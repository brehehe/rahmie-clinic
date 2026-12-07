use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::actions::rbac::{user_branches, user_permissions, user_roles};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let current_user: Option<User> = request.user().await.ok().flatten();

        let (permissions, roles, branches) = if let Some(ref user) = current_user {
            let (perms_res, roles_res, br_res) = tokio::join!(
                user_permissions(user.id),
                user_roles(user.id),
                user_branches(user.id),
            );
            (
                perms_res.unwrap_or_default(),
                roles_res.unwrap_or_default(),
                br_res.unwrap_or_default(),
            )
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };

        let active_branch_id = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("active_branch_id"));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => props! {
                user => current_user,
                activeBranchId => active_branch_id,
                branches => branches,
                permissions => permissions,
                roles => roles,
            },
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
