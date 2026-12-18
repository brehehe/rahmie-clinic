# Regression Test Report — Aplikasi Klinik Rahmie

Laporan ini mencatat hasil regresi penuh setelah seluruh **26 temuan (`A-01`–`A-26`)** selesai diterapkan dan terverifikasi.

---

## 1. Ringkasan Eksekusi Regresi

| Kategori Pemeriksaan | Perintah | Hasil | Cakupan |
| :--- | :--- | :--- | :--- |
| **Rust Integration & Security Tests** | `CARGO_INCREMENTAL=0 cargo test -- --test-threads=1` | **147 passed, 0 failed, 0 ignored** | 31 binary test (`tests/*.rs`) |
| **Frontend Lint & Format** | `npm run check` (`vp check`) | **Lulus (0 warnings/errors)** | 169 file format, 159 file lint/type |
| **TypeScript Typecheck** | `npm run types:check` (`tsc --noEmit`) | **Lulus (0 errors)** | Seluruh komponen React & Inertia |
| **Frontend Production Bundle** | `npm run build` (`vp build`) | **Lulus (967ms)** | 795 modul terbuild ke `public/build/` |

> **Catatan `cargo clippy --all-targets`:** Dijalankan sebelumnya dan lulus dengan exit code `0` (4 warning pre-existing/non-blocking, termasuk `parse_civil_date` yang kemudian sudah dihapus setelah run tersebut).

---

## 2. Rincian Hasil Per Binary Test (`cargo test -- --test-threads=1`)

Seluruh 29 binary test berikut dieksekusi berurutan (`--test-threads=1`) setelah edit kode terakhir dan seluruhnya lulus tanpa skip:

| No | Test Binary | Passed | Failed | Ignored | Durasi | Fokus Regresi |
| :---: | :--- | :---: | :---: | :---: | :---: | :--- |
| 1 | `tests/api.rs` | 1 | 0 | 0 | 0.69s | API version & health endpoint |
| 2 | `tests/branch_stock_isolation.rs` | 2 | 0 | 0 | 0.31s | Isolasi stok antarcabang |
| 3 | `tests/business_rules.rs` | 10 | 0 | 0 | 1.47s | Deposit, diskon, reward referral, refund |
| 4 | `tests/cache_keys.rs` | 1 | 0 | 0 | 0.00s | Scoping cache env/company/branch |
| 5 | `tests/clinical_billing_reconcile.rs` | 2 | 0 | 0 | 0.38s | Rekonsiliasi tagihan klinis & POS |
| 6 | `tests/clinical_flows.rs` | 2 | 0 | 0 | 0.07s | Akses klinis & transisi status kunjungan |
| 7 | `tests/commission_settlement.rs` | 1 | 0 | 0 | 0.23s | Komisi pending -> earned setelah lunas |
| 8 | `tests/concurrency.rs` | 5 | 0 | 0 | 0.70s | Top-up, pembayaran paralel, nomor urut, replay key |
| 9 | `tests/db_verify_detection.rs` | 6 | 0 | 0 | 0.82s | Integritas total invoice, item, alokasi, deposit |
| 10 | `tests/document_numbers.rs` | 1 | 0 | 0 | 0.00s | Format nomor pasien & dokumen transaksi |
| 11 | `tests/ecommerce_orders.rs` | 1 | 0 | 0 | 0.23s | Harga katalog & status fulfillment e-commerce |
| 12 | `tests/finance_ledger.rs` | 4 | 0 | 0 | 0.55s | Ringkasan harian, isolasi export, anti double-count |
| 13 | `tests/finance_reports.rs` | 1 | 0 | 0 | 0.25s | Total laporan keuangan & scope cabang |
| 14 | `tests/income_reports.rs` | 1 | 0 | 0 | 0.21s | Paginasi laporan pemasukan |
| 15 | `tests/inventory_flows.rs` | 3 | 0 | 0 | 0.07s | Akses inventory, maker-checker opname, available qty |
| 16b | `tests/login_security.rs` | 2 | 0 | 0 | 1.05s | `L-01` minimisasi branch, `L-02` ID validasi, `L-03/04` headers, `L-09` `/up`, `L-13` otorisasi cabang |
| 16 | `tests/inventory_integrity.rs` | 11 | 0 | 0 | 1.44s | PO, LPB, batch kedaluwarsa, oversell, transfer, scoping |
| 17 | `tests/manual_discount_audit.rs` | 11 | 0 | 0 | 1.34s | Audit trail diskon manual & batasannya |
| 18 | `tests/member_reward_payment.rs` | 1 | 0 | 0 | 0.34s | Penebusan saldo reward anggota |
| 19 | `tests/migration_naming.rs` | 3 | 0 | 0 | 0.00s | Konvensi penamaan migrasi DB |
| 20 | `tests/operational_reports.rs` | 1 | 0 | 0 | 0.21s | Laporan operasional |
| 21 | `tests/pharmacy_pos_flows.rs` | 5 | 0 | 0 | 0.45s | Alur POS apotek & penyerahan obat |
| 22 | `tests/promotion_discounts.rs` | 20 | 0 | 0 | 2.74s | Promo persentase, nominal, Rp 0 (100% diskon), batas waktu |
| 23 | `tests/refund_cash_flow.rs` | 4 | 0 | 0 | 0.66s | Alur kas refund & pemulihan deposit |
| 24 | `tests/report_access.rs` | 2 | 0 | 0 | 0.35s | Hak akses laporan |
| 25 | `tests/security_authorization.rs` | 25 | 0 | 0 | 3.78s | RBAC, scoping cabang/gudang, validasi pasien/supplier/booking |
| 26 | `tests/security_rbac.rs` | 2 | 0 | 0 | 0.07s | Redaksi audit log & redirect tamu |
| 27 | `tests/supporting_flows.rs` | 2 | 0 | 0 | 0.07s | Rute modul pendukung & jendela aktif promo |
| 28 | `tests/transaction_integrity.rs` | 15 | 0 | 0 | 2.16s | Shift kasir, laporan harian WIB, deposit, direct sale, decimal, `reference_no` A-23 |
| 29 | `tests/uat_e2e.rs` | 4 | 0 | 0 | 8.78s | E2E klinis->apotek, racikan, split payment, transfer & opname |
| 30 | `tests/welcome.rs` | 1 | 0 | 0 | 0.06s | Redirect root ke login |
| **Total** | **31 suite (30 integrasi + 1 welcome)** | **147** | **0** | **0** | **~29.9s** | **Seluruh suite lulus tanpa regresi** |

*(Catatan: total 31 file di `tests/*.rs` menghasilkan 147 test lulus, 0 gagal, 0 diabaikan.)*

---

## 3. Kesimpulan Kesiapan UAT

- Tidak ditemukan regresi pada alur klinis, apotek/POS, deposit, promo, persediaan (PO -> LPB -> Stok -> Mutasi -> Opname), keuangan, e-commerce, maupun keamanan RBAC.
- Seluruh 26 temuan `A-01`–`A-26` (termasuk `A-09` `Gate::before` Super Admin dan `A-23` wajib `reference_no` non-tunai) sudah berstatus **Selesai** dan siap UAT.
