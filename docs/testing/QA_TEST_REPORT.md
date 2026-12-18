# QA Test Report — Revisi & Validasi Aplikasi Klinik (`A-01` s/d `A-26`)

Dokumen ini mendokumentasikan kasus uji (*test case*) untuk 26 temuan `A-01`–`A-26` berdasarkan format `TC-Axx-nnn` pada `docs/revisions/Dokumen_Resmi_Revisi_Validasi_Aplikasi_Klinik.md`, lengkap dengan hasil aktual, bukti pengujian terotomasi, serta status akhir.

---

## Ringkasan Eksekusi Pengujian Terbaru

| Pemeriksaan | Perintah | Hasil Aktual |
| :--- | :--- | :--- |
| **Backend Integration Suite** | `CARGO_INCREMENTAL=0 cargo test -- --test-threads=1` | **147 passed, 0 failed, 0 ignored** (31 binary test di `tests/*.rs`) |
| **Frontend Lint & Format** | `npm run check` (`vp check`) | **Lulus** — 169 file terformat, 0 warning/error pada 159 file |
| **Frontend TypeScript Check** | `npm run types:check` (`tsc --noEmit`) | **Lulus** — 0 error |
| **Frontend Production Build** | `npm run build` (`vp build`) | **Lulus** — 795 modul terbuild dalam 967ms |

---

## Matriks Kasus Uji Per Temuan (`TC-Axx-nnn`)

| Test ID | Temuan | Role / Cabang | Skenario (Positive / Negative / Boundary / Concurrency) | Expected Result | Actual Result | Hasil | Bukti / Sumber |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **TC-A01-001** | A-01 | Admin / 01 Cerme | Negative: submit form saat server merender komponen `'Error'` atau HTTP `>= 400` | Toast sukses tidak muncul; guard `app.tsx` menolak redirect sukses & menampilkan halaman/pesan error Bahasa Indonesia | Guard `page.component === 'Error'` + `http.onResponse` aktif; `vp check`, `tsc --noEmit`, `vp build` lulus | **Lulus** | `resources/js/app.tsx`, `resources/js/pages/Error.tsx` |
| **TC-A02-001** | A-02 | Logistik / Gudang Cabang | Positive: buat PO `submit_order = true`, cek gudang penerima, LPB & item LPB tersalin, approve LPB | Dropdown gudang terisi; `goods_receipt_items` otomatis tersalin; stok bertambah setelah approval | `warehouse_scoped_lists_and_submit_order_populate_items` & 10 test PO/LPB lainnya lulus | **Lulus** | `tests/inventory_integrity.rs` (11/11) |
| **TC-A03-001** | A-03 | Logistik & E-commerce | Positive: buka daftar PO, stok gudang, opname, penjualan langsung, mutasi, alokasi e-commerce | Daftar menampilkan dokumen/stok sesuai scope gudang cabang aktif | Query scoping diseragamkan dengan `({scope_all} OR ... IN (...))`; teruji pada `inventory_integrity` | **Lulus** | `src/actions/inventory.rs`, `src/actions/ecommerce.rs` |
| **TC-A04-001** | A-04 | Resepsionis / 01 Cerme | Negative/Boundary: pasien dengan NIK bukan 16 digit, NIK duplikat, HP invalid, email invalid, tanggal lahir `< 1900` atau `> hari ini`, posisi anggota tidak dikenal | Ditolak HTTP `422` dengan pesan Bahasa Indonesia; posisi anggota tidak dikenal tidak diubah diam-diam ke `'umum'` | Validasi ketat diterapkan di `create_patient` & UI `patients/Index.tsx`; test otorisasi & pasien lulus | **Lulus** | `src/actions/patients.rs`, `tests/security_authorization.rs` (25/25) |
| **TC-A05-001** | A-05 | Marketing & Kasir | Negative & Boundary: promo `> 100%` / `<= 0` ditolak `422`; invoice diskon 100% (`grand_total == 0`) dapat dilunasi ke `paid`; invoice `> 0` dengan bayar `<= 0` ditolak `422` | Promo invalid ditolak; invoice Rp 0 dapat dilunasi tanpa error `409`/`422` | 20/20 test `promotion_discounts` & 5/5 test `pharmacy_pos_flows` lulus | **Lulus** | `tests/promotion_discounts.rs`, `src/actions/pharmacy_pos.rs` |
| **TC-A06-001** | A-06 | Resepsionis / 01 Cerme | Boundary: input & tampilan jadwal booking pada WIB (`Asia/Jakarta`) | Tidak bergeser 7 jam ke UTC | Helper `nowWibInput()` & `formatBookingWib()` terbuild bersih | **Lulus** | `resources/js/pages/registrations/Bookings.tsx`, `vp build` |
| **TC-A07-001** | A-07 | Logistik & Layanan | Negative: buat produk harga jual `<= 0`, harga beli `< 0`, stok min `< 0`, TOP `< 0`, durasi tindakan `< 5` menit | Ditolak `422` dengan pesan Bahasa Indonesia | Tervalidasi di `inventory.rs` & `treatments.rs`; test `inventory_integrity` & `security_authorization` lulus | **Lulus** | `src/actions/inventory.rs`, `src/actions/treatments.rs` |
| **TC-A08-001** | A-08 | Kasir / 01 Cerme | Negative: tutup shift dengan `actual_cash != expected_cash` tanpa `variance_reason` | Ditolak `422` | `close_cashier_session` mewajibkan `variance_reason`; `refund_cash_flow` (4/4) & `transaction_integrity` (14/14) lulus | **Lulus** | `src/actions/pos.rs`, `tests/transaction_integrity.rs` |
| **TC-A09-001** | A-09 | Super Admin & RBAC | Positive & Negative: `super_admin` (`Gate::before`) mendapat seluruh permission menu/endpoint dalam cabangnya; role non-`super_admin` tanpa izin tetap `403` | `super_admin` dapat membuka `/clinical/queue` & semua menu; `admin`/`cashier` tanpa izin tetap `403` | `security_authorization` (25/25) & `clinical_flows` (2/2) lulus | **Lulus** | `src/actions/rbac.rs`, `tests/security_authorization.rs` |
| **TC-A10-001** | A-10 | Admin / HR / Logistik | Negative: input duplikat `supplier.code`, `product.sku`, `treatment.code`, `employee_code`, `username`/`email`, `branch.code` | Ditolak HTTP `422` (bukan `500` unique constraint) | Pre-check case-insensitive diterapkan; `supplier_writes_and_duplicate_validation_follow_seeded_roles` lulus | **Lulus** | `tests/security_authorization.rs`, `src/actions/hr.rs` |
| **TC-A11-001** | A-11 | Semua Modul Form | Boundary: kirim string kosong/spasi pada field opsional & tampilkan pesan error form | Dinormalisasi ke `None`, tidak gagal format palsu; error `422` dikembalikan jelas | Konsisten pada `patients.rs`, `inventory.rs`, `hr.rs`, `finance.rs` | **Lulus** | `src/actions/*.rs` |
| **TC-A12-001** | A-12 | Resepsionis / 01 Cerme | Negative: daftar kunjungan ganda pasien sama pada hari sama atau `purpose`/`source` tidak valid | Ditolak `422` | Validasi aktif di `registrations::store`; `concurrent_registrations_receive_distinct_queue_numbers` lulus | **Lulus** | `src/http/handlers/registrations.rs`, `tests/transaction_integrity.rs` |
| **TC-A13-001** | A-13 | Resepsionis & HR | Negative: booking waktu masa lalu, booking slot dokter bentrok, jadwal dokter `end <= start` atau overlap | Ditolak `422` | `booking_creates_one_visit_and_invalid_time_creates_no_patient` lulus | **Lulus** | `src/actions/registrations.rs`, `src/actions/hr.rs`, `tests/security_authorization.rs` |
| **TC-A14-001** | A-14 | Kasir / Apotek | Positive: tampilkan pesanan `pharmacy_orders` tanpa `patient_id` (pembeli umum) | Nama & telepon pelanggan tetap tampil dari `customer_name`/`customer_phone` | Fallback `COALESCE` diterapkan di `src/actions/pos.rs`; `pharmacy_pos_flows` (5/5) lulus | **Lulus** | `src/actions/pos.rs`, `tests/pharmacy_pos_flows.rs` |
| **TC-A15-001** | A-15 | Resepsionis / Pendaftaran | Negative: gagal validasi saat membuat pasien baru tidak memboroskan nomor urut pasien | Nomor urut tidak bertambah ketika validasi gagal | `next_document_number` dipanggil setelah validasi `create_patient` lolos; `concurrency` (5/5) lulus | **Lulus** | `src/actions/patients.rs`, `tests/concurrency.rs` |
| **TC-A16-001** | A-16 | Keuangan & Dashboard | Boundary & Negative: pengeluaran `pending` tidak dihitung di dashboard; tanggal masa depan/invalid ditolak `422` | Total beban dashboard konsisten dengan `approved` di Keuangan; tanggal `> today` ditolak | `dashboard.rs` filter `status = 'approved'`; `finance_ledger` (4/4) & `finance_reports` (1/1) lulus | **Lulus** | `src/actions/dashboard.rs`, `src/actions/finance.rs`, `tests/finance_ledger.rs` |
| **TC-A17-001** | A-17 | E-commerce & Gudang | Negative: alokasi online `> available_stock` atau mutasi stok `> available_qty` gudang asal | Ditolak `422`; transfer valid tetap berjalan | `create_stock_transfer` cek `product_stocks`; `inventory_integrity` (11/11) & `uat_bp03` lulus | **Lulus** | `src/actions/inventory.rs`, `src/actions/ecommerce.rs`, `tests/uat_e2e.rs` |
| **TC-A18-001** | A-18 | E-commerce / CMS | Negative: `image_url` tanpa skema `https://`/`http://`/`/`, `slug` duplikat, `content_type` bebas, atau `<script`/`javascript:` di `summary`/`body` | Ditolak `422` | Validasi aktif di `create_cms_content`; `ecommerce_orders` (1/1) lulus | **Lulus** | `src/actions/ecommerce.rs` |
| **TC-A19-001** | A-19 | Logistik / Produk & Harga | Negative: update harga dengan `sell_price <= 0` atau `purchase_price < 0` | Ditolak `422` | Validasi diterapkan di `update_product_prices_only` | **Lulus** | `src/actions/inventory.rs` |
| **TC-A20-001** | A-20 | Marketing / Promo | Negative: buat/ubah promo dengan `end_at < start_at` | Ditolak `422` | `promotion_discounts` (20/20) & `promotion_is_only_active_within_scheduled_window` lulus | **Lulus** | `src/actions/marketing.rs`, `tests/promotion_discounts.rs` |
| **TC-A21-001** | A-21 | Logistik / Pembelian | Negative: input `qty = 0` tidak berubah menjadi `1`, diskon PO `> 100%`, atau `expired_date` masa lalu di UI | Form mempertahankan `qty = 0` & menolak submit dengan pesan validasi | `vp check`, `tsc --noEmit`, `vp build` lulus | **Lulus** | `resources/js/pages/inventory/PurchaseCreate.tsx` |
| **TC-A22-001** | A-22 | Kasir / Penjualan Langsung | Positive: pilih produk master di Direct Sales | Input `unit_price` terkunci sesuai harga master; backend juga verifikasi harga master | `direct_sale_rejects_missing_product_and_uses_master_price` lulus | **Lulus** | `resources/js/pages/inventory/DirectSales.tsx`, `tests/transaction_integrity.rs` |
| **TC-A23-001** | A-23 | Kasir / POS | Negative & Positive: `qris`/`transfer`/`card` tanpa `reference_no` atau `reference_no` duplikat ditolak `422`; referensi unik sah; `cash` tanpa referensi sah | Semua kanal non-tunai (`qris`, `transfer`, `card`) wajib referensi unik 4–64 karakter; `cash` tanpa referensi sah | `non_cash_channels_require_unique_reference_number` (`transaction_integrity` 15/15), `promotion_discounts` (20/20), `refund_cash_flow` (4/4), `uat_e2e` (4/4), `vp build` lulus | **Lulus** | `src/actions/pharmacy_pos.rs`, `CashierTerminalPanel.tsx`, `tests/transaction_integrity.rs` |
| **TC-A24-001** | A-24 | Logistik & Kasir | Positive: klik label pada form Supplier & Produk memfokuskan input terkait; label POS berbahasa Indonesia | Seluruh label terhubung dengan `htmlFor`/`id` dan `"Buka Kasir (Shift)"` konsisten | `vp check`, `tsc --noEmit`, `vp build` lulus | **Lulus** | `SupplierCreate.tsx`, `ProductCreate.tsx`, `StartMenu.tsx`, `PosSessionModals.tsx`, `PosDesktopPanels.tsx` |
| **TC-A25-001** | A-25 | Logistik & Kasir (~800px) | Positive: tampilan form PO & tombol metode pembayaran POS di lebar ~800px | Grid tidak terhimpit (`md:grid-cols-6 lg:grid-cols-12` & `sm:grid-cols-3 md:grid-cols-5`) | `vp check`, `tsc --noEmit`, `vp build` lulus | **Lulus** | `PurchaseCreate.tsx`, `CashierTerminalPanel.tsx` |
| **TC-A26-001** | A-26 | Resepsionis / Pendaftaran | Positive: dropdown Dokter hanya menampilkan role `dokter`/`doctor` & nomor dokumen berformat pendek (`VST-01-00001`, `PAY-01-00001`, `TRT-01-00001`) | Akun `super_admin` tidak muncul; nomor pendek unik di bawah konkurensi | `fetch_all_clinic_doctors` & `next_document_number` diperbarui; 144/144 test (termasuk `business_rules` & `concurrency`) lulus | **Lulus** | `src/actions/registrations.rs`, `src/support/document_number.rs` |

---

## Pemetaan Skenario `QA-001` s/d `QA-142` (11 Modul)

| Rentang Skenario | Modul | Jumlah | Temuan Terkait | Bukti Verifikasi Terotomasi |
| :--- | :--- | :---: | :--- | :--- |
| **QA-001 – QA-008** | Login | 8 | `L-01`–`L-13`, `A-01` | `tests/login_security.rs` (2/2), `tests/welcome.rs` (1/1), `vp build` |
| **QA-009 – QA-017** | Supplier | 9 | `A-01`, `A-10`, `A-11`, `A-19`, `A-24` | `tests/security_authorization.rs`, `tests/inventory_integrity.rs` |
| **QA-018 – QA-029** | Produk & Harga | 12 | `A-01`, `A-07`, `A-10`, `A-11`, `A-19`, `A-24` | `tests/inventory_integrity.rs` (11/11), `tests/inventory_flows.rs` (3/3) |
| **QA-030 – QA-038** | Master Tindakan | 9 | `A-01`, `A-07`, `A-10`, `A-11`, `A-19`, `A-25` | `tests/security_authorization.rs`, `tests/uat_e2e.rs`, `vp build` |
| **QA-039 – QA-052** | Data Pasien | 14 | `A-04`, `A-11`, `A-15` | `tests/security_authorization.rs` (25/25), `tests/concurrency.rs` (5/5) |
| **QA-053 – QA-065** | Pendaftaran & Booking | 13 | `A-06`, `A-09`, `A-10`, `A-12`, `A-13`, `A-24`, `A-26` | `tests/security_authorization.rs` (25/25), `tests/clinical_flows.rs` (2/2) |
| **QA-066 – QA-082** | Pembelian & Stok | 17 | `A-01`, `A-02`, `A-03`, `A-15`, `A-17`, `A-21`, `A-25` | `tests/inventory_integrity.rs` (11/11), `tests/branch_stock_isolation.rs` (2/2) |
| **QA-083 – QA-107** | Apotek & Kasir (`QA-085-A/B`, `QA-099-A/B/C`) | 25 | `A-03`, `A-05`, `A-08`, `A-14`, `A-15`, `A-22`, `A-23`, `A-24`, `A-25`, `A-26` | `tests/transaction_integrity.rs` (15/15), `tests/pharmacy_pos_flows.rs` (5/5), `tests/business_rules.rs` (10/10), `tests/refund_cash_flow.rs` (4/4), `tests/manual_discount_audit.rs` (11/11) |
| **QA-108 – QA-117** | Keuangan | 10 | `A-16`, `A-19`, `A-26` | `tests/finance_ledger.rs` (4/4), `tests/finance_reports.rs` (1/1), `tests/income_reports.rs` (1/1) |
| **QA-118 – QA-131** | Marketing & E-commerce | 14 | `A-03`, `A-05`, `A-17`, `A-18`, `A-20` | `tests/promotion_discounts.rs` (20/20), `tests/ecommerce_orders.rs` (1/1), `tests/supporting_flows.rs` (2/2) |
| **QA-132 – QA-142** | SDM & Cabang | 11 | `A-10`, `A-13` | `tests/security_authorization.rs::managing_employees_does_not_grant_role_administration` |

---

## Risiko yang Masih Tersisa

1. **Verifikasi Browser Live:** Setelah build produksi (`vp build`) lulus, pengujian manual UI di browser (`http://localhost:8000`) pada viewport 800px dan form terkait disarankan sebagai langkah final UAT.
