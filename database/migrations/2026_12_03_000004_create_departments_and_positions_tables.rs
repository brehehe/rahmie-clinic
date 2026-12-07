use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("departments", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("name");
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.uuid("deleted_by").nullable();
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("positions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("department_id")
                .references("departments")
                .restrict_on_delete();
            table.string("name");
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.uuid("deleted_by").nullable();
            table.timestamps();
            table.soft_deletes();

            table.unique(["department_id", "name"]);
        })
        .await
}
