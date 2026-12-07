use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE promotion_items
         ADD COLUMN IF NOT EXISTS discount_type VARCHAR(16) NOT NULL DEFAULT 'nominal'"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS member_tier_discounts (
            id UUID PRIMARY KEY,
            company_id UUID NOT NULL REFERENCES companies(id) ON DELETE RESTRICT,
            membership_tier VARCHAR(32) NOT NULL,
            target_type VARCHAR(32) NOT NULL DEFAULT 'all',
            discount_type VARCHAR(16) NOT NULL DEFAULT 'percent',
            discount_value NUMERIC(15,2) NOT NULL DEFAULT 0,
            min_spend NUMERIC(15,2) NOT NULL DEFAULT 0,
            is_active BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_promotions_active_dates
         ON promotions (is_active, start_at, end_at)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_promotion_items_promo_target
         ON promotion_items (promotion_id, target_type, target_id)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_member_tier_discounts_tier
         ON member_tier_discounts (membership_tier, is_active)"
    )
    .update()
    .await?;

    Ok(())
}
