use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, get_pos_workspace_data, open_cashier_session};
use app::actions::refunds::{RequestRefundInput, approve_refund, request_refund_from_payment};
use app::actions::reports::{get_cashier_report, get_finance_report};
use app::models::{Branch, Invoice, MemberRewardLedger, Patient, Payment, Treatment, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

#[laravel::test]
async fn split_member_reward_is_capped_and_refunded_to_the_original_wallet() -> laravel::Result<()> {
    let app = app::testing::configure()
        .with_env("FEATURE_MEMBER_REWARD_REDEEM", "true")
        .with_env("MEMBER_REWARD_MAX_PERCENT", "30")
        .create();
    app.seed(app::seeders::database).await;

    let (cashier, approver, doctor, branch, invoice, wallet_payment, buyer, referrer) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let approver = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let treatment = Treatment::query()
                .filter(Treatment::code.eq("TRT-FAC-01"))
                .first()
                .await?
                .unwrap();
            let referrer = create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "RW-SPLIT-REF".to_string(),
                name: "Perekomendasi".to_string(),
            })
            .await?;
            let buyer = create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "RW-SPLIT-BUY".to_string(),
                name: "Pemilik Saldo".to_string(),
                member_position: "member".to_string(),
                referred_by_patient_id: Some(referrer.id),
                reward_balance: Decimal::from(50_000),
            })
            .await?;

            open_cashier_session(branch.id, cashier.id, Decimal::from(5_000)).await?;
            let invoice = create_pos_invoice(
                branch.id,
                cashier.id,
                Some(buyer.id),
                vec![PosInvoiceLineInput {
                    item_type: "treatment".into(),
                    source_id: treatment.id,
                    description: treatment.name,
                    qty: 1,
                    discount_amount: None,
                    discount_reason: None,
                }],
            )
            .await?;
            assert_eq!(invoice.grand_total, Decimal::from(100_000));

            let pay = |method: &str, amount, key: &str| ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: branch.id,
                cashier_id: cashier.id,
                payment_method: method.into(),
                amount: Decimal::from(amount),
                cash_received: (method == "cash").then(|| Decimal::from(amount)),
                reference_no: None,
                idempotency_key: key.into(),
                deposit_id: None,
            };

            let wallet_payment = Box::pin(process_invoice_payment(pay("reward", 20_000, "wallet-split-first"))).await?;
            let retry = Box::pin(process_invoice_payment(pay("reward", 20_000, "wallet-split-first"))).await?;
            assert_eq!(retry.id, wallet_payment.id);
            assert!(
                Box::pin(process_invoice_payment(pay("reward", 20_001, "wallet-split-first")))
                    .await
                    .is_err()
            );
            assert!(
                Box::pin(process_invoice_payment(pay("reward", 10_001, "wallet-split-over")))
                    .await
                    .is_err()
            );
            assert!(
                Payment::query()
                    .filter(Payment::idempotency_key.eq("wallet-split-over"))
                    .first()
                    .await?
                    .is_none()
            );
            let workspace = Box::pin(get_pos_workspace_data(Some(branch.id), cashier.id, &Default::default())).await?;
            let quote = workspace
                .invoices
                .iter()
                .find(|row| row.id == invoice.id.to_string())
                .unwrap()
                .reward
                .as_ref()
                .unwrap();
            assert_eq!(quote.balance, 30_000.0);
            assert_eq!(quote.max_amount, 10_000.0);

            let second = Box::pin(process_invoice_payment(pay("reward", 10_000, "wallet-split-second"))).await?;
            let cash = Box::pin(process_invoice_payment(pay("cash", 70_000, "wallet-split-cash"))).await?;
            assert_eq!(
                Patient::find_or_fail(referrer.id).await?.reward_balance,
                Decimal::from(700)
            );
            let workspace = Box::pin(get_pos_workspace_data(Some(branch.id), cashier.id, &Default::default())).await?;
            let shift = workspace.active_session.unwrap();
            assert_eq!(shift.expected_cash, 75_000.0);
            assert_eq!(shift.non_cash_collected, 0.0);

            let request = |amount| RequestRefundInput {
                invoice_id: invoice.id,
                branch_id: branch.id,
                amount: Decimal::from(amount),
                reason: "Uji refund terpisah".into(),
                requested_by: cashier.id,
            };
            assert!(Box::pin(request_refund_from_payment(request(1), None)).await.is_err());
            assert!(
                Box::pin(request_refund_from_payment(request(20_001), Some(wallet_payment.id)))
                    .await
                    .is_err()
            );
            let cash_refund = Box::pin(request_refund_from_payment(request(70_000), Some(cash.id))).await?;
            Box::pin(approve_refund(cash_refund, approver.id, branch.id)).await?;
            assert_eq!(
                Patient::find_or_fail(referrer.id).await?.reward_balance,
                Decimal::from(0)
            );

            let second_refund = Box::pin(request_refund_from_payment(request(10_000), Some(second.id))).await?;
            assert!(
                Box::pin(request_refund_from_payment(request(1), Some(second.id)))
                    .await
                    .is_err()
            );
            Box::pin(approve_refund(second_refund.clone(), approver.id, branch.id)).await?;
            assert!(
                Box::pin(approve_refund(second_refund, approver.id, branch.id))
                    .await
                    .is_err()
            );
            Ok((
                cashier,
                approver,
                doctor,
                branch,
                invoice,
                wallet_payment,
                buyer,
                referrer,
            ))
        })
        .await?;

    let refunds_url = format!("/pos/refunds?invoice_number={}", invoice.invoice_number);
    app.get(&refunds_url).acting_as(&doctor).await.assert_forbidden();
    app.get(&refunds_url).acting_as(&cashier).await.assert_ok();
    let payload = serde_json::json!({
        "invoice_id": invoice.id, "payment_id": wallet_payment.id, "amount": "20000.00", "reason": "Saldo dikembalikan"
    });
    app.post("/pos/refunds")
        .acting_as(&cashier)
        .json(payload)
        .await
        .assert_redirect();
    let refund_id: Uuid = app
        .scope(async || -> laravel::Result<_> {
            Ok(app::models::Refund::query()
                .filter(app::models::Refund::payment_id.eq(wallet_payment.id))
                .first()
                .await?
                .unwrap()
                .id)
        })
        .await?;
    let approve_url = format!("/pos/refunds/{refund_id}/approve");
    app.post(&approve_url).acting_as(&cashier).await.assert_forbidden();
    app.get(&refunds_url).acting_as(&approver).await.assert_ok();
    app.post(&approve_url).acting_as(&approver).await.assert_redirect();

    app.scope(async || -> laravel::Result<()> {
        let refund = app::models::Refund::find_or_fail(refund_id).await?;
        assert_eq!(refund.payment_method, "reward");
        assert_eq!(refund.cashier_session_id, None);
        assert_eq!(
            Patient::find_or_fail(buyer.id).await?.reward_balance,
            Decimal::from(50_000)
        );
        assert_eq!(
            Patient::find_or_fail(referrer.id).await?.reward_balance,
            Decimal::from(0)
        );
        assert_eq!(Invoice::find_or_fail(invoice.id).await?.status, "refunded");
        let debit = MemberRewardLedger::query()
            .filter(MemberRewardLedger::source_payment_id.eq(wallet_payment.id))
            .first()
            .await?
            .unwrap();
        let credit = MemberRewardLedger::query()
            .filter(MemberRewardLedger::source_refund_id.eq(refund_id))
            .first()
            .await?
            .unwrap();
        assert_eq!(debit.amount, Decimal::from(-20_000));
        assert_eq!(credit.amount, Decimal::from(20_000));
        assert_eq!(credit.patient_id, buyer.id);

        let cashier_report = Box::pin(get_cashier_report(Some(branch.id), None, None, None, None)).await?;
        assert_eq!(cashier_report.summary.total_collected, 70_000.0);
        assert_eq!(cashier_report.summary.total_refunded, 70_000.0);
        assert!(
            cashier_report
                .methods
                .iter()
                .any(|m| m.payment_method == "REFUND · REWARD" && m.total_amount == -30_000.0)
        );
        let finance = Box::pin(get_finance_report(Some(branch.id), None, None, None, None)).await?;
        assert_eq!(finance.summary.invoice_revenue, 70_000.0);
        Ok(())
    })
    .await
}
