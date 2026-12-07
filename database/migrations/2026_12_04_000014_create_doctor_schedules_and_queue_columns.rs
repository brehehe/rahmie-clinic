use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("doctor_schedules", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("doctor_id")
                .references("users")
                .restrict_on_delete();
            table.string("poli_name").length(100);
            table.integer("day_of_week");
            table.string("start_time").length(10);
            table.string("end_time").length(10);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("doctor_duty_sessions", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("branch_id")
                .references("branches")
                .restrict_on_delete();
            table
                .foreign_uuid("doctor_id")
                .references("users")
                .restrict_on_delete();
            table.string("poli_name").length(100);
            table.date("duty_date");
            table.string("session_type").length(20).default("ad_hoc");
            table.string("status").length(20).default("active");
            table.uuid("created_by").nullable();
            table.timestamps();
        })
        .await?;

    db::query!(
        tx,
        "ALTER TABLE visits
         ADD COLUMN IF NOT EXISTS poli_name VARCHAR(100) NULL,
         ADD COLUMN IF NOT EXISTS called_at TIMESTAMPTZ NULL"
    )
    .update()
    .await?;

    Ok(())
}
