# Security Architecture — Phase 3

> **Status**: Implemented & Compiled  
> **Tanggal**: 3 Desember 2026

## 1. Authentication & Session Security
- **User Primary Key**: `users.id` menggunakan **UUID v7** (`table.uuid("id").primary()`), `sessions.user_id` menggunakan `table.uuid("user_id")`.
- **Login (`src/http/handlers/auth.rs`)**:
  - Mendukung login via `email` atau `username`.
  - Dilindungi rate limiting `Throttle::per_minute(5).bucket("login")` pada `POST /login`.
  - Memverifikasi `user.is_active` dan keanggotaan cabang (`user_has_branch_access`) bila cabang dipilih saat login.
  - Password dibungkus `laravel::hash::Password` agar tidak pernah tercatat di log; `User.password` dan `User.remember_token` memakai `#[serde(skip)]`.
  - `auth.login(&user)` meregenerasi session ID; `auth.logout()` membersihkan session dan `inertia.clear_history()`.

## 2. Multi-Branch Isolation & Channel Authorization
- `POST /branch-switch` (`src/http/handlers/branch_switches.rs`) memvalidasi `user_has_branch_access(user.id, input.branch_id)` di server sebelum memperbarui `active_branch_id` di session.
- `src/routes/channels.rs` memvalidasi langganan private channel `users.{user}` dan `branches.{branch}.{dashboard|reception|doctor|pharmacy|cashier|inventory}` di server.

## 3. Append-Only Audit Log
- Tabel `audit_logs` menyimpan `actor_id`, `action`, `resource_type`, `resource_id`, `before_data`, `after_data`, dan `reason`.
- `src/actions/audit_logs.rs` meredaksi rekursif key sensitif (`password`, `password_hash`, `remember_token`, `token`, `secret`, `app_key`, `diagnosis`, `soap`) menjadi `[REDACTED]`.
