use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("warehouses", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("branch_id")
                .nullable()
                .references("branches")
                .restrict_on_delete();
            table.string("code").length(32);
            table.string("name");
            table.string("warehouse_type").length(32);
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.uuid("deleted_by").nullable();
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "code"]);
            table.index(["branch_id", "is_active"]);
        })
        .await
}
