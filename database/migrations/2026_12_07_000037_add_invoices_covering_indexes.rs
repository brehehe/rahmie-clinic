use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_invoices_branch_issued_cover
         ON invoices (branch_id, issued_at DESC)
         INCLUDE (grand_total, paid_amount, status)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_invoices_issued_cover
         ON invoices (issued_at DESC)
         INCLUDE (grand_total, paid_amount, status)"
    )
    .update()
    .await?;

    Ok(())
}
