use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("commissions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("employee_user_id")
                .references("users")
                .restrict_on_delete();
            table.string("source_type").length(32);
            table.uuid("source_id");
            table.string("reference_number").length(64);
            table.decimal("base_amount", 15, 2);
            table.decimal("commission_rate", 6, 2);
            table.decimal("commission_amount", 15, 2);
            table.string("status").length(24).default("earned");
            table.text("notes").nullable();
            table.timestamps();
        })
        .await?;

    db::query!(
        tx,
        "ALTER TABLE pharmacy_orders
         ADD COLUMN IF NOT EXISTS recommended_by_employee_id UUID NULL"
    )
    .update()
    .await?;

    Ok(())
}
