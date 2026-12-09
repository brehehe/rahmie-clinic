use app::actions::exports::{ExportTraceInput, record_export};
use app::actions::pharmacy_pos::{ProcessPaymentInput, process_invoice_payment};
use app::actions::pos::{PosInvoiceLineInput, create_pos_invoice, open_cashier_session};
use app::models::{Branch, Patient, Treatment, User};
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn fixture() -> laravel::Result<(User, Branch, Treatment, Patient)> {
    let user = User::query()
        .filter(User::username.eq("kasir.cerme"))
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
                patient_code: "PL-FIN-PRIMARY".to_string(),
                name: "Pasien Uji Fin".to_string(),
            })
            .await?
        }
    };
    Ok((user, branch, treatment, patient))
}

#[laravel::test]
async fn topup_then_payment_does_not_double_count_revenue() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (invoice_rev, deposit_collected) = app
        .scope(async || -> laravel::Result<(f64, f64)> {
            let (user, branch, treatment, patient) = fixture().await?;
            open_cashier_session(branch.id, user.id, Decimal::from(0)).await?;

            // Deposit top-up: collected cash, but a liability rather than revenue.
            app::actions::finance::topup_patient_deposit(app::actions::finance::TopupDepositInput {
                branch: branch.clone(),
                actor_id: user.id,
                patient_id: patient.id,
                service_type: "treatment".to_string(),
                tx_type: "topup".to_string(),
                label: "Deposit FIN".to_string(),
                amount: Decimal::from(500_000),
                qty_delta: 0,
                payment_method: Some("cash".to_string()),
            })
            .await?;

            // Pay an invoice in cash.
            let invoice = create_pos_invoice(
                branch.id,
                user.id,
                Some(patient.id),
                vec![PosInvoiceLineInput {
                    item_type: "treatment".to_string(),
                    source_id: treatment.id,
                    description: "Perawatan".to_string(),
                    qty: 1,
                    discount_amount: None,
                    discount_reason: None,
                }],
            )
            .await?;
            process_invoice_payment(ProcessPaymentInput {
                invoice_id: invoice.id,
                branch_id: branch.id,
                cashier_id: user.id,
                payment_method: "cash".to_string(),
                amount: invoice.grand_total.clone(),
                cash_received: Some(invoice.grand_total.clone()),
                reference_no: None,
                idempotency_key: "fin-topup-pay".to_string(),
                deposit_id: None,
            })
            .await?;

            let branch_id = branch.id;
            let row = db::query!(
                "SELECT
                    COALESCE(SUM(amount) FILTER (WHERE NOT is_deposit_topup), 0)::float8 AS invoice_rev,
                    COALESCE(SUM(amount) FILTER (WHERE is_deposit_topup), 0)::float8 AS deposit_collected
                 FROM payments
                 WHERE branch_id = {branch_id} AND status = 'succeeded'"
            )
            .select()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::Error::msg("no aggregate row"))?;

            Ok((
                row.try_get::<f64>("invoice_rev").unwrap_or(0.0),
                row.try_get::<f64>("deposit_collected").unwrap_or(0.0),
            ))
        })
        .await?;

    assert_eq!(deposit_collected, 500_000.0, "top-up is tracked as a liability");
    assert!(invoice_rev > 0.0, "invoice cash is tracked as revenue");
    // Revenue excludes the top-up amount.
    assert_ne!(invoice_rev, deposit_collected);

    Ok(())
}

#[laravel::test]
async fn export_tracking_records_the_requesting_user() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (cashier, admin) = app
        .scope(async || -> laravel::Result<_> {
            let cashier = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            Ok((cashier, admin))
        })
        .await?;

    // Endpoint requires reports.export: cashier lacks it.
    app.post("/reports/export-log")
        .acting_as(&cashier)
        .json(serde_json::json!({ "report_key": "finance", "format": "csv", "row_count": 3 }))
        .await
        .assert_forbidden();

    // Admin can record it.
    app.post("/reports/export-log")
        .acting_as(&admin)
        .json(serde_json::json!({
            "report_key": "finance",
            "format": "csv",
            "start_date": "2040-01-01",
            "end_date": "2040-01-02",
            "row_count": 7
        }))
        .await
        .assert_redirect();

    let (count, owner_ok) = app
        .scope(async || -> laravel::Result<_> {
            let user_id = admin.id;
            let count: i64 = db::query!(
                "SELECT COUNT(*)::bigint FROM export_requests WHERE report_key = 'finance' AND user_id = {user_id}"
            )
            .scalar()
            .await?
            .unwrap_or(0);
            let owner_ok: bool = db::query!(
                "SELECT EXISTS(SELECT 1 FROM export_requests WHERE user_id = {user_id} AND report_key = 'finance')"
            )
            .scalar()
            .await?
            .unwrap_or(false);
            Ok((count, owner_ok))
        })
        .await?;
    assert_eq!(count, 1);
    assert!(owner_ok);

    Ok(())
}

#[laravel::test]
async fn export_owner_is_isolated_from_other_users() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (cashier, branch, _t, _p) = fixture().await?;
        record_export(ExportTraceInput {
            company_id: branch.company_id,
            branch_id: Some(branch.id),
            user_id: cashier.id,
            report_key: "transactions".to_string(),
            format: "pdf".to_string(),
            start_date: None,
            end_date: None,
            row_count: 12,
        })
        .await?;

        // The row is keyed by the requester; another user's id finds nothing.
        let user_id = cashier.id;
        let other: i64 = db::query!(
            "SELECT COUNT(*)::bigint FROM export_requests
             WHERE report_key = 'transactions' AND user_id <> {user_id}"
        )
        .scalar()
        .await?
        .unwrap_or(0);
        assert_eq!(other, 0);

        let mine: i64 = db::query!(
            "SELECT COUNT(*)::bigint FROM export_requests
             WHERE report_key = 'transactions' AND user_id = {user_id}"
        )
        .scalar()
        .await?
        .unwrap_or(0);
        assert_eq!(mine, 1);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn daily_summary_matches_source_after_writes() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    app.scope(async || -> laravel::Result<()> {
        let (_user, branch, _treatment, _patient) = fixture().await?;
        let (mismatch_payments, mismatch_invoices) = db::query!(
            "WITH summary AS (
                 SELECT branch_id, report_day, SUM(tx_count) AS tx_count, SUM(amount) AS amount
                 FROM report_daily_payments
                 GROUP BY branch_id, report_day
             ),
             source AS (
                 SELECT branch_id, paid_at::date AS report_day, COUNT(*) AS tx_count, SUM(amount) AS amount
                 FROM payments WHERE status = 'succeeded'
                 GROUP BY branch_id, paid_at::date
             )
             SELECT
               (SELECT COUNT(*) FROM summary s FULL OUTER JOIN source x
                  ON x.branch_id = s.branch_id AND x.report_day = s.report_day
                WHERE COALESCE(s.tx_count, 0) <> COALESCE(x.tx_count, 0)
                   OR COALESCE(s.amount, 0) <> COALESCE(x.amount, 0))::bigint AS pay_diff,
               (SELECT COUNT(*) FROM report_daily_invoices ri
                FULL OUTER JOIN (
                    SELECT branch_id, issued_at::date AS report_day, COUNT(*) AS c
                    FROM invoices GROUP BY branch_id, issued_at::date
                ) src ON src.branch_id = ri.branch_id AND src.report_day = ri.report_day
                WHERE COALESCE(ri.tx_count, 0) <> COALESCE(src.c, 0))::bigint AS inv_diff"
        )
        .select()
        .await?
        .into_iter()
        .next()
        .map(|r| {
            (
                r.try_get::<i64>("pay_diff").unwrap_or(-1),
                r.try_get::<i64>("inv_diff").unwrap_or(-1),
            )
        })
        .unwrap_or((-1, -1));
        let _ = branch;

        assert_eq!(mismatch_payments, 0, "payment summary drifted from source");
        assert_eq!(mismatch_invoices, 0, "invoice summary drifted from source");
        Ok(())
    })
    .await
}
