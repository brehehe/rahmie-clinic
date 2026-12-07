use app::models::Promotion;
use laravel::testing::MakesHttpRequests;
use laravel::time::Timestamp;

#[test]
fn promotion_is_only_active_within_scheduled_window() {
    let start: Timestamp = "2026-12-01T00:00:00Z".parse().unwrap();
    let end: Timestamp = "2026-12-31T23:59:59Z".parse().unwrap();
    let inside: Timestamp = "2026-12-15T10:00:00Z".parse().unwrap();
    let outside: Timestamp = "2027-01-01T00:00:00Z".parse().unwrap();

    assert!(Promotion::is_active_at(true, start, end, inside));
    assert!(!Promotion::is_active_at(false, start, end, inside));
    assert!(!Promotion::is_active_at(true, start, end, outside));
}

#[laravel::test]
async fn guests_cannot_access_supporting_module_routes() {
    let app = app::create();

    app.get("/finance/incomes").await.assert_redirect();
    app.get("/finance/expenses").await.assert_redirect();
    app.get("/hr/employees").await.assert_redirect();
    app.get("/marketing/events").await.assert_redirect();
    app.get("/ecommerce/allocations").await.assert_redirect();
    app.get("/reports/pharmacy-summary").await.assert_redirect();
}
