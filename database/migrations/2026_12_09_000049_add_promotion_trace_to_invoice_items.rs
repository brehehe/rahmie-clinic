use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Which promotion produced the discount on this line. The id is kept without a foreign key on
    // purpose: deleting an event must never be blocked by, or erase, a paid invoice. The name is
    // copied alongside it so the invoice still explains itself after the event is gone.
    db::query!(
        tx,
        "ALTER TABLE invoice_items
         ADD COLUMN IF NOT EXISTS promotion_item_id UUID,
         ADD COLUMN IF NOT EXISTS promotion_name VARCHAR(255)"
    )
    .update()
    .await?;

    // The POS report groups discounts by promotion, so keep that lookup cheap.
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_invoice_items_promotion_item
         ON invoice_items (promotion_item_id)
         WHERE promotion_item_id IS NOT NULL"
    )
    .update()
    .await?;

    Ok(())
}
