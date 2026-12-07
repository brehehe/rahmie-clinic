use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.uuid("id").primary();
            table.uuid("company_id").nullable().index();
            table.uuid("branch_id").nullable();
            table.uuid("actor_id").nullable();
            table.string("action").length(128);
            table.string("resource_type").length(128);
            table.uuid("resource_id").nullable();
            table.string("request_id").length(64).nullable();
            table.json("before_data").nullable();
            table.json("after_data").nullable();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.text("reason").nullable();
            table.timestamp("created_at");

            table.index(["branch_id", "created_at"]);
            table.index(["resource_type", "resource_id"]);
            table.index(["actor_id", "created_at"]);
        })
        .await
}
