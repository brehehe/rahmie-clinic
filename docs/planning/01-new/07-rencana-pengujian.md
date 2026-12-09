# Rencana Pengujian

> Bagian dari [Fase Perbaikan 01](README.md). Test ditulis mengikuti aturan `AGENTS.md`: feature test HTTP + fakes, test job/listener langsung, tanpa menguji perilaku framework.

## 1. Prinsip

1. **Data sintetis.** Tidak ada data pasien asli.
2. **PostgreSQL nyata** untuk test yang bergantung pada transaksi, lock, atau konkurensi. Database terisolasi, bukan database operasional.
3. **Test negatif wajib.** Setiap endpoint sensitif diuji dengan role yang tidak berhak dan objek di luar cabang.
4. **Test idempotency wajib.** Setiap aksi yang boleh di-retry (pembayaran, receipt, completion) diuji dua kali.
5. **Satu test = satu perilaku bisnis yang bisa gagal karena regresi.**

## 2. Struktur file test yang disarankan

| File | Cakupan |
| :--- | :--- |
| `tests/security_rbac.rs` | Permission dan scope cabang per modul (Fase 1) |
| `tests/clinical_flows.rs` | Registrasi atomik, panggil, finalisasi, addendum (Fase 2) |
| `tests/pharmacy_pos_flows.rs` | Shift, pembayaran, harga server, deposit, handover |
| `tests/transaction_integrity.rs` | Idempotency, sisa tagihan, replay pembayaran |
| `tests/concurrency.rs` (baru) | QA-01/QA-02: registrasi & pembayaran paralel, upsert antrean/dokumen |
| `tests/promotion_discounts.rs` (baru) | Promo event: persen/nominal, tumpang tindih, interaksi diskon manual, reprice, POS, Farmasi, resep, billing tindakan |
| `tests/business_rules.rs` (baru) | Diskon, reward, paket, refund |
| `tests/inventory_flows.rs` | PO/LPB, partial receipt, batch/expiry, opname |
| `tests/report_access.rs` / `tests/finance_reports.rs` | Scope laporan, kas vs pendapatan |
| `tests/uat_e2e.rs` | Alur end-to-end yang sudah ada, diperbarui |
| `tests/branch_stock_isolation.rs` (baru) | Stok antar-cabang tidak bocor; cabang tanpa stok tidak bisa menjual |
| `tests/refund_cash_flow.rs` (baru) | Refund mengurangi kas shift, muncul di laporan kasir, dan dibatasi sisa yang dibayar |
| `tests/commission_settlement.rs` (baru) | Komisi `pending` → `earned` hanya setelah invoice lunas |
| `tests/migration_naming.rs` (baru) | Prefix migrasi baru tidak boleh bentrok; prefix historis tidak boleh di-rename |
| `tests/db_verify_detection.rs` (baru) | `db:verify` benar-benar mendeteksi tiap kerusakan yang diklaimnya |
| `tests/manual_discount_audit.rs` (baru) | 11 test: alasan diskon manual tersimpan, alasan kosong tidak jadi spasi, promo tidak meminjam alasan manual, dihitung ulang saat edit, hilang saat diskon dihapus, alasan beberapa baris terkumpul, tampil di laporan transaksi dan laporan diskon POS, serta audit log menyimpan alasan tiap versi |

## 3. Matriks test per fase

### Fase 1 — Keamanan

- SEC-01 s.d. SEC-08 (lihat [Fase 1 §5](01-keamanan-dan-otorisasi.md#5-test-yang-wajib-ditambahkan)).
- Setiap modul: `403` untuk role tanpa permission, `404` untuk ID di cabang lain.

### Fase 2 — Integritas

- TRX-01 s.d. TRX-10 (lihat [Fase 2 §5](02-integritas-transaksi-klinik.md#5-test-yang-wajib-ditambahkan)).
- Konkurensi memakai `laravel::task::spawn` pada DB yang sama; verifikasi lewat query langsung.

### Fase 3 — Alur bisnis

- BIZ-01 s.d. BIZ-07 (lihat [Fase 3 §6](03-penyelesaian-alur-bisnis.md#6-test-yang-wajib-ditambahkan)).
- Setiap fitur yang dinonaktifkan diuji menghasilkan `403`/`404` dengan pesan jelas.

### Fase 4 — Persediaan

- INV-01 s.d. INV-07 (lihat [Fase 4 §5](04-persediaan-dan-pengadaan.md#5-test-yang-wajib-ditambahkan)).

### Fase 5 — Keuangan

- FIN-01 s.d. FIN-05 (lihat [Fase 5 §5](05-keuangan-dan-pelaporan.md#5-test-yang-wajib-ditambahkan)).

### Fase 6 — Kualitas

- QA-01 s.d. QA-05 (lihat [Fase 6 §5](06-kualitas-dan-observabilitas.md#5-test-yang-wajib-ditambahkan)).
- QA-01 dan QA-02 ada di `tests/concurrency.rs`. Pakai `laravel::task::spawn`, bukan `tokio::spawn`:
  task harus membawa konteks aplikasi agar `laravel::db::manager()` tersedia.

## 4. Format test

Ikuti pola yang sudah ada (`app.get(...)` / `app.post(...)`, `acting_as`, `assert_ok`, `assert_inertia`, `equals`). Contoh kerangka:

```rust
#[laravel::test]
async fn cashier_without_shift_cannot_collect_payment() {
    let app = app::testing::create();
    // fixture: invoice issued, user kasir tanpa shift
    app.post(format!("/pos/invoices/{invoice_id}/pay"))
        .acting_as(&kasir)
        .json(serde_json::json!({
            "payment_method": "cash",
            "amount": "100000",
            "cash_received": "100000",
            "idempotency_key": "test-no-shift"
        }))
        .await
        .assert_status(409);
}
```

## 5. Gate setiap fase

Sebelum fase dinyatakan `Teruji`:

1. `cargo test` lulus (termasuk test baru).
2. `npm run types:check`, `npm run check`, `npm run build` lulus.
3. Test negatif untuk setiap endpoint baru lulus.
4. Tidak ada `unwrap()` baru pada jalur yang menerima input pengguna tanpa penanganan.
5. Bukti uji dicatat di changelog fase.
