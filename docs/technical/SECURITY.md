# Security Architecture

> **Status**: Implemented & Compiled — Fase 1 (Keamanan & Otorisasi) selesai
> **Terakhir diperbarui**: 8 Desember 2026

## 1. Authentication & Session Security
- **User Primary Key**: `users.id` menggunakan **UUID v7** (`table.uuid("id").primary()`), `sessions.user_id` menggunakan `table.uuid("user_id")`.
- **Login (`src/http/handlers/auth.rs`)**:
  - Mendukung login via `email` atau `username`.
  - Dilindungi rate limiting `Throttle::per_minute(5).bucket("login")` pada `POST /login`.
  - Memverifikasi `user.is_active` dan keanggotaan cabang (`user_has_branch_access`) bila cabang dipilih saat login.
  - Password dibungkus `laravel::hash::Password` agar tidak pernah tercatat di log; `User.password` dan `User.remember_token` memakai `#[serde(skip)]`.
  - `auth.login(&user)` meregenerasi session ID; `auth.logout()` membersihkan session dan `inertia.clear_history()`.

## 2. Multi-Branch Isolation & Channel Authorization
- `POST /branch-switch` (`src/http/handlers/branch_switches.rs`) memvalidasi `user_has_branch_access(user.id, input.branch_id)` di server sebelum memperbarui `active_branch_id` di session.
- `src/routes/channels.rs` memvalidasi langganan private channel `users.{user}` dan `branches.{branch}.{dashboard|reception|doctor|pharmacy|cashier|inventory}` di server.
- Setiap endpoint yang menerima ID objek memverifikasi kepemilikan/cabang. Objek di luar cabang mengembalikan **`404`**, bukan `403`, agar ID tidak dapat dipakai untuk menebak keberadaan data.

## 3. Otorisasi per Modul (Fase 1)

| Area | Kontrol |
| :--- | :--- |
| Marketing | `marketing.manage`; semua query difilter `company_id` |
| Ecommerce | `ecommerce.manage`; alokasi/order/CMS difilter `company_id`, gudang difilter per cabang |
| Treatment | `treatments.execute` untuk mulai/selesai; `treatments.manage` untuk master & tarif |
| Inventory | `inventory.view/manage/receive/transfer/adjust/approve`; scope gudang via `warehouse_ids_for_user` + `require_warehouse_access` |
| Keuangan | `finance.manage`, `finance.approve`, `deposits.manage` |
| Klinis | `medical_records.*`; `super_admin` tidak otomatis mendapat akses (BR-25) |
| POS | `payments.collect`; export PDF hanya untuk pembuatnya (`owner_id`) |

Detail matriks dan helper ada di [RBAC.md](RBAC.md).

## 4. Privasi Rekam Medis & Foto

### Foto klinis

- Unggahan JPEG, PNG, dan WebP dibatasi hingga 8 MiB setelah decode. Server memeriksa tanda pengenal format dan menulis nama yang dibuat server ke disk `local` di `storage/app/private/clinical`.
- `GET /clinical/photos/{photo}` memeriksa `medical_records.view` dan akses cabang rekam medis sebelum membaca file. Respons memakai `Cache-Control: private, no-store` dan `X-Content-Type-Options: nosniff`. Workspace juga membatasi riwayat sesuai cabang yang ditugaskan.
- Tambah dan hapus lewat endpoint foto berlaku untuk rekam medis draft. Koreksi teks setelah finalisasi memakai addendum. `image_url` membawa kunci relatif internal. Referensi lama `/uploads/clinical/...` tetap menunjuk file dengan nama yang sama di storage privat.

#### Migrasi per lingkungan

1. Blokir `/uploads/clinical/` pada proxy atau static server yang melayani direktori publik secara langsung. Untuk Laravel, rute lama mengembalikan 404. Ambil backup privat terkontrol dan hentikan penulisan sebelum migrasi.
2. Saat direktori sumber dari deployment lama masih ada, jalankan `rahmie clinical:photos-migrate` dari base path aplikasi atau `cargo run -- clinical:photos-migrate`. Jika deployment menimpa direktori publik, pindahkan folder sumber lama ke host migrasi sebelum penggantian. Container baru mengecualikan `public/uploads` dari build context. Pada migrasi Docker, mount direktori sumber lama pada path aplikasi dan volume target privat hanya selama perintah dijalankan.
3. Perintah membandingkan isi file privat dan sumber sebelum menghapus salinan publik. Jika file tujuan berbeda, perintah berhenti dengan file sumber tetap ada. Perbaiki konflik dari backup dan jalankan kembali. Kunci di database dapat tetap berformat lama. Setiap request baca hanya membuka disk privat.
4. Verifikasi semua referensi foto dapat dibuka dengan akun klinis cabang yang sah dan URL lama merespons 404. Mount volume persisten pada `/app/storage` di Docker. Sertakan `storage/app/private` bersama database dalam [prosedur backup dan restore](BACKUP_RESTORE.md).

## 5. Audit Log & Redaksi
- Tabel `audit_logs` menyimpan `actor_id`, `action`, `resource_type`, `resource_id`, `before_data`, `after_data`, dan `reason`.
- `src/actions/audit_logs.rs` meredaksi rekursif key sensitif (`password`, `password_hash`, `remember_token`, `token`, `secret`, `app_key`, `diagnosis`, `soap`) menjadi `[REDACTED]`.

## 6. Test Keamanan

`tests/security_authorization.rs` mencakup permission per modul, scope gudang lintas cabang, akses foto klinis, kepemilikan export PDF, dan BR-25. Test negatif wajib ditambah setiap kali endpoint baru dibuat.

## 7. Batasan yang masih perlu ditindaklanjuti

- Pemesanan pengaturan permission lewat UI (`/branches/permissions`) mengubah `role_permissions` secara langsung; pastikan aksesnya tetap `users.manage`/`roles.manage` dan diaudit.
- Endpoint export laporan (CSV/PDF) di halaman laporan masih dijalankan di browser; audit export server-side direncanakan pada Fase 5.
- Rate limit login berbasis bucket tunggal; pembatasan per-IP/multi-sumber perlu diukur di staging.
