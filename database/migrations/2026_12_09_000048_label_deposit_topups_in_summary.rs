use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The daily summary aggregates by payment method, so a cash top-up looked identical to cash
    // revenue. Store top-ups under a distinct label and rebuild the summary from source.
    db::query!(
        tx,
        "CREATE OR REPLACE FUNCTION apply_daily_payment_deltas() RETURNS trigger LANGUAGE plpgsql AS $$
        DECLARE
            changes text;
        BEGIN
            IF TG_OP = 'TRUNCATE' THEN
                DELETE FROM report_daily_payments;
                RETURN NULL;
            END IF;

            changes := CASE TG_OP
                WHEN 'INSERT' THEN 'SELECT *, 1 AS direction FROM new_rows'
                WHEN 'DELETE' THEN 'SELECT *, -1 AS direction FROM old_rows'
                ELSE 'SELECT *, -1 AS direction FROM old_rows UNION ALL SELECT *, 1 AS direction FROM new_rows'
            END;

            EXECUTE '
                INSERT INTO report_daily_payments AS totals
                    (branch_id, report_day, shard, payment_method, tx_count, amount)
                SELECT branch_id, paid_at::date, get_byte(uuid_send(id), 15) % 16,
                       CASE WHEN is_deposit_topup THEN ''DEPOSIT_TOPUP'' ELSE payment_method END,
                       SUM(direction), SUM(direction * amount)
                FROM (' || changes || ') AS delta
                WHERE status = ''succeeded''
                GROUP BY 1, 2, 3, 4
                HAVING SUM(direction) <> 0 OR SUM(direction * amount) <> 0
                ORDER BY 1, 2, 3, 4
                ON CONFLICT (branch_id, report_day, shard, payment_method) DO UPDATE SET
                    tx_count = totals.tx_count + EXCLUDED.tx_count,
                    amount = totals.amount + EXCLUDED.amount';
            RETURN NULL;
        END;
        $$;"
    )
    .update()
    .await?;

    // Rebuild the summary so historical rows also carry the distinct label.
    db::query!(tx, "TRUNCATE TABLE report_daily_payments")
        .update()
        .await?;
    db::query!(
        tx,
        "INSERT INTO report_daily_payments (branch_id, report_day, shard, payment_method, tx_count, amount)
         SELECT branch_id, paid_at::date, get_byte(uuid_send(id), 15) % 16,
                CASE WHEN is_deposit_topup THEN 'DEPOSIT_TOPUP' ELSE payment_method END,
                COUNT(*), SUM(amount)
         FROM payments
         WHERE status = 'succeeded'
         GROUP BY 1, 2, 3, 4"
    )
    .update()
    .await?;

    Ok(())
}
