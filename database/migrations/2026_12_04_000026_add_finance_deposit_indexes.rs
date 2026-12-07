use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_deposit_transactions_branch_created_desc
         ON deposit_transactions (branch_id, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_expenses_branch_status_recorded_desc
         ON expenses (branch_id, status, recorded_on DESC)"
    )
    .update()
    .await?;

    Ok(())
}
