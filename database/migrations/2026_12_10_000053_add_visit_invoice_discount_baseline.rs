use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE invoice_items
         ADD COLUMN base_discount_amount NUMERIC(15, 2),
         ADD COLUMN base_promotion_item_id UUID,
         ADD COLUMN base_promotion_name VARCHAR(255)"
    )
    .update()
    .await?;
    Ok(())
}
