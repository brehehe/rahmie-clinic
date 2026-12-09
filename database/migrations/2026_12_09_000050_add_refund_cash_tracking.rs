use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // A refund returns money to the customer, so it is a cash outflow. Until now it only changed the
    // invoice status: no cash movement was recorded, and no report read the `refunds` table at all.
    // These columns let the refund be tied to the shift that paid the money out, so the cashier's
    // expected cash reflects it.
    db::query!(
        tx,
        "ALTER TABLE refunds
         ADD COLUMN IF NOT EXISTS payment_method VARCHAR(32) NOT NULL DEFAULT 'cash',
         ADD COLUMN IF NOT EXISTS cashier_session_id UUID NULL,
         ADD COLUMN IF NOT EXISTS cashier_id UUID NULL"
    )
    .update()
    .await?;

    // Existing approved refunds already changed invoice status; keep their method honest by copying
    // the method of the payment they reverse.
    db::query!(
        tx,
        "UPDATE refunds r
         SET payment_method = p.payment_method
         FROM payments p
         WHERE p.id = r.payment_id
           AND r.payment_method = 'cash'
           AND p.payment_method <> 'cash'"
    )
    .update()
    .await?;

    // Refund figures are read per branch and day by the finance reports.
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_refunds_branch_completed
         ON refunds (branch_id, completed_at)
         WHERE status IN ('approved', 'processing', 'completed')"
    )
    .update()
    .await?;

    Ok(())
}
