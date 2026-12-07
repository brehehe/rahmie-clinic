use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_payments_cashier_session_method
         ON payments (cashier_session_id, payment_method) INCLUDE (amount)
         WHERE cashier_session_id IS NOT NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_cashier_sessions_branch_cashier_status_opened
         ON cashier_sessions (branch_id, cashier_id, status, opened_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_cashier_sessions_branch_opened_desc
         ON cashier_sessions (branch_id, opened_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_deposits_patient_id
         ON deposits (patient_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_product_stocks_product_id
         ON product_stocks (product_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_branch_rec_created_desc
         ON pharmacy_orders (branch_id, created_at DESC)
         WHERE recommended_by_employee_id IS NOT NULL"
    )
    .update()
    .await?;

    Ok(())
}
