use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_visits_branch_created_desc ON visits (branch_id, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_visits_branch_status_queue_asc ON visits (branch_id, status, queue_number ASC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_appointments_branch_scheduled_desc ON appointments (branch_id, scheduled_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_appointments_branch_status ON appointments (branch_id, status)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_doctor_schedules_branch_day_active ON doctor_schedules (branch_id, day_of_week, is_active)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_doctor_duty_sessions_branch_date_status ON doctor_duty_sessions (branch_id, duty_date, status)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_patients_active_name ON patients (name) WHERE deleted_at IS NULL"
    )
    .update()
    .await?;

    Ok(())
}
