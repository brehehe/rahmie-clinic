use app::support::cache_keys::{branch_cache_key, lock_key, scoped_key};

#[test]
fn cache_keys_include_environment_company_and_branch_scope() {
    assert_eq!(
        scoped_key("production", "cache", &["menus", "role-1"]),
        "rahmie:production:cache:menus:role-1"
    );
    assert_eq!(
        branch_cache_key("local", "comp-1", "branch-01", "dashboard"),
        "rahmie:local:cache:comp-1:branch-01:dashboard"
    );
    assert_eq!(
        lock_key("staging", "deposit", "dep-123"),
        "rahmie:staging:lock:deposit:dep-123"
    );
}
