# Daftar Bug Aplikasi & Temuan Login (UAT Chapter 1)

## A. Bug Aplikasi (`A-01` – `A-26`)

| ID | Tingkat | Modul | Ringkasan Temuan | Akar Masalah di Kode |
|---|---|---|---|---|
| **A-01** | Kritis | Semua form | Error server (500) tampil sebagai toast sukses | Handler error / `onSuccess` form Inertia tidak membedakan halaman `Error` dan `unique`/FK violation melempar 500 |
| **A-02** | Kritis | Pembelian & Stok | Dropdown gudang PO kosong; PO → LPB → stok terputus | Query `{scoped_warehouses}::uuid[]` gagal di `sqlx::Any` dan ditelan `.unwrap_or_default()`; `create_purchase_order_full` (`submit_order`) membuat `goods_receipts` tanpa `goods_receipt_items` |
| **A-03** | Tinggi | Persediaan, Apotek, E-commerce | Daftar PO, Stok Gudang, Stok Opname, Mutasi, Alokasi E-commerce tampil 0 | Semua query memakai `{scoped_warehouses}::uuid[]` + `.unwrap_or_default()` |
| **A-04** | Tinggi | Data Pasien | NIK duplikat/invalid, HP huruf, email salah, tanggal lahir 2030/1800, gender bebas tersimpan | Kurang validasi format/range/uniqueness di `StorePatientForm` / `create_patient` |
| **A-05** | Tinggi | Marketing / Kasir | Diskon event > 100%, negatif, nominal > harga, dan invoice Rp 0 macet di "Belum Bayar" | Kurang batas validasi di `create_promotion_item` dan pelunasan otomatis invoice `grand_total = 0` |
| **A-06** | Tinggi | Pendaftaran / Booking | Jam booking bergeser -7 jam (UTC vs WIB) | `Bookings.tsx` memakai `new Date().toISOString().slice(0, 16)` dan `.slice(0, 16)` tanpa konversi zona waktu `Asia/Jakarta` |
| **A-07** | Tinggi | Produk / Harga / Tindakan | Harga beli/jual & tarif tindakan negatif atau Rp 0 diterima | Kurang validasi `> 0` / `>= 0` pada `create_inventory_product`, `update_product_prices_only`, `create_treatment` |
| **A-08** | Tinggi | Kasir | Tutup shift dengan selisih kas tanpa `variance_reason` diterima | `close_cashier_session` tidak mewajibkan `variance_reason` saat `actual_cash != expected_cash` |
| **A-09** | Tinggi | Klinis | Super Admin mendapat 403 saat membuka `/clinical/queue` | Role `super_admin` atau permission check pada `clinical::queue` belum mengizinkan akses pantau |
| **A-10** | Sedang | Banyak modul | Kode duplikat, ID palsu, atau angka terlalu besar menyebabkan error 500 | Kurang pengecekan duplikat (`422`) & eksistensi FK sebelum `INSERT` |
| **A-11** | Sedang | Semua modul | Pesan validasi berbahasa Inggris dan error 422/409 tampil sebagai halaman polos | Error validasi belum seragam dikembalikan sebagai flash/error Inertia berbahasa Indonesia |
| **A-12** | Sedang | Pendaftaran / Booking | Pasien sama bisa daftar berkali-kali di hari sama; nama kosong jadi "Pasien Baru"/"Pasien Booking" | Tidak ada cek duplikat kunjungan aktif hari ini & nama pasien baru tidak diwajibkan |
| **A-13** | Sedang | SDM / Booking | Jadwal dokter jam terbalik / `25:61` / bentrok; booking masa lalu & bentrok diterima | Kurang validasi format `HH:MM`, `end > start`, cek bentrok, dan `scheduled_at >= now` |
| **A-14** | Sedang | Apotek / Kasir / Laporan | Nama pelanggan penjualan langsung tampil "Pelanggan Langsung (Walk-in)" di Kasir | Query POS tidak mengambil `customer_name` / `customer_phone` dari `pharmacy_orders` bila `patient_id` NULL |
| **A-15** | Sedang | Kasir / Apotek | Nomor dokumen invoice loncat saat transaksi gagal validasi | `next_document_number` dipanggil sebelum validasi/transaksi DB selesai |
| **A-16** | Sedang | Dashboard / Keuangan | Angka ringkasan tidak konsisten antar halaman (entri tahun 2030 & biaya pending ikut terhitung) | Filter tanggal masa depan & status `approved` tidak seragam antar query |
| **A-17** | Sedang | Persediaan / E-commerce | Mutasi dan alokasi melebihi stok diterima tanpa pesan | Kurang validasi `qty <= available_stock` dan daftar tersembunyi karena bug `A-03` |
| **A-18** | Sedang | E-commerce CMS | URL `javascript:` dan slug ganda diterima | Kurang validasi skema URL `https://`/`http://` dan unik slug |
| **A-19** | Sedang | Supplier / Keuangan / Tindakan | Nilai tidak valid (TOP negatif, min stok negatif, durasi 0, tanggal invalid) diubah diam-diam | `max(0)` / fallback diam-diam alih-alih menolak dengan 422 |
| **A-20** | Sedang | Marketing | Event dengan `end_at < start_at` diterima | Kurang validasi `end_at >= start_at` |
| **A-21** | Rendah | Pembelian | Ringkasan PO menghitung `qty = 0` sebagai `1` dan diskon > 100% | Ekspresi `(qty || 1)` di frontend PO dan kurang batas diskon 0–100% |
| **A-22** | Rendah | Apotek | Kolom Harga Satuan di Penjualan Langsung bisa diedit padahal diabaikan server | Input harga belum `readOnly` |
| **A-23** | Rendah | Kasir | Pembayaran transfer tanpa `reference_no` diterima | Kurang kewajiban `reference_no` untuk transfer/QRIS/EDC |
| **A-24** | Rendah | Banyak form | Label tidak terhubung ke input (`htmlFor`/`id`) dan label campur bahasa Inggris | Beberapa komponen form & enum status belum diterjemahkan |
| **A-25** | Rendah | UI | Tampilan terpotong di lebar ~800 px dan format angka rupiah tidak konsisten | Grid responsif dan pemakaian `formatThousandsId` |
| **A-26** | Rendah | Pendaftaran | Nomor kunjungan/pembayaran memakai UUID panjang; Admin muncul di dropdown dokter | Format nomor dokumen, filter role dokter di dropdown, dan pencarian pasien |

## B. Temuan Halaman Login (`L-01` – `L-13`)

| ID | Tingkat | Kategori | Ringkasan |
|---|---|---|---|
| **L-01** | Sedang | Keamanan | Daftar cabang dikirim lengkap ke halaman login sebelum autentikasi |
| **L-02** | Sedang | Fungsional / UX | Pesan validasi berbahasa Inggris dan memakai nama field teknis |
| **L-03** | Sedang | Keamanan | Header keamanan (HSTS, CSP, Permissions-Policy) belum terpasang di nginx/app |
| **L-04** | Rendah | Konfigurasi | Header keamanan terkirim ganda |
| **L-05** | Sedang | Performa | Gambar latar login terlalu berat (708 KB) dan diunduh di mobile |
| **L-06** | Rendah | Performa | Cloudflare Rocket Loader bentrok dengan preload Vite |
| **L-07** | Rendah | UX | Halaman error 404/405 polos berbahasa Inggris tanpa tombol kembali |
| **L-08** | Rendah | Keamanan | File manifest build terbuka publik |
| **L-09** | Rendah | Keamanan | Endpoint `/up` terbuka publik |
| **L-10** | Rendah | UI | Judul tab berubah setelah halaman dimuat |
| **L-11** | Rendah | UX | Autofocus tidak berada di field Email/Username |
| **L-12** | Rendah | Keamanan / UX | Password tidak dikosongkan setelah login gagal |
| **L-13** | Rendah | UX | Pilih Cabang tidak ditandai wajib dan default selalu cabang 01 |
