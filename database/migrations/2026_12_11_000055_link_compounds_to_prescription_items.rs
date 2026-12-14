use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE pharmacy_order_items
         ADD COLUMN prescription_item_id UUID REFERENCES prescription_items(id) ON DELETE SET NULL"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "WITH matches AS (
             SELECT poi.id AS order_item_id, pi.id AS prescription_item_id,
                    count(*) OVER (PARTITION BY poi.id) AS item_matches,
                    count(*) OVER (PARTITION BY poi.pharmacy_order_id, pi.id) AS prescription_matches
             FROM pharmacy_order_items poi
             JOIN pharmacy_orders po ON po.id = poi.pharmacy_order_id
             JOIN prescription_items pi ON pi.prescription_id = po.prescription_id AND pi.is_compounded
             WHERE poi.product_id IS NULL
               AND poi.product_name_snapshot = CASE WHEN pi.product_name_snapshot LIKE '[%'
                   THEN pi.product_name_snapshot
                   ELSE COALESCE('[' || NULLIF(BTRIM(pi.racikan_group), '') || '] ', '[Racikan] ')
                        || pi.product_name_snapshot
                        || COALESCE(' (' || NULLIF(BTRIM(pi.dosage_form), '') || ')', '')
                   END
         )
         UPDATE pharmacy_order_items poi SET prescription_item_id = m.prescription_item_id
         FROM matches m WHERE poi.id = m.order_item_id AND m.item_matches = 1 AND m.prescription_matches = 1"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE UNIQUE INDEX pharmacy_order_items_prescription_item_unique
         ON pharmacy_order_items (pharmacy_order_id, prescription_item_id) WHERE prescription_item_id IS NOT NULL"
    )
    .update()
    .await?;
    Ok(())
}
