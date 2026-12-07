use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_categories", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("prefix_code").length(16);
            table.string("name");
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "prefix_code"]);
        })
        .await?;

    tx.schema()
        .create("products", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("category_id")
                .nullable()
                .references("product_categories")
                .null_on_delete();
            table.string("sku").length(64);
            table.string("name");
            table.string("unit").length(32).default("PCS");
            table.decimal("purchase_price", 15, 2).default(0);
            table.decimal("sell_price", 15, 2).default(0);
            table.integer("min_stock").default(0);
            table.boolean("requires_prescription").default(false);
            table.boolean("track_expiry").default(true);
            table.string("photo_path").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "sku"]);
        })
        .await?;

    tx.schema()
        .create("suppliers", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("code").length(64);
            table.string("name");
            table.string("contact_name").nullable();
            table.string("phone").length(64).nullable();
            table.string("email").nullable();
            table.text("address").nullable();
            table.integer("payment_terms_days").default(30);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("product_batches", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table.string("batch_number").length(64);
            table.date("expired_date").nullable();
            table.decimal("cost_price", 15, 2).default(0);
            table.timestamp("created_at");

            table.unique(["product_id", "batch_number"]);
        })
        .await?;

    tx.schema()
        .create("product_stocks", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table
                .foreign_uuid("product_batch_id")
                .nullable()
                .references("product_batches")
                .restrict_on_delete();
            table.integer("on_hand_qty").default(0);
            table.integer("reserved_qty").default(0);
            table.integer("in_transit_qty").default(0);
            table.integer("quarantined_qty").default(0);
            table.timestamp("updated_at");

            table.unique(["warehouse_id", "product_id", "product_batch_id"]);
        })
        .await?;

    tx.schema()
        .create("stock_reservations", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table
                .foreign_uuid("product_batch_id")
                .nullable()
                .references("product_batches")
                .restrict_on_delete();
            table.string("reference_type").length(64);
            table.uuid("reference_id");
            table.integer("qty");
            table.string("status").length(32).default("active");
            table.timestamp("expires_at").nullable();
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("stock_movements", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table
                .foreign_uuid("product_batch_id")
                .nullable()
                .references("product_batches")
                .restrict_on_delete();
            table.string("movement_type").length(32);
            table.integer("qty_delta");
            table.integer("balance_after");
            table.string("document_number").length(64);
            table.string("reference_type").length(64).nullable();
            table.uuid("reference_id").nullable();
            table.uuid("actor_id").nullable();
            table.timestamp("created_at");

            table.index(["warehouse_id", "product_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("purchase_orders", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("supplier_id")
                .references("suppliers")
                .restrict_on_delete();
            table.string("po_number").length(64).unique();
            table.string("status").length(32).default("draft");
            table.decimal("total_amount", 15, 2).default(0);
            table.uuid("ordered_by").nullable();
            table.uuid("approved_by").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("goods_receipts", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("purchase_order_id")
                .nullable()
                .references("purchase_orders")
                .restrict_on_delete();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("supplier_id")
                .references("suppliers")
                .restrict_on_delete();
            table.string("document_number").length(64).unique();
            table.string("delivery_note_no").length(64).nullable();
            table.uuid("received_by");
            table.timestamp("received_at");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("stock_transfers", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("source_warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table
                .foreign_uuid("destination_warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table.string("document_number").length(64).unique();
            table.string("status").length(32).default("draft");
            table.uuid("created_by");
            table.uuid("approved_by").nullable();
            table.uuid("dispatched_by").nullable();
            table.uuid("received_by").nullable();
            table.timestamp("dispatched_at").nullable();
            table.timestamp("received_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("stock_transfer_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("stock_transfer_id")
                .references("stock_transfers")
                .restrict_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table
                .foreign_uuid("product_batch_id")
                .nullable()
                .references("product_batches")
                .restrict_on_delete();
            table.integer("qty_sent");
            table.integer("qty_received").default(0);
            table.integer("qty_damaged").default(0);
        })
        .await?;

    tx.schema()
        .create("stock_opnames", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("warehouse_id")
                .references("warehouses")
                .restrict_on_delete();
            table.string("document_number").length(64).unique();
            table.string("pic_name");
            table.string("status").length(32).default("draft");
            table.uuid("created_by");
            table.uuid("approved_by").nullable();
            table.text("notes").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("stock_opname_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("stock_opname_id")
                .references("stock_opnames")
                .restrict_on_delete();
            table
                .foreign_uuid("product_id")
                .references("products")
                .restrict_on_delete();
            table.integer("system_qty");
            table.integer("physical_qty");
            table.integer("variance_qty");
            table.text("reason").nullable();
        })
        .await
}
