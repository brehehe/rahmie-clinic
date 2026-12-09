use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Manual discounts need an audit trail and a deterministic per-item allocation so a later
    // partial refund can reverse the exact amount that was discounted.
    db::query!(
        tx,
        "ALTER TABLE invoices
         ADD COLUMN IF NOT EXISTS discount_reason TEXT NULL,
         ADD COLUMN IF NOT EXISTS discount_approved_by UUID NULL"
    )
    .update()
    .await?;

    Ok(())
}
