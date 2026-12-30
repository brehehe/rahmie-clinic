use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE treatments ADD COLUMN IF NOT EXISTS uses_stock BOOLEAN NOT NULL DEFAULT FALSE"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS treatment_consumables (
            id UUID PRIMARY KEY,
            treatment_id UUID NOT NULL REFERENCES treatments(id) ON DELETE CASCADE,
            product_id UUID NOT NULL REFERENCES products(id),
            qty INTEGER NOT NULL DEFAULT 1,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (treatment_id, product_id)
        )"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatment_consumables_treatment_id ON treatment_consumables (treatment_id)"
    )
    .update()
    .await?;
    Ok(())
}
