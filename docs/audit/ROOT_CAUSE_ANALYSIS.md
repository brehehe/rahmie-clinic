# Root Cause Analysis — Revisi & Validasi Aplikasi Klinik (A-01 s/d A-26)

Dokumen ini merangkum analisis akar masalah (*root cause analysis*), modul terdampak, dependensi antarmodul, serta solusi teknis untuk seluruh **26 temuan (`A-01` sampai `A-26`)** berdasarkan `docs/revisions/Dokumen_Resmi_Revisi_Validasi_Aplikasi_Klinik.md`.

---

## Ringkasan Dependensi Antarmodul

1. **Pondasi Error Handling & Scoping (`A-01`, `A-02`, `A-03`)** menjadi prasyarat seluruh modul transaksional:
   - Jika `A-01` belum diperbaiki, setiap error server `500`/`422` pada modul mana pun berisiko dianggap sukses oleh UI.
   - Jika `A-02` dan `A-03` belum diperbaiki, stok tidak bisa masuk dari pembelian (`PO -> LPB -> Stok`), sehingga alokasi e-commerce, mutasi gudang (`A-17`), dan POS/resep gagal verifikasi stok.
2. **Keamanan & Master Data (`A-09`, `A-04`, `A-07`, `A-10`, `A-26`)** menopang validitas registrasi, tindakan, dan HR.
3. **Alur Klinis, POS, & Keuangan (`A-05`, `A-06`, `A-08`, `A-12`–`A-16`, `A-20`–`A-23`)** bergantung pada konsistensi zona waktu WIB (`Asia/Jakarta`), penomoran dokumen setelah validasi, dan sinkronisasi agregasi dashboard vs ledger keuangan.

---

## Analisis Per Temuan (`A-01` s/d `A-26`)

### A-01 — Error server ditampilkan sebagai "berhasil disimpan" (Kritis)
- **Akar Masalah:** Callback `onSuccess` di form Inertia (`SupplierCreate`, `PurchaseCreate`, dll.) memicu toast sukses tanpa memeriksa apakah komponen Inertia yang dirender adalah `'Error'`. Selain itu `http.onResponse` di `resources/js/app.tsx` belum menormalisasi header `x-inertia` secara case-insensitive dan belum memiliki guard terpusat untuk status HTTP `>= 400`.
- **File Terdampak:** `resources/js/app.tsx`, `resources/js/pages/Error.tsx`.
- **Solusi:** Menambahkan guard global pada `router.on('start')` / `http.onResponse` di `resources/js/app.tsx` (termasuk cek `page.component === 'Error'` di `visit.onSuccess`) dan memperbarui `resources/js/pages/Error.tsx` dengan pesan error berbahasa Indonesia serta tombol navigasi aman. Validasi backend `422` juga ditambahkan pada endpoint yang sebelumnya memicu `500` akibat constraint DB.

### A-02 — Alur pembelian -> penerimaan barang (PO -> LPB -> stok) terputus (Kritis)
- **Akar Masalah:** Query daftar gudang dan daftar dokumen di `src/actions/inventory.rs` menggunakan pola SQL `{scoped_warehouses}::uuid[]` yang gagal mengembalikan daftar gudang aktif (`warehouses = []`), serta saat `create_purchase_order_full` dengan `submit_order = true` membuat LPB (`goods_receipts`), item dari `purchase_order_items` belum disalin ke `goods_receipt_items`.
- **File Terdampak:** `src/actions/inventory.rs`.
- **Solusi:** Mengganti filter array UUID dengan `({scope_all} OR ... IN ({...filter_warehouses}))` di seluruh query inventory, serta memastikan `create_purchase_order_full` menyalin `purchase_order_items` ke `goods_receipt_items` saat PO langsung disubmit menjadi pesanan.

### A-03 — Daftar dokumen kosong padahal datanya ada (Tinggi)
- **Akar Masalah:** Penyebab yang sama dengan `A-02`: klausa scoping gudang `{scoped_warehouses}::uuid[]` pada `src/actions/inventory.rs` dan `src/actions/ecommerce.rs` menyebabkan query daftar (PO, Stok Gudang, Stok Opname, Penjualan Langsung, Mutasi, Alokasi E-commerce) mengembalikan hasil kosong.
- **File Terdampak:** `src/actions/inventory.rs`, `src/actions/ecommerce.rs`.
- **Solusi:** Menyeragamkan filter gudang menggunakan `({scope_all} OR column IN ({...filter_warehouses}))` di seluruh fungsi daftar inventory dan e-commerce.

### A-04 — Data pasien hampir tanpa validasi (Tinggi)
- **Akar Masalah:** `create_patient` di `src/actions/patients.rs` dan form `resources/js/pages/patients/Index.tsx` tidak memvalidasi panjang/keunikan NIK 16 digit, format nomor telepon, format email, rentang tanggal lahir (`1900-01-01..=today`), jenis kelamin yang diizinkan, serta diam-diam mengubah posisi anggota tidak dikenal menjadi `'umum'`.
- **File Terdampak:** `src/actions/patients.rs`, `src/http/handlers/patients.rs`, `resources/js/pages/patients/Index.tsx`.
- **Solusi:** Menambahkan validasi ketat pada `create_patient`: nama minimal 3 karakter, NIK wajib 16 digit & unik per `company_id`, telepon 6–20 karakter (8–15 digit), email valid, tanggal lahir `1900-01-01` s/d hari ini (WIB), alamat minimal 5 karakter, gender valid (`Laki-laki`/`Perempuan`), dan `normalize_member_position` menolak nilai tidak dikenal dengan `422`.
- **Catatan Keputusan Bisnis:** Kebijakan apakah NIK wajib untuk seluruh pasien (termasuk anak/bayi) atau opsional tetap dicatat untuk konfirmasi pemilik proses (saat ini diwajibkan sesuai permintaan validasi peserta terakhir).

### A-05 — Diskon & invoice Rp 0 bermasalah (Tinggi)
- **Akar Masalah:**
  1. `create_promotion_item` di `src/actions/marketing.rs` tidak menolak persentase diskon `> 100%` atau `<= 0`, maupun target duplikat.
  2. `process_invoice_payment_with_deposit_qty` di `src/actions/pharmacy_pos.rs` menolak `amount <= 0` dan `outstanding <= 0`, sehingga invoice berdiskon 100% (`grand_total == 0`) tidak dapat dilunasi dari status `issued` ke `paid`.
- **File Terdampak:** `src/actions/marketing.rs`, `src/actions/pharmacy_pos.rs`.
- **Solusi:** Memvalidasi diskon promo `0 < percent <= 100` dan mencegah target duplikat di `marketing.rs`; mengizinkan pelunasan `amount == 0` di `pharmacy_pos.rs` khusus apabila `grand_total == 0` dan `outstanding == 0`, sambil tetap menolak `amount <= 0` bila `outstanding > 0`.

### A-06 — Zona waktu booking / jadwal selisih 7 jam (Tinggi)
- **Akar Masalah:** Input dan tampilan waktu di `resources/js/pages/registrations/Bookings.tsx` memakai waktu lokal/UTC browser tanpa konversi eksplisit ke WIB (`Asia/Jakarta`, UTC+7).
- **File Terdampak:** `resources/js/pages/registrations/Bookings.tsx`, `src/support/business_date.rs`.
- **Solusi:** Menambahkan helper `nowWibInput()` dan `formatBookingWib()` berbasis `Asia/Jakarta` di `Bookings.tsx` dan menyelaraskan `clinic_date_now()` di backend.

### A-07 — Harga produk, supplier, & master tindakan tanpa batas wajar (Tinggi)
- **Akar Masalah:** `create_inventory_product`, `update_product_prices_only`, `create_inventory_supplier` (`src/actions/inventory.rs`), dan `create_master_treatment` (`src/actions/treatments.rs`) mengizinkan harga jual `<= 0`, harga beli/stok minimum/TOP `< 0`, atau durasi tindakan `< 5` menit.
- **File Terdampak:** `src/actions/inventory.rs`, `src/actions/treatments.rs`.
- **Solusi:** Menolak harga jual `<= 0`, harga beli `< 0`, `min_stock < 0`, `payment_terms_days < 0`, dan `duration_minutes < 5` dengan HTTP `422` beserta pesan Bahasa Indonesia.

### A-08 — Tutup shift kasir menerima selisih tanpa alasan (Tinggi)
- **Akar Masalah:** `close_cashier_session` di `src/actions/pos.rs` mengizinkan penutupan shift meskipun `actual_cash != expected_cash` tanpa mengisi `variance_reason`.
- **File Terdampak:** `src/actions/pos.rs`.
- **Solusi:** Mewajibkan `variance_reason` (tidak kosong) ketika terdapat selisih kas antara `actual_cash` dan `expected_cash`.

### A-09 — Akses menu & antrean klinis untuk Super Admin (`Gate::before`) (Tinggi)
- **Akar Masalah:** Role `super_admin` sebelumnya tidak memperoleh seluruh permission secara otomatis (`Gate::before`), sehingga menu `/clinical/queue` tidak tampil dan akses endpoint klinis mengembalikan `403`.
- **File Terdampak:** `src/actions/rbac.rs`, `tests/security_authorization.rs`.
- **Solusi:** Menambahkan `is_super_admin` (`Gate::before`) pada `user_has_permission` dan `user_permissions` di `src/actions/rbac.rs` agar akun dengan role `super_admin` memiliki seluruh permission menu dan endpoint di dalam perusahaan/cabangnya, sambil tetap menjaga isolasi cabang (`require_branch_access`) dan pembatasan `403` untuk role non-`super_admin`.

### A-10 — Kode duplikat (Supplier, Produk, Tindakan, Karyawan, Cabang) tidak ditolak 422 (Sedang)
- **Akar Masalah:** Beberapa handler/action langsung melakukan `INSERT` ke database tanpa pre-check keunikan kode/SKU, sehingga duplikasi memicu error `500` PostgreSQL `unique_violation`.
- **File Terdampak:** `src/actions/inventory.rs`, `src/actions/treatments.rs`, `src/actions/hr.rs`.
- **Solusi:** Menambahkan pengecekan duplikat case-insensitive sebelum insert untuk `supplier.code`, `product.sku`, `treatment.code`, `employee.employee_code` (+ `username`/`email` akun), dan `branch.code` agar mengembalikan `422` dengan pesan Bahasa Indonesia yang jelas.

### A-11 — Validasi referensi/field opsional yang belum konsisten pada beberapa form (Sedang)
- **Akar Masalah:** Ketidakkonsistenan validasi antara input opsional di UI dan backend (terutama saat string kosong dikirim alih-alih `null`, serta feedback error inline).
- **File Terdampak:** Handler & halaman form terkait (`patients`, `inventory`, `registrations`).
- **Solusi:** Normalisasi `trim()` dan konversi string kosong ke `None` sebelum validasi format, serta menampilkan pesan error dari server pada form.

### A-12 — Pendaftaran kunjungan ganda di hari yang sama & validasi tujuan (Sedang)
- **Akar Masalah:** `src/http/handlers/registrations.rs::store` tidak menolak kunjungan aktif ganda untuk pasien yang sama pada hari yang sama, dan menerima nilai `purpose`/`source` tidak standar.
- **File Terdampak:** `src/http/handlers/registrations.rs`.
- **Solusi:** Memvalidasi `purpose`/`source`, mewajibkan `new_patient_name` untuk pasien baru, dan menolak pendaftaran ganda aktif pada tanggal bisnis yang sama (`422`), dengan tetap mencatat opsi kebijakan kunjungan ulang di hari yang sama pada daftar keputusan bisnis.

### A-13 — Booking masa lalu & jadwal dokter bentrok (Sedang)
- **Akar Masalah:** `create_booking_appointment` (`src/actions/registrations.rs`) tidak memeriksa apakah `scheduled_at` berada di masa lalu atau bentrok dengan jadwal dokter, dan `create_doctor_schedule` (`src/actions/hr.rs`) belum memvalidasi format `HH:MM`, `end > start`, serta overlap jadwal.
- **File Terdampak:** `src/actions/registrations.rs`, `src/actions/hr.rs`.
- **Solusi:** Menambahkan validasi waktu masa lalu, cek bentrok slot dokter pada booking, serta validasi jam `HH:MM`, `end_time > start_time`, dan deteksi overlap jadwal dokter.

### A-14 — Data pelanggan non-pasien di POS Apotek tidak tampil (Sedang)
- **Akar Masalah:** Query antrean/struk kasir di `src/actions/pos.rs` hanya mengambil nama/telepon dari tabel `patients`, sehingga pesanan `pharmacy_orders` tanpa `patient_id` menampilkan nama kosong.
- **File Terdampak:** `src/actions/pos.rs`.
- **Solusi:** Menggunakan fallback `COALESCE` ke `pharmacy_orders.customer_name` dan `customer_phone` saat `patient_id` bernilai `NULL`.

### A-15 — Nomor urut dokumen terbuang saat validasi gagal (Sedang)
- **Akar Masalah:** Pada `create_patient` (`src/actions/patients.rs`), `next_document_number` sebelumnya dipanggil sebelum validasi input selesai, sehingga kegagalan validasi `422` menghabiskan nomor urut pasien.
- **File Terdampak:** `src/actions/patients.rs` (dan dicatat untuk kebijakan gapless invoice pada modul lain).
- **Solusi:** Memindahkan pemanggilan `next_document_number` ke setelah seluruh validasi lolos. Kebijakan apakah nomor invoice yang dibatalkan (`void`) memerlukan gapless numbering dicatat pada keputusan bisnis terbuka.

### A-16 — Ketidakkonsistenan angka Dashboard vs Keuangan & tanggal masa depan (Sedang)
- **Akar Masalah:**
  1. Query `total_expenses` di `src/actions/dashboard.rs` menghitung seluruh pengeluaran dengan `status <> 'rejected'` (termasuk `pending`), sedangkan `list_expenses_data` di `src/actions/finance.rs` hanya menjumlahkan pengeluaran berstatus `'approved'`.
  2. `parse_civil_date` di `src/actions/finance.rs` diam-diam fallback ke tanggal default dan tidak menolak tanggal masa depan pada pencatatan pemasukan/pengeluaran.
- **File Terdampak:** `src/actions/dashboard.rs`, `src/actions/finance.rs`.
- **Solusi:** Mengubah filter pengeluaran dashboard menjadi `AND status = 'approved'`, serta mengganti `parse_civil_date` dengan `parse_strict_transaction_date` yang menolak format tidak valid, tahun `< 2000`, atau tanggal `> clinic_date_now()` (`422`).

### A-17 — Alokasi e-commerce & mutasi stok melebihi stok tersedia (Sedang)
- **Akar Masalah:** `upsert_online_allocation` (`src/actions/ecommerce.rs`) dan `create_stock_transfer` (`src/actions/inventory.rs`) belum memverifikasi apakah jumlah yang dialokasikan/dimutasi melebihi `available_qty` (`qty_on_hand - qty_reserved`).
- **File Terdampak:** `src/actions/ecommerce.rs`, `src/actions/inventory.rs`.
- **Solusi:** Menambahkan pengecekan saldo tersedia pada kedua fungsi dan mengembalikan `422` apabila permintaan melebihi stok tersedia.

### A-18 — URL gambar CMS tidak tervalidasi & slug duplikat (Sedang)
- **Akar Masalah:** `create_cms_content` di `src/actions/ecommerce.rs` menerima sembarang string `image_url` dan tidak mengecek keunikan `slug`.
- **File Terdampak:** `src/actions/ecommerce.rs`.
- **Solusi:** Memvalidasi `image_url` harus diawali `https://`, `http://`, atau `/`, dan menolak `slug` duplikat dengan `422`.

### A-19 — Harga jual di bawah harga beli / margin negatif tidak terkendali (Sedang)
- **Akar Masalah:** Form dan backend update harga produk (`src/actions/inventory.rs`) belum memblokir harga jual `<= 0` atau harga beli `< 0`.
- **File Terdampak:** `src/actions/inventory.rs`.
- **Solusi:** Menolak harga tidak valid (`sell_price <= 0`, `purchase_price < 0`) dengan `422` pada pembuatan dan pembaruan harga produk.

### A-20 — Tanggal berakhir promo sebelum tanggal mulai (Sedang)
- **Akar Masalah:** `create_promotion_event` dan `update_promotion_event` (`src/actions/marketing.rs`) tidak memvalidasi `end_at >= start_at`.
- **File Terdampak:** `src/actions/marketing.rs`.
- **Solusi:** Menolak `end_at < start_at` dengan HTTP `422`.

### A-21 — Diskon PO > 100% di form Pembelian (Rendah)
- **Akar Masalah:** `PurchaseCreate.tsx` tidak memeriksa batas diskon item `0–100%` sebelum mengirim request.
- **File Terdampak:** `resources/js/pages/inventory/PurchaseCreate.tsx`.
- **Solusi:** Menambahkan validasi rentang diskon pada submit form PO.

### A-22 — Harga satuan bisa diubah bebas saat pilih produk master di Penjualan Langsung (Rendah)
- **Akar Masalah:** Input `unit_price` di `DirectSales.tsx` tetap aktif meski kasir memilih produk dari katalog master.
- **File Terdampak:** `resources/js/pages/inventory/DirectSales.tsx`.
- **Solusi:** Menonaktifkan edit bebas `unit_price` ketika item berasal dari produk master.

### A-23 — Nomor referensi wajib untuk QRIS / Transfer / EDC (Rendah)
- **Akar Masalah:** Pembayaran non-tunai (`qris`, `transfer`, `card`) sebelumnya mengizinkan `reference_no: None` dan tidak mengecek duplikasi referensi.
- **File Terdampak:** `src/actions/pharmacy_pos.rs`, `resources/js/pages/pos/components/CashierTerminalPanel.tsx`, `tests/transaction_integrity.rs`.
- **Solusi:** Mewajibkan `reference_no` (4–64 karakter) dan mencegah duplikasi per cabang + kanal pembayaran non-tunai (`qris`, `transfer`, `card`) setelah pemeriksaan idempotensi (`replay_payment`), sementara `cash` tetap tanpa referensi.

### A-24 — Aksesibilitas label (`htmlFor`/`id`) & konsistensi Bahasa Indonesia (Rendah)
- **Akar Masalah:** Elemen `<label>` pada `SupplierCreate.tsx` dan `ProductCreate.tsx` tidak memiliki atribut `htmlFor` yang terhubung ke `id` `<Input>`, serta label `"Open Cashier (Shift)"` di komponen POS masih berbahasa Inggris.
- **File Terdampak:** `resources/js/pages/inventory/SupplierCreate.tsx`, `resources/js/pages/inventory/ProductCreate.tsx`, `resources/js/pages/pos/components/StartMenu.tsx`, `resources/js/pages/pos/components/PosSessionModals.tsx`, `resources/js/pages/pos/components/PosDesktopPanels.tsx`.
- **Solusi:** Menambahkan pasangan `htmlFor` dan `id` pada seluruh field form terkait serta menerjemahkan `"Open Cashier (Shift)"` menjadi `"Buka Kasir (Shift)"`.

### A-25 — Layout responsif ~800px di PO & POS terhimpit (Rendah)
- **Akar Masalah:** `PurchaseCreate.tsx` menggunakan `sm:grid-cols-12` (aktif sejak `640px`) dengan `sm:col-span-1` untuk Qty, sedangkan `CashierTerminalPanel.tsx` menggunakan `sm:grid-cols-5` untuk 5 tombol metode bayar sehingga sempit di layar ~800px.
- **File Terdampak:** `resources/js/pages/inventory/PurchaseCreate.tsx`, `resources/js/pages/pos/components/CashierTerminalPanel.tsx`.
- **Solusi:** Menyesuaikan breakpoint grid menjadi `md:grid-cols-6 lg:grid-cols-12` di `PurchaseCreate.tsx` dan `sm:grid-cols-3 md:grid-cols-5` di `CashierTerminalPanel.tsx`.

### A-26 — Akun Super Admin muncul di dropdown Dokter & format nomor panjang (Rendah)
- **Akar Masalah:** Query `fetch_all_clinic_doctors` di `src/actions/registrations.rs` menyertakan `'super_admin'` (`r.code IN ('dokter', 'doctor', 'super_admin')`), sehingga akun admin klinik tampil di pilihan dokter. Selain itu, nomor kunjungan (`VST-...`), pembayaran (`PAY-...`), dan tindakan (`TRT-...`) sebelumnya memakai UUID 32 karakter (`.simple()`).
- **File Terdampak:** `src/actions/registrations.rs`, `src/support/document_number.rs`, `src/actions/clinical.rs`, `src/actions/pharmacy_pos.rs`, `src/actions/finance.rs`.
- **Solusi:** Menghapus `'super_admin'` dari `fetch_all_clinic_doctors` sehingga hanya `dokter`/`doctor` yang tampil, membatasi query awal pasien di `/registrations` (`LIMIT 100`), serta mengganti generator nomor `Visit`, `Payment`, dan `TreatmentOrder` dengan `next_document_number` berformat ringkas tanpa garis miring (`VST-01-00001`, `PAY-01-00001`, `TRT-01-00001`).
