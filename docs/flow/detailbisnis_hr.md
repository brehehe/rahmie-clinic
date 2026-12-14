# Detail Bisnis Sistem HR (Terpisah — Persiapan Integrasi) — Rahmie Clinic

> **Status**: Dokumen Konsep Bisnis Terpisah (Belum Diimplementasikan sebagai Aplikasi HR Penuh).  
> **Catatan Integrasi**: Pada aplikasi inti Rahmie Clinic saat ini, data **SDM User, Role (15+ role aktif), Departemen, Jabatan, dan Penempatan Cabang** tetap dikelola sebagai master data operasional & otorisasi akses. Sistem HR penuh di bawah ini disiapkan sebagai modul/layanan terpisah yang nantinya terhubung via `employee_id` & `user_id`.

---


> Lihat [audit implementasi Fase 02](../planning/02-new/02-audit-fitur-dan-gap.md) untuk status alur yang berjalan saat ini.

## 1. Tujuan Pemisahan
1. Menjaga fokus fase implementasi klinik inti (`Pendaftaran -> Dokter -> Kasir -> Apotek -> Gudang -> Keuangan`).
2. Memastikan data kepegawaian sensitif (gaji pokok, tunjangan, potongan, kontrak, dokumen pribadi) terisolasi dari pengguna operasional klinik biasa.
3. Memungkinkan penggabungan (*plug-in*) di kemudian hari karena `employees` sudah terhubung dengan `companies`, `branches`, `departments`, `positions`, dan `users`.

---

## 2. Ruang Lingkup Modul Sistem HR (Future Integration)

### 2.1 Master Karyawan, Penempatan Cabang, & Role
- **Data Karyawan**: ID Karyawan (`SLxxxx`), NIK, identitas, kontak darurat, foto, tanggal masuk, status kontrak (PKWT/PKWTT/Mitra Dokter), cabang utama, departemen, jabatan.
- **Integrasi Akun & Role**: Satu karyawan dapat memiliki akun login di sistem klinik dengan satu atau lebih role (mis. `Dokter`, `Perawat`, `Beauty Therapist`, `Apoteker`, `Kasir`, `Resepsionis`, `Gudang`, `Admin Cabang`, `Keuangan`, `Akunting`, `HR`, `Data Entry`, `Admin Gudang`, `Admin Ecommerce`, `Operator`) serta daftar cabang yang diizinkan (`user_branches`).
- **Penambahan Cabang Baru**: Saat cabang baru dibuka di Master Cabang, HR dapat langsung menugaskan atau merotasi karyawan ke cabang baru tersebut tanpa mengubah struktur database.

### 2.2 Manajemen Shift, Jadwal Kerja, & Absensi
- **Master Shift**: Shift Pagi, Shift Siang, Shift Full, dan Shift Dokter/Therapist.
- **Roster Cabang**: Penjadwalan bulanan per karyawan per cabang, terhubung dengan `doctor_schedules` untuk jadwal praktik dokter.
- **Absensi**: Check-in / Check-out (web/mobile/mesin absensi), validasi lokasi cabang, pencatatan keterlambatan, pulang cepat, sakit, izin, dan lembur.

### 2.3 Cuti & Jenis Cuti
- **Jenis Cuti**: Cuti Tahunan, Cuti Melahirkan, Cuti Sakit, Izin Khusus, dengan kuota tahunan per jenis cuti.
- **Alur Pengajuan**: Karyawan ajukan cuti -> cek sisa kuota & bentrok jadwal cabang -> Approval Atasan Cabang / HR -> potong kuota otomatis.

### 2.4 Penggajian (Payroll) & Integrasi Komisi Klinik
- **Sumber Data Otomatis dari Sistem Klinik**:
  - **Komisi Tindakan Dokter / Perawat / Beauty Therapist**: Ditarik dari `commissions` berdasarkan tindakan & invoice berstatus `paid` di sistem klinik.
  - **Komisi Rekomendasi Produk Perawat/Therapist**: Ditarik dari penjualan apotek/POS yang mencantumkan `recommended_by_employee_id` pada transaksi `paid` (dikurangi *clawback* jika ada refund).
- **Komponen Slip Gaji**:
  - Pendapatan: Gaji Pokok + Tunjangan Jabatan/Transport/Makan + Uang Lembur + Total Komisi Valid.
  - Potongan: Keterlambatan/Alpa + Cicilan/Kasbon + BPJS/Pajak (sesuai kebijakan perusahaan).
- **Approval & Pembayaran**: Draft Payroll -> Review HR -> Approval Keuangan/Owner -> Penerbitan Slip Gaji & Posting Biaya Gaji ke modul Keuangan.
