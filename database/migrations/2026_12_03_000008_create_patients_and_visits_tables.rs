use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("memberships", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table.string("code").length(32);
            table.string("name");
            table.decimal("discount_percent", 5, 2).default(0);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.soft_deletes();

            table.unique(["company_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("patients", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("company_id")
                .references("companies")
                .restrict_on_delete();
            table
                .foreign_uuid("origin_branch_id")
                .references("branches")
                .restrict_on_delete();
            table.string("patient_code").length(32).unique();
            table.string("name");
            table.date("birth_date").nullable();
            table.string("gender").length(16).nullable();
            table.string("phone").length(64).nullable();
            table.string("email").nullable();
            table
                .foreign_uuid("membership_id")
                .nullable()
                .references("memberships")
                .null_on_delete();
            table.string("guardian_name").nullable();
            table.string("guardian_phone").length(64).nullable();
            table.timestamp("last_visit_at").nullable();
            table.integer("total_visits").default(0);
            table.uuid("created_by").nullable();
            table.uuid("updated_by").nullable();
            table.uuid("deleted_by").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["company_id", "name"]);
            table.index(["company_id", "phone"]);
        })
        .await?;

    tx.schema()
        .create("patient_allergies", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .cascade_on_delete();
            table.string("allergen");
            table.string("severity").length(32).default("moderate");
            table.text("notes").nullable();
            table.uuid("recorded_by").nullable();
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("appointments", |table| {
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
            table
                .foreign_uuid("consultant_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("purpose").length(32);
            table.string("source").length(32).default("offline");
            table.timestamp("scheduled_at");
            table.string("status").length(32).default("scheduled");
            table.text("notes").nullable();
            table.timestamps();

            table.index(["branch_id", "scheduled_at", "status"]);
        })
        .await?;

    tx.schema()
        .create("visits", |table| {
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
            table
                .foreign_uuid("appointment_id")
                .nullable()
                .references("appointments")
                .null_on_delete();
            table.string("visit_number").length(64).unique();
            table.string("purpose").length(32);
            table.string("source").length(32).default("offline");
            table
                .foreign_uuid("consultant_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.integer("queue_number");
            table.string("status").length(32).default("waiting");
            table.uuid("registered_by").nullable();
            table.timestamp("checked_in_at");
            table.timestamp("completed_at").nullable();
            table.text("cancel_reason").nullable();
            table.timestamps();

            table.index(["branch_id", "status", "created_at"]);
            table.index(["patient_id", "created_at"]);
        })
        .await
}
