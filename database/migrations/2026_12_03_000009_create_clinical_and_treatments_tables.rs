use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("medical_records", |table| {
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
                .foreign_uuid("visit_id")
                .unique()
                .references("visits")
                .restrict_on_delete();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .restrict_on_delete();
            table
                .foreign_uuid("doctor_id")
                .references("users")
                .restrict_on_delete();
            table.text("subjective").nullable();
            table.text("objective").nullable();
            table.text("skin_condition").nullable();
            table.text("assessment_diagnosis").nullable();
            table.text("plan").nullable();
            table.string("status").length(32).default("draft");
            table.timestamp("finalized_at").nullable();
            table.uuid("finalized_by").nullable();
            table.timestamps();

            table.index(["patient_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("medical_record_addenda", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("medical_record_id")
                .references("medical_records")
                .restrict_on_delete();
            table
                .foreign_uuid("doctor_id")
                .references("users")
                .restrict_on_delete();
            table.text("reason");
            table.text("content");
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("treatment_categories", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("name");
            table.string("group_name").length(64);
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("treatments", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("category_id")
                .nullable()
                .references("treatment_categories")
                .null_on_delete();
            table.string("code").length(64);
            table.string("name");
            table.string("service_type").length(32).default("Jasa");
            table.text("description").nullable();
            table.decimal("base_price", 15, 2).default(0);
            table.integer("duration_minutes").default(30);
            table.boolean("requires_doctor").default(true);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("treatment_orders", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("visit_id")
                .references("visits")
                .restrict_on_delete();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .restrict_on_delete();
            table
                .foreign_uuid("doctor_id")
                .references("users")
                .restrict_on_delete();
            table.string("order_number").length(64).unique();
            table.string("status").length(32).default("ordered");
            table.timestamps();

            table.index(["branch_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("treatment_order_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("treatment_order_id")
                .references("treatment_orders")
                .restrict_on_delete();
            table
                .foreign_uuid("treatment_id")
                .references("treatments")
                .restrict_on_delete();
            table
                .foreign_uuid("assigned_executor_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.integer("qty").default(1);
            table.decimal("unit_price_snapshot", 15, 2);
            table.decimal("discount_amount", 15, 2).default(0);
            table.decimal("subtotal", 15, 2);
            table.text("instructions").nullable();
            table.string("status").length(32).default("ordered");
            table.timestamp("started_at").nullable();
            table.timestamp("completed_at").nullable();
        })
        .await?;

    tx.schema()
        .create("prescriptions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("visit_id")
                .references("visits")
                .restrict_on_delete();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .restrict_on_delete();
            table
                .foreign_uuid("doctor_id")
                .references("users")
                .restrict_on_delete();
            table.string("prescription_number").length(64).unique();
            table.string("status").length(32).default("submitted");
            table.text("notes").nullable();
            table.timestamp("submitted_at");
            table.timestamps();

            table.index(["branch_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("prescription_items", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("prescription_id")
                .references("prescriptions")
                .restrict_on_delete();
            table.uuid("product_id").nullable();
            table.string("product_name_snapshot");
            table.integer("qty").default(1);
            table.string("dosage_instruction");
            table.text("notes").nullable();
        })
        .await
}
