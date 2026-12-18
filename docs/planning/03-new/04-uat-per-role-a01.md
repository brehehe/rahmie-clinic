# A-01 · Uji lokal per role, 15 Desember 2026

Seluruh 19 role lulus skenario A-01 yang tercantum di bawah. Penerimaan QA untuk semua alur bisnis masih terbuka. Aplikasi belum dirilis.

[Pengujian lanjutan variasi transaksi](05-uat-variasi-transaksi.md) mencakup jalur sukses PO gabungan, racikan, pembayaran terbagi, refund, mutasi, opname dan tutup shift. Batas di akhir laporan ini berlaku pada putaran pertama.

## Lingkungan dan hasil

Pengujian menggunakan Chrome, server lokal dan PostgreSQL 17 terpisah yang dimigrasikan dari awal. Setiap akun sintetis hanya memiliki satu role dan satu cabang (01). Seluruh akun berhasil login. Izin halaman dashboard cocok dengan relasi role dan izin hasil seeder. Tidak ada penambahan izin pada role.

1. **Akses halaman.** Setiap akun mengirim 76 GET terautentikasi dengan kode pasien atau ID dokumen uji bila diperlukan. Hasilnya 424 respons halaman HTTP 200 dan 1.020 respons HTTP 403 sesuai pemeriksaan izin handler. Jumlah ini mengukur akses, bukan interaksi pada setiap halaman.
2. **Akses cabang.** Untuk seluruh 19 akun, pemilihan cabang 02 ditolak dengan 403 dan pesan izin tanpa callback sukses. Pemilihan kembali cabang 01 berhasil dan menghasilkan jejak audit untuk 19 aktor.
3. **Interaksi tampilan.** Pada 148 kombinasi role dan aksi, Chrome mencegat POST dengan respons Inertia Error HTTP 500. Pengujian memeriksa POST, notifikasi gagal, tidak ada event sukses, URL tetap dan tombol dapat digunakan kembali. Aksi logout termasuk di dalamnya. Untuk data_entry, operator dan it_admin hanya logout yang diuji lewat tombol.
4. **Router.** Di dashboard masing-masing akun, 86 pola URL POST diuji dengan simulasi HTTP 500. Seluruh 1.634 percobaan masuk callback HTTP error tanpa callback sukses atau perpindahan halaman. Ini menguji penanganan bersama di frontend. Permintaan tidak mencapai server, termasuk untuk URL di luar izin akun.
5. **Supplier dan PO.** Empat role pengelola berhasil membuat masing-masing satu supplier dan satu draft PO. Pengulangan kode supplier menampilkan validasi dan mempertahankan kode. Supplier atau produk PO yang tidak tersedia ditolak. Untuk 15 role lain, POST supplier langsung ditolak dengan HTTP 403 dan pesan izin. Tidak ada perubahan data akibat permintaan tersebut.
6. **Kegagalan database.** Trigger khusus pada database uji menggagalkan INSERT supplier dan PO. Seluruh delapan percobaan menghasilkan HTTP 500 dari server, pesan “Permintaan gagal”, tanpa event sukses. Nilai kontrol form dan URL bertahan, tombol aktif kembali. Jumlah tetap empat supplier, empat PO dan empat baris item. Trigger dan fungsi uji sudah dilepas.

## Rincian per role

Kolom UI menghitung kombinasi aksi dengan simulasi 500. Kolom supplier menunjukkan hasil server. [Matriks CSV](04-matriks-akses-dan-aksi-a01.csv) memuat URL, aksi, dan hasil per role. Sel kosong berarti kombinasi itu tidak diuji.

| Role | GET 200 | GET 403 | UI | Supplier |
|---|---:|---:|---:|---|
| `admin_cabang` | 48 | 28 | 12 | 403 |
| `admin_ecommerce` | 34 | 42 | 4 | 403 |
| `admin_gudang` | 24 | 52 | 12 | Simpan, validasi, 500 |
| `akunting` | 20 | 56 | 3 | 403 |
| `apoteker` | 22 | 54 | 3 | 403 |
| `beauty_therapist` | 12 | 64 | 2 | 403 |
| `data_entry` | 1 | 75 | 1 | 403 |
| `dokter` | 15 | 61 | 4 | 403 |
| `gudang_cabang` | 25 | 51 | 15 | Simpan, validasi, 500 |
| `gudang_pusat` | 25 | 51 | 17 | Simpan, validasi, 500 |
| `hr` | 22 | 54 | 7 | 403 |
| `it_admin` | 1 | 75 | 1 | 403 |
| `kasir` | 9 | 67 | 3 | 403 |
| `keuangan` | 23 | 53 | 4 | 403 |
| `operator` | 1 | 75 | 1 | 403 |
| `owner` | 42 | 34 | 5 | 403 |
| `perawat` | 12 | 64 | 2 | 403 |
| `resepsionis` | 15 | 61 | 8 | 403 |
| `super_admin` | 73 | 3 | 44 | Simpan, validasi, 500 |

## PO dan LPB

- Sebelum perbaikan, enam role tanpa izin pemesanan melihat tombol Pesan PO dan mendapat 403 saat mengekliknya. Daftar kini mensyaratkan `inventory.manage` untuk membuat dan mengedit, serta `inventory.transfer` untuk memesan draft. Ketiga tombol diperiksa ulang pada delapan role yang dapat membaca daftar. Izin seeder tidak berubah.
- Saat draft dipesan, server menyimpan `approved` tanpa membuat LPB. Sebelumnya daftar dan detail menampilkan Draft, notifikasi menyebut LPB menunggu persetujuan dan form LPB menawarkan PO draft yang akan ditolak server. Status, pesan dan pilihan PO telah diselaraskan. Form LPB memuat PO berstatus `approved`, `sent` atau `partially_received` tanpa LPB tertunda.
- Dua PO dipesan oleh gudang_pusat dan super_admin. Setelah perbaikan, kedua PO tampil sebagai disetujui, lengkap dengan item saat membuat LPB. Tiap PO keluar dari pilihan setelah LPB dibuat. Simulasi 500 ketika menyetujui dan menolak LPB lulus pada ketiga role penerima. Kedua LPB tetap pending.
- Pada transaksi nyata di database uji, gudang_cabang menyetujui satu LPB dan super_admin menolak satu lainnya. Stok total berubah dari 75 menjadi 85 sesuai satu penerimaan 10 unit. PO pertama berstatus received. Hanya PO kedua yang tersedia lagi di form penerimaan ketiga role. Uji ulang tombol Pesan PO, Simpan Draft PO dan Buat Draft Penerimaan tercakup pada hitungan UI tanpa duplikasi.

## Regresi

Rangkaian penuh Rust mencatat 141 lulus dan 0 gagal sebelum koreksi terakhir pada daftar PO untuk LPB. Setelah koreksi, seluruh 35 tes inventori dan otorisasi yang dijalankan ulang lulus. Typecheck, lint, pemeriksaan format frontend dan build lulus.

## Cara mengulang dan batas hasil

Jalankan pada database testing terpisah menggunakan seeder proyek.

```sh
cargo test --locked --test security_authorization supplier_writes_and_duplicate_validation_follow_seeded_roles
cargo test --locked --test inventory_integrity submit_only_advances_status_and_stock_waits_for_receipt_approval
npm run types:check
npm run check
npm run build
```

Untuk pengulangan UI, gunakan akun satu role di cabang 01. Buka URL di CSV dan cocokkan status. Ganti penanda ID dengan dokumen uji yang sesuai. Untuk setiap sel Lulus, siapkan form valid dan cegat POST di Chrome dengan halaman Inertia Error berstatus 500. Pastikan pesan gagal muncul tanpa perpindahan halaman, periksa isian dan tombol, lalu pulihkan jaringan dan cek data setelah refresh. Gunakan draft PO untuk aksi pesan dan LPB pending untuk aksi persetujuan atau penolakan.

**Batas hasil.** Tes router dan klik dengan respons simulasi tidak membuktikan seluruh transaksi bisnis tersimpan benar. Tombol Dokter Jaga di pendaftaran hanya tampil dengan izin visits.create. Skenario itu diuji melalui admin_cabang, resepsionis dan super_admin. Pada akun dokter, yang diperiksa di halaman tersebut adalah tombol panggil dan tidak tampilnya tombol Dokter Jaga.

Alur gabungan Simpan & Pesan PO diuji dengan simulasi 500. Jalur sukses gabungan membuat LPB otomatis dan memiliki pemeriksaan izin berbeda dari pemesanan draft. Perbedaan ini perlu peninjauan bisnis tersendiri. Uji langsung seluruh variasi resep, tindakan, pembayaran terbagi, refund dan mutasi antar cabang belum lengkap. Produksi belum dirilis dan belum diverifikasi.
