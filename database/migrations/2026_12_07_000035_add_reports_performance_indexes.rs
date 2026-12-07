use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_invoices_branch_issued_desc ON invoices (branch_id, issued_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_invoices_issued_desc ON invoices (issued_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_branch_created_desc ON pharmacy_orders (branch_id, created_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_created_desc ON pharmacy_orders (created_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_treatment_orders_created_desc ON treatment_orders (created_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_commissions_employee_created_desc ON commissions (employee_user_id, created_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_commissions_created_desc ON commissions (created_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_movements_wh_created_desc ON stock_movements (warehouse_id, created_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_payments_status_paid_at_desc ON payments (status, paid_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_payments_branch_status_paid_desc ON payments (branch_id, status, paid_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_incomes_branch_date_desc ON incomes (branch_id, recorded_on DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_expenses_branch_date_desc ON expenses (branch_id, recorded_on DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_cashier_sessions_cashier_opened_desc ON cashier_sessions (cashier_id, opened_at DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_doctor_duty_sessions_doctor_date_desc ON doctor_duty_sessions (doctor_id, duty_date DESC)")
        .update()
        .await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_visits_created_desc ON visits (created_at DESC)")
        .update()
        .await?;

    Ok(())
}
