use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The visit's business date drives queue numbering. Existing rows inherit the date of
    // their check-in, converted to the clinic timezone.
    db::query!(
        tx,
        "ALTER TABLE visits
         ADD COLUMN IF NOT EXISTS business_date DATE NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "UPDATE visits
         SET business_date = (checked_in_at AT TIME ZONE 'Asia/Jakarta')::date
         WHERE business_date IS NULL"
    )
    .update()
    .await?;

    // Per branch/poli/day counter. The upsert in `next_queue_number` serialises concurrent
    // registrations, replacing the racy `MAX(queue_number) + 1` allocation.
    tx.schema()
        .create("visit_queue_counters", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table.string("poli_key").length(100);
            table.date("business_date");
            table.big_integer("last_number").default(0);
            table.timestamps();

            table.unique(["branch_id", "poli_key", "business_date"]);
        })
        .await?;

    // A queue number is unique per branch, poli, and business date. This is the safety net if
    // the counter is ever bypassed.
    db::query!(
        tx,
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_visits_queue_unique
         ON visits (branch_id, COALESCE(poli_name, ''), business_date, queue_number)
         WHERE business_date IS NOT NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_visits_business_date
         ON visits (branch_id, business_date, status)"
    )
    .update()
    .await?;

    // Backfill legacy sale_type values to the canonical short form.
    db::query!(
        tx,
        "UPDATE pharmacy_orders SET sale_type = 'direct_sale' WHERE sale_type = 'direct'"
    )
    .update()
    .await?;

    Ok(())
}
