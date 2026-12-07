use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("income_categories", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("expense_categories", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("incomes", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("category_id")
                .nullable()
                .references("income_categories")
                .null_on_delete();
            table.string("invoice_number").length(64);
            table.string("title");
            table.date("recorded_on");
            table.decimal("amount", 15, 2);
            table.text("notes").nullable();
            table.uuid("created_by").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("expenses", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("category_id")
                .nullable()
                .references("expense_categories")
                .null_on_delete();
            table.string("invoice_number").length(64);
            table.string("title");
            table.date("recorded_on");
            table.decimal("amount", 15, 2);
            table.string("status").length(32).default("recorded");
            table.uuid("created_by").nullable();
            table.uuid("approved_by").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("employees", |table| {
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
                .foreign_uuid("department_id")
                .nullable()
                .references("departments")
                .null_on_delete();
            table
                .foreign_uuid("position_id")
                .nullable()
                .references("positions")
                .null_on_delete();
            table
                .foreign_uuid("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("employee_code").length(32).unique();
            table.string("name");
            table.string("phone").length(64).nullable();
            table.string("email").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.schema()
        .create("leave_types", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("name");
            table.integer("annual_quota").default(12);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("leave_requests", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("employee_id")
                .references("employees")
                .restrict_on_delete();
            table
                .foreign_uuid("leave_type_id")
                .references("leave_types")
                .restrict_on_delete();
            table.date("start_date");
            table.date("end_date");
            table.text("reason").nullable();
            table.string("status").length(32).default("pending");
            table.uuid("approved_by").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("promotions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.timestamp("start_at");
            table.timestamp("end_at");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("promotion_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("promotion_id")
                .references("promotions")
                .cascade_on_delete();
            table.string("target_type").length(32);
            table.uuid("target_id");
            table.decimal("discount_amount", 15, 2);
        })
        .await?;

    tx.schema()
        .create("online_stock_allocations", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table.integer("allocated_qty").default(0);
            table.timestamps();

            table.unique(["warehouse_id", "product_id"]);
        })
        .await?;

    tx.schema()
        .create("online_orders", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("order_number").length(64).unique();
            table.string("customer_name");
            table.string("customer_phone").length(64);
            table.decimal("grand_total", 15, 2);
            table.string("payment_status").length(32).default("pending");
            table.string("fulfillment_status").length(32).default("pending");
            table.string("tracking_number").length(128).nullable();
            table.timestamps();
        })
        .await
}
