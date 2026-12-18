# Laporan Revisi & Verifikasi Halaman Login (`L-01` s/d `L-13`)

Dokumen ini mencatat hasil audit, perbaikan aplikasi, konfigurasi infrastruktur yang diperlukan, serta bukti pengujian untuk seluruh **13 temuan halaman Login (`L-01` s/d `L-13`)** berdasarkan `docs/revisions/login/MASTER_LOGIN_REVISION.md`.

---

## Ringkasan Status

| Status | Jumlah | ID Temuan |
| :--- | :---: | :--- |
| **Selesai (Kode Aplikasi & Terverifikasi)** | **9** | `L-01`, `L-02`, `L-05`, `L-07`, `L-09`, `L-10`, `L-11`, `L-12`, `L-13` |
| **Selesai di Aplikasi + Perlu Terapan di Reverse Proxy / CDN (Nginx/Cloudflare)** | **4** | `L-03` (HSTS TLS), `L-04` (deduplikasi header Nginx/Cloudflare), `L-06` (Cloudflare Rocket Loader), `L-08` (blokir HTTP `/build/manifest.json` & file sensitif di Nginx) |
| **Total Temuan Login** | **13** | `L-01` s/d `L-13` |

---

## Register Per Temuan (`L-01` s/d `L-13`)

| ID | Temuan | Status | Perubahan / Solusi | Bukti Verifikasi |
| :--- | :--- | :--- | :--- | :--- |
| **L-01** | Public Branch Data Exposure | **Selesai** | `show_login()` ([src/http/handlers/auth.rs](file:///Users/macbookair/Documents/website/klinik/rahmie/src/http/handlers/auth.rs)) kini hanya mengirim `LoginBranchOption { id, code, name }` untuk cabang aktif & tidak terhapus (tanpa `company_id`, `address`, `phone`, `email`, `timezone`). | `login_page_minimizes_branch_payload_and_sets_security_headers` (`tests/login_security.rs`) **Lulus** |
| **L-02** | Login Validation Language | **Selesai** | Pesan validasi `LoginForm` (`identifier`, `password`) di [auth.rs](file:///Users/macbookair/Documents/website/klinik/rahmie/src/http/handlers/auth.rs) dan validasi client-side di [Login.tsx](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/js/pages/auth/Login.tsx) memakai Bahasa Indonesia (`"Email atau username wajib diisi."`, `"Password wajib diisi."`). | `login_validates_in_indonesian_and_enforces_branch_authorization` (`tests/login_security.rs`) **Lulus** |
| **L-03** | Missing Security Headers | **Selesai (App) + Infra TLS** | Middleware [security_headers.rs](file:///Users/macbookair/Documents/website/klinik/rahmie/src/http/middleware/security_headers.rs) terpasang di [app.rs](file:///Users/macbookair/Documents/website/klinik/rahmie/src/app.rs) menambahkan `Referrer-Policy`, `Permissions-Policy: camera=(self), microphone=(), geolocation=()`, dan `Content-Security-Policy-Report-Only`. `Strict-Transport-Security` (`max-age=15552000`) dipasang di layer TLS Nginx/Cloudflare saat deployment HTTPS. | `login_page_minimizes_branch_payload_and_sets_security_headers` **Lulus** |
| **L-04** | Duplicate Security Headers | **Selesai (App) + Infra** | Aplikasi hanya mengandalkan `SecurityHeaders` bawaan Laravel (`X-Frame-Options: SAMEORIGIN`, `X-Content-Type-Options: nosniff`) + `apply_security_headers` tanpa `X-XSS-Protection`. Pada Nginx/Cloudflare produksi, hapus header `X-Frame-Options`/`X-Content-Type-Options`/`X-XSS-Protection` duplikat. | `assert_header` pada `tests/login_security.rs` **Lulus** |
| **L-05** | Heavy Login Background Image | **Selesai** | Gambar `clinic-interior.jpg` (**691 KB**) dikonversi ke `public/images/clinic-interior.webp` (**48 KB**, turun ~93%). Pada [auth-layout.tsx](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/js/components/layout/auth-layout.tsx), `<img>` hanya di-mount saat `matchMedia('(min-width: 1024px)')` aktif sehingga mobile mengunduh **0 byte**. | `ls -lh public/images/` + `vp build` **Lulus** |
| **L-06** | Cloudflare Rocket Loader Conflict | **Perlu Config Cloudflare** | Tidak ada konfigurasi Rocket Loader di repository aplikasi; nonaktifkan Rocket Loader via Cloudflare Page Rule / Configuration Rule untuk `/build/*` dan halaman aplikasi pada environment produksi. | Terdokumentasi untuk ops/infra |
| **L-07** | Plain English 404/405 Error Page | **Selesai** | [Error.tsx](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/js/pages/Error.tsx) sudah menggunakan Bahasa Indonesia dan menyediakan tombol kembali serta menuju dashboard/login. | `vp check`, `tsc --noEmit`, `vp build` **Lulus** |
| **L-08** | Public Build Manifest Exposure | **Perlu Rule Nginx** | Build Vite tetap menyimpan `public/build/manifest.json` untuk dibaca server dari filesystem. Di Nginx produksi, blokir akses HTTP publik ke `/build/manifest.json`, `.env`, `.git`, dan `.map` (lihat snippet di bawah). | `vp build` **Lulus** |
| **L-09** | Public Health Check Endpoint (`/up`) | **Selesai** | Endpoint `/up` di [src/app.rs](file:///Users/macbookair/Documents/website/klinik/rahmie/src/app.rs) dipertahankan untuk uptime monitoring publik dengan respons minimal tanpa credential, konfigurasi DB, env, atau stack trace. | `login_page_minimizes_branch_payload_and_sets_security_headers` (`GET /up` **200 OK**, tanpa kebocoran env/DB) **Lulus** |
| **L-10** | Page Title Flicker | **Selesai** | Menambahkan `<title inertia>Rahmie Clinic</title>` di [resources/views/app.html](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/views/app.html) sebelum `{{ inertia_head }}`. | `vp build` **Lulus** |
| **L-11** | Autofocus Not on Email/Username | **Selesai** | `autoFocus` aktif pada input `identifier` di [Login.tsx](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/js/pages/auth/Login.tsx). | `vp check`, `tsc --noEmit` **Lulus** |
| **L-12** | Password Not Cleared After Failed Login | **Selesai** | `onError: () => setData('password', '')` di [Login.tsx](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/js/pages/auth/Login.tsx) mengosongkan password saat login gagal. | `vp check`, `tsc --noEmit` **Lulus** |
| **L-13** | Branch Selection & Authorization | **Selesai** | Menghapus default tetap cabang `01` ketika terdapat banyak cabang ([Login.tsx](file:///Users/macbookair/Documents/website/klinik/rahmie/resources/js/pages/auth/Login.tsx)), menandai `Pilih Cabang *` wajib, serta memvalidasi di [auth.rs](file:///Users/macbookair/Documents/website/klinik/rahmie/src/http/handlers/auth.rs) bahwa pengguna hanya dapat memilih cabang yang diizinkan (otomatis jika hanya 1 cabang, wajib pilih jika >1 cabang, tolak jika 0 cabang aktif). | `login_validates_in_indonesian_and_enforces_branch_authorization` (`tests/login_security.rs`) **Lulus** |

---

## Konfigurasi Infrastruktur (Nginx & Cloudflare Produksi)

```nginx
# L-03: Aktifkan HSTS hanya pada server block HTTPS terverifikasi
add_header Strict-Transport-Security "max-age=15552000" always;

# L-04: Jangan duplikat X-Frame-Options / X-Content-Type-Options (sudah dikirim aplikasi)
# Pastikan tidak ada `add_header X-XSS-Protection` di Nginx/Cloudflare

# L-08: Blokir akses HTTP ke manifest build & file sensitif
location = /build/manifest.json { deny all; return 404; }
location ~* \.(env|git|log|sql|bak|map)$ { deny all; return 404; }
```
*(Untuk `L-06`, nonaktifkan Cloudflare Rocket Loader melalui Configuration Rule pada domain aplikasi agar script module Vite tidak dimodifikasi oleh proxy.)*
