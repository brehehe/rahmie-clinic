use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("companies", |table| {
            table.uuid("id").primary();
            table.string("code").length(32).unique();
            table.string("name");
            table.string("logo_path").nullable();
            table.string("small_logo_path").nullable();
            table.text("address").nullable();
            table.string("phone").length(64).nullable();
            table.string("email").nullable();
            table.boolean("is_active").default(true);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.uuid("deleted_by").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await
}
