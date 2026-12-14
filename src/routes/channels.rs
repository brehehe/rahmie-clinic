use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::actions::rbac::{user_has_branch_access, user_has_permission};
use crate::models::{Branch, User};

pub fn routes(channel: &mut Channels) {
    channel.private("users.{user}", user_channel);
    channel.private("branches.{branch}.dashboard", branch_channel);
    channel.private("branches.{branch}.reception", branch_channel);
    channel.private("branches.{branch}.doctor", branch_channel);
    channel.private("branches.{branch}.pharmacy", branch_channel);
    channel.private("branches.{branch}.cashier", branch_channel);
    channel.private("branches.{branch}.inventory", branch_channel);
    channel.private("branches.{branch}.queue-display", queue_display_channel);
}

async fn user_channel(target: User, user: Authenticated<User>) -> bool {
    user.id == target.id
}

async fn branch_channel(branch: Branch, user: Authenticated<User>) -> bool {
    user_has_branch_access(user.id, branch.id).await.unwrap_or(false)
}

async fn queue_display_channel(branch: Branch, user: Authenticated<User>) -> laravel::Result<bool> {
    Ok(user_has_branch_access(user.id, branch.id).await?
        && (user_has_permission(user.id, "visits.view").await?
            || user_has_permission(user.id, "medical_records.view").await?))
}
