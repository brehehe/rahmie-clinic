# Fase 1 — Keamanan & Otorisasi

> Bagian dari [Fase Perbaikan 01](README.md). Prasyarat: [00-prinsip-dan-sumber-kebenaran.md](00-prinsip-dan-sumber-kebenaran.md).
> **Risiko utama**: permission longgar, akses lintas cabang, data medis/export bocor, file medis publik.
> **Status: `Teruji` (8 Desember 2026)** — kode, test, fmt, clippy, typecheck, lint, dan build lulus. Lihat §8.

## 1. Tujuan fase

Menutup celah yang memungkinkan pengguna melihat atau mengubah data di luar wewenangnya, tanpa mengubah alur bisnis yang sudah benar. Fase ini hampir seluruhnya adalah perubahan di handler dan seeder permission, sehingga aman dikerjakan sebelum modul lain disentuh.

## 2. Temuan yang harus ditutup

| ID | Temuan | Lokasi | Dampak |
| :--- | :--- | :--- | :--- |
| S1 | Semua handler marketing memakai `dashboard.view` | `src/http/handlers/marketing.rs:100-320` | Semua role bisa membuat/menghapus promo dan diskon anggota |
| S2 | Ecommerce memakai `inventory.view` | `src/http/handlers/ecommerce.rs:108+` | Role gudang bisa mengelola CMS dan order online |
| S3 | Permission di-seed tetapi tidak ditegakkan: `treatments.execute`, `payments.refund`, `payments.approve`, `visits.cancel`, `invoices.create`, `deposits.manage`, `inventory.adjust`, `reports.export` | `database/seeders/rbac.rs` vs `src/http/handlers/*` | Aksi sensitif hanya butuh permission baca |
| S4 | `inventory.opname` dipakai tetapi tidak di-seed | `src/http/handlers/inventory.rs:991` | Tidak membatasi apa pun (fallback `inventory.view`) |
| S5 | Inventory, marketing, ecommerce, HR tidak memeriksa cabang | handler terkait (0 pemanggilan `user_has_branch_access`) | IDOR lintas cabang, gudang cabang lain bisa diakses |
| S6 | Status/download PDF POS tidak memeriksa pemilik export | `src/http/handlers/pos.rs:365-405` | Pengguna mana pun dengan `payments.collect` bisa mengunduh export |
| S7 | Foto klinis disimpan di `public/uploads/clinical` dan disajikan sebagai URL publik | `src/actions/clinical.rs:245-276` | Melanggar aturan *private storage* di `detailbisnis.md` §5 |
| S8 | `example_middleware` no-op masih terpasang | `src/app.rs:25` | Sampah rute middleware, menyulitkan audit |
| S9 | Export laporan hanya dicek di UI (`reports.export`) | `resources/js/pages/reports/components/ReportToolbar.tsx:69` | Backend belum punya endpoint export khusus; keputusan perlu dicatat |

## 3. Rencana kerja

### 3.1 Permission baru dan penegakan

1. Tambahkan `marketing.manage` dan `ecommerce.manage` ke `CORE_PERMISSIONS` dan `ROLE_MATRIX` di `database/seeders/rbac.rs`.
   - `marketing.manage`: super_admin, admin_cabang, (owner lihat saja).
   - `ecommerce.manage`: super_admin, admin_ecommerce.
2. Ganti gate handler marketing dari `dashboard.view` → `marketing.manage`; handler ecommerce dari `inventory.view` → `ecommerce.manage`.
3. Tegakkan permission yang sudah ada:
   - `start`/`complete` tindakan → `treatments.execute` (bukan `treatments.view`).
   - Master tindakan (create) → permission tulis baru atau `users.manage` sesuai keputusan; minimal jangan `treatments.view`.
   - Void invoice/refund → `payments.approve`; pembuatan tagihan → `invoices.create`.
   - Batal kunjungan → `visits.cancel` (route baru bila diperlukan).
   - Deposit top-up/usage → `deposits.manage`.
   - Opname create → `inventory.adjust`; approve → `inventory.approve` (ganti `inventory.opname`).
4. Tambahkan test negatif: role tanpa permission mendapat `403` untuk setiap endpoint sensitif.

### 3.2 Scope cabang di modul yang belum memeriksa

1. Inventory: setiap handler yang menerima `warehouse_id`/`transfer_id`/`opname_id` harus memverifikasi gudang berada di cabang yang dapat diakses user, atau user punya akses lintas gudang eksplisit.
2. Marketing: event dan diskon dibatasi `company_id`; bila promosi berlaku per cabang (migration mendatang), tambahkan `branch_id` dan cek scope.
3. Ecommerce: alokasi stok dan order dibatasi cabang/company pemanggil.
4. HR: akses karyawan/role dibatasi company; jangan biarkan admin cabang mengubah role di luar cabangnya.

### 3.3 Privasi rekam medis

1. Pindahkan penyimpanan foto ke storage privat (mis. `storage/app/clinical`), simpan path relatif, **bukan** URL publik.
2. Tambahkan route ber-otorisasi `GET /clinical/photos/{photo}` yang memeriksa `medical_records.view` **dan** `user_has_branch_access` terhadap cabang visit.
3. Migrasikan baris `medical_record_photos.image_url` lama: pindahkan file dan ubah nilai menjadi path privat.
4. Pastikan `public/uploads/clinical` tidak lagi dapat diakses langsung setelah migrasi.

### 3.4 Export dan file

1. Simpan metadata export (`export_id`, `user_id`, `branch_id`, `created_at`) yang dicek saat status/download.
2. Batasi retensi file export (mis. hapus setelah 24 jam); jadwalkan lewat scheduler fase 6.
3. Putuskan apakah export laporan memerlukan endpoint server (saat ini hanya CSV/PDF dari halaman). Jika iya, catat di register keputusan dan implementasikan dengan permission `reports.export`.

### 3.5 Pembersihan

1. Hapus `example_middleware` dari `src/app.rs` dan `src/http/middleware/mod.rs` jika tidak dipakai.
2. Pastikan tidak ada `TODO`/`false` otorisasi tersisa di `routes/channels.rs`.

## 4. Kriteria keluar

- [ ] Setiap endpoint di `src/routes/web.rs` punya pemeriksaan permission eksplisit; tidak ada lagi yang memakai permission "semua role" kecuali dashboard.
- [ ] Tidak ada handler yang menerima ID objek tanpa cek cabang/pemilik.
- [ ] Foto medis tidak dapat diakses tanpa sesi dan izin; URL lama tidak lagi merespons 200.
- [ ] Export PDF POS menolak `export_id` milik pengguna lain.
- [ ] Test negatif lulus: pengguna role X mendapat `403` pada endpoint yang bukan haknya, dan `404` untuk objek di luar cabangnya.
- [ ] `database/seeders/rbac.rs` tidak lagi memuat permission yang tak pernah di-query, kecuali yang sengaja dicadangkan (didokumentasikan).

## 5. Test yang wajib ditambahkan

| ID | Skenario | Harapan |
| :--- | :--- | :--- |
| SEC-01 | Resepsionis memanggil `POST /marketing/events` | `403` |
| SEC-02 | Admin ecommerce memanggil `GET /marketing/member-discounts` | `200` |
| SEC-03 | Perawat memanggil `POST /treatments/orders/{id}/complete` tanpa `treatments.execute` | `403` |
| SEC-04 | Kasir memanggil `POST /pos/invoices/{id}/void` tanpa `payments.approve` | `403` |
| SEC-05 | User cabang 01 membuka opname gudang cabang 02 | `404` |
| SEC-06 | User tanpa izin mengakses URL foto medis | `403` |
| SEC-07 | User A membuka `export_id` milik user B | `404` |
| SEC-08 | Super admin membuka rekam medis | `403` (BR-25) |

## 6. Rollback

- Perubahan permission bersifat data (seeder) + kode. Rollback kode mengembalikan gate lama; seeder yang sudah terlanjur berjalan tidak menghapus permission lama.
- Migrasi foto harus *copy-then-switch*: file lama tetap ada sampai verifikasi selesai, lalu dihapus manual setelah backup.

## 7. Dependensi & risiko

- Fase ini menyentuh banyak handler sekaligus; kerjakan per modul (marketing → ecommerce → treatments → inventory → clinical) agar review kecil.
- Perubahan permission dapat mengunci role yang selama ini longgar. Siapkan daftar role yang terdampak dan konfirmasi ke operasional sebelum deploy.
- Migrasi foto memerlukan backup dan pengujian restore sesuai [BACKUP_RESTORE.md](../../technical/BACKUP_RESTORE.md).

## 8. Hasil implementasi (8 Desember 2026)

Status: **`Teruji`**. Ringkasan per temuan:

| ID | Status | Implementasi |
| :--- | :--- | :--- |
| S1 | Selesai | Semua handler marketing memakai `marketing.manage` |
| S2 | Selesai | Semua handler ecommerce memakai `ecommerce.manage` |
| S3 | Selesai (sebagian Fase 2/3) | `treatments.execute`, `treatments.manage`, `inventory.manage`, `inventory.adjust`, `inventory.approve`, `finance.manage`, `finance.approve`, `deposits.manage` kini ditegakkan. `payments.refund`/`payments.approve`/`visits.cancel`/`invoices.create`/`reports.export` menyusul di Fase 2 & 5 karena bergantung pada servis refund/void dan export server. |
| S4 | Selesai | `inventory.opname` (tidak di-seed) diganti `inventory.adjust`/`inventory.approve` |
| S5 | Selesai | Inventory: scope gudang; Marketing/Ecommerce: scope `company_id`. HR tetap memakai `users.manage`/`roles.manage` dengan scope company. |
| S6 | Selesai | `ExportJobStatus` menyimpan `owner_id`; status/download memfilter pemilik |
| S7 | Selesai | Foto pindah ke storage privat + route ber-otorisasi `GET /clinical/photos/{photo}` |
| S8 | Selesai | `example_middleware` dihapus |
| S9 | Ditunda | Endpoint export laporan server-side masuk Fase 5 |

Bukti validasi:

- `cargo fmt --all -- --check` — lulus
- `cargo clippy --all-targets -- -D warnings` — 0 temuan
- `cargo test` — 28 test lulus, termasuk 12 test baru di `tests/security_authorization.rs`
- `npm run types:check`, `npm run check`, `npm run build` — lulus

Catatan perilaku:

- `super_admin` tidak lagi mendapat `treatments.execute`; pelaksanaan tindakan tetap milik role klinis.
- Role tanpa baris `ROLE_MATRIX` dibersihkan grant lamanya oleh seeder (idempoten).
- Fase 01 memakai salin saat dibaca. Fase 02 menggantinya dengan [perintah migrasi deployment](../../technical/SECURITY.md#foto-klinis) yang memverifikasi file privat lalu menghapus sumber publik.
