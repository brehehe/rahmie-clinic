# Master Traceability Matrix — Rahmie Clinic Execution V3.0

Dokumen ini memetakan seluruh cakupan revisi (`L-01`–`L-13`, `A-01`–`A-26`, `D-01`–`D-10`, dan `QA-001`–`QA-142`) terhadap implementasi kode, dokumen laporan, dan bukti verifikasi.

## Ringkasan Cakupan

| Kelompok Revisi | Cakupan | Dokumen Sumber & Laporan | Status Implementasi |
| :--- | :--- | :--- | :--- |
| **Login & Keamanan Autentikasi** | `L-01` – `L-13` | `docs/revisions/login/MASTER_LOGIN_REVISION.md`, `docs/revisions/login/LOGIN_REVISION_REPORT.md` | Selesai (Teruji via `tests/login_security.rs`) |
| **Aplikasi & Bug Bisnis** | `A-01` – `A-26` | `docs/revisions/application/MASTER_APPLICATION_REVISION.md`, `docs/audit/REVISION_PROGRESS.md`, `docs/audit/ROOT_CAUSE_ANALYSIS.md` | Selesai (Teruji via `cargo test` & `vp check`/`vp build`) |
| **Validasi Input & Skenario QA** | `QA-001` – `QA-142` | `docs/revisions/validation/MASTER_VALIDATION_REVISION.md`, `docs/testing/QA_TEST_REPORT.md`, `docs/testing/REGRESSION_TEST_REPORT.md` | Selesai (Teruji via `cargo test` & `tsc --noEmit`) |
| **Keamanan & Alur Klinis** | `D-01` – `D-10` | `docs/revisions/clinical/MASTER_CLINICAL_REVISION.md`, `docs/revisions/clinical/CLINICAL_REVISION_REPORT.md` | Selesai untuk seluruh perbaikan kode yang aman; UAT klinis & cleanup data menunggu persetujuan |
| **QA Completion & Data Cleanup** | — | `docs/revisions/qa-completion/MASTER_QA_COMPLETION_AND_DATA_CLEANUP.md` | Tidak ada di repository (Blocked — tidak boleh hapus data tanpa persetujuan) |

## Pemetaan Area Kode Utama

- **Autentikasi, Session & Security Headers**: `src/http/handlers/auth.rs`, `src/http/middleware/security_headers.rs`, `src/app.rs`, `resources/js/pages/auth/Login.tsx`, `resources/js/layouts/auth-layout.tsx`, `resources/views/app.html`
- **Branding Rahmie Clinic (`/asset/rahmie/`)**: `resources/views/app.html`, `resources/js/layouts/auth-layout.tsx`, `resources/js/pages/auth/Login.tsx`, `resources/js/components/layout/sidebar.tsx`, `resources/js/pages/Error.tsx`
- **RBAC & Otorisasi**: `src/actions/rbac.rs` (`is_super_admin` `Gate::before`), `src/actions/hr.rs` (kebijakan password >= 8 karakter)
- **Klinis & Tindakan**: `src/http/handlers/clinical.rs`, `src/http/handlers/treatments.rs`, `resources/js/pages/clinical/Examine.tsx`, `resources/js/pages/clinical/components/ResepSection.tsx`, `resources/js/pages/treatments/Index.tsx`
- **Dashboard & Isolasi Aktivitas**: `src/actions/dashboard.rs`
- **Kasir, Apotek, Pembelian, Persediaan, Pasien & Booking**: `src/actions/pharmacy_pos.rs`, `src/actions/purchases.rs`, `src/actions/inventory.rs`, `src/actions/patients.rs`, `src/http/handlers/registrations.rs`, `src/support/document_number.rs`
