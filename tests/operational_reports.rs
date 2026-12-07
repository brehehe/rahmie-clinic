use app::actions::reports::{get_cashier_report, get_transactions_report};
use app::models::{Branch, User};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn cashier_and_transaction_reports_keep_exact_totals_across_date_ranges() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (user, branch_id) = app
        .scope(async || -> laravel::Result<_> {
            let user = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let branch = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap().id;
            let branch_id = branch.id;
            let company_id = branch.company_id;
            let actor = user.id;

            db::query!(
                "INSERT INTO payments (id, branch_id, payment_number, payment_method, amount,
                                       idempotency_key, status, paid_at, processed_by)
                 SELECT gen_random_uuid(), branch, number, method, amount, number, status,
                        paid_at::timestamp, {actor}
                 FROM (VALUES
                     ({branch_id}, 'OP-PAY-1', 'cash', 100.25, 'succeeded', '2040-01-31 23:59:59.999999'),
                     ({branch_id}, 'OP-PAY-2', 'cash', 50.50, 'succeeded', '2040-02-01 00:00:00'),
                     ({branch_id}, 'OP-PAY-3', 'card', 20.25, 'succeeded', '2040-02-02 23:59:59.999999'),
                     ({branch_id}, 'OP-PAY-4', 'cash', 500, 'failed', '2040-01-01 00:00:00'),
                     ({branch_id}, 'OP-PAY-5', 'cash', 500, 'succeeded', '2040-02-03 00:00:00'),
                     ({other_branch}, 'OP-PAY-6', 'card', 1000, 'succeeded', '2040-02-02 08:00:00')
                 ) AS fixture(branch, number, method, amount, status, paid_at)"
            )
            .update()
            .await?;

            db::query!(
                "INSERT INTO invoices (id, company_id, branch_id, invoice_number, subtotal,
                                       grand_total, paid_amount, status, issued_at)
                 SELECT gen_random_uuid(), {company_id}, branch, number, grand, grand, paid,
                        status, issued_at::timestamp
                 FROM (VALUES
                     ({branch_id}, 'OP-INV-1', 100, 100, 'paid', '2040-01-31 23:59:59.999999'),
                     ({branch_id}, 'OP-INV-2', 80, 30, 'partially_paid', '2040-02-01 00:00:00'),
                     ({branch_id}, 'OP-INV-3', 60, 0, 'voided', '2040-02-02 23:59:59.999999'),
                     ({branch_id}, 'OP-INV-4', 10, 15, 'paid', '2040-02-02 12:00:00'),
                     ({branch_id}, 'OP-INV-5', 500, 0, 'issued', '2040-02-03 00:00:00'),
                     ({other_branch}, 'OP-INV-6', 200, 0, 'issued', '2040-02-02 08:00:00')
                 ) AS fixture(branch, number, grand, paid, status, issued_at)"
            )
            .update()
            .await?;

            Ok((user, branch_id))
        })
        .await?;

    let filters = format!("branch_id={branch_id}&start_date=2040-01-01&end_date=2040-02-02");
    app.get(format!("/reports/cashier?{filters}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("summary.totalPayments", 3)
        .equals("summary.totalCollected", 171.0)
        .has_count("methods", 2)
        .equals("methods.0.paymentMethod", "cash")
        .equals("methods.0.txCount", 2)
        .equals("methods.0.totalAmount", 150.75);

    app.get(format!("/reports/transactions?{filters}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 4)
        .equals("summary.totalGrand", 250.0)
        .equals("summary.totalPaid", 145.0)
        .equals("summary.totalOutstanding", 110.0)
        .equals("summary.paidCount", 2)
        .equals("summary.unpaidCount", 1)
        .has_count("chart_series", 3)
        .equals("chart_series.1.date", "2040-02-01")
        .equals("chart_series.2.grandTotal", 70.0);

    app.scope(async || -> laravel::Result<()> {
        let cashier = get_cashier_report(None, Some("2040-01-01"), Some("2040-02-02"), None, None).await?;
        assert_eq!(cashier.summary.total_payments, 4);
        assert_eq!(cashier.summary.total_collected, 1171.0);

        let transactions = get_transactions_report(None, Some("2040-01-01"), Some("2040-02-02"), None, None).await?;
        assert_eq!(transactions.pagination.total, 5);
        assert_eq!(transactions.summary.total_outstanding, 310.0);
        assert_eq!(transactions.chart_series[2].grand_total, 270.0);
        Ok(())
    })
    .await?;

    app.scope(async || -> laravel::Result<()> {
        let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap().id;
        db::query!(
            "UPDATE payments
             SET status = CASE WHEN payment_number = 'OP-PAY-1' THEN 'failed' ELSE 'succeeded' END
             WHERE payment_number IN ('OP-PAY-1', 'OP-PAY-4')"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE payments SET paid_at = '2040-02-03', branch_id = {other_branch}
             WHERE payment_number = 'OP-PAY-2'"
        )
        .update()
        .await?;
        db::query!("DELETE FROM payments WHERE payment_number = 'OP-PAY-6'")
            .delete()
            .await?;

        db::query!("UPDATE invoices SET paid_amount = 80, status = 'paid' WHERE invoice_number = 'OP-INV-2'")
            .update()
            .await?;
        db::query!("UPDATE invoices SET branch_id = {other_branch} WHERE invoice_number = 'OP-INV-3'")
            .update()
            .await?;
        db::query!("DELETE FROM invoices WHERE invoice_number = 'OP-INV-6'")
            .delete()
            .await?;

        let rolled_back: laravel::Result<()> = db::transaction(async |tx| {
            db::query!(tx, "DELETE FROM payments WHERE payment_number = 'OP-PAY-3'")
                .delete()
                .await?;
            db::query!(tx, "DELETE FROM invoices WHERE invoice_number = 'OP-INV-1'")
                .delete()
                .await?;
            Err(laravel::abort(409))
        })
        .await;
        assert!(rolled_back.is_err());

        let cashier = get_cashier_report(None, Some("2040-01-01"), Some("2040-02-02"), None, None).await?;
        assert_eq!(cashier.summary.total_payments, 2);
        assert_eq!(cashier.summary.total_collected, 520.25);

        let transactions = get_transactions_report(None, Some("2040-01-01"), Some("2040-02-02"), None, None).await?;
        assert_eq!(transactions.pagination.total, 4);
        assert_eq!(transactions.summary.total_grand, 250.0);
        assert_eq!(transactions.summary.total_paid, 195.0);
        assert_eq!(transactions.summary.total_outstanding, 60.0);
        assert_eq!(transactions.summary.paid_count, 3);
        assert_eq!(transactions.summary.unpaid_count, 0);
        Ok(())
    })
    .await?;

    app.get(format!("/reports/transactions?{filters}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 3)
        .equals("summary.totalOutstanding", 0.0);

    Ok(())
}
