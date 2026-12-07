use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_purchase_orders_created_desc
         ON purchase_orders (created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_stock_movements_created_desc
         ON stock_movements (created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_suppliers_active_name
         ON suppliers (name)
         WHERE deleted_at IS NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_product_batches_product_expiry
         ON product_batches (product_id, expired_date)"
    )
    .update()
    .await?;

    Ok(())
}
