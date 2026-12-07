use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatment_orders_branch_status_created_desc
         ON treatment_orders (branch_id, status, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatment_order_items_order_id
         ON treatment_order_items (treatment_order_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_commissions_branch_created_desc
         ON commissions (branch_id, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_commissions_branch_status_created_desc
         ON commissions (branch_id, status, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatments_active_name
         ON treatments (name)
         WHERE deleted_at IS NULL"
    )
    .update()
    .await?;

    Ok(())
}
