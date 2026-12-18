use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn all_56_sidebar_menus_render_200_for_super_admin_and_respect_doctor_rbac() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let (admin, doctor) = app
        .scope(async || -> laravel::Result<_> {
            let admin = User::query()
                .filter(User::username.eq("admin.cerme"))
                .first()
                .await?
                .unwrap();
            let doctor = User::query()
                .filter(User::username.eq("dokter.cerme"))
                .first()
                .await?
                .unwrap();
            Ok((admin, doctor))
        })
        .await?;

    let all_menu_routes = [
        "/dashboard",
        "/registrations",
        "/registrations/history",
        "/registrations/bookings",
        "/queue-display",
        "/patients",
        "/patients/membership",
        "/patients/rewards",
        "/clinical/queue",
        "/clinical/history",
        "/treatments/orders",
        "/treatments/master",
        "/treatments/commissions",
        "/pharmacy/orders",
        "/pharmacy/direct-sales",
        "/pharmacy/handovers",
        "/pos",
        "/pos/refunds",
        "/finance/deposits",
        "/finance/incomes",
        "/finance/expenses",
        "/inventory/stocks",
        "/inventory/products",
        "/inventory/prices",
        "/inventory/suppliers",
        "/inventory/purchases",
        "/inventory/receipts",
        "/inventory/mutations",
        "/inventory/opnames",
        "/inventory/stock-in",
        "/inventory/stock-out",
        "/hr/employees",
        "/hr/roles",
        "/hr/schedules",
        "/marketing/events",
        "/marketing/event-discounts",
        "/marketing/member-discounts",
        "/ecommerce/allocations",
        "/ecommerce/orders",
        "/ecommerce/cms",
        "/reports/pharmacy-summary",
        "/reports/pharmacy-detail",
        "/reports/treatments",
        "/reports/treatments-detail",
        "/reports/inventory",
        "/reports/mutations-detail",
        "/reports/payroll",
        "/reports/attendance",
        "/reports/incomes",
        "/reports/transactions",
        "/reports/expenses",
        "/reports/cashier",
        "/reports/finance",
        "/reports/visits",
        "/branches",
        "/branches/permissions",
    ];

    let mut failures = Vec::new();
    for route in all_menu_routes {
        let res = app.get(route).acting_as(&admin).await;
        if res.status() != 200 {
            failures.push(format!("{route} -> {}", res.status()));
        } else {
            res.assert_inertia();
        }
    }
    assert!(failures.is_empty(), "Failing routes: {failures:?}");

    // Doctor allowed clinical menus
    for route in ["/dashboard", "/clinical/queue", "/clinical/history", "/treatments/orders"] {
        app.get(route)
            .acting_as(&doctor)
            .await
            .assert_ok()
            .assert_inertia();
    }

    // Doctor forbidden non-clinical menus
    for route in ["/treatments/master", "/pos", "/hr/employees", "/branches"] {
        app.get(route).acting_as(&doctor).await.assert_forbidden();
    }

    Ok(())
}
