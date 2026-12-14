# Menu 06: Apotek & Penjualan Langsung (`BP-02`)

> **Nomor Urut / Tahap**: Tahap 1 — Menu #6  
> **Route Utama**: `GET /pharmacy/orders`, `GET /pharmacy/direct-sales`, `POST /pharmacy/direct-sales`, `GET /pharmacy/handovers`, `POST /pharmacy/orders/{order}/handover`  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian 1.3, 2, & 7, [DESIGN.md](../../DESIGN.md)  
> **Status Implementasi**: `Selesai & Terverifikasi` (`types:check`, `vp check`, `vp build` lulus; `cargo test --locked` dijalankan)

---

## 1. Tujuan & Posisi di Alur Bisnis
Menu **Apotek** menangani 3 alur utama:
1. **Resep Masuk (`/pharmacy/orders`)**: Verifikasi resep dokter yang masuk dari pemeriksaan klinis (`BP-01`). Edit resep sebelum pembayaran memperbarui subtotal dan diskon pada order apotek serta invoice gabungan.
2. **Penjualan Langsung (`/pharmacy/direct-sales`, `BP-02`)**: Pelanggan yang datang langsung membeli produk skincare/obat bebas tanpa konsultasi dokter. Sistem mewajibkan input Nama & No. HP (atau pilih pasien terdaftar), **memblokir produk bertanda wajib resep dokter (`requires_prescription = true`)**, opsional mencatat **Perawat / Beauty Therapist yang merekomendasikan (`recommended_by_employee_id`)**, dan langsung menerbitkan tagihan ke **Kasir**.
3. **Penyerahan Barang (`/pharmacy/handovers`)**: Apoteker menyerahkan barang ke pelanggan dengan **Hard Gate wajib lunas (`paid`)** dari Kasir.

---

## 2. Daftar Submenu & Navigasi (Halaman Mandiri Tanpa Tab)
| Submenu | Route | Permission Key | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| **Antrean Resep Masuk** | `/pharmacy/orders` | `prescriptions.verify` | Daftar resep & order apotek cabang, filter pencarian & status |
| **Penjualan Langsung (BP-02)** | `/pharmacy/direct-sales` | `prescriptions.verify` | Daftar & Modal **Buat Penjualan Langsung** (pilih produk non-resep, pasien/pelanggan, perekomendasi) |
| **Penyerahan Barang** | `/pharmacy/handovers` | `prescriptions.dispense` / `prescriptions.verify` | Daftar order `ready_for_pickup` (lunas) vs `waiting_payment`, Modal konfirmasi serah barang + nama penerima |

---

## 3. Hak Akses Role & Scope Cabang
| Role | Akses (`E` / `V` / `—`) | Scope Cabang | Catatan Khusus |
| :--- | :---: | :--- | :--- |
| **Apoteker** | **E** | Cabang Aktif | Verifikasi resep, buat penjualan langsung, & serahkan barang setelah lunas |
| **Kasir / Admin Cabang / Super Admin** | **V** | Cabang / Semua | Pantau antrean apotek & status penyerahan |
| **Resepsionis / Dokter / Gudang / IT** | **—** | — | Ditolak server (`403 Forbidden`) |

---

## 4. Informasi, Widget, & Field yang Ditampilkan
- **Antrean Resep Masuk (`/pharmacy/orders`)**: KPI (`Menunggu Bayar`, `Siap Serah`, `Sudah Diserahkan`, `Total Nilai`), filter `Cari No. Bill / Pelanggan` + `Status`.
- **Penjualan Langsung (`/pharmacy/direct-sales`)**: Filter khusus `Cari Bill / Pelanggan`, Modal **Buat Penjualan Langsung** (`Pasien Terdaftar` via `SelectSearch`, `Nama`, `No. HP`, `Produk` via `SelectSearch` yang memfilter produk non-resep, `Qty`, `Direkomendasikan Oleh` via `SelectSearch`).
- **Penyerahan Barang (`/pharmacy/handovers`)**: Filter khusus `Cari Bill / Pelanggan` + `Status Penyerahan` (`ready_for_pickup`, `waiting_payment`, `handed_over`), Modal **Konfirmasi Penyerahan Barang** (input nama penerima).

---

## 5. Aturan Bisnis & Validasi
1. **Blokir Obat Wajib Resep**: Penjualan langsung (`BP-02`) menolak produk dengan `requires_prescription = true` di server (`422`).
2. **Hard Gate Penyerahan**: Apoteker **tidak bisa** menyerahkan barang sebelum status invoice di Kasir `paid` (`handover_status = ready_for_pickup`).
3. **Edit order** tersedia saat order menunggu pembayaran dan invoice masih `issued`. Penyuntingan menghitung ulang total gabungan dengan mempertahankan biaya tindakan dan apotek lain.
4. **Komisi Rekomendasi**: `recommended_by_employee_id` disimpan pada `pharmacy_orders` untuk perhitungan komisi saat invoice lunas.

---

## 6. Endpoint Backend & Komponen Frontend
- **Model**: `src/models/pharmacy.rs` (`recommended_by_employee_id` pada `PharmacyOrder`).
- **Service**: `src/actions/pharmacy_pos.rs` (`create_direct_pharmacy_sale`, `handover_pharmacy_order`) + `src/actions/pharmacy.rs` (`list_pharmacy_data`, `list_direct_sale_catalog`).
- **Handler**: `src/http/handlers/pharmacy.rs` (`index`, `direct_sales`, `store_direct_sale`, `handovers`, `store_handover`).
- **Frontend**: `resources/js/pages/pharmacy/Index.tsx`, `DirectSales.tsx`, `Handovers.tsx` — menggunakan **`Modal`**, **`SelectSearch`**, dan **AlertToast (`toast`)**.

---

## 7. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Spesifikasi lengkap Menu 06 (3 submenu mandiri: Antrean Resep, Penjualan Langsung BP-02, Penyerahan Barang Hard Gate `paid`) | `Selesai` |
| 2026-12-04 | Penambahan halaman dedicated `/pharmacy/orders/{order}` (detail), `/pharmacy/orders/{order}/edit` (edit saat `waiting_payment`), `/pharmacy/direct-sales/create` (form multi-item OTC), `/pharmacy/direct-sales/{order}` (detail), `/pharmacy/direct-sales/{order}/edit` (edit saat `waiting_payment`), dan `/pharmacy/handovers/{order}` (detail & konfirmasi serah terima) | `Selesai` |
| 2026-12-04 | Optimasi penuh query & indexing Menu 06: menghapus full-load `users` di `list_pharmacy_orders_data`, filter `sale_type`/`status`/`search` & agregasi `PharmacySummary` langsung di PostgreSQL (`LEFT JOIN users`), paralelisasi `tokio::join!` pada catalog, detail order, & `direct_sales` handler, serta migrasi indeks (`pharmacy_orders`, `pharmacy_order_items`, `handovers`, `invoice_items`, `products`) | `Selesai` |
