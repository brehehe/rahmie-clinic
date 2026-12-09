use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The old constraint made `(item_type, source_id)` unique across every invoice, so selling the
    // same product or treatment on two separate invoices failed. Uniqueness belongs per invoice:
    // it still blocks a duplicated line inside one bill (double submit) without forbidding repeat
    // sales. Cross-document idempotency is enforced in the billing services themselves.
    db::query!(
        tx,
        "ALTER TABLE invoice_items
         DROP CONSTRAINT IF EXISTS invoice_items_item_type_source_id_unique"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_invoice_items_unique_per_invoice
         ON invoice_items (invoice_id, item_type, source_id)"
    )
    .update()
    .await?;

    Ok(())
}
