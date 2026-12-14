use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS visit_planned_deposits (
            visit_id UUID NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
            deposit_id UUID NOT NULL REFERENCES deposits(id) ON DELETE CASCADE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            PRIMARY KEY (visit_id, deposit_id)
        )"
    )
    .update()
    .await?;
    Ok(())
}
