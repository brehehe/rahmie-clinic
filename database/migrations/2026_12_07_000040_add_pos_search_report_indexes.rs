use laravel::db::{self, AnyConnection};

pub async fn migrate(connection: &AnyConnection) -> laravel::Result<()> {
    connection
        .query("CREATE EXTENSION IF NOT EXISTS pg_trgm")
        .statement()
        .await?;

    let indexes = [
        (
            "idx_invoices_pos_number_trgm",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_invoices_pos_number_trgm",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_invoices_pos_number_trgm
             ON invoices USING gin (invoice_number gin_trgm_ops)",
        ),
        (
            "idx_invoices_pos_discount_report",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_invoices_pos_discount_report",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_invoices_pos_discount_report
             ON invoices (branch_id, issued_at DESC, id DESC) WHERE discount_total > 0",
        ),
        (
            "idx_invoices_pos_cancel_report",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_invoices_pos_cancel_report",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_invoices_pos_cancel_report
             ON invoices (branch_id, issued_at DESC, id DESC) WHERE status IN ('voided', 'refunded')",
        ),
    ];

    for (name, drop_invalid, create) in indexes {
        let invalid = db::query!(
            connection,
            "SELECT NOT indisvalid FROM pg_index WHERE indexrelid = to_regclass({name})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if invalid {
            connection.query(drop_invalid).statement().await?;
        }
        connection.query(create).statement().await?;
    }

    Ok(())
}
