use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE pharmacy_order_items
         ADD COLUMN ingredient_plan JSONB,
         ADD COLUMN ingredient_approved_by UUID REFERENCES users(id)"
    )
    .update()
    .await?;
    Ok(())
}
