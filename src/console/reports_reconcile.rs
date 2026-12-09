use laravel::console::{Console, command};
use laravel::db;

/// Membandingkan tabel ringkasan laporan (`report_daily_payments`, `report_daily_invoices`)
/// dengan tabel sumbernya. Hanya melaporkan selisih — tidak pernah memperbaiki data diam-diam.
#[command("reports:reconcile")]
pub async fn reports_reconcile(
    /// Cetak rincian per cabang/tanggal, bukan hanya total.
    #[arg(long)]
    details: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    console.line("Rekonsiliasi ringkasan laporan dengan tabel sumber…");

    let payment_mismatches: Vec<_> = db::query!(
        "WITH summary AS (
             SELECT branch_id, report_day, payment_method,
                    SUM(tx_count) AS tx_count, SUM(amount) AS amount
             FROM report_daily_payments
             GROUP BY branch_id, report_day, payment_method
         ),
         source AS (
             SELECT branch_id, paid_at::date AS report_day, payment_method,
                    COUNT(*) AS tx_count, SUM(amount) AS amount
             FROM payments
             WHERE status = 'succeeded'
             GROUP BY branch_id, paid_at::date, payment_method
         )
         SELECT s.branch_id::text AS branch_id, s.report_day::text AS report_day, s.payment_method,
                COALESCE(s.tx_count, 0) AS summary_count, COALESCE(x.tx_count, 0) AS source_count,
                COALESCE(s.amount, 0) AS summary_amount, COALESCE(x.amount, 0) AS source_amount
         FROM summary s
         FULL OUTER JOIN source x
           ON x.branch_id = s.branch_id AND x.report_day = s.report_day AND x.payment_method = s.payment_method
         WHERE COALESCE(s.tx_count, 0) <> COALESCE(x.tx_count, 0)
            OR COALESCE(s.amount, 0) <> COALESCE(x.amount, 0)
         ORDER BY s.report_day DESC NULLS LAST, s.branch_id"
    )
    .select()
    .await
    .unwrap_or_default();

    let invoice_mismatches: Vec<_> = db::query!(
        "WITH summary AS (
             SELECT branch_id, report_day,
                    SUM(tx_count) AS tx_count, SUM(grand_total) AS grand_total,
                    SUM(paid_amount) AS paid_amount, SUM(outstanding) AS outstanding
             FROM report_daily_invoices
             GROUP BY branch_id, report_day
         ),
         source AS (
             SELECT branch_id, issued_at::date AS report_day,
                    COUNT(*) AS tx_count, SUM(grand_total) AS grand_total,
                    SUM(paid_amount) AS paid_amount,
                    SUM(GREATEST(grand_total - paid_amount, 0)) AS outstanding
             FROM invoices
             GROUP BY branch_id, issued_at::date
         )
         SELECT COALESCE(s.branch_id, x.branch_id)::text AS branch_id,
                COALESCE(s.report_day, x.report_day)::text AS report_day,
                COALESCE(s.tx_count, 0) AS summary_count, COALESCE(x.tx_count, 0) AS source_count,
                COALESCE(s.paid_amount, 0) AS summary_paid, COALESCE(x.paid_amount, 0) AS source_paid
         FROM summary s
         FULL OUTER JOIN source x
           ON x.branch_id = s.branch_id AND x.report_day = s.report_day
         WHERE COALESCE(s.tx_count, 0) <> COALESCE(x.tx_count, 0)
            OR COALESCE(s.paid_amount, 0) <> COALESCE(x.paid_amount, 0)
         ORDER BY COALESCE(s.report_day, x.report_day) DESC NULLS LAST, COALESCE(s.branch_id, x.branch_id)"
    )
    .select()
    .await
    .unwrap_or_default();

    console.line(format!(
        "report_daily_payments: {} baris selisih; report_daily_invoices: {} baris selisih",
        payment_mismatches.len(),
        invoice_mismatches.len()
    ));

    if details {
        for row in &payment_mismatches {
            console.line(format!(
                "  payments branch={} day={} method={} ringkasan={}/{} sumber={}/{}",
                row.try_get::<String>("branch_id").unwrap_or_default(),
                row.try_get::<String>("report_day").unwrap_or_default(),
                row.try_get::<String>("payment_method").unwrap_or_default(),
                row.try_get::<i64>("summary_count").unwrap_or(0),
                row.try_get::<f64>("summary_amount").unwrap_or(0.0),
                row.try_get::<i64>("source_count").unwrap_or(0),
                row.try_get::<f64>("source_amount").unwrap_or(0.0),
            ));
        }
        for row in &invoice_mismatches {
            console.line(format!(
                "  invoices branch={} day={} ringkasan={}/{} sumber={}/{}",
                row.try_get::<String>("branch_id").unwrap_or_default(),
                row.try_get::<String>("report_day").unwrap_or_default(),
                row.try_get::<i64>("summary_count").unwrap_or(0),
                row.try_get::<f64>("summary_paid").unwrap_or(0.0),
                row.try_get::<i64>("source_count").unwrap_or(0),
                row.try_get::<f64>("source_paid").unwrap_or(0.0),
            ));
        }
    }

    Ok(())
}
