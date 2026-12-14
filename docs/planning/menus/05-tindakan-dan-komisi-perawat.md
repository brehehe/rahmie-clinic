# Menu 05: Tindakan / Treatment & Komisi Rekomendasi (`/treatments/orders`)

> **Nomor Urut / Tahap**: Tahap 1 — Menu #5  
> **Route Utama**: `GET /treatments/orders`, `POST /treatments/orders/{order}/start`, `POST /treatments/orders/{order}/complete`, `GET /treatments/master`, `POST /treatments/master`, `GET /treatments/commissions`  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian 1.2, 4, & 7, [DESIGN.md](../../DESIGN.md)  
> **Status Implementasi**: Alur dasar tersedia. Rekonsiliasi billing, aturan pembayaran di muka dan komisi lanjutan ada di [Fase 02](../02-new/02-audit-fitur-dan-gap.md).

---

## 1. Tujuan & Posisi di Alur Bisnis
Menu **Tindakan / Treatment** menjembatani instruksi klinis dokter dengan pelaksanaan di Ruang Perawatan oleh **Dokter, Perawat, atau Beauty Therapist**, sekaligus mencatat **Komisi Tindakan & Rekomendasi Produk**:
1. Order tindakan masuk antrean pelaksana setelah dokter memfinalisasi pemeriksaan (`clinical/visits/{visit}`).
2. Petugas ruang tindakan menugaskan pelaksana (*executor*) dan memulai tindakan (`pending` → `in_progress`).
3. Setelah tindakan selesai (`completed`), sistem dapat mencatat **Perawat / Beauty Therapist yang merekomendasikan produk (`recommended_by_employee_id`)** serta membentuk entri pada tabel **`commissions`**.

---

## 2. Daftar Submenu & Navigasi (Halaman Mandiri Tanpa Tab)
| Submenu | Route | Permission Key | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| **Antrean Tindakan** | `/treatments/orders` | `treatments.view` | Daftar order tindakan cabang, filter status & pencarian, Modal **Mulai/Tugaskan** & **Selesaikan Tindakan** |
| **Master Tindakan & Tarif** | `/treatments/master` | `treatments.view` | Katalog layanan & tarif dasar klinik, Modal **Tambah Tindakan Baru** |
| **Komisi Rekomendasi** | `/treatments/commissions` | `treatments.view` | Rekap komisi tindakan & rekomendasi produk Perawat/Therapist/Dokter (`earned`, `reversed`, `paid`) |

---

## 3. Hak Akses Role & Scope Cabang
| Role | Akses (`E` / `V` / `—`) | Scope Cabang | Catatan Khusus |
| :--- | :---: | :--- | :--- |
| **Dokter** | **E** | Cabang Aktif | Eksekusi tindakan medis dokter |
| **Perawat / Beauty Therapist** | **E** | Cabang Aktif | Eksekusi tindakan facial/perawatan sesuai kewenangan & lihat komisi pribadi |
| **Admin Cabang / Super Admin** | **V / E** | Cabang / Semua | Pantau antrean, kelola Master Tindakan, & audit komisi |
| **Resepsionis / Kasir / Gudang / IT** | **—** | — | Ditolak server (`403 Forbidden`) |

---

## 4. Informasi, Widget, & Field yang Ditampilkan
- **Antrean Tindakan (`/treatments/orders`)**: KPI (`Menunggu`, `Sedang Dikerjakan`, `Selesai`, `Total Order`), filter `Cari No. Order / Pasien` + `Status` (`SelectSearch`), Modal **Mulai & Tugaskan Pelaksana** (`SelectSearch`), Modal **Selesaikan Tindakan** (opsi catatan & rekomendasi).
- **Master Tindakan (`/treatments/master`)**: Filter `Cari Kode / Nama` + `Kategori`, Modal **Tambah Tindakan Baru** (`Kode`, `Nama`, `Kategori` via `SelectSearch`, `Durasi`, `Tarif Dasar`, `Wajib Dokter`).
- **Komisi Rekomendasi (`/treatments/commissions`)**: Filter `Cari Karyawan / Referensi` + `Status Komisi` (`earned`, `reversed`, `paid`), KPI total komisi `earned` vs `reversed`.

---

## 5. Aturan Bisnis & Validasi
1. Server memeriksa izin eksekusi dan cabang. Pada item Wajib Dokter, pelaksana harus dokter aktif yang ditugaskan di cabang. Penyelesaian tanpa penugasan memeriksa akun dokter yang menjalankan penyelesaian.
2. Aksi mulai menerima `pending` atau `ordered`. Aksi selesai menerima kedua status tersebut serta `in_progress`. Penyelesaian, komisi pending, dan billing berada dalam satu transaksi. Lihat F02-03 untuk data lama dan aturan pembayaran.
3. Penyelesaian menghasilkan komisi `pending` yang dapat menjadi `earned` setelah invoice dibayar. Aturan tarif, rekomendasi produk, dan reversal refund masih F02-08.

---

## 6. Endpoint Backend & Komponen Frontend
- **Migration**: `database/migrations/2026_12_04_000016_create_commissions_table.rs` (`commissions`, `recommended_by_employee_id`).
- **Service**: `src/actions/treatments.rs` (`list_treatment_orders_data`, `start_treatment_order`, `complete_treatment_order`, `list_master_treatments`, `create_master_treatment`, `list_commissions_data`).
- **Handler**: `src/http/handlers/treatments.rs` (`index`, `start`, `complete`, `master`, `store_master`, `commissions`).
- **Frontend**: `resources/js/pages/treatments/Index.tsx`, `Master.tsx`, `Commissions.tsx` — seluruh form menggunakan **`Modal`**, semua dropdown memakai **`SelectSearch`**, dan notifikasi aksi memakai **AlertToast (`toast`)**.

---

## 7. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Spesifikasi lengkap Menu 05 (3 submenu mandiri: Antrean Tindakan, Master Tindakan & Tarif, Komisi Rekomendasi) | `Selesai` |
| 2026-12-04 | Optimasi penuh query & indexing Menu 05: menghapus full-table load (`patients`, `users`, `treatments`), filter & agregasi KPI langsung di PostgreSQL (`LEFT JOIN`), mengganti N+1 `UPDATE treatment_order_items` saat `start`/`complete` menjadi single bulk `UPDATE`, paralelisasi `tokio::join!`, serta migrasi indeks (`treatment_orders`, `treatment_order_items`, `commissions`, `treatments`) | `Selesai` |
