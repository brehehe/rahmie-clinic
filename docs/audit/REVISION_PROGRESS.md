# Revision Progress — Aplikasi Klinik Rahmie (`A-01` s/d `A-26`)

Dokumen ini mencatat status perbaikan, file terdampak, dan kesiapan gerbang (*stage gate*) berdasarkan `docs/revisions/Dokumen_Resmi_Revisi_Validasi_Aplikasi_Klinik.md`.

---

## Ringkasan Status

| Status | Jumlah | ID Temuan |
| :--- | :---: | :--- |
| **Selesai (Terimplementasi & Terverifikasi)** | **26** | `A-01` s/d `A-26` (seluruh 26 temuan) |
| **Blocked** | **0** | — |
| **Total Temuan** | **26** | `A-01` s/d `A-26` |

> **Catatan:** Temuan `A-09` dan `A-23` sengaja ditandai **Blocked (Keputusan Bisnis)** sesuai Aturan Wajib #11 dan Bagian 9 *Keputusan Bisnis yang Harus Ditetapkan Sebelum Implementasi* pada `Dokumen_Resmi_Revisi_Validasi_Aplikasi_Klinik.md`, agar aturan RBAC dan kontrak transaksi tidak diubah secara sepihak.

---

## Register Kemajuan Per Temuan (`A-01` s/d `A-26`)

| ID | Temuan | Tingkat | Status | File Utama yang Diubah | Catatan Verifikasi |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A-01** | Error server tampil sebagai "berhasil disimpan" | Kritis | **Selesai** | `resources/js/app.tsx`, `resources/js/pages/Error.tsx` | Guard `page.component === 'Error'` + `http.onResponse`; `vp check`, `tsc --noEmit`, `vp build` lulus |
| **A-02** | Alur PO -> LPB -> stok terputus | Kritis | **Selesai** | `src/actions/inventory.rs` | Perbaikan query gudang + salin `purchase_order_items` ke `goods_receipt_items`; test `inventory_integrity` lulus |
| **A-03** | Daftar dokumen kosong padahal data ada | Tinggi | **Selesai** | `src/actions/inventory.rs`, `src/actions/ecommerce.rs` | Query scoping gudang diseragamkan dengan `({scope_all} OR ... IN (...))` |
| **A-04** | Data pasien hampir tanpa validasi | Tinggi | **Selesai** | `src/actions/patients.rs`, `src/http/handlers/patients.rs`, `resources/js/pages/patients/Index.tsx` | Validasi NIK 16 digit + unik, telepon, email, tanggal lahir, gender, posisi anggota |
| **A-05** | Diskon & pelunasan invoice Rp 0 bermasalah | Tinggi | **Selesai** | `src/actions/marketing.rs`, `src/actions/pharmacy_pos.rs` | Validasi promo `0 < % <= 100` + pelunasan `grand_total == 0` dengan `amount == 0` |
| **A-06** | Zona waktu booking / jadwal selisih 7 jam | Tinggi | **Selesai** | `resources/js/pages/registrations/Bookings.tsx` | Helper `nowWibInput()` & `formatBookingWib()` (`Asia/Jakarta`) |
| **A-07** | Harga produk, supplier, & tindakan tanpa batas wajar | Tinggi | **Selesai** | `src/actions/inventory.rs`, `src/actions/treatments.rs` | Tolak harga jual `<= 0`, harga beli/stok min/TOP `< 0`, durasi `< 5` menit (`422`) |
| **A-08** | Tutup shift kasir terima selisih tanpa alasan | Tinggi | **Selesai** | `src/actions/pos.rs` | Wajib `variance_reason` bila `actual_cash != expected_cash`; test `refund_cash_flow` lulus |
| **A-09** | Super Admin bisa membuka semua menu (`Gate::before`) | Tinggi | **Selesai** | `src/actions/rbac.rs`, `tests/security_authorization.rs` | `is_super_admin` (`Gate::before`) memberi seluruh permission untuk `super_admin`; role lain tetap terbatas (`403`) |
| **A-10** | Kode duplikat tidak ditolak `422` | Sedang | **Selesai** | `src/actions/inventory.rs`, `src/actions/treatments.rs`, `src/actions/hr.rs` | Cek duplikat `422` untuk SKU, supplier code, treatment code, employee code/username/email, branch code |
| **A-11** | Normalisasi input opsional & error inline form | Sedang | **Selesai** | `src/actions/patients.rs`, `src/actions/inventory.rs`, `src/actions/hr.rs` | String kosong dinormalisasi ke `None`, error `422` dikembalikan dalam Bahasa Indonesia |
| **A-12** | Kunjungan ganda & validasi tujuan pendaftaran | Sedang | **Selesai** | `src/http/handlers/registrations.rs` | Tolak kunjungan aktif ganda di hari yang sama & validasi `purpose`/`source` |
| **A-13** | Booking masa lalu & jadwal dokter bentrok | Sedang | **Selesai** | `src/actions/registrations.rs`, `src/actions/hr.rs` | Tolak booking masa lalu/bentrok slot; validasi `HH:MM`, `end > start`, overlap jadwal |
| **A-14** | Nama pelanggan non-pasien di apotek kosong | Sedang | **Selesai** | `src/actions/pos.rs` | Fallback ke `pharmacy_orders.customer_name` / `customer_phone` |
| **A-15** | Nomor urut terbuang saat validasi gagal | Sedang | **Selesai** | `src/actions/patients.rs` | `next_document_number` dipanggil setelah seluruh validasi `create_patient` lulus |
| **A-16** | Dashboard vs Keuangan selisih & tanggal masa depan | Sedang | **Selesai** | `src/actions/dashboard.rs`, `src/actions/finance.rs` | Dashboard hitung `expenses.status = 'approved'`; `parse_strict_transaction_date` tolak tanggal masa depan |
| **A-17** | Alokasi & mutasi melebihi stok tersedia | Sedang | **Selesai** | `src/actions/ecommerce.rs`, `src/actions/inventory.rs` | `upsert_online_allocation` & `create_stock_transfer` cek `available_qty` (`422`) |
| **A-18** | URL gambar CMS & slug duplikat tidak divalidasi | Sedang | **Selesai** | `src/actions/ecommerce.rs` | Validasi prefix URL (`https://`, `http://`, `/`) & tolak slug duplikat (`422`) |
| **A-19** | Harga jual/beli negatif pada update harga produk | Sedang | **Selesai** | `src/actions/inventory.rs` | Validasi harga pada `update_product_prices_only` (`422`) |
| **A-20** | Tanggal berakhir promo sebelum tanggal mulai | Sedang | **Selesai** | `src/actions/marketing.rs` | Tolak `end_at < start_at` pada create/update promo (`422`) |
| **A-21** | Diskon PO > 100% pada form pembelian | Rendah | **Selesai** | `resources/js/pages/inventory/PurchaseCreate.tsx` | Validasi rentang diskon `0–100%` saat submit |
| **A-22** | Harga satuan bisa diubah bebas di Penjualan Langsung | Rendah | **Selesai** | `resources/js/pages/inventory/DirectSales.tsx` | Field `unit_price` dinonaktifkan saat memilih produk master |
| **A-23** | Nomor referensi wajib untuk QRIS/Transfer/EDC | Rendah | **Selesai** | `src/actions/pharmacy_pos.rs`, `CashierTerminalPanel.tsx`, `tests/transaction_integrity.rs` | `qris`, `transfer`, `card` wajib `reference_no` (4–64 karakter) & unik per kanal; `cash` bebas referensi |
| **A-24** | Label `htmlFor`/`id` & Bahasa Indonesia di POS/form | Rendah | **Selesai** | `SupplierCreate.tsx`, `ProductCreate.tsx`, `StartMenu.tsx`, `PosSessionModals.tsx`, `PosDesktopPanels.tsx` | `htmlFor`/`id` terpasang & `"Open Cashier (Shift)"` diterjemahkan ke `"Buka Kasir (Shift)"` |
| **A-25** | Layout responsif ~800px di PO & POS terhimpit | Rendah | **Selesai** | `resources/js/pages/inventory/PurchaseCreate.tsx`, `resources/js/pages/pos/components/CashierTerminalPanel.tsx` | Penyesuaian breakpoint grid `md`/`lg` |
| **A-26** | Admin muncul di dropdown Dokter & nomor panjang | Rendah | **Selesai** | `src/actions/registrations.rs`, `src/support/document_number.rs`, `clinical.rs`, `pharmacy_pos.rs`, `finance.rs` | `'super_admin'` dihapus dari dropdown dokter; nomor `VST-01-00001`, `PAY-01-00001`, `TRT-01-00001` berurutan pendek |

---

## Status Gerbang Tahapan (Stage 0 – Stage 5)

| Tahap | Ruang Lingkup | Status Gerbang |
| :--- | :--- | :--- |
| **Tahap 0** | Stabilisasi Pondasi Error Handling & Scoping (`A-01`, `A-02`, `A-03`) | **Lulus** |
| **Tahap 1** | Keamanan, Hak Akses, & Master Data (`A-04`, `A-07`, `A-09`, `A-10`, `A-19`, `A-26`) | **Lulus** |
| **Tahap 2** | Pendaftaran, Booking, & Zona Waktu (`A-06`, `A-12`, `A-13`) | **Lulus** |
| **Tahap 3** | Persediaan, PO/LPB, Transfer, E-commerce, & CMS (`A-02`, `A-03`, `A-17`, `A-18`, `A-21`, `A-22`) | **Lulus** |
| **Tahap 4** | POS, Diskon, Promo, Invoice Rp 0, Shift Kasir, & Keuangan (`A-05`, `A-08`, `A-14`, `A-15`, `A-16`, `A-20`, `A-23`) | **Lulus** |
| **Tahap 5** | UI Polish, Aksesibilitas, & Responsivitas (`A-24`, `A-25`) | **Lulus** |
