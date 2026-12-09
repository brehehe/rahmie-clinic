use std::time::Instant;

use laravel::console::{Console, command};
use laravel::db;

use crate::models::{Branch, User};

/// Commands that write or delete bulk synthetic data may only run against a developer or CI
/// database. `APP_ENV` is the single source of truth so a production shell cannot bypass it with
/// `--force`.
fn assert_non_production(command: &str, console: &mut Console) -> bool {
    let env = &laravel::config().app.env;
    if crate::support::environment::allows_bulk_writes(env) {
        return true;
    }

    console.error(format!(
        "`{command}` ditolak: hanya boleh dijalankan pada APP_ENV=local atau testing (saat ini `{}`). \
         Perintah ini membuat/menghapus data massal dan tidak boleh menyentuh database operasional.",
        env.as_str()
    ));
    false
}

/// Generate transaksi dummy (default 50.000.000 data) secara batch untuk uji performa, atau hapus dengan `--clear`.
#[command("dummy:transactions")]
pub async fn dummy_transactions(
    /// Jumlah total transaksi dummy yang akan dibuat (default: 50000000).
    #[arg(long, default_value_t = 50_000_000)]
    count: i64,
    /// Jumlah baris per batch insert (default: 100000).
    #[arg(long, default_value_t = 100_000)]
    batch: i64,
    /// Kode cabang target (opsional, default cabang aktif pertama).
    #[arg(long)]
    branch: Option<String>,
    /// Hapus seluruh data transaksi dummy (`DUMMY-INV-%` & `DUMMY-PAY-%`).
    #[arg(long)]
    clear: bool,
    /// Lewati konfirmasi interaktif.
    #[arg(short, long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if !assert_non_production("dummy:transactions", console) {
        return Ok(());
    }

    if clear {
        return clear_dummy_transactions(force, console).await;
    }

    if count <= 0 || batch <= 0 {
        console.error("Parameter `--count` dan `--batch` harus lebih besar dari 0.");
        return Ok(());
    }

    let target_branch = if let Some(ref code) = branch {
        Branch::query()
            .filter(Branch::code.eq(code) & Branch::deleted_at.is_null())
            .first()
            .await?
    } else {
        Branch::query()
            .filter(Branch::is_active.eq(true) & Branch::deleted_at.is_null())
            .order_by(Branch::code.asc())
            .first()
            .await?
    };

    let Some(branch_row) = target_branch else {
        console.error("Cabang aktif tidak ditemukan. Jalankan seeder terlebih dahulu.");
        return Ok(());
    };

    let Some(user_row) = User::query()
        .filter(User::is_active.eq(true) & User::deleted_at.is_null())
        .first()
        .await?
    else {
        console.error("User aktif tidak ditemukan. Jalankan seeder terlebih dahulu.");
        return Ok(());
    };

    if !force && count >= 1_000_000 {
        let proceed = console
            .confirm(format!(
                "Akan membuat {count} transaksi dummy pada cabang {} ({}). Lanjutkan?",
                branch_row.code, branch_row.name
            ))
            .await
            .unwrap_or(false);
        if !proceed {
            console.warn("Dibatalkan oleh pengguna.");
            return Ok(());
        }
    }

    let max_seq: Option<i64> = db::query!(
        "SELECT COALESCE(MAX(SUBSTRING(invoice_number FROM 11)::bigint), 0)
         FROM invoices
         WHERE invoice_number LIKE 'DUMMY-INV-%'"
    )
    .scalar()
    .await
    .unwrap_or(Some(0));
    let start_seq = max_seq.unwrap_or(0) + 1;
    let end_seq = start_seq + count - 1;

    console.info(format!(
        "Memulai generate {count} transaksi dummy (batch {batch}) pada cabang {} — {}...",
        branch_row.code, branch_row.name
    ));

    let started = Instant::now();
    let mut cursor = start_seq;
    let mut inserted: i64 = 0;

    while cursor <= end_seq {
        let batch_end = (cursor + batch - 1).min(end_seq);
        let company_id = branch_row.company_id;
        let branch_id = branch_row.id;
        let user_id = user_row.id;

        db::query!(
            "WITH batch AS (
                SELECT
                    gs AS seq,
                    gen_random_uuid() AS inv_id,
                    gen_random_uuid() AS pay_id,
                    gen_random_uuid() AS src_id,
                    (ARRAY[145000, 150000, 250000, 350000, 500000])[1 + (gs % 5)]::numeric(15,2) AS amt,
                    (ARRAY['cash', 'qris', 'transfer', 'card'])[1 + (gs % 4)] AS method,
                    NOW() - ((gs % 365) || ' days')::interval AS ts
                FROM generate_series({cursor}::bigint, {batch_end}::bigint) AS gs
            ),
            ins_inv AS (
                INSERT INTO invoices (
                    id, company_id, branch_id, patient_id, visit_id,
                    invoice_number, subtotal, discount_total, tax_total, grand_total, paid_amount,
                    status, issued_by, issued_at, created_at, updated_at
                )
                SELECT
                    inv_id, {company_id}, {branch_id}, NULL, NULL,
                    'DUMMY-INV-' || lpad(seq::text, 10, '0'),
                    amt, 0, 0, amt, amt,
                    'paid', {user_id}, ts, ts, ts
                FROM batch
            ),
            ins_item AS (
                INSERT INTO invoice_items (
                    id, invoice_id, item_type, source_id, description,
                    qty, unit_price, discount_amount, line_total
                )
                SELECT
                    gen_random_uuid(), inv_id,
                    CASE WHEN seq % 2 = 0 THEN 'pharmacy' ELSE 'treatment' END,
                    src_id,
                    CASE WHEN seq % 2 = 0 THEN 'Dummy Produk Skincare' ELSE 'Dummy Treatment Facial' END,
                    1, amt, 0, amt
                FROM batch
            ),
            ins_pay AS (
                INSERT INTO payments (
                    id, branch_id, cashier_session_id, patient_id,
                    payment_number, payment_method, amount, cash_received, change_amount,
                    reference_no, idempotency_key, status, paid_at, processed_by, created_at, updated_at
                )
                SELECT
                    pay_id, {branch_id}, NULL, NULL,
                    'DUMMY-PAY-' || lpad(seq::text, 10, '0'),
                    method, amt, CASE WHEN method = 'cash' THEN amt ELSE NULL END, 0,
                    NULL, 'dummy-key-' || seq::text, 'succeeded', ts, {user_id}, ts, ts
                FROM batch
            )
            INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount)
            SELECT gen_random_uuid(), pay_id, inv_id, amt FROM batch"
        )
        .update()
        .await?;

        inserted += batch_end - cursor + 1;
        cursor = batch_end + 1;

        console.line(format!(
            "  Progress: {inserted} / {count} transaksi ({:.1}%)",
            (inserted as f64 / count as f64) * 100.0
        ));
    }

    console.success(format!(
        "Selesai membuat {inserted} transaksi dummy dalam {:.2} detik.",
        started.elapsed().as_secs_f64()
    ));

    Ok(())
}

/// Hapus seluruh data transaksi dummy (`DUMMY-INV-%` dan `DUMMY-PAY-%`) tanpa menyentuh data asli.
#[command("dummy:transactions:clear")]
pub async fn dummy_transactions_clear(
    /// Lewati konfirmasi interaktif.
    #[arg(short, long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    if !assert_non_production("dummy:transactions:clear", console) {
        return Ok(());
    }

    clear_dummy_transactions(force, console).await
}

async fn clear_dummy_transactions(force: bool, console: &mut Console) -> laravel::Result<()> {
    let existing: Option<i64> = db::query!("SELECT COUNT(*) FROM invoices WHERE invoice_number LIKE 'DUMMY-INV-%'")
        .scalar()
        .await
        .unwrap_or(Some(0));
    let total_dummy = existing.unwrap_or(0);

    if total_dummy == 0 {
        console.info("Tidak ada transaksi dummy untuk dihapus.");
        return Ok(());
    }

    if !force {
        let proceed = console
            .confirm(format!(
                "Akan menghapus {total_dummy} invoice dummy beserta item & pembayarannya. Lanjutkan?"
            ))
            .await
            .unwrap_or(false);
        if !proceed {
            console.warn("Penghapusan dibatalkan.");
            return Ok(());
        }
    }

    let started = Instant::now();
    console.info(format!("Menghapus {total_dummy} transaksi dummy..."));

    db::query!(
        "DELETE FROM payment_allocations
         WHERE invoice_id IN (SELECT id FROM invoices WHERE invoice_number LIKE 'DUMMY-INV-%')"
    )
    .update()
    .await?;

    db::query!("DELETE FROM payments WHERE payment_number LIKE 'DUMMY-PAY-%'")
        .update()
        .await?;

    db::query!(
        "DELETE FROM invoice_items
         WHERE invoice_id IN (SELECT id FROM invoices WHERE invoice_number LIKE 'DUMMY-INV-%')"
    )
    .update()
    .await?;

    db::query!("DELETE FROM invoices WHERE invoice_number LIKE 'DUMMY-INV-%'")
        .update()
        .await?;

    console.success(format!(
        "Berhasil menghapus {total_dummy} transaksi dummy dalam {:.2} detik.",
        started.elapsed().as_secs_f64()
    ));

    Ok(())
}
