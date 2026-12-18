# Rencana Perbaikan & Status Verifikasi (Fase 03)

## Gelombang 1 — Prioritas Kritis & Tinggi

1. **A-02 & A-03 (Gudang & Daftar Persediaan/E-commerce):**
   - Ganti seluruh query `{scoped_warehouses}::uuid[]` di `src/actions/inventory.rs` dan `src/actions/ecommerce.rs` dengan helper/branch `IN ({...allowed_warehouses})` agar kompatibel dengan driver `sqlx::Any`.
   - Pada `create_purchase_order_full` (`submit_order = true`), salin `purchase_order_items` ke `goods_receipt_items` saat `goods_receipt` dibuat sehingga LPB tidak kosong dan bisa di-approve masuk ke stok.
2. **A-06 (Zona Waktu Booking):**
   - Format dan inisialisasi `scheduledAt` pada `resources/js/pages/registrations/Bookings.tsx` menggunakan zona waktu `Asia/Jakarta` (WIB), bukan UTC (`toISOString()`).
3. **A-08 (Alasan Selisih Tutup Shift):**
   - Wajibkan `variance_reason` di `close_cashier_session` (`src/actions/pos.rs`) ketika `actual_cash != expected_cash`.
4. **A-04 (Validasi Data Pasien):**
   - Validasi `nik` (16 digit angka + unik per perusahaan), `phone`, `email`, `birth_date` (tidak di masa depan & `>= 1900-01-01`), `gender`, dan `member_position`.
5. **A-05 (Validasi Diskon Event & Tagihan Rp 0):**
   - Validasi `discount_type` (`percent` / `nominal`), `discount_value` (`0..=100` untuk persen, `>= 0` untuk nominal), dan cegah duplikasi target pada event yang sama.
6. **A-07 (Validasi Harga & Tarif):**
   - Tolak harga beli/jual/tarif tindakan negatif atau `<= 0` di `inventory.rs` dan `treatments.rs`.
7. **A-01 & A-10 (Error Server & Duplikat Kode):**
   - Tambahkan pengecekan duplikat kode (`SKU`, kode supplier, kode tindakan, kode karyawan, kode cabang) agar mengembalikan `422` dengan pesan jelas alih-alih `500`.

## Gelombang 2 — Prioritas Sedang

- **A-12 & A-13:** Cek kunjungan aktif pasien di hari yang sama, wajibkan nama pasien baru/booking, validasi format jam `HH:MM`, `end_time > start_time`, `scheduled_at >= now`.
- **A-14:** Tampilkan `customer_name` dan `customer_phone` dari `pharmacy_orders` di daftar/detail Kasir untuk penjualan langsung (walk-in).
- **A-15:** Pindahkan pengambilan nomor dokumen ke dalam transaksi setelah seluruh validasi lolos.
- **A-16:** Samakan filter status `approved` dan batas tanggal tidak di masa depan pada ringkasan Dashboard & Keuangan.
- **A-18 & A-20:** Validasi URL `http://`/`https://` & unik slug di CMS; validasi `end_at >= start_at` di event Marketing.

## Gelombang 3 — Prioritas Rendah & Temuan Login

- **A-21 – A-26:** Perbaiki `qty || 1` di ringkasan PO, jadikan harga satuan penjualan langsung `readOnly`, perbaiki label & aksesibilitas form, responsivitas lebar 800 px, serta temuan login `L-01`–`L-13`.

## A-01 · Perbaikan lokal 15 Desember 2026

**Status siap diuji ulang oleh QA.** Form Inertia menghentikan callback sukses saat menerima kegagalan HTTP, gangguan jaringan, atau halaman `Error` yang dibungkus HTTP 200. Validasi supplier memeriksa kode unik dan validasi PO memeriksa supplier serta produk dalam perusahaan gudang untuk pembuatan dan perubahan.

- Chrome dengan server dan PostgreSQL sementara mengonfirmasi supplier baru serta PO draft berhasil tersimpan. Kode supplier duplikat dan referensi supplier/produk PO yang tidak tersedia memunculkan pesan validasi. Percobaan gagal tidak menambah baris.
- Simulasi respons pada form tambah supplier dan buat PO mencakup HTTP 409, 422, 500, halaman HTML 500, halaman Inertia `Error` dengan HTTP 200, gangguan jaringan dan error validasi. Form tetap terbuka dan tombol dapat dipakai kembali.
- [Uji lokal lintas modul](03-verifikasi-lokal-a01.md) mencakup 44 interaksi browser dengan HTTP 500 dan uji callback di 100 lokasi POST Inertia. [Pengujian per role](04-uat-per-role-a01.md) lulus untuk 19 role dalam skenario A-01 yang tercatat. UAT seluruh siklus transaksi masih parsial. Verifikasi produksi menunggu rilis.

## Status Perbaikan Saat Ini

- **Sudah diperbaiki & diverifikasi di workspace:**
  - **A-02 & A-03:** Mengganti seluruh query `{scoped_warehouses}::uuid[]` di `src/actions/inventory.rs` & `src/actions/ecommerce.rs` menjadi `({scope_all} OR ... IN ({...filter_warehouses}))` agar kompatibel dengan `sqlx::Any`, serta menyalin `purchase_order_items` ke `goods_receipt_items` saat PO disubmit langsung (`create_purchase_order_full`).
  - **A-04:** Validasi NIK (16 digit angka + unik per perusahaan), format telepon & email, jenis kelamin, serta rentang `birth_date` (`1900-01-01` s/d hari ini) di `src/actions/patients.rs`.
  - **A-05 (validasi diskon) & A-20:** Validasi tipe diskon (`percent`/`nominal`), nilai (`0..=100` untuk persen, `> 0`), cegah duplikasi target promo, dan validasi `end_at >= start_at` di `src/actions/marketing.rs`.
  - **A-06:** Perbaikan zona waktu `Asia/Jakarta` (WIB) untuk default input & tampilan `scheduledAt` di `resources/js/pages/registrations/Bookings.tsx`.
  - **A-07 & A-19 (harga, tarif, termin, durasi):** Menolak `purchase_price < 0`, `sell_price <= 0`, `base_price <= 0`, `duration_minutes < 5`, `payment_terms_days < 0` dengan HTTP `422` di `src/actions/inventory.rs` & `src/actions/treatments.rs`.
  - **A-08:** Mewajibkan `variance_reason` di `close_cashier_session` (`src/actions/pos.rs`) ketika `actual_cash != expected_cash`.
  - **A-10 (duplikat kode master):** Menambahkan pengecekan duplikat SKU produk, kode supplier, dan kode tindakan agar mengembalikan `422` alih-alih `500`.
  - **A-12 (duplikat & sampah pendaftaran/booking):** Menolak `purpose`/`source` tidak valid, mewajibkan nama pasien baru bila tanpa `patient_id`, dan menolak pendaftaran ganda pasien yang masih aktif di antrean hari ini (`src/http/handlers/registrations.rs`, `src/actions/registrations.rs`).
  - **A-13 (jadwal dokter & booking bentrok):** Validasi format `HH:MM` (00:00–23:59), `end_time > start_time`, anti-bentrok jadwal dokter (`src/actions/hr.rs`), serta menolak booking masa lalu atau bentrok jam dokter (`src/actions/registrations.rs`).
  - **A-14:** Menampilkan `customer_name` dan `customer_phone` dari `pharmacy_orders` pada daftar & detail tagihan di Kasir (`src/actions/pos.rs`).
  - **A-15 (nomor PL pasien):** Memindahkan pengambilan `next_document_number` di `create_patient` setelah seluruh validasi lolos.
  - **A-17 (alokasi e-commerce melebihi stok):** Menolak `allocated_qty > available_stock` di gudang (`src/actions/ecommerce.rs`).
  - **A-18:** Validasi skema URL gambar (`https://`, `http://`, `/`) dan keunikan slug CMS di `src/actions/ecommerce.rs`.
  - **A-21 & A-22:** Validasi diskon persen PO `0–100%` di `PurchaseCreate.tsx` dan menonaktifkan edit harga satuan saat memilih produk master di `DirectSales.tsx`.
  - **L-11 & L-12:** Menambahkan `autoFocus` pada field Email/Username dan mengosongkan password saat login gagal di `Login.tsx`.
- **Masih terbuka untuk iterasi berikutnya (opsional/infrastruktur):** `A-09` (kebijakan akses `/clinical/queue` untuk Super Admin), `A-11` (lokalisasi seluruh pesan validasi framework), `A-16` (pembatasan entri keuangan tanggal masa depan), `A-23`–`A-26`, serta konfigurasi nginx/Cloudflare `L-01`–`L-10` & `L-13`.
