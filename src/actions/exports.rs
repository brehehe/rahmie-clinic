use laravel::db;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};

pub struct ExportTraceInput {
    pub company_id: Uuid,
    pub branch_id: Option<Uuid>,
    pub user_id: Uuid,
    pub report_key: String,
    pub format: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub row_count: i64,
}

/// Records who triggered an export and with which filters. The CSV/PDF is still assembled in the
/// browser, so this is the durable audit trail the report screen otherwise lacks.
pub async fn record_export(input: ExportTraceInput) -> laravel::Result<Uuid> {
    let id = laravel::str::uuid7();
    let now = laravel::now();
    let format = match input.format.as_str() {
        "pdf" => "pdf",
        "csv" => "csv",
        _ => "csv",
    };
    let start_date = input.start_date.filter(|s| !s.trim().is_empty());
    let end_date = input.end_date.filter(|s| !s.trim().is_empty());
    let company_id = input.company_id;
    let branch_id = input.branch_id;
    let user_id = input.user_id;
    let report_key = input.report_key;
    let row_count = input.row_count;

    db::query!(
        "INSERT INTO export_requests
            (id, company_id, branch_id, user_id, report_key, format, start_date, end_date,
             file_path, size_bytes, status, created_at, updated_at)
         VALUES
            ({id}, {company_id}, {branch_id}, {user_id}, {report_key}, {format},
             {start_date}::date, {end_date}::date, '', {row_count}, 'ready', {now}, {now})"
    )
    .update()
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: Some(input.company_id),
        branch_id: input.branch_id,
        actor_id: Some(input.user_id),
        action: "report.exported".to_string(),
        resource_type: "export_request".to_string(),
        resource_id: Some(id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({
            "report_key": report_key,
            "format": format,
            "start_date": start_date,
            "end_date": end_date,
            "rows": row_count,
        })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(id)
}
