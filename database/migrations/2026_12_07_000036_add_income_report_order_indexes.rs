use laravel::db::{self, AnyConnection};

pub async fn migrate(connection: &AnyConnection) -> laravel::Result<()> {
    let indexes = [
        (
            "idx_payments_income_report_order",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_payments_income_report_order",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_payments_income_report_order
             ON payments (paid_at DESC, id DESC) INCLUDE (branch_id)
             WHERE status = 'succeeded'",
        ),
        (
            "idx_payments_branch_income_report_order",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_payments_branch_income_report_order",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_payments_branch_income_report_order
             ON payments (branch_id, paid_at DESC, id DESC)
             WHERE status = 'succeeded'",
        ),
        (
            "idx_incomes_report_order",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_incomes_report_order",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_incomes_report_order
             ON incomes ((recorded_on::timestamp AT TIME ZONE 'Asia/Jakarta') DESC, id DESC)
             INCLUDE (branch_id, recorded_on)",
        ),
        (
            "idx_incomes_branch_report_order",
            "DROP INDEX CONCURRENTLY IF EXISTS idx_incomes_branch_report_order",
            "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_incomes_branch_report_order
             ON incomes (branch_id, (recorded_on::timestamp AT TIME ZONE 'Asia/Jakarta') DESC, id DESC)
             INCLUDE (recorded_on)",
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
