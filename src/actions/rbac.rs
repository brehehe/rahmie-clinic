use laravel::db;
use laravel::str::Uuid;

use crate::models::Branch;

pub async fn user_has_permission(user_id: Uuid, permission_code: &str) -> laravel::Result<bool> {
    let exists: bool = db::query!(
        "SELECT EXISTS(
            SELECT 1
            FROM user_roles ur
            INNER JOIN role_permissions rp ON rp.role_id = ur.role_id
            INNER JOIN permissions p ON p.id = rp.permission_id
            WHERE ur.user_id = {user_id} AND p.code = {permission_code}
        )"
    )
    .scalar()
    .await?
    .unwrap_or(false);

    Ok(exists)
}

pub async fn user_has_branch_access(user_id: Uuid, branch_id: Uuid) -> laravel::Result<bool> {
    let exists: bool = db::query!(
        "SELECT EXISTS(
            SELECT 1
            FROM user_branches ub
            INNER JOIN branches b ON b.id = ub.branch_id
            WHERE ub.user_id = {user_id}
              AND ub.branch_id = {branch_id}
              AND b.is_active = TRUE
              AND b.deleted_at IS NULL
        )"
    )
    .scalar()
    .await?
    .unwrap_or(false);

    Ok(exists)
}

pub async fn user_permissions(user_id: Uuid) -> laravel::Result<Vec<String>> {
    let rows = db::query!(
        "SELECT DISTINCT p.code
         FROM user_roles ur
         INNER JOIN role_permissions rp ON rp.role_id = ur.role_id
         INNER JOIN permissions p ON p.id = rp.permission_id
         WHERE ur.user_id = {user_id}
         ORDER BY p.code"
    )
    .select()
    .await?;

    rows.into_iter().map(|row| row.try_get("code")).collect()
}

pub async fn user_roles(user_id: Uuid) -> laravel::Result<Vec<String>> {
    let rows = db::query!(
        "SELECT r.name
         FROM user_roles ur
         INNER JOIN roles r ON r.id = ur.role_id
         WHERE ur.user_id = {user_id}
         ORDER BY r.name"
    )
    .select()
    .await?;

    rows.into_iter().map(|row| row.try_get("name")).collect()
}

pub async fn user_branches(user_id: Uuid) -> laravel::Result<Vec<Branch>> {
    let assignments = db::table("user_branches")
        .select(["branch_id"])
        .filter(db::col("user_id").eq(user_id));

    Branch::query()
        .filter(Branch::id.is_in(assignments) & Branch::is_active.eq(true) & Branch::deleted_at.is_null())
        .order_by(Branch::code.asc())
        .get()
        .await
}
