use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_patients_active_created_desc
         ON patients (created_at DESC)
         WHERE deleted_at IS NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_patients_active_member_pos_created_desc
         ON patients (member_position, created_at DESC)
         WHERE deleted_at IS NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_patients_referred_by
         ON patients (referred_by_patient_id)
         WHERE referred_by_patient_id IS NOT NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_member_reward_ledger_created_desc
         ON member_reward_ledger (created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_member_reward_ledger_patient_created_desc
         ON member_reward_ledger (patient_id, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_member_reward_ledger_type_created_desc
         ON member_reward_ledger (entry_type, created_at DESC)"
    )
    .update()
    .await?;

    Ok(())
}
