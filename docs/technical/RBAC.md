# RBAC Specification — Phase 3

> **Status**: Implemented & Seeded (`database/seeders/rbac.rs`)  
> **Tanggal**: 3 Desember 2026

## 1. Struktur Tabel RBAC
- `roles` (`company_id`, `code`, `name`, `is_system`)
- `permissions` (`code`, `module`, `description`)
- `user_roles` (`user_id`, `role_id`)
- `role_permissions` (`role_id`, `permission_id`)
- `user_branches` (`user_id`, `branch_id`, `is_default`)

## 2. 19 Role Sistem (`SYSTEM_ROLES`)
`owner`, `super_admin`, `admin_cabang`, `resepsionis`, `dokter`, `perawat`, `beauty_therapist`, `apoteker`, `kasir`, `keuangan`, `akunting`, `gudang_pusat`, `gudang_cabang`, `admin_gudang`, `hr`, `admin_ecommerce`, `data_entry`, `operator`, `it_admin`.

## 3. Pemisahan Akses Klinis (`BR-25`)
- Pada seeder `super_admin`, permission `medical_records.*` **tidak** diberikan secara otomatis; rekam medis hanya diakses oleh tenaga klinis berwenang.
- Query pengecekan izin dilakukan di server via `src/actions/rbac.rs` (`user_has_permission`, `user_has_branch_access`).
