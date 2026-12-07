use laravel::auth::Auth;
use laravel::hash::{self, Password};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit_logs::{AuditEntry, record_audit_log};
use crate::actions::rbac::{user_branches, user_has_branch_access};
use crate::http::handlers::dashboard;
use crate::models::{Branch, User};

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[validate(required, max_length(255))]
    pub identifier: String,
    #[validate(required)]
    pub password: Password,
    pub branch_id: Option<Uuid>,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> laravel::Result<Page> {
    let branches = Branch::query()
        .filter(Branch::is_active.eq(true) & Branch::deleted_at.is_null())
        .order_by(Branch::code.asc())
        .get()
        .await
        .unwrap_or_default();

    Ok(inertia::render(
        "auth/Login",
        props! {
            branches,
        },
    ))
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<LoginForm>) -> laravel::Result<Redirect> {
    let identifier = form.identifier.trim().to_string();

    let user = User::query()
        .filter((User::email.eq(&identifier) | User::username.eq(&identifier)) & User::deleted_at.is_null())
        .first()
        .await?;

    let mut user = match user {
        Some(user) => user,
        None => {
            let _ = record_audit_log(AuditEntry {
                company_id: None,
                branch_id: form.branch_id,
                actor_id: None,
                action: "auth.login_failed".to_string(),
                resource_type: "user".to_string(),
                resource_id: None,
                request_id: None,
                before_data: None,
                after_data: Some(json!({ "identifier": identifier })),
                ip_address: None,
                user_agent: None,
                reason: Some("invalid_credentials".to_string()),
            })
            .await;

            invalid!(identifier => "Email/username atau password tidak sesuai.");
        }
    };

    if !user.is_active {
        invalid!(identifier => "Akun Anda sedang dinonaktifkan. Hubungi Admin.");
    }

    if !hash::check(&form.password, &user.password).await {
        let _ = record_audit_log(AuditEntry {
            company_id: user.company_id,
            branch_id: form.branch_id,
            actor_id: Some(user.id),
            action: "auth.login_failed".to_string(),
            resource_type: "user".to_string(),
            resource_id: Some(user.id),
            request_id: None,
            before_data: None,
            after_data: None,
            ip_address: None,
            user_agent: None,
            reason: Some("wrong_password".to_string()),
        })
        .await;

        invalid!(identifier => "Email/username atau password tidak sesuai.");
    }

    let selected_branch_id = if let Some(branch_id) = form.branch_id {
        if !user_has_branch_access(user.id, branch_id).await? {
            invalid!(branch_id => "Anda tidak memiliki akses ke cabang yang dipilih.");
        }
        Some(branch_id)
    } else if let Some(default_id) = user.default_branch_id {
        if user_has_branch_access(user.id, default_id).await? {
            Some(default_id)
        } else {
            user_branches(user.id).await?.first().map(|b| b.id)
        }
    } else {
        user_branches(user.id).await?.first().map(|b| b.id)
    };

    auth.login(&user).remember(form.remember).await?;

    if let Some(branch_id) = selected_branch_id {
        session.put("active_branch_id", branch_id.to_string());
    }

    update!(user {
        last_login_at: Some(laravel::now()),
    })
    .await?;

    let _ = record_audit_log(AuditEntry {
        company_id: user.company_id,
        branch_id: selected_branch_id,
        actor_id: Some(user.id),
        action: "auth.login".to_string(),
        resource_type: "user".to_string(),
        resource_id: Some(user.id),
        request_id: None,
        before_data: None,
        after_data: Some(json!({ "branch_id": selected_branch_id })),
        ip_address: None,
        user_agent: None,
        reason: None,
    })
    .await;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    if let Some(user) = auth.user().await? {
        let _ = record_audit_log(AuditEntry {
            company_id: user.company_id,
            branch_id: user.default_branch_id,
            actor_id: Some(user.id),
            action: "auth.logout".to_string(),
            resource_type: "user".to_string(),
            resource_id: Some(user.id),
            request_id: None,
            before_data: None,
            after_data: None,
            ip_address: None,
            user_agent: None,
            reason: None,
        })
        .await;
    }

    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
