use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Receipt lines frozen from the PO so approval books exactly what was delivered, supports
    // partial/quantity-damaged receipts, and cannot be edited after the fact.
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS goods_receipt_items (
            id UUID PRIMARY KEY,
            goods_receipt_id UUID NOT NULL REFERENCES goods_receipts(id) ON DELETE CASCADE,
            purchase_order_item_id UUID NOT NULL REFERENCES purchase_order_items(id) ON DELETE RESTRICT,
            product_id UUID NOT NULL REFERENCES products(id) ON DELETE RESTRICT,
            qty_ordered INTEGER NOT NULL DEFAULT 0,
            qty_received INTEGER NOT NULL DEFAULT 0,
            qty_damaged INTEGER NOT NULL DEFAULT 0,
            batch_number VARCHAR(64) NULL,
            expired_date DATE NULL,
            unit_cost NUMERIC(15,2) NOT NULL DEFAULT 0,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_goods_receipt_items_receipt
         ON goods_receipt_items (goods_receipt_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_goods_receipt_items_po_item
         ON goods_receipt_items (purchase_order_item_id)"
    )
    .update()
    .await?;

    Ok(())
}
