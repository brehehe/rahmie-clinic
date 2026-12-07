use app::models::{Branch, User};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn income_report_paginates_matching_payments_and_other_income() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (user, branch_id) = app
        .scope(async || -> laravel::Result<_> {
            let user = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let branch_id = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap().id;
            let user_id = user.id;
            db::query!(
                "INSERT INTO payments (id, branch_id, payment_number, payment_method, amount,
                                       idempotency_key, status, paid_at, processed_by)
                 SELECT lpad(n::text, 32, '0')::uuid, {branch_id}, 'REPORT-PAY-' || n, 'cash', 100,
                        'income-report-' || n, CASE WHEN n = 12 THEN 'failed' ELSE 'succeeded' END,
                        '2040-01-01 12:00:00+07'::timestamptz, {user_id}
                 FROM generate_series(1, 12) n"
            )
            .update()
            .await?;
            db::query!(
                "INSERT INTO incomes (id, branch_id, invoice_number, title, recorded_on, amount)
                 VALUES (gen_random_uuid(), {branch_id}, 'REPORT-IN-1', 'Other income', '2040-01-01', 200)"
            )
            .update()
            .await?;

            Ok((user, branch_id))
        })
        .await?;

    let url = format!("/reports/incomes?branch_id={branch_id}&start_date=2040-01-01&end_date=2040-01-01&per_page=10");
    app.get(&url)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("reports/Incomes")
        .has_count("rows", 10)
        .equals("rows.0.documentNumber", "REPORT-PAY-11")
        .equals("rows.9.documentNumber", "REPORT-PAY-2")
        .equals("pagination.total", 12)
        .equals("pagination.hasMore", true);

    app.get(format!("{url}&page=2"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("rows", 2)
        .equals("rows.0.documentNumber", "REPORT-PAY-1")
        .equals("rows.1.documentNumber", "REPORT-IN-1")
        .equals("pagination.from", 11)
        .equals("pagination.to", 12)
        .equals("pagination.hasMore", false);

    for page in [120_000, i64::MAX] {
        app.get(format!("{url}&page={page}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("rows", 0)
            .equals("pagination.totalPages", 2)
            .equals("pagination.total", 12)
            .equals("pagination.hasMore", false);
    }

    Ok(())
}
