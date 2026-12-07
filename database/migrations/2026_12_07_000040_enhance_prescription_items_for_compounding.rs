use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE prescription_items
         ADD COLUMN IF NOT EXISTS is_compounded BOOLEAN NOT NULL DEFAULT FALSE,
         ADD COLUMN IF NOT EXISTS racikan_group VARCHAR(32),
         ADD COLUMN IF NOT EXISTS dosage_form VARCHAR(64),
         ADD COLUMN IF NOT EXISTS dose_per_unit VARCHAR(64),
         ADD COLUMN IF NOT EXISTS frequency VARCHAR(64),
         ADD COLUMN IF NOT EXISTS route VARCHAR(32),
         ADD COLUMN IF NOT EXISTS duration_days INTEGER,
         ADD COLUMN IF NOT EXISTS ingredients_json JSONB"
    )
    .update()
    .await?;

    Ok(())
}
