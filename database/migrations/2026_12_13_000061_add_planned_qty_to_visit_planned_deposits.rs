use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE visit_planned_deposits ADD COLUMN IF NOT EXISTS planned_qty INTEGER NOT NULL DEFAULT 1"
    )
    .update()
    .await?;
    Ok(())
}
