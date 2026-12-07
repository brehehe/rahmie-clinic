# Repository Audit & Baseline Report — Rahmie Clinic

> **Tanggal Audit**: 3 Desember 2026  
> **Fase**: Phase 0 — Audit & Baseline (`AGENTS_BACKEND.md` Sec 5 & `docs/planning/IMPLEMENTATION_PHASES.md`)  
> **Status**: Selesai & Terverifikasi

---

## 1. Status Git, Toolchain, & Versi Framework

| Komponen | Hasil Observasi Aktual |
| :--- | :--- |
| **Git Repository** | Belum diinisialisasi sebagai repository Git (`fatal: not a git repository`). Disarankan `git init` sebelum memulai Phase 1 agar setiap fase memiliki riwayat commit yang aman. |
| **Rust Toolchain** | `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Rust Edition (`Cargo.toml`)** | `edition = "2024"`, `rust-version = "1.99"`, package `rahmie v0.1.0` (`[lib] name = "app"`). |
| **Laravel for Rust** | `laravel-rust = "0.1"` (`0.1.5` di `Cargo.lock`) dengan features: `["database-postgres", "redis", "sqs"]`. |
| **Laravel CLI** | Tersedia di `/Users/macbookair/.laravel/bin/laravel`. |
| **Node.js & npm** | `node v24.13.0`, `npm 11.11.0`. |
| **Frontend Stack (`package.json`)** | `@inertiajs/react ^3.8.0`, `@inertiajs/vite ^3.8.0`, `react ^19.3.0`, `react-dom ^19.3.0`, `tailwindcss ^4.3.3` (`@tailwindcss/vite`), `typescript ^5.9.3`, `vite-plus 1.8.0` (`vp`). |

---

## 2. Inventaris Struktur & Fitur Existing

Repository saat ini merupakan **starter template Laravel for Rust** yang bersih dan belum memiliki modul bisnis klinik:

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
  - Saat ini `SESSION_DRIVER=database`, `CACHE_STORE=database`, `QUEUE_CONNECTION=database`, `BROADCAST_CONNECTION=log`, `INERTIA_SSR=false`.

---

## 3. Hasil Baseline Checks & Automated Tests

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

## 4. Temuan Gap, Keamanan, & Performa (Baseline)

1. **Primary Key `users` Masih Integer (`u64`)**:
   - `src/models/user.rs` & `0001_01_01_000000_create_users_table.rs` masih memakai `id: u64` (`table.id()`). Wajib dimigrasikan ke **UUID v7** sebelum membangun modul bisnis (Phase 2 & 3).
2. **Placeholder Private Channel Authorization**:
   - `src/routes/channels.rs` berisi `channel.private("example-channel", async || true);` yang mengizinkan semua subscriber tanpa cek otorisasi. Wajib diganti dengan otorisasi cabang & user di Phase 1/3.
3. **Driver Redis & Reverb Belum Aktif di `.env` / `Cargo.toml`**:
   - `.env` masih memakai `database` untuk cache/queue/session dan `log` untuk broadcast. Fitur `reverb` belum ditambahkan di `Cargo.toml` (perlu diverifikasi dukungannya di `laravel-rust 0.1.5` pada Phase 1).
4. **Belum Ada RBAC, Multi-Branch Isolation, & Audit Log**:
   - Belum ada tabel `companies`, `branches`, `roles`, `permissions`, `user_branches`, `audit_logs`, maupun middleware isolasi cabang.
5. **Belum Ada Design System & Komponen Reusable (`DESIGN.md`)**:
   - `resources/css/tokens.css` dan `resources/js/components/` belum dibuat.
6. **Belum Ada Modul Bisnis Klinik (`BP-01` s/d `BP-16`)**:
   - Seluruh domain (Pasien, Pendaftaran, Rekam Medis, Treatment, Resep, Apotek, Kasir POS, Deposit/Paket, Persediaan, Purchasing, Keuangan, SDM, Marketing, Ecommerce, Laporan) belum diimplementasikan.

---

## 5. Prioritas Implementasi Selanjutnya

Sesuai `docs/planning/IMPLEMENTATION_PHASES.md`:
1. **Phase 1 — Infrastructure & Observability**: Aktifkan Redis (cache/queue/session), verifikasi dukungan `reverb` di `laravel-rust 0.1.5`, konfigurasi queue workers, scheduler, structured logging, dan Docker Compose.
2. **Phase 2 — Database Foundation**: Terapkan strategi UUID v7, FK constraints, soft delete terpusat, `companies`, 3 `branches` (`01`, `02`, `03`), `warehouses`, `departments`, dan `document_sequences`.
3. **Phase 3 — Security & RBAC Foundation**: Migrasi `users` ke UUID v7, implementasi 19 role RBAC, isolasi cabang, policy, dan `audit_logs`.
4. **Phase 4 — Frontend Design System & Shell**: Terapkan `tokens.css` (`DESIGN.md`), bangun `resources/js/components/`, halaman Login Desktop/Mobile, dan Role-Based Dashboard.
