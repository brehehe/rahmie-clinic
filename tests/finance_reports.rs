use app::models::{Branch, User};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn finance_report_preserves_totals_and_branch_scope() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (user, branch_id, other_branch) = app
        .scope(async || -> laravel::Result<_> {
            let user = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let branch_id = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap().id;
            let other_branch = Branch::query().filter(Branch::code.eq("02")).first().await?.unwrap().id;
            let actor_id = user.id;

            db::query!(
                "INSERT INTO payments (id, branch_id, payment_number, payment_method, amount,
                                       idempotency_key, status, paid_at, processed_by)
                 SELECT gen_random_uuid(), branch, number, method, amount, number, status,
                        paid_at::timestamp, {actor_id}
                 FROM (VALUES
                     ({branch_id}, 'FIN-1', 'cash', 100.25, 'succeeded', '2040-01-01 16:00:00'),
                     ({branch_id}, 'FIN-2', 'cash', 50.50, 'succeeded', '2040-01-02 06:59:59.999999'),
                     ({branch_id}, 'FIN-3', 'card', 20.25, 'succeeded', '2040-01-02 07:00:00'),
                     ({branch_id}, 'FIN-4', 'card', 500, 'failed', '2040-01-02 16:00:00'),
                     ({other_branch}, 'FIN-5', 'card', 1000, 'succeeded', '2040-01-02 16:00:00')
                 ) AS fixture(branch, number, method, amount, status, paid_at)"
            )
            .update()
            .await?;
            db::query!(
                "INSERT INTO incomes (id, branch_id, invoice_number, title, recorded_on, amount)
                 VALUES (gen_random_uuid(), {branch_id}, 'FIN-IN', 'Other income', '2040-01-02', 10.25)"
            )
            .update()
            .await?;
            db::query!(
                "INSERT INTO expenses (id, branch_id, invoice_number, title, recorded_on, amount, status)
                 VALUES (gen_random_uuid(), {branch_id}, 'FIN-OUT-1', 'Approved', '2040-01-02', 5.5, 'approved'),
                        (gen_random_uuid(), {branch_id}, 'FIN-OUT-2', 'Recorded', '2040-01-02', 8, 'recorded')"
            )
            .update()
            .await?;

            Ok((user, branch_id, other_branch))
        })
        .await?;

    let url = format!("/reports/finance?branch_id={branch_id}&start_date=2040-01-01&end_date=2040-01-02");
    app.get(&url).await.assert_redirect();
    app.get(format!("/reports/finance?branch_id={other_branch}"))
        .acting_as(&user)
        .await
        .assert_forbidden();

    for (timezone, first_day_income, second_day_income) in [("Asia/Jakarta", 100.25, 81.0), ("UTC", 150.75, 30.5)] {
        app.scope(async || {
            db::query!("SELECT set_config('TimeZone', {timezone}, true)")
                .scalar::<String>()
                .await
        })
        .await?;

        app.get(&url)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component("reports/Finance")
            .has_count("rows", 6)
            .equals("pagination.total", 6)
            .equals("summary.invoiceRevenue", 171.0)
            .equals("summary.netCashflow", 175.75)
            .equals("method_breakdown.0.paymentMethod", "CASH")
            .equals("method_breakdown.0.txCount", 2)
            .equals("method_breakdown.0.totalAmount", 150.75)
            .equals(
                "chart_series",
                serde_json::json!([
                    {"date": "2040-01-01", "income": first_day_income, "expense": 0.0, "net": first_day_income},
                    {"date": "2040-01-02", "income": second_day_income, "expense": 5.5, "net": second_day_income - 5.5},
                ]),
            );
    }

    app.get(format!("{url}&page={}", i64::MAX))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("rows", 0)
        .equals("pagination.total", 6);

    app.scope(async || {
        let actor_id = user.id;
        db::query!(
            "INSERT INTO payments (id, branch_id, payment_number, idempotency_key, payment_method,
                                   amount, status, paid_at, processed_by)
             SELECT gen_random_uuid(), {branch_id}, 'FIN-SPARSE-' || n || '-' || day_offset,
                    'FIN-SPARSE-' || n || '-' || day_offset, 'cash', 2.25, 'succeeded',
                    '2050-01-01'::timestamp + n * interval '5 days'
                        + day_offset * interval '1 day' + paid_time, {actor_id}
             FROM generate_series(0, 32) n
             CROSS JOIN (VALUES (0, interval '7 hours'), (1, interval '06:59:59.999999'))
                AS payments_by_day(day_offset, paid_time)"
        )
        .update()
        .await
    })
    .await?;

    app.get(format!(
        "/reports/finance?branch_id={branch_id}&start_date=2050-01-01&end_date=2050-06-15"
    ))
    .acting_as(&user)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("pagination.total", 66)
    .equals("summary.invoiceRevenue", 148.5)
    .equals("method_breakdown.0.txCount", 66)
    .has_count("chart_series", 31)
    .equals("chart_series.0.date", "2050-01-11")
    .equals("chart_series.0.income", 4.5)
    .equals("chart_series.30.date", "2050-06-10")
    .equals("chart_series.30.income", 4.5);

    Ok(())
}
