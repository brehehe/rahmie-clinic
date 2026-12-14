use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE deposit_transactions
         ADD COLUMN refund_id UUID REFERENCES refunds(id) ON DELETE RESTRICT"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "WITH one_usage AS (
             SELECT invoice_id, (array_agg(id))[1] AS usage_id
             FROM deposit_transactions
             WHERE tx_type = 'usage' AND invoice_id IS NOT NULL
             GROUP BY invoice_id HAVING COUNT(*) = 1
         ), one_payment AS (
             SELECT a.invoice_id, (array_agg(p.id))[1] AS payment_id, SUM(a.allocated_amount) AS amount
             FROM payment_allocations a JOIN payments p ON p.id = a.payment_id
             WHERE p.payment_method = 'deposit' AND p.status = 'succeeded'
             GROUP BY a.invoice_id HAVING COUNT(*) = 1
         )
         UPDATE deposit_transactions dt
         SET payment_id = p.id
         FROM one_usage u JOIN one_payment src ON src.invoice_id = u.invoice_id
         JOIN invoices i ON i.id = u.invoice_id JOIN payments p ON p.id = src.payment_id
         WHERE dt.id = u.usage_id AND dt.payment_id IS NULL AND dt.qty_delta = 0
           AND i.branch_id = dt.branch_id AND p.branch_id = i.branch_id AND p.patient_id = i.patient_id
           AND src.amount = dt.amount
           AND EXISTS (
               SELECT 1 FROM deposits d WHERE d.id = dt.deposit_id AND d.branch_id = i.branch_id
                     AND d.company_id = i.company_id AND d.patient_id = i.patient_id
           )
           AND NOT EXISTS (
               SELECT 1 FROM refunds r WHERE r.payment_id = p.id AND r.status IN ('approved', 'processing', 'completed')
           )"
    )
    .update()
    .await?;

    db::query!(
        tx,
        "CREATE UNIQUE INDEX deposit_transactions_invoice_usage_payment_unique
         ON deposit_transactions (payment_id)
         WHERE tx_type = 'usage' AND invoice_id IS NOT NULL AND payment_id IS NOT NULL"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "CREATE UNIQUE INDEX deposit_transactions_refund_unique
         ON deposit_transactions (refund_id) WHERE refund_id IS NOT NULL"
    )
    .update()
    .await?;
    Ok(())
}
