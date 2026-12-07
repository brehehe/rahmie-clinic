use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE goods_receipts
         ADD COLUMN IF NOT EXISTS status VARCHAR(24) NOT NULL DEFAULT 'approved',
         ADD COLUMN IF NOT EXISTS approved_by UUID NULL,
         ADD COLUMN IF NOT EXISTS approved_at TIMESTAMPTZ NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_goods_receipts_status_received_at
         ON goods_receipts (status, received_at DESC)"
    )
    .update()
    .await?;

    Ok(())
}
