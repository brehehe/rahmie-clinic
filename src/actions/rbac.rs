use laravel::db;
use laravel::str::Uuid;

use crate::models::Branch;

/// Fails with `403` unless the user holds `permission_code`.
pub async fn require_permission(user_id: Uuid, permission_code: &str) -> laravel::Result<()> {
    if user_has_permission(user_id, permission_code).await? {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

/// Hidden-object access (a record in another branch) returns `404` so the caller cannot probe IDs.
pub async fn require_branch_access(user_id: Uuid, branch_id: Uuid) -> laravel::Result<()> {
    if user_has_branch_access(user_id, branch_id).await? {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

pub async fn is_super_admin(user_id: Uuid) -> laravel::Result<bool> {
    let exists: bool = db::query!(
        "SELECT EXISTS(
            SELECT 1
            FROM user_roles ur
            INNER JOIN roles r ON r.id = ur.role_id
            INNER JOIN users u ON u.id = ur.user_id AND u.company_id = r.company_id
            WHERE ur.user_id = {user_id} AND r.code = 'super_admin'
        )"
    )
    .scalar()
    .await?
    .unwrap_or(false);

    Ok(exists)
}

pub async fn user_has_permission(user_id: Uuid, permission_code: &str) -> laravel::Result<bool> {
    if is_super_admin(user_id).await? {
        return Ok(true);
    }

    let exists: bool = db::query!(
        "SELECT EXISTS(
            SELECT 1
            FROM user_roles ur
            INNER JOIN roles r ON r.id = ur.role_id
            INNER JOIN users u ON u.id = ur.user_id AND u.company_id = r.company_id
            INNER JOIN role_permissions rp ON rp.role_id = r.id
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
            INNER JOIN users u ON u.id = ub.user_id AND u.company_id = b.company_id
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
    if is_super_admin(user_id).await? {
        let rows = db::query!("SELECT code FROM permissions ORDER BY code")
            .select()
            .await?;
        return rows.into_iter().map(|row| row.try_get("code")).collect();
    }

    let rows = db::query!(
        "SELECT DISTINCT p.code
         FROM user_roles ur
         INNER JOIN roles r ON r.id = ur.role_id
         INNER JOIN users u ON u.id = ur.user_id AND u.company_id = r.company_id
         INNER JOIN role_permissions rp ON rp.role_id = r.id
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
         INNER JOIN users u ON u.id = ur.user_id AND u.company_id = r.company_id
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
    let company_id = db::query!("SELECT company_id FROM users WHERE id = {user_id}")
        .scalar::<Option<Uuid>>()
        .await?
        .flatten();
    let Some(company_id) = company_id else {
        return Ok(Vec::new());
    };

    Branch::query()
        .filter(
            Branch::id.is_in(assignments)
                & Branch::company_id.eq(company_id)
                & Branch::is_active.eq(true)
                & Branch::deleted_at.is_null(),
        )
        .order_by(Branch::code.asc())
        .get()
        .await
}

/// Warehouse IDs the user may operate on: warehouses bound to their assigned branches, plus
/// company-wide warehouses (no `branch_id`) inside their company.
pub async fn warehouse_ids_for_user(user_id: Uuid, company_id: Option<Uuid>) -> laravel::Result<Vec<Uuid>> {
    let branch_ids: Vec<Uuid> = db::query!(
        "SELECT ub.branch_id
         FROM user_branches ub
         INNER JOIN branches b ON b.id = ub.branch_id
         INNER JOIN users u ON u.id = ub.user_id AND u.company_id = b.company_id
         WHERE ub.user_id = {user_id}
           AND b.is_active = TRUE
           AND b.deleted_at IS NULL"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| row.try_get::<Uuid>("branch_id"))
    .collect::<laravel::Result<Vec<Uuid>>>()?;

    let scoped_branch_ids = if branch_ids.is_empty() { None } else { Some(branch_ids) };

    let user_company = db::query!("SELECT company_id FROM users WHERE id = {user_id}")
        .scalar::<Option<Uuid>>()
        .await?
        .flatten();
    let Some(company_id) = user_company.filter(|company| company_id.is_none_or(|scope| scope == *company)) else {
        return Ok(Vec::new());
    };
    let rows = match scoped_branch_ids {
        Some(branches) => {
            db::query!(
                "SELECT id FROM warehouses
             WHERE is_active = TRUE AND deleted_at IS NULL AND company_id = {company_id}
               AND (branch_id IS NULL OR branch_id IN ({...branches}))"
            )
            .select()
            .await?
        }
        None => {
            db::query!(
                "SELECT id FROM warehouses
             WHERE is_active = TRUE AND deleted_at IS NULL AND company_id = {company_id} AND branch_id IS NULL"
            )
            .select()
            .await?
        }
    };

    rows.into_iter().map(|row| row.try_get::<Uuid>("id")).collect()
}

/// Fails with `404` unless the warehouse belongs to one of the user's accessible branches.
pub async fn require_warehouse_access(user_id: Uuid, warehouse_id: Uuid) -> laravel::Result<()> {
    let allowed = warehouse_ids_for_user(user_id, None).await?;
    if allowed.contains(&warehouse_id) {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}
