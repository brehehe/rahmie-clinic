use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::rbac::user_has_branch_access;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchBranchInput {
    pub branch_id: Uuid,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<SwitchBranchInput>,
) -> laravel::Result<Redirect> {
    if !user_has_branch_access(user.id, input.branch_id).await? {
        return Err(laravel::abort(403));
    }

    session.put("active_branch_id", input.branch_id.to_string());

    let _ = record_audit_log(AuditEntry {
        company_id: user.company_id,
        branch_id: Some(input.branch_id),
        actor_id: Some(user.id),
        action: "branch.switched".to_string(),
        resource_type: "branch".to_string(),
        resource_id: Some(input.branch_id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "branch_id": input.branch_id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(Redirect::back())
}
