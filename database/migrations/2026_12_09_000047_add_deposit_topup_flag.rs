use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // A deposit top-up is cash in but not revenue. Track it explicitly so the cash drawer can
    // include it while revenue totals exclude it, regardless of the payment method used.
    db::query!(
        tx,
        "ALTER TABLE payments
         ADD COLUMN IF NOT EXISTS is_deposit_topup BOOLEAN NOT NULL DEFAULT FALSE"
    )
    .update()
    .await?;

    // Backfill rows created before the flag existed.
    db::query!(
        tx,
        "UPDATE payments SET is_deposit_topup = TRUE WHERE payment_method = 'deposit_topup'"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_payments_deposit_topup
         ON payments (branch_id, paid_at) WHERE is_deposit_topup = TRUE"
    )
    .update()
    .await?;

    Ok(())
}
