use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("deposits", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .restrict_on_delete();
            table.string("service_type").length(32);
            table.string("label");
            table.decimal("balance", 15, 2).default(0);
            table.integer("remaining_qty").default(0);
            table.timestamps();

            table.index(["patient_id", "service_type"]);
        })
        .await?;

    tx.schema()
        .create("deposit_transactions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("deposit_id")
                .references("deposits")
                .restrict_on_delete();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table.string("document_number").length(64).unique();
            table.string("tx_type").length(32);
            table.decimal("amount", 15, 2);
            table.integer("qty_delta").default(0);
            table.decimal("balance_after", 15, 2);
            table.uuid("payment_id").nullable();
            table.uuid("invoice_id").nullable();
            table.uuid("created_by").nullable();
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("treatment_packages", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("code").length(64).unique();
            table.string("name");
            table
                .foreign_uuid("treatment_id")
                .references("treatments")
                .restrict_on_delete();
            table.integer("total_sessions");
            table.decimal("price", 15, 2);
            table.integer("validity_days").default(365);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("patient_packages", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .restrict_on_delete();
            table
                .foreign_uuid("treatment_package_id")
                .references("treatment_packages")
                .restrict_on_delete();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("invoice_id")
                .references("invoices")
                .restrict_on_delete();
            table.integer("total_sessions");
            table.integer("used_sessions").default(0);
            table.timestamp("expires_at").nullable();
            table.string("status").length(32).default("active");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("package_usages", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("patient_package_id")
                .references("patient_packages")
                .restrict_on_delete();
            table
                .foreign_uuid("treatment_order_item_id")
                .unique()
                .references("treatment_order_items")
                .restrict_on_delete();
            table.timestamp("used_at");
            table.uuid("recorded_by").nullable();
        })
        .await
}
