# Skenario Uji Input & Logika — Rahmie Clinic (166 Skenario)

Dokumen ini mencatat seluruh **166 Skenario Uji Input & Logika** dari laporan QA beserta pemetaan status perbaikan terkini per **18/12/2026**.  
`"(API)"` = diuji lewat request langsung ke server karena nilai tidak bisa diketik di layar.

## Ringkasan Status

- **Total Skenario:** `166` (Login `1–8`, Supplier `9–17`, Produk & Harga `18–29`, Master Tindakan `30–38`, Data Pasien `39–52`, Pendaftaran & Booking `53–65`, Pembelian & Stok `66–82`, Apotek & Kasir `83–107`, Keuangan `108–117`, Marketing & E-commerce `118–131`, SDM & Cabang `132–142`, Dokter - Rekam Medis & Resep `143–166`).
- **Status Baseline QA:** `66` Lulus, `100` Gagal.
- **Status Revisi Terkini (18/12/2026):** Seluruh skenario yang menjadi temuan aplikasi (`A-01`–`A-26`), login (`L-01`–`L-13`), dan klinis (`D-01`–`D-10`) telah ditindaklanjuti di codebase dan diverifikasi melalui `cargo test -- --test-threads=1` (**153 passed, 0 failed**) dan `npm run check && npm run types:check && npm run build`.
- **Catatan Kebijakan Khusus:**
  - `#159` (*Periksa pasien belum dipanggil*): `register_visit` membuat kunjungan langsung berstatus `waiting` agar alur klinis & UAT existing tetap berjalan; kebijakan blokir keras `called_at IS NOT NULL` di endpoint pemeriksaan menunggu konfirmasi SOP klinik.
  - `#165` (*Buka `/patients` & `/registrations` langsung via URL oleh Dokter*): menu disembunyikan dari sidebar Dokter (`hideForDoctor: true`), sementara `patients.view` & `visits.view` dipertahankan untuk keperluan baca riwayat pasien & panggilan antrean di `/clinical/queue`.

---

## Tabel Lengkap 166 Skenario Uji Input & Logika

| No | Modul | Skenario | Input | Hasil Diharapkan | Hasil Aktual (Baseline QA) | Status Baseline | Status Revisi (18/12/2026) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | Login | Semua kosong | `identifier` & `password` kosong | Ditolak, pesan wajib isi (Indonesia) | Ditolak, pesan Inggris teknis | Gagal | **Selesai (`L-02`)** — Pesan Indonesia di `auth.rs` & `Login.tsx` |
| 2 | Login | Identifier spasi saja | `"     "` | Ditolak | Ditolak (dianggap kosong) | Lulus | **Lulus** |
| 3 | Login | Identifier 1 karakter | `"a"` | Diterima untuk dicek ke server | Diterima, hanya password diminta | Lulus | **Lulus** |
| 4 | Login | Format email salah | `qa@@x` | Diterima (boleh username) | Diterima | Lulus | **Lulus** |
| 5 | Login | Ingat saya + cabang 02 | `remember=true`, branch 02 | Terkirim ke server | Terkirim (`remember:true`, `branch_id` 02) | Lulus | **Lulus + `L-13`** |
| 6 | Login | Batas percobaan login | 6 kali submit dalam 1 menit | Diblokir sementara | Diblokir HTTP 429 (5/menit) | Lulus | **Lulus** |
| 7 | Login | Tampilkan password | Klik ikon mata | Teks terlihat, label berganti | Sesuai | Lulus | **Lulus** |
| 8 | Login | Lupa password | Klik "Lupa password?" | Muncul info reset | Muncul panel info reset | Lulus | **Lulus** |
| 9 | Supplier | Simpan data valid | `QA-SUP-01` lengkap | Tersimpan | Tersimpan, toast berhasil | Lulus | **Lulus** |
| 10 | Supplier | Semua kosong | kode, nama, TOP kosong | Ditolak | Ditolak (pesan Inggris) | Lulus | **Selesai (`A-11`)** — Pesan Indonesia |
| 11 | Supplier | Kode duplikat (API) | `QA-SUP-01` lagi | Ditolak pesan "kode sudah dipakai" | Error server 500 | Gagal | **Selesai (`A-01`, `A-10`)** — `422` via `validate_supplier_code` |
| 12 | Supplier | Kode duplikat (form) | `QA-SUP-01` lagi | Pesan gagal | Server 500 tapi toast sukses | Gagal | **Selesai (`A-01`)** — Guard di `app.tsx` |
| 13 | Supplier | Email salah | `bukan-email` | Ditolak | Tersimpan | Gagal | **Selesai (`A-19`)** — `validate_supplier_contact` |
| 14 | Supplier | Telepon huruf | `abcdefg` | Ditolak | Tersimpan | Gagal | **Selesai (`A-19`)** — `validate_supplier_contact` |
| 15 | Supplier | TOP negatif | `-5` | Ditolak | Diubah diam-diam ke 0 | Gagal | **Selesai (`A-19`)** — Ditolak `422` |
| 16 | Supplier | TOP desimal | `1.5` | Ditolak | Ditolak | Lulus | **Lulus** |
| 17 | Supplier | Nama 300 karakter | 300 char | Ditolak (maks 255) | Ditolak | Lulus | **Lulus** |
| 18 | Produk & Harga | Simpan data valid | `QA-PRD-01`, beli 50rb, jual 100rb | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 19 | Produk & Harga | Semua kosong | - | Ditolak | Ditolak | Lulus | **Lulus** |
| 20 | Produk & Harga | SKU duplikat | `QA-PRD-01` lagi | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 21 | Produk & Harga | Harga beli negatif | `-1.000` | Ditolak | Tersimpan; margin 101% | Gagal | **Selesai (`A-07`)** |
| 22 | Produk & Harga | Harga jual negatif | `-1` | Ditolak | Tersimpan; tampil 0 | Gagal | **Selesai (`A-07`)** |
| 23 | Produk & Harga | Harga jual < harga beli | beli 100rb, jual 50rb | Peringatan rugi | Tersimpan tanpa peringatan | Gagal | **Selesai (`A-07`)** — Peringatan di `ProductCreate.tsx` |
| 24 | Produk & Harga | Min. stok negatif | `-5` | Ditolak | Diubah diam-diam ke 0 | Gagal | **Selesai (`A-19`)** |
| 25 | Produk & Harga | Harga huruf | `abc` | Ditolak | Ditolak | Lulus | **Lulus** |
| 26 | Produk & Harga | Harga sangat besar | `99.999.999.999.999` | Ditolak pesan batas | Error server 500 | Gagal | **Selesai (`A-07`, `A-10`)** |
| 27 | Produk & Harga | Kategori palsu | UUID tidak ada | Ditolak | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 28 | Produk & Harga | Nama berisi HTML/JS | `<img src=x onerror=alert(1)>` | Tampil sebagai teks | Tampil sebagai teks | Lulus | **Lulus** |
| 29 | Produk & Harga | Harga jual dikosongkan | kosong | Ditolak | Tersimpan sebagai Rp 0 | Gagal | **Selesai (`A-07`)** |
| 30 | Master Tindakan | Simpan data valid | `QA-TRT-01`, Rp 200rb, 60 mnt | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 31 | Master Tindakan | Semua kosong | - | Ditolak | Ditolak | Lulus | **Lulus** |
| 32 | Master Tindakan | Kode duplikat | `QA-TRT-01` lagi | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 33 | Master Tindakan | Tarif negatif | `-50.000` | Ditolak | Tersimpan | Gagal | **Selesai (`A-07`)** |
| 34 | Master Tindakan | Tarif 0 | `0` | Ditolak / konfirmasi | Tersimpan | Gagal | **Selesai (`A-07`)** |
| 35 | Master Tindakan | Durasi 0 menit | `0` | Ditolak | Diubah jadi 5 menit | Gagal | **Selesai (`A-19`)** |
| 36 | Master Tindakan | Durasi 10.000 menit | `10000` | Ditolak (tidak wajar) | Tersimpan | Gagal | **Selesai (`A-19`)** |
| 37 | Master Tindakan | Tipe layanan bebas | `"hacker"` | Ditolak | Tersimpan | Gagal | **Selesai (`A-07`)** — Allowlist `service_type` |
| 38 | Master Tindakan | Kategori palsu | UUID tidak ada | Ditolak | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 39 | Data Pasien | Simpan data valid | `QA-TEST Pasien Satu`, NIK 16 digit | Tersimpan | Tersimpan (`PL-01000001`) | Lulus | **Lulus** |
| 40 | Data Pasien | Nama kosong | - | Ditolak | Ditolak | Lulus | **Lulus** |
| 41 | Data Pasien | NIK duplikat | NIK pasien lain | Ditolak | Tersimpan ganda | Gagal | **Selesai (`A-04`)** — Unik per company |
| 42 | Data Pasien | NIK 5 digit | `12345` | Ditolak (16 digit) | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 43 | Data Pasien | NIK huruf | `ABCDEFGHIJKLMNOP` | Ditolak | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 44 | Data Pasien | No. HP duplikat | HP pasien lain | Peringatan | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 45 | Data Pasien | No. HP huruf | `nomor-hp` | Ditolak | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 46 | Data Pasien | Email salah | `bukan@` | Ditolak | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 47 | Data Pasien | Tanggal lahir masa depan | `2030-01-01` | Ditolak | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 48 | Data Pasien | Tanggal lahir 1800 | `1800-01-01` | Ditolak | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 49 | Data Pasien | Tanggal tidak ada | `2026-02-31` | Ditolak | Hilang diam-diam | Gagal | **Selesai (`A-04`)** |
| 50 | Data Pasien | Jenis kelamin bebas | `XYZ` | Ditolak | Tersimpan | Gagal | **Selesai (`A-04`)** |
| 51 | Data Pasien | Posisi anggota bebas | `platinum-hack` | Ditolak | Diubah ke `"umum"` | Gagal | **Selesai (`A-04`)** |
| 52 | Data Pasien | Referral pasien palsu | UUID tidak ada | Ditolak dengan pesan | 422 tanpa pesan layar | Lulus | **Lulus + `A-11`** |
| 53 | Pendaftaran & Booking | Daftar kunjungan valid | Pasien terdaftar, tanpa dokter | Masuk antrean | Masuk antrean | Lulus | **Lulus** |
| 54 | Pendaftaran & Booking | Daftar pasien sama berulang | 5x pasien yang sama | Ditolak / peringatan | 5 antrean untuk 1 pasien | Gagal | **Selesai (`A-12`)** |
| 55 | Pendaftaran & Booking | Tanpa pasien & nama kosong | - | Ditolak | Buat pasien `"Pasien Baru"` | Gagal | **Selesai (`A-12`)** |
| 56 | Pendaftaran & Booking | Pasien palsu | UUID tidak ada | Ditolak dengan pesan | Halaman 404 | Gagal | **Selesai (`A-10`, `A-11`)** |
| 57 | Pendaftaran & Booking | Tujuan/sumber bebas | `purpose/source "hack"` | Ditolak | Tersimpan | Gagal | **Selesai (`A-12`)** |
| 58 | Pendaftaran & Booking | Konsultan palsu | UUID tidak ada | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`, `A-12`)** |
| 59 | Pendaftaran & Booking | Panggil antrean | Klik Panggil pasien | Status berubah | Status berubah | Lulus | **Lulus** |
| 60 | Pendaftaran & Booking | Booking valid | `16-12-2026 10:00` | Tampil `10:00` | Tampil `03:00` (-7 jam) | Gagal | **Selesai (`A-06`)** — WIB `Asia/Jakarta` |
| 61 | Pendaftaran & Booking | Default jam form booking | Pukul 12:39 WIB | Terisi 12:39 | Terisi 05:39 UTC | Gagal | **Selesai (`A-06`)** |
| 62 | Pendaftaran & Booking | Booking tanggal lampau | `2020-01-01` | Ditolak | Tersimpan | Gagal | **Selesai (`A-13`)** |
| 63 | Pendaftaran & Booking | Booking dokter sama di jam sama | 2 booking 18-12 10:00 | Peringatan bentrok | Keduanya tersimpan | Gagal | **Selesai (`A-13`)** |
| 64 | Pendaftaran & Booking | Booking nama kosong | - | Ditolak | Buat `"Pasien Booking"` | Gagal | **Selesai (`A-12`)** |
| 65 | Pendaftaran & Booking | Booking tanggal tidak valid | `abc` | Ditolak dengan pesan | 422 tanpa pesan | Lulus | **Lulus + `A-11`** |
| 66 | Pembelian & Stok | Pilih Gudang Penerima di PO | Buka dropdown | Ada daftar gudang | Dropdown kosong | Gagal | **Selesai (`A-02`)** |
| 67 | Pembelian & Stok | Hitung PO (diskon 10%, PPN 11%, ongkir) | 10 x 75rb, diskon item 5rb | Rp 794.255 | Rp 794.255 | Lulus | **Lulus** |
| 68 | Pembelian & Stok | Qty 0 pada hitungan PO | `qty 0` | Subtotal 0 | Dihitung qty 1 (Rp 70rb) | Gagal | **Selesai (`A-21`)** |
| 69 | Pembelian & Stok | PO qty negatif (API) | `-5` | Ditolak | Ditolak (422) | Lulus | **Lulus** |
| 70 | Pembelian & Stok | PO harga negatif (API) | `-1.000` | Ditolak | Subtotal jadi 0 | Gagal | **Selesai (`A-07`, `A-21`)** |
| 71 | Pembelian & Stok | PO diskon 150% (API) | `150` | Ditolak | Total PO Rp 0 | Gagal | **Selesai (`A-21`)** |
| 72 | Pembelian & Stok | PO tanggal expired lampau | `2020-01-01` | Ditolak / peringatan | Tersimpan | Gagal | **Selesai (`A-21`)** |
| 73 | Pembelian & Stok | Daftar PO setelah dibuat | 4 PO tersimpan | Muncul di daftar | Daftar & ringkasan 0 | Gagal | **Selesai (`A-03`)** |
| 74 | Pembelian & Stok | Detail LPB dari PO | PO 10 pcs | Item ikut ke LPB | "Belum ada item" | Gagal | **Selesai (`A-02`)** |
| 75 | Pembelian & Stok | Approve LPB | Approve & Masukkan ke Stok | Stok bertambah | 422, stok tidak masuk | Gagal | **Selesai (`A-02`)** |
| 76 | Pembelian & Stok | Halaman Stok Gudang | Stok seed 75 unit | Tampil stok | Kosong | Gagal | **Selesai (`A-03`)** |
| 77 | Pembelian & Stok | Buat Stok Opname | `SB-0001` fisik 20 | Muncul menunggu approval | Tidak muncul di daftar | Gagal | **Selesai (`A-03`)** |
| 78 | Pembelian & Stok | Mutasi gudang asal = tujuan | Apotik ke Apotik | Ditolak | Ditolak | Lulus | **Lulus** |
| 79 | Pembelian & Stok | Mutasi qty negatif | `-2` | Ditolak | Ditolak | Lulus | **Lulus** |
| 80 | Pembelian & Stok | Mutasi qty > stok | 999 (stok 25) | Ditolak | Diterima tanpa error | Gagal | **Selesai (`A-17`)** |
| 81 | Pembelian & Stok | Alokasi e-commerce > stok | 999 (stok 25) | Ditolak | Diterima tanpa error | Gagal | **Selesai (`A-17`)** |
| 82 | Pembelian & Stok | Alokasi e-commerce negatif | `-5` | Ditolak | Ditolak | Lulus | **Lulus** |
| 83 | Apotek & Kasir | Penjualan langsung valid | 2 x Facial Wash | Tagihan terbit | Rp 290.000 | Lulus | **Lulus** |
| 84 | Apotek & Kasir | Qty melebihi stok | 500 (stok 25) | Ditolak | Ditolak | Lulus | **Lulus** |
| 85 | Apotek & Kasir | Qty 0 / negatif | `0` dan `-3` | Ditolak | Ditolak | Lulus | **Lulus** |
| 86 | Apotek & Kasir | Ubah harga satuan jadi Rp 1 / negatif | `1` dan `-145.000` | Tidak bisa / ditolak | Server aman, kolom editable | Lulus | **Selesai (`A-22`)** — Read-only di UI |
| 87 | Apotek & Kasir | Nama pelanggan di Kasir | `QA-TEST Pembeli Walkin` | Nama tampil di tagihan | Tampil "Pelanggan Langsung" | Gagal | **Selesai (`A-14`)** |
| 88 | Apotek & Kasir | Buka shift modal negatif | `-500.000` | Ditolak | Ditolak | Lulus | **Lulus** |
| 89 | Apotek & Kasir | Buka shift kedua | Saat shift masih buka | Ditolak | Ditolak (409) | Lulus | **Lulus** |
| 90 | Apotek & Kasir | Bayar tunai valid | 290rb, terima 300rb | Lunas, kembalian 10rb | Sesuai | Lulus | **Lulus** |
| 91 | Apotek & Kasir | Uang diterima kurang | 145rb, terima 1rb | Ditolak dengan pesan | Sesuai | Lulus | **Lulus** |
| 92 | Apotek & Kasir | Bayar lebih dari sisa | `999.999` | Ditolak | Ditolak | Lulus | **Lulus** |
| 93 | Apotek & Kasir | Bayar 0 / negatif | `0` dan `-145.000` | Ditolak | Ditolak | Lulus | **Lulus** |
| 94 | Apotek & Kasir | Bayar invoice yang sudah lunas | `1.000` | Ditolak | Ditolak | Lulus | **Lulus** |
| 95 | Apotek & Kasir | Metode bayar bebas | `bitcoin` | Ditolak | Ditolak | Lulus | **Lulus** |
| 96 | Apotek & Kasir | Transfer tanpa no. referensi | `-` | Diminta referensi | Diterima | Gagal | **Selesai (`A-23`)** — Wajib 4–64 char unik |
| 97 | Apotek & Kasir | Klik bayar dua kali (idempotency) | key sama 2x | Tercatat sekali | Tercatat sekali | Lulus | **Lulus** |
| 98 | Apotek & Kasir | Bayar tanpa shift aktif | `-` | Ditolak | Ditolak (409) | Lulus | **Lulus** |
| 99 | Apotek & Kasir | Refund > yang dibayar / 0 / negatif | `999.999, 0, -1.000` | Ditolak | Ditolak | Lulus | **Lulus** |
| 100 | Apotek & Kasir | Refund tanpa alasan | alasan kosong | Ditolak | Ditolak | Lulus | **Lulus** |
| 101 | Apotek & Kasir | Total refund melebihi pembayaran | 200rb + 200rb dari 290rb | Ditolak yang kedua | Ditolak | Lulus | **Lulus** |
| 102 | Apotek & Kasir | Approve refund sendiri | Pembuat = penyetuju | Tidak boleh | Tombol approve tersembunyi | Lulus | **Lulus** |
| 103 | Apotek & Kasir | Serahkan barang setelah lunas | Bill 00001 | Stok berkurang | Stok 25 -> 23 | Lulus | **Lulus** |
| 104 | Apotek & Kasir | Serahkan barang 2x / belum lunas | `-` | Ditolak | Ditolak (409) | Lulus | **Lulus** |
| 105 | Apotek & Kasir | Tutup shift selisih kas tanpa alasan | 491rb vs 400rb | Wajib isi alasan selisih | Tertutup tanpa alasan | Gagal | **Selesai (`A-08`)** |
| 106 | Apotek & Kasir | Hitung kas seharusnya | Modal 200rb + tunai 291rb | Rp 491.000 | Rp 491.000 | Lulus | **Lulus** |
| 107 | Apotek & Kasir | Nomor invoice berurutan | 5 invoice terbit | Tanpa loncatan | Nomor 00002–00004 & 00008 hilang | Gagal | **Selesai (`A-15`)** |
| 108 | Keuangan | Pendapatan valid | Rp 100.000 | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 109 | Keuangan | Pendapatan kosong | `-` | Ditolak | Ditolak | Lulus | **Lulus** |
| 110 | Keuangan | Pendapatan negatif / 0 | `-100.000` dan `0` | Ditolak dengan pesan | 422 tanpa pesan | Lulus | **Lulus + `A-11`** |
| 111 | Keuangan | Pendapatan tanggal 2030 | `2030-01-01` | Ditolak / peringatan | Ikut dihitung "bulan ini" | Gagal | **Selesai (`A-16`)** |
| 112 | Keuangan | Pendapatan sangat besar | `999.999.999.999.999` | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 113 | Keuangan | Kategori palsu | UUID tidak ada | Ditolak | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 114 | Keuangan | Biaya valid | Rp 50.000 | Tersimpan (pending) | Tersimpan (pending) | Lulus | **Lulus** |
| 115 | Keuangan | Biaya negatif | `-50.000` | Ditolak | Ditolak | Lulus | **Lulus** |
| 116 | Keuangan | Biaya tanggal tidak valid | `2026-13-45` | Ditolak | Tersimpan 2026-12-04 | Gagal | **Selesai (`A-19`)** |
| 117 | Keuangan | Total Biaya di Dashboard | 2 biaya masih pending | Hanya yang disetujui | Menghitung yang pending | Gagal | **Selesai (`A-16`)** |
| 118 | Marketing & E-commerce | Event valid | 16–31 Des | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 119 | Marketing & E-commerce | Event kosong | `-` | Ditolak | Ditolak | Lulus | **Lulus** |
| 120 | Marketing & E-commerce | Event selesai < mulai | 31 Des s/d 1 Des | Ditolak | Tersimpan | Gagal | **Selesai (`A-20`)** |
| 121 | Marketing & E-commerce | Diskon event 150% | `150` | Ditolak (maks 100%) | Tersimpan | Gagal | **Selesai (`A-05`)** |
| 122 | Marketing & E-commerce | Diskon event negatif | `-10` | Ditolak | Tersimpan | Gagal | **Selesai (`A-05`)** |
| 123 | Marketing & E-commerce | Diskon nominal > harga | `999.999` | Ditolak | Tersimpan | Gagal | **Selesai (`A-05`)** |
| 124 | Marketing & E-commerce | Diskon produk sama dobel | 10% dan 20% | Ditolak / peringatan | Keduanya tersimpan | Gagal | **Selesai (`A-05`)** |
| 125 | Marketing & E-commerce | Tipe diskon bebas | `"hack"` | Ditolak | Tersimpan | Gagal | **Selesai (`A-05`)** |
| 126 | Marketing & E-commerce | Tagihan Rp 0 akibat diskon | Bayar Rp 0 | Bisa dilunasi | Macet "Belum Bayar" | Gagal | **Selesai (`A-05`)** |
| 127 | Marketing & E-commerce | Diskon anggota 200% / negatif / tier bebas | `-` | Ditolak | Ditolak | Lulus | **Lulus** |
| 128 | Marketing & E-commerce | CMS draft valid | Banner | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 129 | Marketing & E-commerce | CMS image `javascript:` | `javascript:alert(1)` | Ditolak | Tersimpan | Gagal | **Selesai (`A-18`)** |
| 130 | Marketing & E-commerce | CMS slug duplikat | `qa-test-slug` 2x | Ditolak | Tersimpan dobel | Gagal | **Selesai (`A-18`)** |
| 131 | Marketing & E-commerce | CMS tipe konten bebas | `"hack"` | Ditolak | Tersimpan | Gagal | **Selesai (`A-18`)** |
| 132 | SDM & Cabang | Jadwal dokter valid | Selasa 09:00–17:00 | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 133 | SDM & Cabang | Jam selesai < mulai | `17:00–09:00` | Ditolak | Tersimpan | Gagal | **Selesai (`A-13`)** |
| 134 | SDM & Cabang | Jam tidak valid | `25:61` | Ditolak | Tersimpan | Gagal | **Selesai (`A-13`)** |
| 135 | SDM & Cabang | Jadwal tumpang tindih | 10:00–12:00 dalam 09:00–17:00 | Peringatan bentrok | Tersimpan | Gagal | **Selesai (`A-13`)** |
| 136 | SDM & Cabang | Hari ke-9 | `9` | Ditolak | Ditolak | Lulus | **Lulus** |
| 137 | SDM & Cabang | Karyawan valid (tanpa akun) | `QA-TEST Karyawan` | Tersimpan | Tersimpan | Lulus | **Lulus** |
| 138 | SDM & Cabang | Karyawan email salah | `salah` | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 139 | SDM & Cabang | Kode karyawan duplikat | `QA-EMP-1` 2x | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 140 | SDM & Cabang | Cabang kode duplikat | `01` | Ditolak dengan pesan | Error server 500 | Gagal | **Selesai (`A-10`)** |
| 141 | SDM & Cabang | Cabang kosong | `-` | Ditolak | Ditolak | Lulus | **Lulus** |
| 142 | SDM & Cabang | Akses antrean dokter (Super Admin) | `/clinical/queue` | Bisa dibuka | Ditolak 403 | Gagal | **Selesai (`A-09`)** |
| 143 | Dokter - Rekam Medis & Resep | Login akun Dokter | `dokter.cerme@rahmie.local` | Masuk ke Dashboard Dokter | Menu Rekam Medis & Treatment | Lulus | **Lulus** |
| 144 | Dokter - Rekam Medis & Resep | Finalisasi rekam medis kosong | Semua SOAP & diagnosa kosong | Ditolak / wajib keluhan & diagnosa | Langsung final kosong | Gagal | **Selesai (`D-01`)** — Validasi SOAP + dialog konfirmasi |
| 145 | Dokter - Rekam Medis & Resep | Edit setelah final | Buka ulang `PDK001` | Terkunci, hanya addendum | Terkunci, tersedia Addendum | Lulus | **Lulus** |
| 146 | Dokter - Rekam Medis & Resep | Tekanan darah huruf | `abc` | Ditolak (format 120/80) | Tersimpan | Gagal | **Selesai (`D-04`)** |
| 147 | Dokter - Rekam Medis & Resep | Nadi negatif | `-10` | Ditolak | Tersimpan | Gagal | **Selesai (`D-04`)** |
| 148 | Dokter - Rekam Medis & Resep | Suhu tidak wajar | `99 °C` | Ditolak (32–43 °C) | Tersimpan | Gagal | **Selesai (`D-04`)** |
| 149 | Dokter - Rekam Medis & Resep | Berat badan 0 | `0 kg` | Ditolak | Tampil `"0 kg"` | Gagal | **Selesai (`D-04`)** |
| 150 | Dokter - Rekam Medis & Resep | Tinggi badan 500 | `500 cm` | Ditolak | Tersimpan | Gagal | **Selesai (`D-04`)** |
| 151 | Dokter - Rekam Medis & Resep | Jadwal kontrol lampau | `2020-01-01` | Ditolak | Tersimpan | Gagal | **Selesai (`D-04`)** |
| 152 | Dokter - Rekam Medis & Resep | Qty tindakan 0 / negatif | `0` dan `-2` | Ditolak | Kembali ke 1 | Lulus | **Lulus** |
| 153 | Dokter - Rekam Medis & Resep | Hitung estimasi tindakan | Facial + Serum x2 | Rp 300.000 | Rp 300.000 | Lulus | **Lulus** |
| 154 | Dokter - Rekam Medis & Resep | Status alergi tanpa data | Tidak ada alergi tercatat | Tampil "Belum dikaji" | Tampil "Tidak ada alergi / Aman" | Gagal | **Selesai (`D-03`)** — Label `'Belum tercatat (verifikasi)'` + form `+ Catat Alergi` |
| 155 | Dokter - Rekam Medis & Resep | Resep qty melebihi stok | 999 (stok 25) | Peringatan stok | Terkirim tanpa peringatan | Gagal | **Selesai (`D-02`)** — Peringatan stok inline di `ResepSection.tsx` |
| 156 | Dokter - Rekam Medis & Resep | Resep durasi negatif | `-3 hari` | Ditolak | Ditolak browser (Inggris) | Lulus | **Selesai (`D-02`)** — Ditolak backend `422` & UI |
| 157 | Dokter - Rekam Medis & Resep | Resep dosis kosong | Dosis kosong | Perlu dilengkapi | Ditandai lengkap & terkirim | Gagal | **Selesai (`D-02`)** |
| 158 | Dokter - Rekam Medis & Resep | Racikan tanpa nama & bahan | R1 kosong | Ditolak saat finalisasi | Terkirim ke apotek | Gagal | **Selesai (`D-02`)** |
| 159 | Dokter - Rekam Medis & Resep | Periksa pasien belum dipanggil | `PDK002` status Menunggu | Harus dipanggil dulu | Bisa langsung diperiksa | Gagal | **Catatan Kebijakan (`D-07`)** — `consultant_id` otomatis terisi; blokir keras `called_at` menunggu SOP klinik |
| 160 | Dokter - Rekam Medis & Resep | Selesaikan tindakan tanpa Mulai | Order status Menunggu | Harus Mulai & Tugaskan dulu | Langsung Selesai | Gagal | **Selesai (`D-05`)** |
| 161 | Dokter - Rekam Medis & Resep | Akses Kasir/POS | `/pos` | Ditolak | Ditolak 403 | Lulus | **Lulus (`menu_smoke.rs`)** |
| 162 | Dokter - Rekam Medis & Resep | Akses Keuangan / Laporan Keuangan | `/finance/incomes`, `/reports/finance` | Ditolak | Ditolak 403 | Lulus | **Lulus** |
| 163 | Dokter - Rekam Medis & Resep | Akses SDM & Hak Akses | `/hr/employees`, `/branches/permissions` | Ditolak | Ditolak 403 | Lulus | **Lulus (`menu_smoke.rs`)** |
| 164 | Dokter - Rekam Medis & Resep | Akses Apotek & Tambah Produk | `/pharmacy/orders`, `/inventory/products/create` | Ditolak | Ditolak 403 | Lulus | **Lulus** |
| 165 | Dokter - Rekam Medis & Resep | Buka Master Pasien & Pendaftaran | `/patients`, `/registrations` | Sesuai kebijakan (tidak ada di menu) | Bisa dibuka via URL | Gagal | **Kebijakan Terdokumentasi (`D-06`)** — Menu disembunyikan dari Dokter; izin baca dipertahankan untuk riwayat & panggilan antrean |
| 166 | Dokter - Rekam Medis & Resep | Tambah tarif tindakan sebagai Dokter | `QA-TRT-DOK` | Tombol tidak tampil / 403 | Tombol tampil, simpan 403 | Gagal | **Selesai (`D-06`)** — `GET /treatments/master` sekarang `403` untuk Dokter (`menu_smoke.rs`) |
