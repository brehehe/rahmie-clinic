# Repository Audit & Baseline Report — Rahmie Clinic

> **Tanggal Audit**: 3 Desember 2026
> **Fase**: Phase 0 — Audit & Baseline (`AGENTS_BACKEND.md` Sec 5 & `docs/planning/IMPLEMENTATION_PHASES.md`)
> **Status**: **Snapshot historis.** Seluruh temuan di bawah sudah ditutup oleh Fase 1–5. Dokumen ini
> disimpan sebagai bukti kondisi awal, bukan sebagai gambaran repository saat ini — lihat
> [§6 Kondisi Sekarang](#6-kondisi-sekarang).

---

## 1. Status Git, Toolchain, & Versi Framework

| Komponen | Hasil Observasi (3 Des 2026) |
| :--- | :--- |
| **Git Repository** | Belum diinisialisasi sebagai repository Git (`fatal: not a git repository`). Disarankan `git init` sebelum memulai Phase 1 agar setiap fase memiliki riwayat commit yang aman. |
| **Rust Toolchain** | `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Rust Edition (`Cargo.toml`)** | `edition = "2024"`, `rust-version = "1.99"`, package `rahmie v0.1.0` (`[lib] name = "app"`). |
| **Laravel for Rust** | `laravel-rust = "0.1"` (`0.1.5` di `Cargo.lock`) dengan features: `["database-postgres", "redis", "sqs"]`. |
| **Laravel CLI** | Tersedia di `/Users/macbookair/.laravel/bin/laravel`. |
| **Node.js & npm** | `node v24.13.0`, `npm 11.11.0`. |
| **Frontend Stack (`package.json`)** | `@inertiajs/react ^3.8.0`, `@inertiajs/vite ^3.8.0`, `react ^19.3.0`, `react-dom ^19.3.0`, `tailwindcss ^4.3.3` (`@tailwindcss/vite`), `typescript ^5.9.3`, `vite-plus 1.8.0` (`vp`). |

---

## 2. Inventaris Struktur & Fitur Existing (kondisi 3 Desember 2026)

Saat audit dilakukan, repository masih berupa **starter template Laravel for Rust** tanpa modul bisnis klinik:

- **Konfigurasi & Bootstrap (`src/`)**:
  - `src/app.rs`: `Application::configure()` dengan migrasi (`database/migrations`), schema (`database/schema`), session auth (`model::Users<User>`), routing (`web`, `api`, `channels`, `/up` health check), dan middleware Inertia (`HandleInertiaRequests`).
  - `src/config/`: `database.rs` (`postgres`), `cors.rs`, `services.rs`.
  - `src/models/user.rs`: `User` memakai `id: u64` (auto-increment integer, **belum UUID**), `email`, `password` (`#[serde(skip)]`), `remember_token` (`#[serde(skip)]`), plus `UserFactory`.
  - `src/http/handlers/welcome.rs`: hanya merender halaman starter `Welcome`.
  - `src/routes/`: `web.rs` (`/` -> `welcome::show`), `api.rs` (`/version`), `channels.rs` (`example-channel` mengembalikan `async || true`).
- **Database (`database/migrations/`)**:
  - `0001_01_01_000000_create_users_table.rs` (`users` dengan `table.id()` + `sessions` dengan `user_id` `big_integer`).
  - `0001_01_01_000001_create_cache_table.rs` & `0001_01_01_000002_create_jobs_table.rs`.
  - `database/seeders/mod.rs` (starter seeder).
- **Frontend (`resources/`)**:
  - `resources/css/app.css`: `@import 'tailwindcss';` dengan font starter `Instrument Sans` / `Instrument Serif`.
  - `resources/js/app.tsx`: `createInertiaApp` standar.
  - `resources/js/pages/`: hanya `Welcome.tsx` dan `Error.tsx`. Belum ada `resources/js/components/`, `tokens.css`, maupun library chart/ikon/motion.
- **Konfigurasi Environment (`.env`)**:
  - `APP_ENV=local`, `DB_CONNECTION=postgres`.
  - Saat itu `SESSION_DRIVER=database`, `CACHE_STORE=database`, `QUEUE_CONNECTION=database`, `BROADCAST_CONNECTION=log`, `INERTIA_SSR=false`.

---

## 3. Hasil Baseline Checks & Automated Tests (3 Desember 2026)

Seluruh perintah pengecekan dijalankan pada 3 Desember 2026 dan **semua lulus dengan exit code 0**:

| Check | Perintah | Hasil Aktual |
| :--- | :--- | :--- |
| **Rust Format** | `cargo fmt --all -- --check` | Lulus (`0` diff). |
| **Rust Linter** | `cargo clippy --all-targets --locked -- -D warnings` | Lulus (`0` warnings/errors). |
| **Rust Tests** | `cargo test --locked` | Lulus: `tests/api.rs` (`1 passed`), `tests/welcome.rs` (`1 passed`), unit/doc tests (`0`). |
| **TypeScript** | `npm run types:check` (`tsc --noEmit`) | Lulus (`0` errors). |
| **Frontend Check** | `npm run check` (`vp check`) | Lulus: 12 file terformat, 0 warning/lint/type error di 5 file. |
| **Production Build** | `npm run build` (`vp build`) | Lulus: 646 modul ditransformasi, output ke `public/build/` dalam `804ms`. |

---

## 4. Temuan Gap Saat Itu & Cara Penutupannya

| # | Temuan baseline | Ditutup oleh |
| :--: | :--- | :--- |
| 1 | Primary key `users` masih integer (`u64`) | Fase 1 — `upgrade_users_uuid`, seluruh tabel bisnis memakai UUID v7 |
| 2 | `example-channel` mengizinkan semua subscriber | Fase 1 — kanal privat per cabang, otorisasi `user_has_branch_access` |
| 3 | Redis/Reverb belum aktif | Fase 1 — Redis untuk cache/queue/session, Reverb untuk broadcast |
| 4 | Belum ada RBAC, isolasi cabang, audit log | Fase 1 — `companies`, `branches`, `roles`, `permissions`, `user_branches`, `audit_logs`, middleware scope cabang |
| 5 | Belum ada design system & komponen reusable | Fase 1 — `tokens.css` + `resources/js/components/` |
| 6 | Belum ada modul bisnis klinik | Fase 2–5 — lihat [§6](#6-kondisi-sekarang) |

---

## 5. Rencana Phase 1–4 (historis, seluruhnya selesai)

Rencana awal mengikuti `docs/planning/IMPLEMENTATION_PHASES.md`: aktivasi Redis & Reverb, fondasi database
(UUID v7, `companies`, 3 cabang `01`/`02`/`03`, `warehouses`, `document_sequences`), RBAC 19 role dengan
isolasi cabang, lalu design system + shell frontend. Keempat phase ini dieksekusi dan digantikan oleh
peta fase terbaru di [`docs/planning/01-new/README.md`](../planning/01-new/README.md).

---

## 6. Kondisi Sekarang

Repository sudah menjadi aplikasi klinik penuh. Angka di bawah diambil langsung dari kode pada
9 Desember 2026:

| Metrik | Baseline (3 Des) | Sekarang (9 Des) |
| :--- | :--- | :--- |
| Migrasi | 3 | 55 |
| Route web | 2 | 175 |
| Handler | 1 (`welcome`) | 19 modul di `src/http/handlers/` |
| Halaman Inertia | 2 | 101 file `.tsx` di `resources/js/pages/` |
| Test suite | 2 | 67 test di 19 file |
| Role RBAC | 0 | 19 |
| Cabang | 0 | 3 (`01` Cerme, `02` Duduk Sampeyan, `03` Giri–Kebomas) |

Alur bisnis yang sudah berjalan end-to-end: **BP-01** (registrasi → pemeriksaan → tindakan → apotek →
kasir), **BP-02** (penjualan langsung apotek), **BP-03** (purchase order → penerimaan → stok → opname).
Rincian per fase ada di [`docs/technical/CHANGELOG.md`](./CHANGELOG.md), dan status per menu di
[`docs/planning/ROADMAP.md`](../planning/ROADMAP.md).
