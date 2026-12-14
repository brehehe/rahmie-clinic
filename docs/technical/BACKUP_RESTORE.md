# Backup & Disaster Recovery Runbook — Rahmie Clinic

> **Tanggal**: 3 Desember 2026 · **Terakhir diuji**: 9 Desember 2026 (QA-04)
> **Scope**: PostgreSQL, Private Storage, & Konfigurasi Aplikasi

## 1. Objek yang Wajib Di-Backup

1. **Database PostgreSQL** (`rahmie`): seluruh data master, rekam medis, transaksi POS, deposit, stok ledger, dan `audit_logs`.
2. **Private Storage** (`storage/app/private`): saat ini menyimpan foto klinis Before, After, dan Progress. Dokumen lain yang memakai storage privat perlu mengikuti prosedur backup yang sama saat fiturnya dibangun.
3. **Konfigurasi Environment** (disimpan terenkripsi di secret manager terpisah dari repository Git, termasuk `APP_KEY`).

> `storage/app/pos_exports` **tidak** perlu di-backup: isinya PDF hasil export yang bisa dibuat ulang, dan
> `exports:prune` menghapusnya otomatis setelah 7 hari. Jejak siapa mengekspor apa ada di tabel
> `export_requests` (ikut ter-backup bersama database).

## 2. Prosedur Backup Terenkripsi (PostgreSQL)

```bash
# Backup format custom terkompresi + enkripsi GPG/age sebelum kirim ke offsite storage
pg_dump --format=custom --no-owner --no-acl "$DATABASE_URL" -f "rahmie_$(date +%Y%m%d_%H%M%S).dump"
```

Selalu pakai `--format=custom`: format ini bisa di-restore selektif (`pg_restore -t tabel`) dan mendukung
`--exit-on-error`, yang penting agar kegagalan restore tidak lolos diam-diam.

## 3. Prosedur Uji Restore (`UAT-27` / QA-04)

> **Larangan**: Jangan pernah menjalankan restore langsung ke database produksi tanpa persetujuan eksplisit Owner/IT Admin.

### 3.1 Uji otomatis (dipakai untuk QA-04)

```bash
./scripts/restore-drill.sh
```

Skrip menjalankan seluruh prosedur di bawah pada database uji terpisah, lalu membandingkan hasilnya:

1. `db:verify --json` pada sumber **sebelum** dump, sebagai pembanding.
2. `pg_dump --format=custom` ke `storage/app/backups/`.
3. `CREATE DATABASE rahmie_restore_test` (database uji, bukan produksi).
4. `pg_restore --clean --if-exists --no-owner --no-acl --exit-on-error`.
5. `db:verify --json` pada hasil restore, dibandingkan dengan laporan langkah 1.
6. Database uji dihapus di akhir (`KEEP=1` untuk mempertahankannya).

Exit code `0` hanya bila laporan identik **dan** tidak ada masalah konsistensi. Skrip juga mendeteksi
bila database sumber berubah selama uji (misalnya dev server masih jalan) dan melaporkan hasilnya
sebagai *tidak dapat disimpulkan*, bukan sebagai kehilangan data.

### 3.2 Yang diperiksa `db:verify`

Jumlah baris pada tabel yang tidak bisa direkonstruksi dari mana pun:

`patients`, `visits`, `invoices`, `invoice_items`, `payments`, `payment_allocations`, `deposits`,
`deposit_transactions`, `stock_movements`, `medical_records`, `medical_record_photos`, `audit_logs`.

Pemeriksaan konsistensi internal menangkap relasi yang putus meski jumlah barisnya sama.

| Pemeriksaan | Arti bila gagal |
| :--- | :--- |
| `invoice.grand_total = SUM(invoice_items.line_total)` | Baris tagihan hilang/berlebih |
| Setiap payment `succeeded` punya alokasi | Pembayaran kehilangan tujuan |
| `deposit.balance = SUM(deposit_transactions.amount)` | Saldo anggota tidak cocok dengan ledger |
| Setiap `visit` punya `patient` | Relasi terputus |
| Resep final dengan item terhubung ke order apotek dan invoice | Handoff resep atau billing belum lengkap |
| Setiap baris tindakan selesai terhubung ke invoice visit | Billing tindakan belum tercatat |

Keempat pemeriksaan ini **diuji deteksinya** oleh `tests/db_verify_detection.rs` (6 test): setiap test
merusak satu baris lalu memastikan pemeriksaan yang tepat menyala dengan jumlah yang benar, dan satu
test memastikan database bersih tidak melaporkan apa pun. Tanpa itu, `db:verify` bisa saja selalu
hijau tanpa ada yang sadar.

### 3.2a Migrasi dari database kosong

Database dev menumpuk migrasi selama berbulan-bulan, sehingga migrasi yang hanya jalan di database
yang sudah termigrasi tidak akan terlihat di sana — tetapi gagal di deploy pertama ke lingkungan
kosong. Empat prefix migrasi juga ganda (`000005`, `000036`, `000039`, `000040`) dan tidak boleh
di-rename karena akan merusak tabel `migrations`, jadi urutan yang dihasilkannya harus dibuktikan.

```bash
SCHEMA_REFERENCE_URL="postgres://postgres@127.0.0.1/rahmie" ./scripts/fresh-migration-check.sh
```

Skrip ini membuat database baru dari nol, menjalankan semua migrasi, memastikan jumlah yang tercatat
sama dengan jumlah berkas, membandingkan skema dengan database acuan (`pg_dump -s`), menjalankan
seed + `db:verify`, lalu menjalankan seluruh test pada database baru itu.

Hasil 9 Desember 2026: **57 dari 57 migrasi**, skema **identik**, `db:verify` 0 selisih,
**120 test lulus**. CI menjalankan jalur migrasi-dari-nol yang sama pada setiap push.

### 3.3 Prosedur manual (bila skrip tidak bisa dipakai)

```bash
# 1. Verifikasi sumber dulu, simpan laporannya
cargo run -- db:verify --json > /tmp/source.json

# 2. Backup
pg_dump --format=custom --no-owner --no-acl "$DATABASE_URL" -f rahmie_backup.dump

# 3. Restore ke database uji
createdb -h 127.0.0.1 -U postgres rahmie_restore_test
pg_restore --clean --if-exists --no-owner --no-acl --exit-on-error \
  -d "postgres://postgres@127.0.0.1/rahmie_restore_test" rahmie_backup.dump

# 4. Verifikasi hasil restore
DATABASE_URL="postgres://postgres@127.0.0.1/rahmie_restore_test" \
  cargo run -- db:verify --json > /tmp/restored.json

# 5. Bandingkan — harus kosong
diff /tmp/source.json /tmp/restored.json

# 6. Bersihkan
dropdb -h 127.0.0.1 -U postgres --force rahmie_restore_test
```

### 3.4 Verifikasi storage privat

`db:verify` hanya menguji database. Untuk file, bandingkan jumlah objek dan total ukurannya:

```bash
# Pada sumber dan pada salinan restore, angkanya harus sama
find storage/app/private -type f | wc -l
du -sh storage/app/private
```

Lalu buka satu foto before–after dari hasil restore lewat aplikasi untuk memastikan file benar-benar
terbaca, bukan hanya ada di disk.

## 4. Hasil Uji 9 Desember 2026 (QA-04)

Dijalankan pada database lokal berisi 2.000 invoice + 2.000 payment:

| Metrik | Hasil |
| :--- | :--- |
| Ukuran dump | 728 KB |
| Waktu backup | < 1 detik |
| Waktu restore | 1 detik |
| Baris identik (12 tabel) | ✅ |
| Pemeriksaan konsistensi | ✅ 0 masalah |
| Deteksi kerusakan (uji negatif: 5 `invoice_items` dihapus) | ✅ terdeteksi |

**RPO/RTO aktual pada dataset ini: ~1 detik.** Angka ini belum mewakili produksi — dataset produksi jauh
lebih besar, jadi RPO/RTO final harus diukur ulang pada salinan data operasional sebelum disepakati
dengan client.

## 5. Jadwal yang Disarankan

| Frekuensi | Tindakan |
| :--- | :--- |
| Harian | `pg_dump --format=custom` + enkripsi, kirim ke offsite |
| Harian | Backup `storage/app/private` (rsync/object storage, versi terenkripsi) |
| Mingguan | `./scripts/restore-drill.sh` pada salinan terbaru |
| Bulanan | Uji restore manual penuh + verifikasi foto lewat aplikasi (butir 3.4) |
| Setiap rilis | Catat RPO/RTO terukur di tabel §4 |
