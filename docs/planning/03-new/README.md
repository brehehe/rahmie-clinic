# Fase 03 · Perbaikan Temuan UAT Chapter 1 (Input, Validasi & Alur Persediaan)

Dokumentasi ini disusun berdasarkan hasil pengujian UAT pada:
- [Laporan Uji Input Rahmie Clinic.docx](../../../public/bug/chapter-1/Laporan%20Uji%20Input%20Rahmie%20Clinic.docx)
- [Data Laporan Uji Input Rahmie Clinic.xlsx](../../../public/bug/chapter-1/Data%20Laporan%20Uji%20Input%20Rahmie%20Clinic.xlsx)

Lingkup pengujian awal: **142 skenario** (62 lulus, 80 gagal) yang menghasilkan **26 bug aplikasi (`A-01`–`A-26`)** dan **13 temuan halaman login (`L-01`–`L-13`)**.

## Struktur Dokumen

1. [01-daftar-bug-dan-prioritas.md](01-daftar-bug-dan-prioritas.md) — Daftar lengkap 26 bug aplikasi (`A-01`–`A-26`) dan 13 temuan login (`L-01`–`L-13`) beserta akar masalah di kode.
2. [02-rencana-perbaikan-dan-verifikasi.md](02-rencana-perbaikan-dan-verifikasi.md) — Rencana perbaikan bertahap (Gelombang 1 Kritis/Tinggi, Gelombang 2 Sedang, Gelombang 3 Rendah/Login) dan status verifikasi.
3. [Verifikasi lokal A-01](03-verifikasi-lokal-a01.md)
4. [UAT per role](04-uat-per-role-a01.md) dan [matriks akses serta aksi](04-matriks-akses-dan-aksi-a01.csv)
5. [Variasi transaksi bisnis](05-uat-variasi-transaksi.md) dan [hasil regresi Rust](05-hasil-regresi.csv)
