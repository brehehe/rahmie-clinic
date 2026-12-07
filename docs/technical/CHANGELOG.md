# Changelog — Rahmie Clinic

## [0.1.0] — 2026-12-03

### Added (Implemented & Compiled/Tested)
- **Phase 0 (Audit & Baseline)**: Audit repository `laravel-rust 0.1.5` di `docs/technical/REPOSITORY_AUDIT.md` dan dokumen perencanaan lengkap di `docs/planning/`.
- **Phase 1 (Infrastructure)**: Aktivasi fitur `reverb` di `Cargo.toml`, konfigurasi Redis (`src/config/redis.rs`), helper scoping key `src/support/cache_keys.rs`, otorisasi channel `users.{user}`, `docker-compose.yml`, dan multi-stage `Dockerfile`.
- **Phase 2 (Database Foundation)**: Migrasi UUID v7 (`companies`, `branches`, `warehouses`, `departments`, `positions`, `document_sequences`), model & seeder 3 cabang resmi (`01` Cerme, `02` Duduk Sampeyan, `03` Giri-Kebomas), 4 gudang, 13 departemen, serta generator nomor dokumen atomik (`PL`, `APK`, `RES`, `BKM`, `BKB`, `BTB`, `ADJ`, `STO`, `INV`).
- **Phase 3 (Security & RBAC)**: Migrasi `users` & `sessions` ke UUID v7, RBAC 19 role + granular permissions, `user_branches`, login email/username dengan `Throttle`, isolasi cabang (`/branch-switch` & private channels), serta `audit_logs` append-only dengan redaksi rekursif data sensitif.
- **Phase 4 (Frontend Design System & Shell)**: `resources/css/tokens.css` (`DESIGN.md`), komponen reusable di `resources/js/components/` (`ui`, `layout`, `forms`, `tables`, `cards`, `feedback`, `shared`), halaman `auth/Login.tsx` (Desktop 50/50 & Mobile), dan `dashboard/Index.tsx` berbasis role tanpa flowchart PDF.
- **Phase 5 (Clinical Operations)**: Migrasi & model `patients`, `appointments`, `visits`, `medical_records`, `treatments`, `treatment_orders`, `prescriptions`; transaksi `register_visit` & `save_examination`; event Reverb `VisitAssigned`, `TreatmentOrdered`, `PrescriptionCreated`; serta halaman Inertia Pendaftaran, Pasien, Antrean Dokter, Pemeriksaan SOAP, dan Order Tindakan.
- **Phase 6 (Pharmacy & Integrated POS)**: Migrasi & model `pharmacy_orders`, `handovers`, `cashier_sessions`, `invoices`, `payments` (idempoten), `deposits` (anti-negatif), `treatment_packages`; hard-gate penyerahan barang hanya setelah `invoice.status == paid`; serta halaman Apotek, Web POS, dan Deposit.
- **Phase 7 (Inventory & Purchasing)**: Migrasi & seeder 14 kategori produk (`BC`..`RT`), model stok terpisah (`on_hand`, `reserved`, `in_transit`, `quarantined`), transaksi transfer `BKB` (`dispatch` & `receive`), serta Stok Opname `STO` dengan Maker-Checker approval.
- **Phase 8 (Supporting Modules & Reporting)**: Migrasi, model, handler, dan halaman untuk Keuangan (`Incomes`, `Expenses`), SDM (`Employees` Kartu/Daftar), Promo (`Events`), Ecommerce (`Allocations`), dan Laporan Apotek Rekap.
- **Phase 9 (Production Hardening)**: CI/CD workflow `.github/workflows/ci.yml` dan runbook `BACKUP_RESTORE.md`.

### Pending Client / Runtime Verification
- Eksekusi `laravel migrate` & `laravel db:seed` terhadap PostgreSQL + Redis aktif dan verifikasi UAT end-to-end (`UAT-01` s/d `UAT-29`) bersama client.
- Penutupan daftar keputusan `TBD` di `docs/planning/FLOW_ANALYSIS_COMPLETE.md` (partial payment, aturan substitusi obat, integrasi payment gateway, dan PPN).
