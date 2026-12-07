use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS online_order_items (
            id UUID PRIMARY KEY,
            online_order_id UUID NOT NULL REFERENCES online_orders(id) ON DELETE CASCADE,
            product_id UUID NOT NULL REFERENCES products(id) ON DELETE RESTRICT,
            product_name VARCHAR(255) NOT NULL,
            qty INTEGER NOT NULL,
            unit_price NUMERIC(15,2) NOT NULL DEFAULT 0,
            subtotal NUMERIC(15,2) NOT NULL DEFAULT 0
        )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE TABLE IF NOT EXISTS cms_contents (
            id UUID PRIMARY KEY,
            company_id UUID NOT NULL REFERENCES companies(id) ON DELETE RESTRICT,
            content_type VARCHAR(32) NOT NULL DEFAULT 'banner',
            title VARCHAR(255) NOT NULL,
            slug VARCHAR(255) NOT NULL,
            summary TEXT NULL,
            body TEXT NULL,
            image_url TEXT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            is_published BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_online_orders_status_created
         ON online_orders (payment_status, fulfillment_status, created_at DESC)"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE INDEX IF NOT EXISTS idx_cms_contents_type_pub_sort
         ON cms_contents (content_type, is_published, sort_order)"
    )
    .update()
    .await?;

    Ok(())
}
