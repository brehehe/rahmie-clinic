# REVISION CHANGELOG — Rahmie Clinic V2

Tanggal: 17/12/2026  
Referensi: `docs/revisions/application/MASTER_APPLICATION_REVISION_V2.md`

## Perubahan Kode Utama Batch V2

1. **Backend — Keamanan Klinis & Atribusi Dokter**
   - `src/http/handlers/clinical.rs`: Menambahkan `validate_examination_input`, `validate_blood_pressure`, dan `validate_opt_f64_range` untuk menegakkan kelengkapan SOAP saat `finalize: true` (`D-01`), kelengkapan baris resep aktif (`D-02`), batas fisiologis tanda vital dan `follow_up_date >= today` WIB (`D-04`).
   - `src/actions/clinical.rs`: Mengisi `visits.consultant_id` secara atomik saat pemeriksaan disimpan jika masih kosong (`D-07`).
   - `src/http/handlers/treatments.rs` & `src/actions/treatments.rs`: Memeriksa otorisasi dokter (`require_doctor_for_treatments`) sebelum memvalidasi transisi status agar `complete` menolak order berstatus `ordered`/`pending` dengan `422` (`D-05`).
   - `src/actions/hr.rs`: Menegakkan panjang password minimum 10 karakter saat pembuatan akun karyawan/dokter (`D-08`).
   - `src/actions/dashboard.rs`: Membatasi `recent_pharmacy` hanya untuk pengguna berizin apotek/kasir/laporan (`D-10`).

2. **Frontend — UX Konfirmasi Finalisasi, Peringatan Stok, Aksesibilitas & Layout 800px**
   - `resources/js/pages/clinical/Examine.tsx`: Menambahkan dialog konfirmasi eksplisit sebelum finalisasi rekam medis dengan ringkasan keluhan, diagnosa, jumlah tindakan/resep, serta peringatan penguncian record (`D-01`); menerjemahkan `'Finalized'` -> `'Final'` (`D-09`); default rute resep `'Topikal'` (`D-09`).
   - `resources/js/pages/clinical/components/ResepSection.tsx`: Menambahkan peringatan stok inline saat `qty > availableStock` (`D-02`), memperbarui badge alergi kosong menjadi `'Belum tercatat (verifikasi)'` (`D-03`), memperbaiki breakpoint grid menjadi `lg:grid-cols-12` agar `Hapus` tidak menimpa `Frekuensi` di layar `800px` (`D-09`), serta default rute `'Topikal'` (`D-09`).
   - `resources/js/pages/treatments/Index.tsx`: Menyembunyikan tombol `Selesaikan` ketika status tindakan masih `ordered`/`pending` (`D-05`) dan membersihkan variabel tidak terpakai.

3. **Pengujian & Dokumentasi**
   - `tests/clinical_safety.rs`: Menambahkan uji integrasi untuk `D-01`, `D-02`, `D-04`, `D-05`, dan `D-07`.
   - `tests/uat_e2e.rs` & `tests/security_authorization.rs`: Memperbarui payload finalisasi uji agar menyertakan SOAP dan kelengkapan resep sesuai aturan keselamatan klinis `D-01`/`D-02`.
   - `docs/revisions/clinic-qa/`: Menyusun `REVISION_AUDIT.md`, `REVISION_TRACKER.md`, `REVISION_TEST_REPORT.md`, `DATABASE_MIGRATION_AND_ROLLBACK.md`, dan `REVISION_CHANGELOG.md`.
