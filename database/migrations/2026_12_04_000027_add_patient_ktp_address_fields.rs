use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE patients
         ADD COLUMN IF NOT EXISTS marital_status VARCHAR(32) NULL,
         ADD COLUMN IF NOT EXISTS nik VARCHAR(32) NULL,
         ADD COLUMN IF NOT EXISTS address TEXT NULL"
    )
    .update()
    .await?;

    Ok(())
}
