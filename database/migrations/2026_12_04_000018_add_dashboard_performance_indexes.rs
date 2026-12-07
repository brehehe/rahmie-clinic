use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_payments_branch_paid_at_desc ON payments (branch_id, paid_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_visits_branch_checked_in_at_desc ON visits (branch_id, checked_in_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatment_orders_branch_created_desc ON treatment_orders (branch_id, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_appointments_branch_scheduled_at ON appointments (branch_id, scheduled_at)"
    )
    .update()
    .await?;

    Ok(())
}
