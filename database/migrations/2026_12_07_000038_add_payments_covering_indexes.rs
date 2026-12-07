use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_payments_branch_status_paid_cover
         ON payments (branch_id, status, paid_at DESC)
         INCLUDE (payment_method, amount)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_payments_status_paid_cover
         ON payments (status, paid_at DESC)
         INCLUDE (payment_method, amount)"
    )
    .update()
    .await?;

    Ok(())
}
