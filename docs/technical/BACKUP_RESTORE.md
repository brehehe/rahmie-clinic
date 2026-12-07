# Backup & Disaster Recovery Runbook — Rahmie Clinic

> **Tanggal**: 3 Desember 2026  
> **Scope**: PostgreSQL, Private Storage, & Konfigurasi Aplikasi

## 1. Objek yang Wajib Di-Backup
1. **Database PostgreSQL** (`rahmie`): seluruh data master, rekam medis, transaksi POS, deposit, stok ledger, dan `audit_logs`.
2. **Private Storage** (`storage/app/private`): foto before-after pasien, dokumen informed consent, dokumen karyawan, dan lampiran keuangan.
3. **Konfigurasi Environment** (disimpan terenkripsi di secret manager terpisah dari repository Git, termasuk `APP_KEY`).

## 2. Prosedur Backup Terenkripsi (PostgreSQL)
```bash
# Backup format custom terkompresi + enkripsi GPG/age sebelum kirim ke offsite storage
pg_dump --format=custom --no-owner --no-acl "$DATABASE_URL" -f "rahmie_$(date +%Y%m%d_%H%M%S).dump"
```

## 3. Prosedur Uji Restore (`UAT-27`)
> **Larangan**: Jangan pernah menjalankan restore langsung ke database produksi tanpa persetujuan eksplisit Owner/IT Admin.

1. Siapkan database uji terisolasi (`rahmie_restore_test`).
2. Jalankan `pg_restore --clean --if-exists --no-owner --no-acl -d "$TEST_DATABASE_URL" rahmie_backup.dump`.
3. Verifikasi integritas:
   - Jumlah baris `patients`, `visits`, `invoices`, `payments`, `deposits`, `stock_movements`, `audit_logs`.
   - Rekonsiliasi saldo akhir `deposits` vs `SUM(deposit_transactions)` dan saldo stok akhir vs `stock_movements`.
4. Catat waktu mulai & selesai restore untuk memvalidasi RPO/RTO yang disetujui client.
