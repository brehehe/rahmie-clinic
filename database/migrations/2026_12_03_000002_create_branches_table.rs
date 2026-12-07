use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("branches", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("code").length(16);
            table.string("name");
            table.string("office_type").length(32).default("branch_office");
            table.text("address").nullable();
            table.string("phone").length(64).nullable();
            table.string("email").nullable();
            table.string("timezone").length(64).default("Asia/Jakarta");
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.uuid("deleted_by").nullable();
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "code"]);
            table.index(["company_id", "is_active"]);
        })
        .await
}
