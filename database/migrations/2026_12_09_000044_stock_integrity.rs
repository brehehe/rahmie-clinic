use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // One ledger row per (document, warehouse, product, batch). This makes stock posting
    // idempotent: approving the same receipt or paying the same invoice twice cannot double the
    // movement, and a partial receipt can record the remainder under a new document.
    db::query!(
        tx,
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_stock_movements_dedupe
         ON stock_movements (reference_type, reference_id, warehouse_id, product_id, COALESCE(product_batch_id, '00000000-0000-0000-0000-000000000000'::uuid))"
    )
    .update()
    .await?;

    // Opname can now target a specific batch; older rows keep `NULL` and are matched to the
    // product-level stock row.
    db::query!(
        tx,
        "ALTER TABLE stock_opname_items
         ADD COLUMN IF NOT EXISTS product_batch_id UUID NULL"
    )
    .update()
    .await?;

    Ok(())
}
