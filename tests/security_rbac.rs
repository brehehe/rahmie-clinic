use app::actions::audit_logs::redact_sensitive_json;
use laravel::testing::MakesHttpRequests;
use serde_json::json;

#[laravel::test]
async fn guests_are_redirected_from_protected_routes() {
    let app = app::create();

    app.get("/dashboard").await.assert_redirect();
    app.post("/branch-switch").json(json!({})).await.assert_unauthorized();
}

#[test]
fn audit_log_redacts_sensitive_fields_recursively() {
    let payload = json!({
        "username": "kasir01",
        "password": "secret-password",
        "nested": {
            "remember_token": "abc",
            "diagnosis": "Acne vulgaris",
            "branch_code": "01"
        }
    });

    let redacted = redact_sensitive_json(payload);

    assert_eq!(redacted["username"], "kasir01");
    assert_eq!(redacted["password"], "[REDACTED]");
    assert_eq!(redacted["nested"]["remember_token"], "[REDACTED]");
    assert_eq!(redacted["nested"]["diagnosis"], "[REDACTED]");
    assert_eq!(redacted["nested"]["branch_code"], "01");
}
