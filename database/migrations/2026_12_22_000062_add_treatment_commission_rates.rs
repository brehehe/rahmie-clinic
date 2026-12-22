use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE treatments ADD COLUMN IF NOT EXISTS commission_rate NUMERIC(6,2) NOT NULL DEFAULT 5.00"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "ALTER TABLE treatments ADD COLUMN IF NOT EXISTS recommendation_rate NUMERIC(6,2) NOT NULL DEFAULT 0.00"
    )
    .update()
    .await?;
    Ok(())
}
