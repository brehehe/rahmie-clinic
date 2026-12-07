use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pharmacy_orders", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("visit_id")
                .nullable()
                .references("visits")
                .restrict_on_delete();
            table
                .foreign_uuid("prescription_id")
                .nullable()
                .references("prescriptions")
                .restrict_on_delete();
            table
                .foreign_uuid("patient_id")
                .nullable()
                .references("patients")
                .restrict_on_delete();
            table.string("customer_name");
            table.string("customer_phone").length(64).nullable();
            table.string("bill_number").length(64).unique();
            table.string("sale_type").length(32);
            table.uuid("consultant_id").nullable();
            table
                .foreign_uuid("pharmacist_id")
                .references("users")
                .restrict_on_delete();
            table.decimal("subtotal", 15, 2).default(0);
            table.decimal("discount_total", 15, 2).default(0);
            table.decimal("grand_total", 15, 2).default(0);
            table
                .string("handover_status")
                .length(32)
                .default("waiting_payment");
            table.timestamps();

            table.index(["branch_id", "handover_status", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("pharmacy_order_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("pharmacy_order_id")
                .references("pharmacy_orders")
                .restrict_on_delete();
            table.uuid("product_id").nullable();
            table.string("product_name_snapshot");
            table.integer("qty").default(1);
            table.decimal("unit_price_snapshot", 15, 2);
            table.decimal("discount_amount", 15, 2).default(0);
            table.decimal("subtotal", 15, 2);
        })
        .await?;

    tx.schema()
        .create("cashier_sessions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("cashier_id")
                .references("users")
                .restrict_on_delete();
            table.timestamp("opened_at");
            table.decimal("opening_cash", 15, 2).default(0);
            table.timestamp("closed_at").nullable();
            table.decimal("expected_cash", 15, 2).nullable();
            table.decimal("actual_cash", 15, 2).nullable();
            table.decimal("variance_amount", 15, 2).nullable();
            table.text("variance_reason").nullable();
            table.string("status").length(32).default("open");

            table.index(["branch_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("invoices", |table| {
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
                .nullable()
                .references("patients")
                .restrict_on_delete();
            table
                .foreign_uuid("visit_id")
                .nullable()
                .references("visits")
                .restrict_on_delete();
            table.string("invoice_number").length(64).unique();
            table.decimal("subtotal", 15, 2).default(0);
            table.decimal("discount_total", 15, 2).default(0);
            table.decimal("tax_total", 15, 2).default(0);
            table.decimal("grand_total", 15, 2).default(0);
            table.decimal("paid_amount", 15, 2).default(0);
            table.string("status").length(32).default("issued");
            table.uuid("issued_by").nullable();
            table.timestamp("issued_at");
            table.timestamps();

            table.index(["branch_id", "status", "created_at"]);
            table.index(["patient_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("invoice_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("invoice_id")
                .references("invoices")
                .restrict_on_delete();
            table.string("item_type").length(32);
            table.uuid("source_id");
            table.string("description");
            table.integer("qty").default(1);
            table.decimal("unit_price", 15, 2);
            table.decimal("discount_amount", 15, 2).default(0);
            table.decimal("line_total", 15, 2);

            table.unique(["item_type", "source_id"]);
        })
        .await?;

    tx.schema()
        .create("handovers", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("pharmacy_order_id")
                .unique()
                .references("pharmacy_orders")
                .restrict_on_delete();
            table
                .foreign_uuid("invoice_id")
                .references("invoices")
                .restrict_on_delete();
            table
                .foreign_uuid("handed_over_by")
                .references("users")
                .restrict_on_delete();
            table.string("received_by_name").nullable();
            table.timestamp("handed_over_at");
            table.text("notes").nullable();
        })
        .await?;

    tx.schema()
        .create("payments", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("cashier_session_id")
                .nullable()
                .references("cashier_sessions")
                .restrict_on_delete();
            table
                .foreign_uuid("patient_id")
                .nullable()
                .references("patients")
                .restrict_on_delete();
            table.string("payment_number").length(64).unique();
            table.string("payment_method").length(32);
            table.decimal("amount", 15, 2);
            table.decimal("cash_received", 15, 2).nullable();
            table.decimal("change_amount", 15, 2).default(0);
            table.string("reference_no").length(128).nullable();
            table.string("idempotency_key").length(128).unique();
            table.string("status").length(32).default("succeeded");
            table.timestamp("paid_at");
            table
                .foreign_uuid("processed_by")
                .references("users")
                .restrict_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("payment_allocations", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("payment_id")
                .references("payments")
                .restrict_on_delete();
            table
                .foreign_uuid("invoice_id")
                .references("invoices")
                .restrict_on_delete();
            table.decimal("allocated_amount", 15, 2);
        })
        .await?;

    tx.schema()
        .create("refunds", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("invoice_id")
                .references("invoices")
                .restrict_on_delete();
            table
                .foreign_uuid("payment_id")
                .references("payments")
                .restrict_on_delete();
            table.string("refund_number").length(64).unique();
            table.decimal("amount", 15, 2);
            table.text("reason");
            table.string("status").length(32).default("requested");
            table
                .foreign_uuid("requested_by")
                .references("users")
                .restrict_on_delete();
            table.uuid("approved_by").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();
        })
        .await
}
