use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE pharmacy_order_items ADD COLUMN preparation_details JSONB")
        .update()
        .await?;
    Ok(())
}
