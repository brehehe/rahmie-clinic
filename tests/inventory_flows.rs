use app::models::{OpnameStatus, ProductStock};
use laravel::str::uuid7;
use laravel::testing::MakesHttpRequests;

#[test]
fn opname_approval_enforces_maker_checker_separation() {
    let maker = uuid7();
    let checker = uuid7();

    assert!(!OpnameStatus::can_approve(maker, maker, "in_review"));
    assert!(OpnameStatus::can_approve(maker, checker, "in_review"));
    assert!(!OpnameStatus::can_approve(maker, checker, "done"));
}

#[test]
fn product_stock_available_qty_excludes_reserved_and_quarantined() {
    assert_eq!(ProductStock::compute_available(20, 5, 2), 13);
    assert_eq!(ProductStock::compute_available(5, 8, 1), 0);
}

#[laravel::test]
async fn guests_cannot_access_inventory_routes() {
    let app = app::create();

    app.get("/inventory/stocks").await.assert_redirect();
    app.get("/inventory/mutations").await.assert_redirect();
    app.get("/inventory/opnames").await.assert_redirect();
}
