use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchase_order_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("purchase_order_id")
                .references("purchase_orders")
                .cascade_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table.integer("qty");
            table.decimal("unit_cost", 15, 2);
            table.decimal("subtotal", 15, 2);
            table.string("batch_number").length(64).nullable();
            table.date("expired_date").nullable();
        })
        .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_purchase_order_items_po_id
         ON purchase_order_items (purchase_order_id)"
    )
    .update()
    .await?;

    Ok(())
}
