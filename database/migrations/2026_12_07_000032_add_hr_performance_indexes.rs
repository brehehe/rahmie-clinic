use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_employees_active_branch_name
         ON employees (deleted_at, is_active, branch_id, name)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_user_roles_user_id
         ON user_roles (user_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_user_branches_user_id
         ON user_branches (user_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_doctor_schedules_branch_day
         ON doctor_schedules (branch_id, day_of_week, is_active)"
    )
    .update()
    .await?;

    Ok(())
}
