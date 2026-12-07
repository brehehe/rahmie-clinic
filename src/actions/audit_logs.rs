use laravel::model::create;
use laravel::str::Uuid;
use serde_json::Value;

use crate::models::AuditLog;

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "password_hash",
    "remember_token",
    "token",
    "secret",
    "app_key",
    "diagnosis",
    "soap",
];

pub fn redact_sensitive_json(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let redacted = map
                .into_iter()
                .map(|(k, v)| {
                    let lower = k.to_ascii_lowercase();
                    if SENSITIVE_KEYS.iter().any(|s| lower.contains(s)) {
                        (k, Value::String("[REDACTED]".to_string()))
                    } else {
                        (k, redact_sensitive_json(v))
                    }
                })
                .collect();
            Value::Object(redacted)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(redact_sensitive_json).collect()),
        other => other,
    }
}

pub struct AuditEntry {
    pub company_id: Option<Uuid>,
    pub branch_id: Option<Uuid>,
    pub actor_id: Option<Uuid>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub request_id: Option<String>,
    pub before_data: Option<Value>,
    pub after_data: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub reason: Option<String>,
}

pub async fn record_audit_log(entry: AuditEntry) -> laravel::Result<AuditLog> {
    create!(AuditLog {
        company_id: entry.company_id,
        branch_id: entry.branch_id,
        actor_id: entry.actor_id,
        action: entry.action,
        resource_type: entry.resource_type,
        resource_id: entry.resource_id,
        request_id: entry.request_id,
        before_data: entry.before_data.map(redact_sensitive_json),
        after_data: entry.after_data.map(redact_sensitive_json),
        ip_address: entry.ip_address,
        user_agent: entry.user_agent,
        reason: entry.reason,
        created_at: laravel::now(),
    })
    .await
}
