# REVISION AUDIT — Rahmie Clinic (`A-01`–`A-26` & `D-01`–`D-10`)

Tanggal: 17/12/2026  
Referensi: `docs/revisions/application/MASTER_APPLICATION_REVISION_V2.md`

## 1. Baseline & Arsitektur Repository

- **Stack Aktual:** `laravel-rust` `0.1.5` (Rust backend), Inertia.js + React + TypeScript + Tailwind CSS (frontend via Vite+ / `vp`), PostgreSQL (database utama).
- **Lapisan Utama:**
  - `src/http/handlers/` — Request handlers & `Valid<T>` input structs.
  - `src/actions/` — Domain services & transaksi DB (`db::transaction`).
  - `src/models/` — Model DB, enums, dan relasi.
  - `src/http/middleware/` — RBAC/branch context & security headers.
  - `resources/js/pages/` & `resources/js/components/` — Halaman Inertia & komponen UI.
  - `tests/` — Suite integrasi & feature test berbasis PostgreSQL (`#[laravel::test]`).

## 2. Pemetaan Root Cause & Dependensi (36 Temuan)

### Kelompok Kritis / P0 (4 Temuan)
- **A-01:** `onSuccess` di form frontend menganggap response error / HTTP 500 Inertia sebagai sukses, dan beberapa handler melempar error DB mentah alih-alih `422` validasi terstruktur.
- **A-02:** Query daftar gudang pada form PO/stok/alokasi mengembalikan array kosong akibat mismatch filter cabang/gudang aktif, dan alur `PO -> LPB -> stok` perlu penyalinan item serta approval atomik idempoten.
- **D-01:** `src/http/handlers/clinical.rs::store` mengizinkan `finalize: true` dengan SOAP kosong, serta tombol `Finalisasi Rekam Medis` di `Examine.tsx` mengirim tanpa dialog konfirmasi.
- **D-02:** `src/http/handlers/clinical.rs::store` mengizinkan `finalize: true` dengan baris resep tidak lengkap (tanpa `frequency`, `route`, `duration_days > 0`, atau `ingredients` racikan), dan form resep perlu peringatan inline saat `qty > availableStock`.

### Kelompok Tinggi / P1 (9 Temuan)
- **A-03:** Ketidaksinkronan scope cabang/gudang antara daftar dokumen, ringkasan, dan export (`PO`, `Stok Gudang`, `Opname`, `Penjualan Langsung`, `Mutasi`, `Alokasi E-commerce`).
- **A-04:** Master pasien belum menegakkan validasi ketat NIK 16 digit unik per company, nomor HP, email, tanggal kalender valid (`> 1900-01-01` s.d. hari ini), gender, dan `member_position` dari master.
- **A-05:** Diskon event menerima persentase `> 100%`, negatif, nominal `> harga`, tipe tidak valid, promo duplikat, serta invoice bernilai `Rp 0` macet pada status belum lunas.
- **A-06:** Pergeseran waktu `-7` jam pada booking karena konversi zona waktu lokal `Asia/Jakarta` vs UTC dan penggunaan `toISOString()` di frontend.
- **A-07:** Harga beli/jual/tarif menerima nilai negatif atau `Rp 0` akibat field kosong yang terkoersi menjadi nol.
- **A-08:** Tutup shift kasir mengizinkan selisih kas tanpa `variance_reason`.
- **A-09:** Super Admin terkena `403` pada beberapa menu/antrean; perlu pemetaan permission yang tepat tanpa membuka akses rekam medis klinis secara liar (`super_admin_cannot_read_medical_records_by_default` tetap dipertahankan).
- **D-03:** Status alergi kosong ditampilkan seolah aman (`"Tidak ada alergi"` / `"Aman / Tidak ada"`), padahal belum dikaji (`'Belum tercatat (verifikasi)'`).
- **D-04:** Tanda vital (`blood_pressure`, `heart_rate`, `temperature_c`, `weight_kg`, `height_cm`) dan `follow_up_date` tidak divalidasi batas fisiologis & tanggal validnya.

### Kelompok Sedang / P2 (15 Temuan)
- **A-10:** Kode duplikat, foreign ID palsu/lintas cabang, email salah, dan overflow numerik memicu HTTP `500` alih-alih `422`.
- **A-11:** Pesan validasi berbahasa Inggris dan penolakan bisnis tampil sebagai halaman error polos tanpa pesan Bahasa Indonesia.
- **A-12:** Pendaftaran dan booking memungkinkan duplikasi kunjungan aktif di hari yang sama, membuat pasien placeholder `"Pasien Baru"`/`"Pasien Booking"`, dan menerima `purpose`/`source` bebas.
- **A-13:** Jadwal dokter menerima format jam tidak valid (`25:61`), selesai `< mulai`, overlap jadwal, dan booking di masa lalu.
- **A-14:** Nama/HP pelanggan penjualan langsung (`walk-in`) tidak terbawa konsisten ke kasir dan laporan transaksi.
- **A-15:** Nomor dokumen terpakai oleh transaksi yang gagal validasi/rollback.
- **A-16:** Inkonsistensi angka ringkasan dashboard vs laporan keuangan (entri masa depan, biaya pending vs approved, pasien unik vs jumlah kunjungan).
- **A-17:** Mutasi dan alokasi e-commerce melebihi stok tersedia diterima tanpa pesan.
- **A-18:** CMS menerima URL `javascript:`, slug ganda, `content_type` bebas, dan HTML berisiko XSS.
- **A-19:** TOP negatif, min stok negatif, durasi 0, dan tanggal invalid diubah diam-diam alih-alih ditolak.
- **A-20:** Event promo menerima `end_at < start_at`.
- **D-05:** Order tindakan berstatus `ordered`/`pending` dapat langsung diselesaikan tanpa melalui `start` (`in_progress`).
- **D-06:** Audit akses dokter pada endpoint dan menu non-klinis (`/patients`, `/registrations`, `/treatments/master`).
- **D-07:** Antrean dokter & atribusi `visits.consultant_id` belum terisi otomatis saat pemeriksaan dimulai/disimpan (`"Dokter belum dipilih"`).
- **D-08:** Pembuatan akun karyawan/dokter tanpa password memakai fallback lemah `"password"` dan panjang minimum kurang dari 10 karakter.

### Kelompok Rendah / P3 (8 Temuan)
- **A-21:** Kalkulasi PO menganggap `qty 0` sebagai `1`, menerima diskon `> 100%`, dan menerima expiry lampau.
- **A-22:** Harga satuan di Penjualan Langsung tampak editable di UI padahal diabaikan server.
- **A-23:** Pembayaran non-tunai (`QRIS`, `Transfer Bank`, `Kartu EDC`) diterima tanpa `reference_no` yang valid & unik.
- **A-24:** Input tanpa `htmlFor`/`id` dan label/status campuran bahasa Inggris.
- **A-25:** Layout terpotong di lebar layar ~800px (PO, Kasir, dan format nominal).
- **A-26:** Nomor kunjungan/pembayaran terlalu panjang (UUID mentah), Admin muncul di dropdown dokter, dan master pasien dimuat penuh ke browser.
- **D-09:** Label `'Finalized'` masih berbahasa Inggris, grid resep menimpa tombol `Hapus` dan `Frekuensi` di lebar `800px`, dan default rute resep adalah `'Oral'` bukan `'Topikal'`.
- **D-10:** Dashboard dokter memuat aktivitas non-klinis (penjualan apotek).
