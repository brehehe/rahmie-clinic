# 09 — SDM & Karyawan

## 1. Tujuan Modul
Mengelola master data karyawan, pembuatan akun login aplikasi, penetapan role & akses multi-cabang, serta jadwal praktik dokter (rutin mingguan & sesi ad-hoc).

## 2. Daftar Menu & Rute
| Submenu | Rute Utama | Halaman / Aksi Pendukung |
|---|---|---|
| Data Karyawan & User | `/hr/employees` | `/hr/employees/create`, `/hr/employees/{id}`, `/hr/employees/{id}/edit`, `POST /hr/employees/{id}/toggle` |
| Role & Penempatan Cabang | `/hr/roles` | `POST /hr/roles/users/{target_user}` (update `user_roles`, `user_branches`, `default_branch_id`) |
| Jadwal Dokter (Rutin & Ad-Hoc) | `/hr/schedules` | `POST /hr/schedules`, `POST /hr/schedules/{id}/toggle`, `POST /hr/schedules/{id}/delete` |

## 3. Indeks Database (`2026_12_07_000032_add_hr_performance_indexes`)
- `idx_employees_active_branch_name` pada `employees (deleted_at, is_active, branch_id, name)`
- `idx_user_roles_user_id` pada `user_roles (user_id)`
- `idx_user_branches_user_id` pada `user_branches (user_id)`
- `idx_doctor_schedules_branch_day` pada `doctor_schedules (branch_id, day_of_week, is_active)`

## 4. Verifikasi
- `cargo run -- migrate`
- `CARGO_INCREMENTAL=0 cargo check --locked --all-targets`
- `npm run check:fix && npm run types:check && npm run check && npm run build`
