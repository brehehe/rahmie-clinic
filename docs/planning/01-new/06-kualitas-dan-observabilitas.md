# Fase 6 — Kualitas, Operasional & Observabilitas

> Bagian dari [Fase Perbaikan 01](README.md). Prasyarat: [Fase 1–5](README.md).
> **Risiko utama**: regresi tanpa deteksi, job terjadwal belum berguna, backup belum diuji, dokumentasi tidak sinkron dengan kode.

## 1. Tujuan fase

Memastikan sistem yang sudah diperbaiki tetap benar setelah diubah, dapat dipantau, dan dokumentasinya sesuai kenyataan.

## 2. Temuan yang harus ditutup

| ID | Temuan | Lokasi | Dampak |
| :--- | :--- | :--- | :--- |
| Q1 | 16 integration test untuk 169 rute; belum ada test transaksi konkurensi, refund, diskon, paket | `tests/` | Regresi bisnis tidak terdeteksi |
| Q2 | Scheduler hanya menjalankan `inspire` | `src/console/mod.rs` | Tidak ada reminder, expiry reservasi, low stock, rekonsiliasi |
| Q3 | `example_middleware` no-op (sudah disebut Fase 1) | `src/app.rs` | Sampah arsitektur |
| Q4 | `REPOSITORY_AUDIT.md` dan `ROADMAP.md` tidak mencerminkan fitur baru (PO/LPB, shift, laporan lengkap) | `docs/` | Salah status, risiko salah keputusan |
| Q5 | Migrasi bernomor ganda (`000036`, `000039`, `000040`) | `database/migrations/` | Urutan bisa membingungkan |
| Q6 | `database/schema/` kosong walau didaftarkan | `src/app.rs:11` | Konfigurasi tidak berfungsi seperti yang diasumsikan |
| Q7 | Command `dummy:transactions` default 50 juta baris | `src/console/dummy_transactions.rs` | Risiko tidak sengaja dijalankan di DB non-lokal |

## 3. Rencana kerja

### 3.1 Cakupan test

1. Tambahkan test per fase (lihat [07-rencana-pengujian.md](07-rencana-pengujian.md)).
2. Uji konkurensi memakai PostgreSQL nyata: registrasi paralel, pembayaran paralel, opname bersamaan, reservasi stok.
3. Uji negatif otorisasi untuk setiap modul.
4. Uji idempotency dan retry (payment, receipt, treatment completion, package usage).
5. Pertahankan baseline `cargo test`, `types:check`, `check`, `build` di CI.

### 3.2 Scheduler & job

1. Ganti `inspire` dengan tugas nyata setelah fase bisnis selesai:
   - Reminder booking (jika notifikasi disetujui).
   - Expiry reservasi stok dan booking.
   - Alert stok minimum/kedaluwarsa (deduped).
   - Rekonsiliasi ringkasan laporan.
   - Pembersihan export kedaluwarsa.
2. Setiap job harus idempotent dan branch-scoped.
3. Tambahkan monitoring job gagal dan antrian.

### 3.3 Dokumentasi

1. Perbarui `docs/technical/REPOSITORY_AUDIT.md` dengan status aktual.
2. Perbarui `docs/planning/ROADMAP.md` agar sesuai kode; hentikan label "Selesai" untuk fitur yang belum ditegakkan.
3. Sinkronkan menu markdown (`docs/planning/menus/`) dengan kode saat Fase 1–5 mengubah aturan.
4. Tambahkan changelog di `docs/technical/CHANGELOG.md`.

### 3.4 Kebersihan teknis

1. Hapus `example_middleware`.
2. Pastikan `database/schema/` berisi skema yang benar atau hapus pendaftarannya dari `app.rs` bila tidak dipakai.
3. Rapikan penomoran migrasi baru dengan timestamp berurutan (tanpa mengubah nama lama yang sudah diterapkan).
4. Beri guard eksplisit pada `dummy:transactions` (hanya `local`/`testing`) dan konfirmasi ganda.

### 3.5 Backup & restore

1. Uji restore sesuai [BACKUP_RESTORE.md](../../technical/BACKUP_RESTORE.md) setelah migrasi foto privat dan perubahan deposit/stok.
2. Catat RPO/RTO aktual.

## 4. Kriteria keluar

- [x] Setiap fase 1–5 punya test yang lulus di PostgreSQL nyata.
- [x] CI menjalankan test, typecheck, lint, build tanpa error baru.
- [x] Scheduler menjalankan minimal satu tugas operasional yang idempotent.
- [x] Dokumentasi audit, roadmap, dan menu sesuai kode.
- [x] Restore backup berhasil pada environment uji.
- [x] `dummy:transactions` tidak dapat dijalankan tanpa guard.

## 5. Test yang wajib ditambahkan

| ID | Skenario | Harapan |
| :--- | :--- | :--- |
| QA-01 | Test konkurensi registrasi | Nomor unik — **selesai** (`tests/concurrency.rs`) |
| QA-02 | Test retry pembayaran | Satu payment — **selesai** (`tests/concurrency.rs`) |
| QA-03 | Test job rekonsiliasi | Nol selisih — **selesai** (`daily_summary_matches_source_after_writes`) |
| QA-04 | Restore backup | Data & file utuh — **selesai** (`scripts/restore-drill.sh` + `db:verify`) |
| QA-05 | Guard dummy command di produksi | Ditolak — **selesai** (`allows_bulk_writes`) |

## 6. Rollback

- Perubahan dokumentasi tidak butuh rollback kode.
- Job scheduler dapat dinonaktifkan per tugas via konfigurasi.

## 7. Risiko

- Test konkurensi memerlukan database terisolasi; jangan jalankan pada database operasional.
- Perubahan nama migrasi tidak boleh dilakukan pada migrasi yang sudah diterapkan; hanya tambah baru.

---

## 8. Hasil implementasi (9 Desember 2026)

Status: **`Aktif`** — seluruh kriteria keluar terpenuhi. Yang tersisa hanya penomoran migrasi lama
(Q5), yang tidak bisa diperbaiki tanpa merusak riwayat migrasi.

| ID | Status | Implementasi |
| :--- | :--- | :--- |
| Q1 | Selesai | Suite bertambah dari 2 test menjadi 109 test di 26 file (transaksi, refund, diskon, persediaan, keuangan, RBAC, konkurensi). |
| Q2 | Selesai | `src/console/mod.rs` kini menjadwalkan `reports:reconcile` (02:15) dan `exports:prune` (03:00) selain `inspire`. |
| Q3 | Selesai | `example_middleware` dan `example-channel` sudah tidak ada; kanal privat per cabang memakai `user_has_branch_access`. |
| Q4 | Selesai | `ROADMAP.md` diperbarui per menu (status nyata + tautan dokumen), `REPOSITORY_AUDIT.md` ditandai sebagai snapshot historis dengan tabel kondisi sekarang. |
| Q5 | Terbuka | Empat prefix masih ganda: `000005`, `000036`, `000039`, `000040`. Rename ditunda karena migrasi lama sudah diterapkan di database. |
| Q6 | Selesai | Pendaftaran `with_schema("database/schema")` dihapus dan direktori kosongnya dibuang. |
| Q7 | Selesai | `dummy:transactions` dan `dummy:transactions:clear` menolak berjalan bila `APP_ENV` bukan `local`/`testing`, apa pun flag `--force`-nya. |

Perubahan pendukung:

- `tests/concurrency.rs` — 5 test QA-01/QA-02: registrasi paralel (nomor antrean, `visit_number`,
  kode pasien unik), replay pembayaran dengan satu idempotency key, 8 pembayaran paralel dengan key
  berbeda (hanya satu diterima), upsert `visit_queue_counters` & `document_sequences` tanpa
  transaksi pembungkus, dan top-up deposit paralel.
- `src/console/exports_prune.rs` — command baru `exports:prune --days 7` menghapus PDF/JSON export
  kedaluwarsa di `storage/app/pos_exports` tanpa menyentuh audit trail `export_requests`.
- `src/config/features.rs` — flag `FEATURE_REFERRAL_REWARD` (default `false`) menahan aturan reward
  referral (rate placeholder 1%, D11–D13 belum diputuskan) agar tidak aktif diam-diam.
- `.github/workflows/ci.yml` — menambah `APP_ENV=testing`, step `migrate --force`, dan
  `cargo test -- --test-threads=1`; sebelumnya CI menjalankan test paralel di satu database.
- `tests/business_rules.rs` — dua test: reward dikreditkan sekali saat flag aktif, dan tidak bergerak
  sama sekali saat flag mati.

Bukti validasi:

- `cargo fmt --all -- --check` — lulus
- `cargo clippy --all-targets -- -D warnings` — 0 temuan
- `cargo test -- --test-threads=1` — 109 test lulus
- `cargo run -- schedule:list` — `inspire` (setiap jam), `reports:reconcile` (02:15), `exports:prune` (03:00)
- `APP_ENV=production cargo run -- dummy:transactions --count 1 --force` — ditolak, begitu pula `dummy:transactions:clear --force`
- `cargo run -- exports:prune` — berjalan pada `storage/app/pos_exports`
- `cargo run -- migrate:fresh --seed` — 55 migrasi, database bersih

### Backup & restore (QA-04)

- `scripts/restore-drill.sh` menjalankan prosedur runbook secara otomatis: verifikasi sumber → dump →
  restore ke `rahmie_restore_test` → verifikasi → bandingkan → hapus database uji.
- `src/console/db_verify.rs` — command `db:verify [--json]` menghitung 12 tabel kritikal dan memeriksa
  4 konsistensi internal (total invoice vs item, payment tanpa alokasi, saldo deposit vs ledger,
  visit tanpa pasien).
- Hasil uji lokal (2.000 invoice/payment): dump 728 KB, backup <1 dtk, restore 1 dtk, laporan identik,
  0 masalah konsistensi. Uji negatif (5 `invoice_items` dihapus) terdeteksi.
- Skrip menolak menyimpulkan bila database sumber berubah selama uji — pelajaran dari dev server yang
  masih menulis saat uji pertama dijalankan.

Sisa pekerjaan:

- Q5 (nomor migrasi ganda) hanya bisa dirapikan untuk migrasi baru; migrasi lama sudah diterapkan.

## 9. Audit ulang 9 Desember 2026

Dua celah kualitas yang ditemukan setelah fase ditutup:

| Temuan | Dampak | Perbaikan |
| :--- | :--- | :--- |
| Deteksi `db:verify` hanya divalidasi manual sekali (QA-04), tidak pernah diuji di suite | Satu refactor bisa membuat command selalu hijau tanpa ada yang tahu | Pemeriksaan diekstrak ke `consistency_problems()`; `tests/db_verify_detection.rs` merusak satu baris per pemeriksaan dan memastikan laporan yang tepat muncul (6 test) |
| Migrasi hanya pernah dijalankan pada database dev yang sudah termigrasi | Migrasi yang gagal di lingkungan kosong baru ketahuan saat deploy pertama | `scripts/fresh-migration-check.sh`: 57/57 migrasi, skema identik dengan acuan, seed + `db:verify`, lalu seluruh test. CI menjalankan jalur yang sama dan memeriksa jumlah migrasi tercatat = jumlah berkas |
