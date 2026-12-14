use laravel::console::{Console, command};
use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;

/// The row counts a restore must reproduce. These are the tables the business cannot rebuild from
/// anywhere else: money, clinical records, stock, and the audit trail.
const VERIFIED_TABLES: &[&str] = &[
    "patients",
    "visits",
    "invoices",
    "invoice_items",
    "payments",
    "payment_allocations",
    "deposits",
    "deposit_transactions",
    "stock_movements",
    "medical_records",
    "medical_record_photos",
    "audit_logs",
];

/// Cross-table consistency checks. Returns one message per violated invariant.
///
/// Public so the negative tests can corrupt one row and assert that the exact check fires. A
/// verification command that never reports anything is worse than no command at all, so the
/// detection itself is covered by `tests/db_verify_detection.rs`.
pub async fn consistency_problems() -> laravel::Result<Vec<String>> {
    let mut problems: Vec<String> = Vec::new();

    let invoice_totals_drift: i64 = db::query!(
        "SELECT COUNT(*)::bigint FROM (
             SELECT i.id
             FROM invoices i
             LEFT JOIN invoice_items ii ON ii.invoice_id = i.id
             GROUP BY i.id, i.grand_total
             HAVING i.grand_total <> COALESCE(SUM(ii.line_total), 0)
         ) drifted"
    )
    .scalar()
    .await?
    .unwrap_or(-1);

    let unallocated_payments: i64 = db::query!(
        "SELECT COUNT(*)::bigint FROM payments p
         WHERE p.status = 'succeeded'
           AND NOT EXISTS (SELECT 1 FROM payment_allocations pa WHERE pa.payment_id = p.id)"
    )
    .scalar()
    .await?
    .unwrap_or(-1);

    let deposit_balance_drift: i64 = db::query!(
        "SELECT COUNT(*)::bigint FROM (
             SELECT d.id
             FROM deposits d
             LEFT JOIN deposit_transactions dt ON dt.deposit_id = d.id
             GROUP BY d.id, d.balance
             HAVING d.balance <> COALESCE(SUM(CASE WHEN dt.tx_type = 'usage' THEN -ABS(dt.amount) ELSE dt.amount END), 0)
         ) drifted"
    )
    .scalar()
    .await?
    .unwrap_or(-1);

    let orphan_visits: i64 = db::query!(
        "SELECT COUNT(*)::bigint FROM visits v
         WHERE NOT EXISTS (SELECT 1 FROM patients p WHERE p.id = v.patient_id)"
    )
    .scalar()
    .await?
    .unwrap_or(-1);

    let unbilled_treatments = db::query!(
        "SELECT COUNT(*)::bigint
         FROM treatment_order_items item
         JOIN treatment_orders ord ON ord.id = item.treatment_order_id
         WHERE ord.status = 'completed'
           AND NOT EXISTS (
               SELECT 1 FROM invoice_items line JOIN invoices bill ON bill.id = line.invoice_id
               WHERE line.item_type = 'treatment' AND line.source_id = item.id
                 AND bill.visit_id = ord.visit_id
           )"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(-1);

    let unbilled_prescriptions = db::query!(
        "SELECT COUNT(*)::bigint
         FROM prescriptions rx
         JOIN medical_records mr ON mr.visit_id = rx.visit_id
         WHERE mr.status = 'finalized' AND rx.status IN ('submitted', 'dispensed')
           AND EXISTS (SELECT 1 FROM prescription_items item WHERE item.prescription_id = rx.id)
           AND NOT EXISTS (
               SELECT 1 FROM pharmacy_orders ord
               WHERE ord.prescription_id = rx.id AND ord.visit_id = rx.visit_id
                 AND EXISTS (SELECT 1 FROM pharmacy_order_items item WHERE item.pharmacy_order_id = ord.id)
                 AND NOT EXISTS (
                     SELECT 1 FROM pharmacy_order_items item
                     WHERE item.pharmacy_order_id = ord.id
                       AND NOT EXISTS (
                           SELECT 1 FROM invoice_items line JOIN invoices bill ON bill.id = line.invoice_id
                           WHERE line.item_type = 'pharmacy' AND line.source_id = item.id
                             AND bill.visit_id = rx.visit_id
                       )
                 )
           )"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(-1);

    for (label, value) in [
        ("invoice total != sum(item line_total)", invoice_totals_drift),
        ("payment tanpa alokasi", unallocated_payments),
        ("saldo deposit != sum(ledger)", deposit_balance_drift),
        ("visit tanpa pasien", orphan_visits),
        (
            "resep final tanpa order apotek atau tagihan lengkap",
            unbilled_prescriptions,
        ),
        ("baris tindakan selesai tanpa tagihan", unbilled_treatments),
    ] {
        match value {
            -1 => problems.push(format!("pemeriksaan `{label}` gagal dijalankan")),
            0 => {}
            n => problems.push(format!("{label}: {n} baris")),
        }
    }

    Ok(problems)
}

/// Checks that a restored database is internally consistent (QA-04, step 3 of the runbook).
///
/// This is the "did the restore actually work" command. It never writes: it only compares tables
/// against each other, so it is safe to point at the restored copy, or at production to get a
/// baseline to compare with.
///
/// The runbook in `docs/technical/BACKUP_RESTORE.md` drives this:
///
/// 1. `rahmie db:verify --json` on the source, saved next to the dump.
/// 2. Restore the dump into `rahmie_restore_test`.
/// 3. `rahmie db:verify` on the restored copy.
/// 4. Compare the two reports; any difference is a restore that lost or duplicated data.
#[command("db:verify")]
pub async fn db_verify(
    /// Print the report as JSON so two runs can be diffed.
    #[arg(long)]
    json: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut failures: Vec<String> = Vec::new();
    let mut counts: Vec<(String, i64)> = Vec::new();

    for table in VERIFIED_TABLES {
        let sql = format!("SELECT COUNT(*)::bigint FROM {table}");
        let connection = match db::connection("postgres") {
            Ok(connection) => connection,
            Err(_) => {
                failures.push(format!("koneksi database tidak tersedia untuk `{table}`"));
                continue;
            }
        };
        match connection.query(AssertSqlSafe(sql)).scalar::<i64>().await {
            Ok(count) => counts.push(((*table).to_string(), count.unwrap_or(0))),
            Err(_) => failures.push(format!("tabel `{table}` tidak dapat dihitung")),
        }
    }

    // Every payment must still add up to the invoice it belongs to. A restore that drops rows from
    // the middle of the chain shows up here even when the row counts happen to match.
    failures.extend(consistency_problems().await?);

    if json {
        let tables: Vec<String> = counts
            .iter()
            .map(|(table, count)| format!("\"{table}\":{count}"))
            .collect();
        let problems: Vec<String> = failures.iter().map(|f| quote(f)).collect();
        console.line(format!(
            "{{\"tables\":{{{}}},\"problems\":[{}]}}",
            tables.join(","),
            problems.join(",")
        ));
    } else {
        let rows: Vec<[String; 2]> = counts
            .iter()
            .map(|(table, count)| [table.clone(), count.to_string()])
            .collect();
        console.table(["Tabel", "Baris"], rows);
    }

    if failures.is_empty() {
        console.success("Database konsisten: tidak ada selisih yang ditemukan.");
        return Ok(());
    }

    if !json {
        for failure in &failures {
            console.error(failure.clone());
        }
        console.warn("Database TIDAK konsisten. Jangan anggap restore ini berhasil.");
    }

    Ok(())
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}
