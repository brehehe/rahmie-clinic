# Temuan Halaman Login — Laporan Revisi Terbaru (`L-01` s/d `L-13`)

Tanggal Pembaruan: 18/12/2026  
Referensi Uji Aplikasi: `tests/login_security.rs` (2/2 passed), `vp check`, `tsc --noEmit`, `vp build`.

## Ringkasan Status

| Status | Jumlah | ID Temuan |
| :--- | :---: | :--- |
| **Selesai (Aplikasi & Terverifikasi)** | **9** | `L-01`, `L-02`, `L-05`, `L-07`, `L-09`, `L-10`, `L-11`, `L-12`, `L-13` |
| **Selesai di Aplikasi + Perlu Konfigurasi Infra (Nginx / Cloudflare)** | **4** | `L-03` (HSTS TLS), `L-04` (hapus duplikat header di Nginx/Cloudflare), `L-06` (matikan Rocket Loader di Cloudflare), `L-08` (blokir `/build/manifest.json` di Nginx) |
| **Total** | **13** | `L-01` s/d `L-13` |

---

## Tabel Temuan Halaman Login

| ID | Temuan | Kategori | Tingkat | Lokasi | Langkah Reproduksi | Hasil Aktual (Sebelum) | Hasil Diharapkan | Rekomendasi & Realisasi Perbaikan | PIC | Status | Tanggal Selesai |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **L-01** | Data cabang dikirim lengkap ke halaman login sebelum pengguna masuk | Keamanan | Sedang | `/login` (props Inertia: `branches`) | Buka `/login`, lalu lihat sumber halaman (`script data-page`) atau tab Network. | Setiap cabang dikirim sebagai objek lengkap (`id`, `company_id`, `code`, `office_type`, alamat, telepon, email, timezone, `created_by`, `updated_by`, `deleted_by`, timestamps). | Halaman login hanya menerima `id`, `code`, dan `name` cabang aktif yang dibutuhkan dropdown. | `show_login()` di `src/http/handlers/auth.rs` kini hanya mengirim `LoginBranchOption { id, code, name }` untuk cabang aktif & tidak terhapus. Teruji di `tests/login_security.rs`. | Engineering | Selesai | 18/12/2026 |
| **L-02** | Pesan validasi berbahasa Inggris dan memakai nama field teknis | Fungsional / UX | Sedang | Form login (`identifier`, `password`) | Kosongkan semua field, klik Masuk. | Muncul `'The identifier field is required.'` dan `'The password field is required.'`. | Pesan berbahasa Indonesia sesuai label (`'Email atau username wajib diisi.'` dan `'Password wajib diisi.'`). | `LoginForm` di `src/http/handlers/auth.rs` dan validasi client-side di `resources/js/pages/auth/Login.tsx` memakai pesan Bahasa Indonesia. Teruji di `tests/login_security.rs`. | Engineering | Selesai | 18/12/2026 |
| **L-03** | Header keamanan penting tidak ada (HSTS, CSP, Permissions-Policy) | Keamanan | Sedang | Semua respons HTML | Periksa response header `/login`. | Tidak ada `Strict-Transport-Security`, `Content-Security-Policy`, dan `Permissions-Policy`. | HSTS aktif (TLS), CSP membatasi sumber skrip/style, `Permissions-Policy` mengizinkan `camera=(self)`. | Middleware `src/http/middleware/security_headers.rs` aktif di `src/app.rs` menambahkan `Referrer-Policy`, `Permissions-Policy: camera=(self), microphone=(), geolocation=()`, dan `Content-Security-Policy-Report-Only`. Teruji di `tests/login_security.rs`. HSTS dipasang di Nginx/Cloudflare saat HTTPS produksi. | Engineering / Infra | Selesai (App) · Menunggu HSTS Infra | 18/12/2026 |
| **L-04** | Header keamanan terkirim ganda | Konfigurasi | Rendah | Semua respons HTML | Periksa response header `/login`. | `X-Frame-Options` bernilai `'SAMEORIGIN, SAMEORIGIN'`, `X-Content-Type-Options` bernilai `'nosniff, nosniff'`, plus `X-XSS-Protection`. | Setiap header hanya diset sekali di satu tempat; tanpa `X-XSS-Protection`. | Pada aplikasi hanya dikirim satu kali (`assert_header` tunggal lulus di `tests/login_security.rs`). Duplikat header di Nginx/Cloudflare produksi wajib dihapus saat deploy. | Engineering / Infra | Selesai (App) · Menunggu Deduplikasi Infra | 18/12/2026 |
| **L-05** | Gambar latar login terlalu berat (708 KB) dan tetap diunduh di HP | Performa | Sedang | `/images/clinic-interior.jpg` | Buka `/login`, lihat tab Network; ulangi di ukuran layar HP (375 px). | File JPG berukuran 708 KB, dirender ganda di DOM dan tetap diunduh di HP. | Gambar di bawah 150 KB, format modern, dan tidak diunduh jika tidak tampil di HP. | Dikonversi ke `public/images/clinic-interior.webp` (48 KB) dan hanya di-mount pada layar desktop (`min-width: 1024px`) di `resources/js/layouts/auth-layout.tsx`. | Engineering | Selesai | 18/12/2026 |
| **L-06** | Cloudflare Rocket Loader bentrok dengan preload Vite: skrip diunduh dua kali | Performa | Rendah | `/login` (konsol browser) | Buka `/login`, lihat Console dan Network. | Peringatan preload ES module & unduhan skrip ganda karena Cloudflare Rocket Loader. | Setiap skrip diunduh sekali, konsol bersih. | Tidak ada setting Rocket Loader di repo; nonaktifkan **Rocket Loader** pada domain produksi di dashboard Cloudflare (`Speed > Optimization`). | Infra / DevOps | Menunggu Konfigurasi Cloudflare | — |
| **L-07** | Halaman error 404 dan 405 polos, berbahasa Inggris, tanpa jalan kembali | UX | Rendah | URL tidak dikenal & `GET /logout` | Buka URL yang tidak ada, atau buka `/logout` langsung di browser. | 404/405 polos berbahasa Inggris tanpa tombol kembali. | Halaman error bermerek Rahmie Clinic berbahasa Indonesia dengan tombol kembali ke Dashboard / Login. | `resources/js/pages/Error.tsx` sudah bermerek Rahmie Clinic, berbahasa Indonesia, dan menyediakan tombol kembali / menuju `/dashboard` atau `/login`. | Engineering | Selesai | 18/12/2026 |
| **L-08** | File manifest build terbuka publik dan memetakan seluruh modul aplikasi | Keamanan (informasi) | Rendah | `/build/manifest.json` | Buka `/build/manifest.json`. | Berisi daftar komponen/halaman internal yang bisa diakses publik. | Manifest tidak diakses publik; server membacanya langsung dari disk. | Tambahkan aturan blokir di Nginx produksi: `location = /build/manifest.json { deny all; return 404; }`. | Infra / DevOps | Menunggu Konfigurasi Nginx | — |
| **L-09** | Endpoint health check `/up` terbuka publik | Keamanan (informasi) | Rendah | `/up` | Buka `/up`. | Menandai framework yang dipakai pada endpoint health check. | Endpoint minimal tanpa kebocoran env/DB/stack trace dan dapat dibatasi IP monitoring bila perlu. | `/up` teruji mengembalikan `200 OK` minimal tanpa membocorkan `POSTGRES`/`APP_KEY`/`DATABASE_URL` (`tests/login_security.rs`). Pembatasan IP opsional di Nginx. | Engineering | Selesai | 18/12/2026 |
| **L-10** | Judul tab berubah setelah halaman dimuat | UI | Rendah | `/login` | Muat ulang `/login` dan perhatikan judul tab. | Judul awal berubah setelah JS berjalan. | Judul konsisten sejak HTML pertama. | `<title inertia>Rahmie Clinic</title>` sudah diset di `resources/views/app.html` sebelum `{{ inertia_head }}`. | Engineering | Selesai | 18/12/2026 |
| **L-11** | Kursor tidak otomatis berada di field Email/Username | UX | Rendah | Form login | Buka `/login` di desktop. | Tidak ada field yang fokus saat halaman dimuat. | Field Email/Username langsung fokus di desktop. | `autoFocus` aktif pada input `identifier` di `resources/js/pages/auth/Login.tsx`. | Engineering | Selesai | 18/12/2026 |
| **L-12** | Password tidak dikosongkan setelah login gagal | Keamanan / UX | Rendah | `Login.tsx` | Login dengan password salah. | Isi password tetap tertinggal di form setelah gagal. | Field password dikosongkan setelah gagal. | `onError: () => setData('password', '')` di `resources/js/pages/auth/Login.tsx` mengosongkan password saat gagal. | Engineering | Selesai | 18/12/2026 |
| **L-13** | Pilih Cabang tidak ditandai wajib dan default selalu cabang 01 | UX | Rendah | Field Pilih Cabang | Buka `/login` dan lihat dropdown cabang. | Dropdown selalu otomatis memilih `01 Cerme`. | Cabang wajib dipilih saat lebih dari 1 cabang, atau otomatis jika hanya 1, dan backend memvalidasi akses cabang. | `Login.tsx` menandai field wajib & tidak memaksa default cabang `01` bila multi-cabang; `auth.rs` memvalidasi hak akses cabang akun (`tests/login_security.rs` lulus). | Engineering | Selesai | 18/12/2026 |

---

## Checklist Konfigurasi Infrastruktur Produksi (Nginx & Cloudflare)

```nginx
# L-03: Aktifkan HSTS pada server block HTTPS terverifikasi
add_header Strict-Transport-Security "max-age=15552000" always;

# L-04: Hapus duplikat header X-Frame-Options, X-Content-Type-Options, X-XSS-Protection di Nginx/Cloudflare
# (Sudah dikirim 1x oleh middleware aplikasi)

# L-08: Blokir akses HTTP publik ke manifest build & file sensitif
location = /build/manifest.json { deny all; return 404; }
location ~* \.(env|git|log|sql|bak|map)$ { deny all; return 404; }
```

- **Cloudflare (`L-06`):** Nonaktifkan **Rocket Loader** (`Speed > Optimization`) untuk domain aplikasi agar module preload Vite tidak terduplikasi.
