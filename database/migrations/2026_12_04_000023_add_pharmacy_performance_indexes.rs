use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_branch_status_created_desc
         ON pharmacy_orders (branch_id, handover_status, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_branch_type_created_desc
         ON pharmacy_orders (branch_id, sale_type, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_pharmacy_order_items_order_id
         ON pharmacy_order_items (pharmacy_order_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_handovers_pharmacy_order_id
         ON handovers (pharmacy_order_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_invoice_items_type_source_id
         ON invoice_items (item_type, source_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_products_otc_active_name
         ON products (name)
         WHERE is_active = TRUE AND requires_prescription = FALSE AND deleted_at IS NULL"
    )
    .update()
    .await?;

    Ok(())
}
