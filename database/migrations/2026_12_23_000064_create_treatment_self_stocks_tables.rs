use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE treatments ADD COLUMN IF NOT EXISTS stock_mode VARCHAR(20) NOT NULL DEFAULT 'none'"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "UPDATE treatments SET stock_mode = 'consumables' WHERE uses_stock = TRUE AND stock_mode = 'none'"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS treatment_stocks (
            id UUID PRIMARY KEY,
            treatment_id UUID NOT NULL REFERENCES treatments(id) ON DELETE CASCADE,
            branch_id UUID NOT NULL REFERENCES branches(id) ON DELETE CASCADE,
            qty INTEGER NOT NULL DEFAULT 0,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (treatment_id, branch_id)
        )"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS treatment_stock_movements (
            id UUID PRIMARY KEY,
            treatment_id UUID NOT NULL REFERENCES treatments(id) ON DELETE CASCADE,
            branch_id UUID NOT NULL REFERENCES branches(id) ON DELETE CASCADE,
            movement_type VARCHAR(32) NOT NULL,
            qty_delta INTEGER NOT NULL,
            balance_after INTEGER NOT NULL,
            reference_type VARCHAR(64),
            reference_id UUID,
            notes TEXT,
            actor_id UUID REFERENCES users(id),
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatment_stock_movements_lookup
         ON treatment_stock_movements (treatment_id, branch_id, created_at DESC)"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_treatment_stock_movements_ref
         ON treatment_stock_movements (reference_type, reference_id)"
    )
    .update()
    .await?;
    Ok(())
}
