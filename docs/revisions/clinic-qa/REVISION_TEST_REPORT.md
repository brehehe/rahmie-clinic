# REVISION TEST REPORT — Rahmie Clinic V2

Tanggal Pengujian: 17/12/2026  
Referensi: `docs/revisions/application/MASTER_APPLICATION_REVISION_V2.md`

## 1. Perintah & Hasil Aktual

| Komponen | Perintah Aktual | Hasil | Rincian |
| :--- | :--- | :--- | :--- |
| **Backend & Integrasi (PostgreSQL)** | `CARGO_INCREMENTAL=0 cargo test -- --test-threads=1` | **PASS** | `35` test suites/binaries, **152 passed, 0 failed, 0 ignored** (exit code `0`) |
| **Frontend Lint & Format** | `npm run check` (`vp check`) | **PASS** | `169` files formatted, `0` warnings, `0` lint/type errors across `159` files |
| **TypeScript Typecheck** | `npm run types:check` (`tsc --noEmit`) | **PASS** | Exit code `0` |
| **Frontend Production Build** | `npm run build` (`vp build`) | **PASS** | `795` modules transformed, built in `530ms` |

## 2. Cakupan Pengujian Kunci

- **`tests/clinical_safety.rs` (`2/2` passed):**
  - `clinical_safety_blocks_incomplete_soap_incomplete_rx_and_bad_vitals`: Memastikan `finalize: true` dengan SOAP kosong (`D-01`), resep tanpa frekuensi/rute/durasi (`D-02`), serta vital sign invalid (`heart_rate: 999`, `blood_pressure: "80/120"`, `temperature_c: "50.0"`, `follow_up_date: "2020-01-01"`) (`D-04`) ditolak dengan `422`.
  - `treatment_order_cannot_complete_before_start`: Memastikan order berstatus `ordered` ditolak `422` saat `/complete` dipanggil sebelum `/start` (`D-05`), berhasil `completed` setelah `/start`, dan `visits.consultant_id` terisi otomatis oleh dokter pemeriksa (`D-07`).
- **`tests/security_authorization.rs` (`25/25` passed):** Memverifikasi isolasi tenant/cabang, hak akses klinis (`D-06`), penolakan non-dokter pada tindakan khusus dokter (`403`), foto privat, dan pembatasan Super Admin pada rekam medis (`A-09`).
- **`tests/uat_e2e.rs` (`4/4` passed):** Memverifikasi alur klinis -> resep racikan & non-racikan -> pembayaran split -> penyerahan apotek, serta retry finalisasi setelah konflik billing.
- **`tests/transaction_integrity.rs` (`15/15` passed), `tests/business_rules.rs` (`10/10` passed), `tests/promotion_discounts.rs` (`20/20` passed), `tests/login_security.rs` (`2/2` passed), `tests/branch_stock_isolation.rs` (`2/2` passed), `tests/concurrency.rs`, `tests/refund_cash_flow.rs` (`4/4` passed).**

## 3. Data Sintetik & Catatan Lingkungan

- Seluruh pengujian dijalankan pada database test PostgreSQL terisolasi menggunakan seeder aplikasi (`app::seeders::database`) dan data sintetik tanpa menyentuh database produksi.
- Pengujian manual browser / UAT multi-role di staging tetap direkomendasikan sebelum rilis produksi untuk mengonfirmasi tata letak `800px` dan alur persetujuan SOP klinis.
