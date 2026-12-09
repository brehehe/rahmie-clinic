# RBAC Specification

> **Status**: Implemented & Seeded (`database/seeders/rbac.rs`) — Fase 1 (Keamanan & Otorisasi) selesai
> **Terakhir diperbarui**: 8 Desember 2026

## 1. Struktur Tabel RBAC
- `roles` (`company_id`, `code`, `name`, `is_system`)
- `permissions` (`code`, `module`, `description`)
- `user_roles` (`user_id`, `role_id`)
- `role_permissions` (`role_id`, `permission_id`)
- `user_branches` (`user_id`, `branch_id`, `is_default`)

## 2. 19 Role Sistem (`SYSTEM_ROLES`)
`owner`, `super_admin`, `admin_cabang`, `resepsionis`, `dokter`, `perawat`, `beauty_therapist`, `apoteker`, `kasir`, `keuangan`, `akunting`, `gudang_pusat`, `gudang_cabang`, `admin_gudang`, `hr`, `admin_ecommerce`, `data_entry`, `operator`, `it_admin`.

## 3. Pemisahan Akses Klinis (`BR-25`)
- Seeder `super_admin` **tidak** memberikan `medical_records.*` maupun `treatments.execute`. Rekam medis dan pelaksanaan tindakan hanya untuk tenaga klinis berwenang.
- Role yang tidak punya baris eksplisit di `ROLE_MATRIX` hanya menerima `dashboard.view`; seeder juga menghapus grant lama di luar `dashboard.view` agar hasil seed idempoten.
- Penegakan dilakukan di server via `src/actions/rbac.rs`.

## 4. Helper Otorisasi

| Helper | Perilaku |
| :--- | :--- |
| `require_permission(user_id, code)` | `403` bila permission tidak dimiliki |
| `require_branch_access(user_id, branch_id)` | `404` bila objek di luar cabang pengguna (tidak membocorkan keberadaan) |
| `warehouse_ids_for_user(user_id, company_id)` | Daftar gudang yang boleh diakses: gudang cabang yang ditugaskan + gudang tanpa cabang (company-wide) |
| `require_warehouse_access(user_id, warehouse_id)` | `404` bila gudang tidak termasuk daftar di atas |
| `user_has_permission`, `user_has_branch_access` | Pengecekan boolean untuk alur yang butuh kombinasi |

Gunakan `require_*` untuk gate tunggal; pertahankan `user_has_*` saat handler memang menerima beberapa permission alternatif (mis. apoteker: `prescriptions.verify` **atau** `prescriptions.dispense`).

## 5. Permission per modul (setelah Fase 1)

| Modul | Permission | Dipakai di |
| :--- | :--- | :--- |
| Marketing | `marketing.manage` | Semua handler `src/http/handlers/marketing.rs` |
| Ecommerce | `ecommerce.manage` | Semua handler `src/http/handlers/ecommerce.rs` |
| Treatment | `treatments.execute` (mulai/selesai), `treatments.manage` (master & tarif) | `src/http/handlers/treatments.rs` |
| Inventory | `inventory.view` (baca), `inventory.manage` (produk, pemasok, harga, PO), `inventory.receive`, `inventory.transfer`, `inventory.adjust` (opname/stok manual), `inventory.approve` | `src/http/handlers/inventory.rs` |
| Keuangan | `finance.manage` (pendapatan/biaya), `finance.approve` (approve/tolak biaya), `deposits.manage` (top-up/pemakaian) | `src/http/handlers/finance.rs`, `deposits.rs` |
| Klinis | `medical_records.view/create/finalize/amend` | `src/http/handlers/clinical.rs` |
| POS | `payments.collect`, `payments.approve`, `payments.refund` | `src/http/handlers/pos.rs` |

## 6. Scope objek

- **Inventory**: setiap endpoint yang menerima `warehouse_id` memanggil `require_warehouse_access`; daftar (stok, mutasi, opname, PO, penerimaan) difilter memakai `warehouse_ids_for_user`.
- **Marketing / Ecommerce**: seluruh query difilter `company_id` pemanggil; aksi pada ID tertentu memakai `WHERE ... AND company_id = {company_id}` sehingga ID milik company lain menghasilkan `404`.
- **Foto klinis**: disajikan lewat `GET /clinical/photos/{photo}`; butuh `medical_records.view` **dan** akses cabang visit. File disimpan privat di disk `local` (`storage/app/private/clinical`).
- **Export POS PDF**: status/download hanya untuk `owner_id` pembuat export.

## 7. Test yang menjaga aturan ini

`tests/security_authorization.rs` (12 test):

| Test | Membuktikan |
| :--- | :--- |
| `marketing_requires_marketing_permission` | Kasir ditolak, admin cabang boleh |
| `ecommerce_requires_ecommerce_permission` | Role gudang ditolak, super admin boleh |
| `treatment_execution_requires_execute_permission` | Admin & kasir ditolak, dokter boleh memulai tindakan |
| `inventory_master_data_requires_manage_permission` | Apoteker baca-saja; gudang boleh kelola master |
| `opname_creation_requires_adjust_permission` | Apoteker ditolak, gudang boleh |
| `finance_mutations_require_finance_permissions` | Kasir tidak bisa input pendapatan/biaya |
| `deposit_topup_requires_manage_permission` | Resepsionis tidak bisa top-up |
| `inventory_warehouse_scope_rejects_other_branch` | `404` untuk gudang cabang lain |
| `clinical_photos_are_only_served_to_clinical_users` | Foto tidak bisa diakses non-klinis |
| `pos_report_export_is_owned_by_the_requesting_user` | Export pengguna lain `404` |
| `super_admin_cannot_read_medical_records_by_default` | BR-25 tetap berlaku |
| `enforced_permissions_exist_in_the_catalogue` | Tidak ada permission di kode yang tidak ada di seeder |

## 8. Catatan operasional

- Seeder idempoten: aman dijalankan ulang; perubahan matriks role akan menambah grant baru tanpa menghapus grant lama kecuali untuk role tanpa baris matriks.
- Menambah permission baru: tambahkan ke `CORE_PERMISSIONS`, berikan ke `ROLE_MATRIX`, lalu pakai `require_permission` di handler dan tambahkan test negatif.
- Jangan memakai `dashboard.view` sebagai gate modul. `dashboard.view` hanya untuk akses dashboard.
