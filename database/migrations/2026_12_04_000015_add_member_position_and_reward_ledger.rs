use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE patients
         ADD COLUMN IF NOT EXISTS member_position VARCHAR(32) NOT NULL DEFAULT 'umum',
         ADD COLUMN IF NOT EXISTS referred_by_patient_id UUID NULL,
         ADD COLUMN IF NOT EXISTS reward_balance NUMERIC(15, 2) NOT NULL DEFAULT 0"
    )
    .update()
    .await?;

    tx.schema()
        .create("member_reward_ledger", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("patient_id")
                .references("patients")
                .restrict_on_delete();
            table.uuid("source_invoice_id").nullable();
            table.string("entry_type").length(24);
            table.decimal("amount", 15, 2);
            table.decimal("balance_after", 15, 2);
            table.text("notes").nullable();
            table.uuid("created_by").nullable();
            table.timestamp("created_at");
        })
        .await?;

    Ok(())
}
