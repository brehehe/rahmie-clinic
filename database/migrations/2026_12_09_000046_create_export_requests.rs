use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // One row per export request so finance can answer "who downloaded what, when".
    tx.schema()
        .create("export_requests", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("branch_id")
                .nullable()
                .references("branches")
                .null_on_delete();
            table
                .foreign_uuid("user_id")
                .references("users")
                .restrict_on_delete();
            table.string("report_key").length(64);
            table.string("format").length(16);
            table.date("start_date").nullable();
            table.date("end_date").nullable();
            table.string("file_path");
            table.big_integer("size_bytes").default(0);
            table.string("status").length(16).default("ready");
            table.timestamps();
        })
        .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_export_requests_user_created
         ON export_requests (user_id, created_at DESC)"
    )
    .update()
    .await?;

    Ok(())
}
