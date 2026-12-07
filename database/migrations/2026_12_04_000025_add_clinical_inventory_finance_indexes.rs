use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_medical_records_visit_id
         ON medical_records (visit_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_product_stocks_warehouse_id
         ON product_stocks (warehouse_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_stock_transfers_created_desc
         ON stock_transfers (created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_stock_opnames_created_desc
         ON stock_opnames (created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_stock_transfer_items_transfer_id
         ON stock_transfer_items (stock_transfer_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_stock_opname_items_opname_id
         ON stock_opname_items (stock_opname_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_incomes_branch_recorded_desc
         ON incomes (branch_id, recorded_on DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_expenses_branch_recorded_desc
         ON expenses (branch_id, recorded_on DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_deposits_branch_updated_desc
         ON deposits (branch_id, updated_at DESC)"
    )
    .update()
    .await?;

    Ok(())
}
