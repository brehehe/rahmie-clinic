# DATABASE MIGRATION AND ROLLBACK PLAN — Rahmie Clinic

Tanggal: 17/12/2026  
Referensi: `docs/revisions/application/MASTER_APPLICATION_REVISION_V2.md`

## 1. Preflight & Prinsip Keamanan Data

- Tidak ada operasi destruktif (`migrate:fresh`, `migrate:refresh`, `db:wipe`, `TRUNCATE`, `DROP`) yang dijalankan terhadap database produksi maupun data historis.
- Seluruh perbaikan validasi pada batch V2 (`D-01`–`D-10`, `A-01`–`A-26`) menjaga kompatibilitas skema database yang sudah ada dan tidak mengubah UUID/PK historis maupun menimpa data rekam medis/transaksi lama secara diam-diam.

## 2. Perubahan Skema & Invarian Data

- **Penomoran Dokumen Pendek (`A-26`):** `src/support/document_number.rs` menghasilkan format nomor pendek baru (`VST-01-00001`, `PAY-01-00001`, `TRT-01-00001`) tanpa mengubah primary key UUID atau nomor dokumen historis yang sudah terbit.
- **Alokasi Nomor Transaksional (`A-15`):** Pengambilan nomor invoice/pembayaran/bill dilakukan di dalam `db::transaction` setelah validasi lolos, dengan proteksi `UNIQUE` di PostgreSQL.
- **Atribusi Dokter (`D-07`):** `visits.consultant_id` diisi secara atomik dengan `COALESCE` perilaku aplikasi (`visit.consultant_id.or(Some(input.doctor_id))`) saat pemeriksaan disimpan, tanpa mengubah data historis yang sudah memiliki dokter.
- **Deposit Terencana (`visit_planned_deposits`):** Tabel telah dimigrasi dan diverifikasi pada PostgreSQL lokal & test suite.

## 3. Rencana Backup & Rollback Staging/Produksi

1. **Pre-Deploy Backup:** Jalankan `pg_dump --format=custom --no-owner --file=rahmie_pre_v2.dump "$DATABASE_URL"` sebelum deploy.
2. **Preflight Check:** Verifikasi `cargo run -- migrate --pretend` (atau cek status migrasi) pada staging yang berisi salinan data teranonimkan.
3. **Rollback Aplikasi:** Revert binary aplikasi ke commit sebelum rilis V2; karena perubahan V2 bersifat *additive* dan kompatibel ke belakang pada skema tabel yang ada, aplikasi versi sebelumnya tetap dapat membaca data tanpa error skema.
4. **Rollback Database (jika ada migrasi baru di masa depan):** Gunakan `pg_restore` dari `rahmie_pre_v2.dump` ke database staging/produksi sesuai SOP pemeliharaan terotorisasi.
