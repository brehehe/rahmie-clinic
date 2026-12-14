use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE invoice_items ADD COLUMN member_discount_id UUID"
    )
    .update()
    .await?;
    Ok(())
}
