use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_payments_branch_paid_at_cover
         ON payments (branch_id, paid_at DESC) INCLUDE (amount)
         WHERE status NOT IN ('voided', 'refunded')"
    )
    .update()
    .await?;

    Ok(())
}
