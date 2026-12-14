use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE member_reward_ledger
         ADD COLUMN source_payment_id UUID REFERENCES payments(id) ON DELETE RESTRICT,
         ADD COLUMN source_refund_id UUID REFERENCES refunds(id) ON DELETE RESTRICT"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE UNIQUE INDEX member_reward_ledger_source_payment_unique ON member_reward_ledger (source_payment_id)
         WHERE source_payment_id IS NOT NULL"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE UNIQUE INDEX member_reward_ledger_source_refund_unique ON member_reward_ledger (source_refund_id)
         WHERE source_refund_id IS NOT NULL"
    )
    .update()
    .await?;
    Ok(())
}
