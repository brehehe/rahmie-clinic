use app::actions::finance::{TopupDepositInput, topup_patient_deposit};
use app::actions::patients::credit_referral_reward;
use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, open_cashier_session};
use app::actions::refunds::{RequestRefundInput, approve_refund, request_refund};
use app::models::{Branch, Deposit, Invoice, MemberRewardLedger, Patient, Payment, Treatment, User};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

struct Ctx {
    cashier: User,
    approver: User,
    branch: Branch,
    treatment: Treatment,
    patient: Patient,
}

fn line(source_id: laravel::str::Uuid, qty: i32, discount: Option<i64>) -> PosInvoiceLineInput {
    PosInvoiceLineInput {
        item_type: "treatment".to_string(),
        source_id,
        description: "Perawatan uji".to_string(),
        qty,
        discount_amount: discount.map(Decimal::from),
        discount_reason: None,
    }
}

async fn ctx() -> laravel::Result<Ctx> {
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
    let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
    let treatment = Treatment::query()
        .filter(Treatment::code.eq("TRT-FAC-01"))
        .first()
        .await?
        .unwrap();
    let patient = match Patient::query().first().await? {
        Some(p) => p,
        None => {
            laravel::model::create!(Patient {
                company_id: branch.company_id,
                origin_branch_id: branch.id,
                patient_code: "PL-BIZ-PRIMARY".to_string(),
                name: "Pasien Uji".to_string(),
            })
            .await?
        }
    };
    Ok(Ctx {
        cashier,
        approver,
        branch,
        treatment,
        patient,
    })
}

async fn pay_invoice(cx: &Ctx, invoice: &Invoice, key: &str) -> laravel::Result<Payment> {
    process_invoice_payment(ProcessPaymentInput {
        invoice_id: invoice.id,
        branch_id: cx.branch.id,
        cashier_id: cx.cashier.id,
        payment_method: "cash".to_string(),
        amount: invoice.grand_total.clone(),
        cash_received: Some(invoice.grand_total.clone()),
        reference_no: None,
        idempotency_key: key.to_string(),
        deposit_id: None,
    })
    .await
}

#[laravel::test]
async fn deposit_topup_records_a_payment_and_usage_does_not_add_cash() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;

        let deposit = topup_patient_deposit(TopupDepositInput {
            branch: cx.branch.clone(),
            actor_id: cx.cashier.id,
            patient_id: cx.patient.id,
            service_type: "treatment".to_string(),
            tx_type: "topup".to_string(),
            label: "Deposit Uji".to_string(),
            amount: Decimal::from(1_000_000),
            qty_delta: 0,
            payment_method: Some("cash".to_string()),
        })
        .await?;
        assert_eq!(deposit.balance, Decimal::from(1_000_000));

        // The top-up must have produced exactly one cash receipt payment.
        let topup_payments = Payment::query()
            .filter(Payment::patient_id.eq(cx.patient.id))
            .get()
            .await?;
        assert_eq!(topup_payments.len(), 1);
        assert_eq!(topup_payments[0].amount, Decimal::from(1_000_000));
        assert_eq!(topup_payments[0].payment_method, "cash");

        // Using part of the deposit reduces the balance and does not create a second cash receipt.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            cashier_id: cx.cashier.id,
            payment_method: "deposit".to_string(),
            amount: invoice.grand_total.clone(),
            cash_received: None,
            reference_no: None,
            idempotency_key: "biz-deposit-usage".to_string(),
            deposit_id: Some(deposit.id),
        })
        .await?;

        let deposit_after = Deposit::find_or_fail(deposit.id).await?;
        assert_eq!(
            deposit_after.balance,
            Decimal::from(1_000_000) - invoice.grand_total.clone()
        );

        let cash_receipts = Payment::query()
            .filter(Payment::patient_id.eq(cx.patient.id) & Payment::payment_method.ne("deposit"))
            .get()
            .await?;
        assert_eq!(cash_receipts.len(), 1, "using a deposit must not add a cash receipt");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn deposit_topup_requires_an_open_shift() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let result = app
        .scope(async || -> laravel::Result<()> {
            let cx = ctx().await?;
            topup_patient_deposit(TopupDepositInput {
                branch: cx.branch.clone(),
                actor_id: cx.cashier.id,
                patient_id: cx.patient.id,
                service_type: "treatment".to_string(),
                tx_type: "topup".to_string(),
                label: "Deposit Tanpa Shift".to_string(),
                amount: Decimal::from(100_000),
                qty_delta: 0,
                payment_method: Some("cash".to_string()),
            })
            .await?;
            Ok(())
        })
        .await;
    assert!(result.is_err(), "top-up without shift must be rejected");
    Ok(())
}

#[laravel::test]
async fn cashier_uses_only_local_deposits_and_can_pay_the_remainder_in_cash() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (cx, invoice) = app
        .scope(async || -> laravel::Result<_> {
            let cx = ctx().await?;
            open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap();
            laravel::model::create!(Deposit {
                company_id: cx.branch.company_id,
                branch_id: other_branch.id,
                patient_id: cx.patient.id,
                service_type: "treatment",
                label: "Deposit cabang lain",
                balance: Decimal::from(500_000),
            })
            .await?;
            let invoice = create_pos_invoice(
                cx.branch.id,
                cx.cashier.id,
                Some(cx.patient.id),
                vec![line(cx.treatment.id, 1, None)],
            )
            .await?;
            Ok((cx, invoice))
        })
        .await?;
    let patient_search = format!("/finance/deposits/patients?search={}", cx.patient.patient_code);
    app.get(&patient_search).await.assert_redirect();
    app.get(&patient_search)
        .acting_as(&cx.cashier)
        .await
        .assert_ok()
        .assert_json_path("0.id", cx.patient.id.to_string());

    app.post("/pos/deposits")
        .acting_as(&cx.cashier)
        .json(json!({
            "patient_id": cx.patient.id,
            "service_type": "treatment",
            "label": "Deposit QRIS",
            "amount": 10000,
            "payment_method": "qris"
        }))
        .await
        .assert_redirect();
    let deposit = app
        .scope(async || {
            Deposit::query()
                .filter(Deposit::branch_id.eq(cx.branch.id) & Deposit::patient_id.eq(cx.patient.id))
                .first_or_fail()
                .await
        })
        .await?;
    app.get("/pos")
        .acting_as(&cx.cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("invoices.0.deposits", 1)
        .equals("invoices.0.deposits.0.id", deposit.id.to_string());

    let pay_url = format!("/pos/invoices/{}/pay", invoice.id);
    app.post(&pay_url)
        .acting_as(&cx.cashier)
        .json(json!({
            "payment_method": "deposit",
            "deposit_id": deposit.id,
            "amount": 10001,
            "idempotency_key": "deposit-over-balance"
        }))
        .await
        .assert_status(409);

    app.post(&pay_url)
        .acting_as(&cx.cashier)
        .json(json!({
            "payment_method": "deposit",
            "deposit_id": deposit.id,
            "amount": 10000,
            "idempotency_key": "deposit-partial"
        }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice.id, "status": "partially_paid", "paid_amount": 10000 }),
    )
    .await;
    app.assert_database_has(
        "deposit_transactions",
        json!({
            "deposit_id": deposit.id, "invoice_id": invoice.id, "tx_type": "usage", "amount": 10000, "balance_after": 0
        }),
    )
    .await;

    let remaining = (invoice.grand_total - Decimal::from(10_000)).to_string();
    app.post(&pay_url)
        .acting_as(&cx.cashier)
        .json(json!({
            "payment_method": "cash",
            "amount": remaining,
            "cash_received": remaining,
            "idempotency_key": "deposit-remainder"
        }))
        .await
        .assert_redirect();
    app.assert_database_has("invoices", json!({ "id": invoice.id, "status": "paid" }))
        .await;
    let history_url = format!("/finance/deposits?search={}", cx.patient.patient_code);
    app.get(&history_url)
        .acting_as(&cx.cashier)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("transactions", 2)
        .equals("transactions.0.invoiceNumber", invoice.invoice_number)
        .equals("transactions.1.paymentMethod", "qris");
    Ok(())
}

#[laravel::test]
async fn manual_discount_is_allocated_per_line() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        // Facial Standart is 100_000; 10 × = 1_000_000 with a 100_000 discount.
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 10, Some(100_000))],
        )
        .await?;

        assert_eq!(invoice.subtotal, Decimal::from(1_000_000));
        assert_eq!(invoice.discount_total, Decimal::from(100_000));
        assert_eq!(invoice.grand_total, Decimal::from(900_000));

        let items = app::models::InvoiceItem::query()
            .filter(app::models::InvoiceItem::invoice_id.eq(invoice.id))
            .get()
            .await?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].discount_amount, Decimal::from(100_000));
        assert_eq!(items[0].line_total, Decimal::from(900_000));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn discount_beyond_the_line_total_is_clamped() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, Some(999_999_999))],
        )
        .await?;
        assert!(invoice.grand_total >= Decimal::from(0));
        assert_eq!(invoice.grand_total, Decimal::from(0));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn referral_reward_is_capped_credited_once_and_reversed_for_refunds() -> laravel::Result<()> {
    let app = app::testing::configure()
        .with_env("REFERRAL_REWARD_PERCENT", "2")
        .with_env("REFERRAL_REWARD_MAX_PER_INVOICE", "1500")
        .create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let referrer = Patient::query().first().await?.unwrap();
        let referred = laravel::model::create!(Patient {
            company_id: cx.branch.company_id,
            origin_branch_id: cx.branch.id,
            patient_code: "PL-BIZ-REF".to_string(),
            name: "Pasien Direkomendasikan".to_string(),
            referred_by_patient_id: Some(referrer.id),
        })
        .await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(referred.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        let before = Patient::find_or_fail(referrer.id).await?.reward_balance;

        laravel::db::transaction(async |tx| credit_referral_reward(tx, invoice.id, cx.cashier.id).await).await?;
        assert_eq!(Patient::find_or_fail(referrer.id).await?.reward_balance, before);
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let unsupported = Box::pin(process_invoice_payment(ProcessPaymentInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            cashier_id: cx.cashier.id,
            payment_method: "reward".into(),
            amount: invoice.grand_total.clone(),
            cash_received: None,
            reference_no: None,
            idempotency_key: "unavailable-reward-debit".into(),
            deposit_id: None,
        }))
        .await;
        assert!(unsupported.is_err());
        Box::pin(pay_invoice(&cx, &invoice, "loyalty-paid")).await?;

        laravel::db::transaction(async |tx| credit_referral_reward(tx, invoice.id, cx.cashier.id).await).await?;

        let after = Patient::find_or_fail(referrer.id).await?.reward_balance;
        let expected = before.clone() + Decimal::from(1500);
        assert_eq!(after, expected, "reward is credited once per invoice");

        let ledger = MemberRewardLedger::query()
            .filter(MemberRewardLedger::patient_id.eq(referrer.id))
            .filter(MemberRewardLedger::source_invoice_id.eq(invoice.id))
            .get()
            .await?;
        assert_eq!(ledger.len(), 1);

        for remaining_reward in [750, 0] {
            let requested = request_refund(RequestRefundInput {
                invoice_id: invoice.id,
                branch_id: cx.branch.id,
                amount: invoice.grand_total.clone() / Decimal::from(2),
                reason: "Uji refund dan koreksi reward".into(),
                requested_by: cx.cashier.id,
            })
            .await?;
            Box::pin(approve_refund(requested.clone(), cx.approver.id, cx.branch.id)).await?;
            assert!(
                Box::pin(approve_refund(requested, cx.approver.id, cx.branch.id))
                    .await
                    .is_err()
            );
            let balance = Patient::find_or_fail(referrer.id).await?.reward_balance;
            assert_eq!(balance, before.clone() + Decimal::from(remaining_reward));
        }
        Ok(())
    })
    .await
}

#[laravel::test]
async fn referral_reward_stays_off_until_the_rule_is_decided() -> laravel::Result<()> {
    // The reward rate and clawback rules are still an open decision (D11–D13), so the rule must be
    // inert in every environment that has not explicitly opted in.
    let app = app::testing::configure()
        .with_env("FEATURE_REFERRAL_REWARD", "false")
        .create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let referrer = Patient::query().first().await?.unwrap();
        let referred = laravel::model::create!(Patient {
            company_id: cx.branch.company_id,
            origin_branch_id: cx.branch.id,
            patient_code: "PL-BIZ-REF-OFF".to_string(),
            name: "Pasien Tanpa Reward".to_string(),
            referred_by_patient_id: Some(referrer.id),
        })
        .await?;

        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(referred.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        let before = Patient::find_or_fail(referrer.id).await?.reward_balance;

        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        Box::pin(pay_invoice(&cx, &invoice, "loyalty-disabled")).await?;

        let after = Patient::find_or_fail(referrer.id).await?.reward_balance;
        assert_eq!(after, before, "a disabled rule must not move the balance");

        let ledger = MemberRewardLedger::query()
            .filter(MemberRewardLedger::source_invoice_id.eq(invoice.id))
            .get()
            .await?;
        assert!(ledger.is_empty(), "a disabled rule must not write a ledger row");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn refund_cannot_exceed_the_refundable_amount() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        pay_invoice(&cx, &invoice, "biz-refund-pay").await?;

        let too_much = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: invoice.grand_total.clone() + Decimal::from(1),
            reason: "Melebihi".to_string(),
            requested_by: cx.cashier.id,
        })
        .await;
        assert!(too_much.is_err(), "refund above the paid amount is rejected");

        let ok = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: invoice.grand_total.clone(),
            reason: "Komplain".to_string(),
            requested_by: cx.cashier.id,
        })
        .await?;
        assert_eq!(ok.status, "requested");
        Ok(())
    })
    .await
}

#[laravel::test]
async fn refund_approval_requires_a_different_user() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let invoice = create_pos_invoice(
            cx.branch.id,
            cx.cashier.id,
            Some(cx.patient.id),
            vec![line(cx.treatment.id, 1, None)],
        )
        .await?;
        pay_invoice(&cx, &invoice, "biz-refund-maker").await?;

        let refund = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: invoice.grand_total.clone(),
            reason: "Uji maker checker".to_string(),
            requested_by: cx.cashier.id,
        })
        .await?;

        // The requester cannot approve their own refund.
        let self_approve = approve_refund(refund.clone(), cx.cashier.id, cx.branch.id).await;
        assert!(self_approve.is_err(), "maker cannot be checker");

        // A different approver succeeds and a fully refunded invoice becomes `refunded`.
        let approved = approve_refund(refund, cx.approver.id, cx.branch.id).await?;
        assert_eq!(approved.status, "approved");

        let updated = Invoice::find_or_fail(invoice.id).await?;
        assert_eq!(updated.status, "refunded");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn refund_restores_the_original_deposit_without_moving_cash() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (cashier, approver, branch, invoice, payment, deposit, other) = app
        .scope(async || -> laravel::Result<_> {
            let cx = ctx().await?;
            open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
            let input = |label: &str| TopupDepositInput {
                branch: cx.branch.clone(),
                actor_id: cx.cashier.id,
                patient_id: cx.patient.id,
                service_type: "treatment".into(),
                tx_type: "topup".into(),
                label: label.into(),
                amount: Decimal::from(150_000),
                qty_delta: 0,
                payment_method: Some("cash".into()),
            };
            let deposit = Box::pin(topup_patient_deposit(input("Saldo A"))).await?;
            let other = Box::pin(topup_patient_deposit(input("Saldo B"))).await?;
            let invoice = create_pos_invoice(
                cx.branch.id,
                cx.cashier.id,
                Some(cx.patient.id),
                vec![line(cx.treatment.id, 1, None)],
            )
            .await?;
            let pay = |id, key: &str| ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: cx.branch.id,
                cashier_id: cx.cashier.id,
                payment_method: "deposit".into(),
                amount: Decimal::from(50_000),
                cash_received: None,
                reference_no: None,
                idempotency_key: key.into(),
                deposit_id: Some(id),
            };
            let payment = Box::pin(process_invoice_payment(pay(deposit.id, "refund-deposit-a"))).await?;
            assert!(
                Box::pin(process_invoice_payment(pay(other.id, "refund-deposit-a")))
                    .await
                    .is_err()
            );
            Box::pin(process_invoice_payment(pay(other.id, "refund-deposit-b"))).await?;
            assert_eq!(Deposit::find_or_fail(deposit.id).await?.balance, Decimal::from(100_000));
            assert_eq!(Deposit::find_or_fail(other.id).await?.balance, Decimal::from(100_000));
            Ok((cx.cashier, cx.approver, cx.branch, invoice, payment, deposit, other))
        })
        .await?;

    let url = format!("/pos/refunds?invoice_number={}", invoice.invoice_number);
    app.get(&url)
        .acting_as(&cashier)
        .await
        .assert_ok()
        .assert_see(&payment.payment_number);
    app.post("/pos/refunds").acting_as(&cashier).json(serde_json::json!({
        "invoice_id": invoice.id, "payment_id": payment.id, "amount": "40000", "reason": "Koreksi pembayaran deposit",
    })).await.assert_redirect();

    let refund_id = app
        .scope(async || -> laravel::Result<_> {
            let refund = app::models::Refund::query()
                .filter(app::models::Refund::payment_id.eq(payment.id))
                .first()
                .await?
                .unwrap();
            assert_eq!(Deposit::find_or_fail(deposit.id).await?.balance, Decimal::from(100_000));
            Ok(refund.id)
        })
        .await?;
    let approve_url = format!("/pos/refunds/{refund_id}/approve");
    app.post(&approve_url).acting_as(&approver).await.assert_redirect();
    app.post(&approve_url).acting_as(&approver).await.assert_status(409);

    app.scope(async || -> laravel::Result<()> {
        let refund = app::models::Refund::find_or_fail(refund_id).await?;
        assert_eq!(refund.cashier_session_id, None);
        let mutation = app::models::DepositTransaction::query()
            .filter(app::models::DepositTransaction::refund_id.eq(refund_id))
            .first()
            .await?
            .unwrap();
        assert_eq!(mutation.payment_id, Some(payment.id));
        assert_eq!(mutation.deposit_id, deposit.id);
        assert_eq!(mutation.tx_type, "refund_restore");
        assert_eq!(Deposit::find_or_fail(deposit.id).await?.balance, Decimal::from(140_000));
        assert_eq!(Deposit::find_or_fail(other.id).await?.balance, Decimal::from(100_000));
        let report = Box::pin(app::actions::reports::get_cashier_report(
            Some(branch.id),
            None,
            None,
            None,
            None,
        ))
        .await?;
        assert_eq!(report.summary.total_refunded, 0.0);
        assert_eq!(report.summary.total_collected, 300_000.0);
        assert!(
            app::console::db_verify::consistency_problems()
                .await?
                .iter()
                .all(|problem| !problem.contains("saldo deposit"))
        );
        Ok(())
    })
    .await
}
