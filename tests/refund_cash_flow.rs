//! A refund must move money, not just change a status (audit finding #5).
//!
//! Before this, approving a refund flipped the invoice to `refunded` while no cash left the drawer
//! and no report mentioned the refund. The cashier's expected cash therefore stayed at the
//! pre-refund figure, and every shift that refunded anything closed with a fake shortfall.

use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};
use app::actions::pos::{
    PosInvoiceLineInput, close_cashier_session, create_pos_invoice, get_pos_workspace_data, open_cashier_session,
};
use app::actions::refunds::{RequestRefundInput, approve_refund, refundable_amount, request_refund};
use app::models::{Branch, Invoice, Refund, Treatment, User};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

struct Ctx {
    cashier: User,
    approver: User,
    branch: Branch,
    treatment: Treatment,
}

fn line(source_id: laravel::str::Uuid) -> PosInvoiceLineInput {
    PosInvoiceLineInput {
        item_type: "treatment".to_string(),
        source_id,
        description: "Perawatan uji refund".to_string(),
        qty: 1,
        discount_amount: None,
        discount_reason: None,
    }
}

async fn ctx() -> laravel::Result<Ctx> {
    let cashier = User::query()
        .filter(User::username.eq("kasir.cerme"))
        .first()
        .await?
        .unwrap();
    // A different person, so maker ≠ checker holds.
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
    Ok(Ctx {
        cashier,
        approver,
        branch,
        treatment,
    })
}

/// Creates and fully pays a cash invoice, returning it.
async fn paid_invoice(cx: &Ctx, key: &str) -> laravel::Result<Invoice> {
    let invoice = create_pos_invoice(cx.branch.id, cx.cashier.id, None, vec![line(cx.treatment.id)]).await?;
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
    .await?;
    Invoice::query()
        .filter(Invoice::id.eq(invoice.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

#[laravel::test]
async fn a_cash_refund_reduces_the_shifts_expected_cash() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        let session = open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(200_000))
            .await?
            .id;
        let invoice = paid_invoice(&cx, "refund-shift-1").await?;
        assert_eq!(invoice.grand_total, Decimal::from(100_000));

        // Refund 40.000 of the 100.000 paid.
        let requested = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: Decimal::from(40_000),
            reason: "Pasien membatalkan sebagian tindakan".to_string(),
            requested_by: cx.cashier.id,
        })
        .await?;

        // No shift is open for the approver yet. Approval must still succeed — refusing it would be a
        // policy nobody agreed to — it just cannot attribute the payout to a shift.
        approve_refund(requested, cx.approver.id, cx.branch.id).await?;

        let stored = Refund::query()
            .filter(Refund::invoice_id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(stored.payment_method, "cash");
        assert_eq!(stored.cashier_id, Some(cx.approver.id));
        assert_eq!(stored.cashier_session_id, None);

        // A second refund, this time with the approver's own shift open, is attributed to that shift.
        let second = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: Decimal::from(30_000),
            reason: "Koreksi tindakan".to_string(),
            requested_by: cx.cashier.id,
        })
        .await?;
        let approver_session = open_cashier_session(cx.branch.id, cx.approver.id, Decimal::from(0))
            .await?
            .id;
        approve_refund(second, cx.approver.id, cx.branch.id).await?;

        let attributed = Refund::query()
            .filter(Refund::invoice_id.eq(invoice.id) & Refund::amount.eq(Decimal::from(30_000)))
            .first()
            .await?
            .unwrap();
        assert_eq!(attributed.cashier_session_id, Some(approver_session));

        let workspace = get_pos_workspace_data(Some(cx.branch.id), cx.approver.id, &Default::default()).await?;
        let active_shift = workspace.active_session.unwrap();
        assert_eq!(active_shift.cash_refunded, 30_000.0);
        assert_eq!(active_shift.expected_cash, -30_000.0);

        // Closing the approver's shift must account for the 30.000 handed back: expected cash is
        // 0 opening + 0 collected - 30.000 refunded = -30.000, so closing with 0 cash leaves a
        // +30.000 variance instead of pretending nothing happened.
        close_cashier_session(
            approver_session,
            cx.branch.id,
            cx.approver.id,
            Decimal::from(0),
            Some("Selisih kas refund tunai".to_string()),
        )
        .await?;

        let variance: Option<Option<Decimal>> =
            db::query!("SELECT variance_amount FROM cashier_sessions WHERE id = {approver_session}")
                .scalar()
                .await?;
        assert_eq!(variance, Some(Some(Decimal::from(30_000))));

        // The original cashier's shift is untouched by the other shift's refund.
        let cashier_variance: Option<Option<Decimal>> =
            db::query!("SELECT variance_amount FROM cashier_sessions WHERE id = {session}")
                .scalar()
                .await?;
        assert_eq!(cashier_variance, Some(None));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_refund_appears_in_the_cashier_report_as_money_out() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let invoice = paid_invoice(&cx, "refund-report-1").await?;

        let requested = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: Decimal::from(25_000),
            reason: "Kelebihan bayar".to_string(),
            requested_by: cx.cashier.id,
        })
        .await?;
        open_cashier_session(cx.branch.id, cx.approver.id, Decimal::from(0)).await?;
        approve_refund(requested, cx.approver.id, cx.branch.id).await?;

        let report = app::actions::reports::get_cashier_report(Some(cx.branch.id), None, None, None, None).await?;
        let refund_row = report
            .methods
            .iter()
            .find(|m| m.payment_method.starts_with("REFUND"))
            .expect("baris refund harus muncul di laporan kasir");
        assert_eq!(refund_row.tx_count, 1);
        assert_eq!(refund_row.total_amount, -25_000.0);

        // The refund must not be subtracted from the money collected a second time. `total_collected`
        // is what came in (100.000); the refund is reported on its own line and in its own total.
        assert_eq!(
            report.summary.total_collected, 100_000.0,
            "total_collected harus tetap jumlah uang yang masuk, bukan dikurangi refund"
        );
        assert_eq!(report.summary.total_refunded, 25_000.0);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn refunds_cannot_exceed_what_was_paid() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let cx = ctx().await?;
        open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
        let invoice = paid_invoice(&cx, "refund-cap-1").await?;

        let first = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: Decimal::from(60_000),
            reason: "Refund pertama".to_string(),
            requested_by: cx.cashier.id,
        })
        .await?;
        open_cashier_session(cx.branch.id, cx.approver.id, Decimal::from(0)).await?;
        approve_refund(first, cx.approver.id, cx.branch.id).await?;

        // Only 40.000 of the 100.000 is left, so asking for 50.000 must be refused.
        let over = request_refund(RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: Decimal::from(50_000),
            reason: "Melebihi sisa".to_string(),
            requested_by: cx.cashier.id,
        })
        .await;
        assert!(over.is_err(), "refund melebihi sisa seharusnya ditolak");

        let stored = Invoice::query()
            .filter(Invoice::id.eq(invoice.id))
            .first()
            .await?
            .unwrap();
        assert_eq!(refundable_amount(&stored).await?, Decimal::from(40_000));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn split_payment_retries_and_refunds_are_bounded_per_source() -> laravel::Result<()> {
    use app::actions::refunds::request_refund_from_payment;
    use serde_json::json;
    let app = app::testing::create();
    app.seed(app::seeders::database).await;
    let (cx, invoice) = app
        .scope(async || -> laravel::Result<_> {
            let cx = ctx().await?;
            open_cashier_session(cx.branch.id, cx.cashier.id, Decimal::from(0)).await?;
            let invoice = create_pos_invoice(cx.branch.id, cx.cashier.id, None, vec![line(cx.treatment.id)]).await?;
            Ok((cx, invoice))
        })
        .await?;
    let url = format!("/pos/invoices/{}/pay", invoice.id);
    for (method, amount, paid, status) in [
        ("cash", 40_000, 40_000, "partially_paid"),
        ("qris", 60_000, 100_000, "paid"),
    ] {
        let payload = json!({"payment_method":method,"amount":amount.to_string(),
            "cash_received":(method=="cash").then(||amount.to_string()), "reference_no":(method=="qris").then(||"QRIS-SPLIT-01"), "idempotency_key":format!("split-{method}")});
        for _ in 0..2 {
            app.post(&url)
                .acting_as(&cx.cashier)
                .json(payload.clone())
                .await
                .assert_redirect();
        }
        let stored = app.scope(async || Invoice::find_or_fail(invoice.id).await).await?;
        assert_eq!(stored.status, status);
        assert_eq!(stored.paid_amount, Decimal::from(paid));
    }
    app.assert_database_count("payments", 2).await;
    app.assert_database_count("payment_allocations", 2).await;
    app.scope(async || -> laravel::Result<()> {
        let request = |amount| RequestRefundInput {
            invoice_id: invoice.id,
            branch_id: cx.branch.id,
            amount: Decimal::from(amount),
            reason: "Uji pengembalian sesuai sumber".into(),
            requested_by: cx.cashier.id,
        };
        for (method, amount) in [("cash", 40_000), ("qris", 60_000)] {
            let key = format!("split-{method}");
            let id = db::query!("SELECT id FROM payments WHERE idempotency_key = {key}")
                .scalar::<laravel::str::Uuid>()
                .await?
                .unwrap();
            assert!(
                request_refund_from_payment(request(amount + 1), Some(id))
                    .await
                    .is_err()
            );
            let refund = request_refund_from_payment(request(amount), Some(id)).await?;
            assert_eq!(refund.payment_method, method);
            assert!(request_refund_from_payment(request(1), Some(id)).await.is_err());
            assert!(
                approve_refund(refund.clone(), cx.cashier.id, cx.branch.id)
                    .await
                    .is_err()
            );
            approve_refund(refund.clone(), cx.approver.id, cx.branch.id).await?;
            assert!(approve_refund(refund, cx.approver.id, cx.branch.id).await.is_err());
        }
        let stored = Invoice::find_or_fail(invoice.id).await?;
        assert_eq!(stored.status, "refunded");
        assert_eq!(refundable_amount(&stored).await?, Decimal::from(0));
        Ok(())
    })
    .await?;
    app.assert_database_count("refunds", 2).await;
    Ok(())
}
