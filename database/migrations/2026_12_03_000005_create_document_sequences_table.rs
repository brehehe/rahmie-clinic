use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("document_sequences", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table.string("doc_type").length(16);
            table.integer("year");
            table.integer("month");
            table.big_integer("last_number").default(0);
            table.timestamps();

            table.unique(["branch_id", "doc_type", "year", "month"]);
        })
        .await
}
