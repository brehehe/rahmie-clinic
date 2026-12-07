use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE purchase_orders
         ADD COLUMN IF NOT EXISTS subtotal NUMERIC(15,2) NOT NULL DEFAULT 0,
         ADD COLUMN IF NOT EXISTS discount_type VARCHAR(16) NOT NULL DEFAULT 'nominal',
         ADD COLUMN IF NOT EXISTS discount_value NUMERIC(15,2) NOT NULL DEFAULT 0,
         ADD COLUMN IF NOT EXISTS discount_amount NUMERIC(15,2) NOT NULL DEFAULT 0,
         ADD COLUMN IF NOT EXISTS tax_percent NUMERIC(5,2) NOT NULL DEFAULT 0,
         ADD COLUMN IF NOT EXISTS tax_amount NUMERIC(15,2) NOT NULL DEFAULT 0,
         ADD COLUMN IF NOT EXISTS shipping_cost NUMERIC(15,2) NOT NULL DEFAULT 0,
         ADD COLUMN IF NOT EXISTS payment_terms VARCHAR(64) NULL,
         ADD COLUMN IF NOT EXISTS expected_date DATE NULL,
         ADD COLUMN IF NOT EXISTS notes TEXT NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "ALTER TABLE purchase_order_items
         ADD COLUMN IF NOT EXISTS discount_amount NUMERIC(15,2) NOT NULL DEFAULT 0"
    )
    .update()
    .await?;

    Ok(())
}
