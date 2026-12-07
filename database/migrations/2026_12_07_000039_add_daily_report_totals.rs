use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        r"
        SET LOCAL lock_timeout = '5s';
        LOCK TABLE invoices, payments IN SHARE ROW EXCLUSIVE MODE;

        CREATE TABLE report_daily_payments (
            branch_id uuid NOT NULL,
            report_day date NOT NULL,
            shard smallint NOT NULL,
            payment_method text NOT NULL,
            tx_count bigint NOT NULL,
            amount numeric NOT NULL,
            PRIMARY KEY (branch_id, report_day, shard, payment_method)
        );

        CREATE TABLE report_daily_invoices (
            branch_id uuid NOT NULL,
            report_day date NOT NULL,
            shard smallint NOT NULL,
            tx_count bigint NOT NULL,
            grand_total numeric NOT NULL,
            paid_amount numeric NOT NULL,
            outstanding numeric NOT NULL,
            paid_count bigint NOT NULL,
            unpaid_count bigint NOT NULL,
            PRIMARY KEY (branch_id, report_day, shard)
        );

        -- Spread writes for one branch and day across UUID-derived shards.
        INSERT INTO report_daily_payments (branch_id, report_day, shard, payment_method, tx_count, amount)
        SELECT branch_id, paid_at::date, get_byte(uuid_send(id), 15) % 16, payment_method, COUNT(*), SUM(amount)
        FROM payments
        WHERE status = 'succeeded'
        GROUP BY 1, 2, 3, 4;

        INSERT INTO report_daily_invoices
            (branch_id, report_day, shard, tx_count, grand_total, paid_amount, outstanding, paid_count, unpaid_count)
        SELECT branch_id, issued_at::date, get_byte(uuid_send(id), 15) % 16, COUNT(*),
               SUM(grand_total), SUM(paid_amount), SUM(GREATEST(grand_total - paid_amount, 0)),
               COUNT(*) FILTER (WHERE status = 'paid'),
               COUNT(*) FILTER (WHERE status IN ('issued', 'partially_paid'))
        FROM invoices
        GROUP BY 1, 2, 3;

        CREATE FUNCTION apply_daily_payment_deltas() RETURNS trigger LANGUAGE plpgsql AS $$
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
                SELECT branch_id, paid_at::date, get_byte(uuid_send(id), 15) % 16, payment_method,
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
        $$;

        CREATE FUNCTION apply_daily_invoice_deltas() RETURNS trigger LANGUAGE plpgsql AS $$
        DECLARE
            changes text;
        BEGIN
            IF TG_OP = 'TRUNCATE' THEN
                DELETE FROM report_daily_invoices;
                RETURN NULL;
            END IF;

            changes := CASE TG_OP
                WHEN 'INSERT' THEN 'SELECT *, 1 AS direction FROM new_rows'
                WHEN 'DELETE' THEN 'SELECT *, -1 AS direction FROM old_rows'
                ELSE 'SELECT *, -1 AS direction FROM old_rows UNION ALL SELECT *, 1 AS direction FROM new_rows'
            END;

            EXECUTE '
                INSERT INTO report_daily_invoices AS totals
                    (branch_id, report_day, shard, tx_count, grand_total, paid_amount, outstanding, paid_count, unpaid_count)
                WITH changes AS (
                    SELECT branch_id, issued_at::date AS report_day,
                           get_byte(uuid_send(id), 15) % 16 AS shard,
                           SUM(direction) AS tx_count, SUM(direction * grand_total) AS grand_total,
                           SUM(direction * paid_amount) AS paid_amount,
                           SUM(direction * GREATEST(grand_total - paid_amount, 0)) AS outstanding,
                           COALESCE(SUM(direction) FILTER (WHERE status = ''paid''), 0) AS paid_count,
                           COALESCE(SUM(direction)
                               FILTER (WHERE status IN (''issued'', ''partially_paid'')), 0) AS unpaid_count
                    FROM (' || changes || ') AS delta
                    GROUP BY 1, 2, 3
                )
                SELECT branch_id, report_day, shard, tx_count, grand_total, paid_amount,
                       outstanding, paid_count, unpaid_count
                FROM changes
                WHERE tx_count <> 0 OR grand_total <> 0 OR paid_amount <> 0 OR outstanding <> 0
                   OR paid_count <> 0 OR unpaid_count <> 0
                ORDER BY branch_id, report_day, shard
                ON CONFLICT (branch_id, report_day, shard) DO UPDATE SET
                    tx_count = totals.tx_count + EXCLUDED.tx_count,
                    grand_total = totals.grand_total + EXCLUDED.grand_total,
                    paid_amount = totals.paid_amount + EXCLUDED.paid_amount,
                    outstanding = totals.outstanding + EXCLUDED.outstanding,
                    paid_count = totals.paid_count + EXCLUDED.paid_count,
                    unpaid_count = totals.unpaid_count + EXCLUDED.unpaid_count';
            RETURN NULL;
        END;
        $$;

        CREATE TRIGGER report_daily_payments_insert AFTER INSERT ON payments
            REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_payment_deltas();
        CREATE TRIGGER report_daily_payments_update AFTER UPDATE ON payments
            REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows
            FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_payment_deltas();
        CREATE TRIGGER report_daily_payments_delete AFTER DELETE ON payments
            REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_payment_deltas();
        CREATE TRIGGER report_daily_payments_truncate AFTER TRUNCATE ON payments
            FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_payment_deltas();

        CREATE TRIGGER report_daily_invoices_insert AFTER INSERT ON invoices
            REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_invoice_deltas();
        CREATE TRIGGER report_daily_invoices_update AFTER UPDATE ON invoices
            REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows
            FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_invoice_deltas();
        CREATE TRIGGER report_daily_invoices_delete AFTER DELETE ON invoices
            REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_invoice_deltas();
        CREATE TRIGGER report_daily_invoices_truncate AFTER TRUNCATE ON invoices
            FOR EACH STATEMENT EXECUTE FUNCTION apply_daily_invoice_deltas();
        ",
    )
    .unprepared()
    .await?;

    Ok(())
}
