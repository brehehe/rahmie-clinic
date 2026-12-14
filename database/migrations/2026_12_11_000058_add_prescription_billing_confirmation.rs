use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE pharmacy_orders ADD COLUMN prescription_verified_by UUID REFERENCES users(id)"
    )
    .update()
    .await?;
    Ok(())
}
