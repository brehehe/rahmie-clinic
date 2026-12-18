# MASTER EXECUTION PROMPT
## RAHMIE CLINIC — LOGIN, AUTHENTICATION, SECURITY & PERFORMANCE REVISION

**Version:** 1.0  
**Project:** Rahmie Clinic  
**Document Type:** Official Revision & Quality Assurance Specification  
**Scope:** L-01 sampai L-13  
**Execution Mode:** Audit, Analyze, Implement, Validate, Test & Verify  
**Priority:** Security, Data Integrity, Authentication, Performance & User Experience

---

## 1. ROLE & RESPONSIBILITY

Bertindak sebagai tim engineering profesional yang terdiri dari:

- Principal Software Architect.
- Senior Laravel Engineer.
- Senior React & Inertia.js Engineer.
- TypeScript Engineer.
- Application Security Engineer.
- Authentication & Authorization Specialist.
- Database Engineer.
- DevOps & Infrastructure Engineer.
- UI/UX Engineer.
- Performance Engineer.
- Quality Assurance Engineer.

Lakukan analisis, perbaikan, pengujian dan dokumentasi secara menyeluruh terhadap sistem login Rahmie Clinic.

Jangan hanya memperbaiki gejala permasalahan. Identifikasi dan selesaikan akar masalah dengan tetap mempertahankan seluruh fungsi bisnis aplikasi yang sudah berjalan.

---

## 2. SINGLE SOURCE OF TRUTH

Baca dan pahami seluruh dokumen revisi halaman login yang diberikan, termasuk temuan L-01 sampai L-13.

Periksa juga apabila tersedia:

- AGENTS.md.
- CLAUDE.md.
- GEMINI.md.
- SKILL.md.
- Dokumentasi arsitektur aplikasi.
- Master Blueprint.
- Master Technical Prompt.
- Master UI/UX Prompt.
- Dokumen revisi aplikasi setelah login A-01 sampai A-26.
- Dokumentasi database.
- Dokumentasi deployment.
- Konfigurasi environment.

Gunakan dokumen existing sebagai referensi utama.

Jangan mengubah arsitektur, framework, database, atau teknologi existing tanpa alasan teknis yang jelas dan persetujuan yang diperlukan.

Apabila dokumen tidak sesuai dengan implementasi aktual, dokumentasikan perbedaannya sebelum melakukan perubahan.

---

## 3. MANDATORY REPOSITORY AUDIT

Sebelum melakukan implementasi, periksa:

### 3.1 Backend

- routes/web.php.
- routes/auth.php apabila tersedia.
- bootstrap/app.php.
- config/app.php.
- config/auth.php.
- config/session.php.
- config/cache.php.
- Authentication controller.
- Login FormRequest.
- Authentication service.
- Authorization policy.
- Middleware.
- Exception handler.
- Model User.
- Model Branch.
- Model Company.
- Relasi user, role, permission, company dan branch.
- Migration dan database constraint.
- Inertia shared props.
- API Resource dan serialization.
- Authentication event dan audit log.

### 3.2 Frontend

- Login.tsx atau komponen login aktual.
- Error.tsx.
- Authentication layout.
- Input component.
- Select dan dropdown component.
- Password input.
- Form validation component.
- Toast dan notification component.
- Loading state.
- Responsive layout.
- Vite configuration.
- Asset loading.
- Page title dan metadata.
- Accessibility implementation.

### 3.3 Infrastructure

- Nginx configuration.
- PHP-FPM configuration.
- HTTPS dan SSL/TLS.
- Cloudflare configuration.
- Rocket Loader.
- Cache policy.
- Security response headers.
- Reverse proxy.
- Trusted proxies.
- Session storage.
- Redis apabila digunakan.
- Health check endpoint.
- Build directory.
- Public directory.
- File permission.

Jangan mengasumsikan seluruh file tersebut tersedia. Temukan struktur aktual repository terlebih dahulu.

---

## 4. NON-NEGOTIABLE ENGINEERING RULES

1. Jangan menghapus fitur existing.
2. Jangan menghapus data pengguna.
3. Jangan menjalankan migrate:fresh atau db:wipe pada database existing.
4. Jangan melakukan hardcode company_id, branch_id, role_id atau user_id.
5. Jangan mengandalkan validasi frontend sebagai satu-satunya perlindungan.
6. Jangan menonaktifkan CSRF untuk memperbaiki masalah login.
7. Jangan menonaktifkan authentication atau authorization middleware.
8. Jangan memberikan akses seluruh cabang kepada semua pengguna.
9. Jangan menyimpan password, token atau session identifier di localStorage.
10. Jangan menampilkan password, token, cookie atau credential pada log.
11. Jangan mengubah HTTP 403, 404, 405, 422 atau 500 menjadi respons sukses palsu.
12. Jangan menambahkan library baru apabila fungsi existing sudah mencukupi.
13. Jangan mengubah desain secara keseluruhan apabila revisi hanya membutuhkan perbaikan komponen.
14. Jangan mengklaim perbaikan berhasil tanpa bukti pengujian.
15. Jangan melakukan deployment production tanpa persetujuan.
16. Jangan mengubah konfigurasi Cloudflare atau server production tanpa otorisasi.
17. Jangan menandai pekerjaan selesai apabila terdapat pengujian wajib yang gagal.
18. Jangan menyembunyikan error hanya untuk membuat konsol terlihat bersih.

---

# 5. EXECUTION ROADMAP

Laksanakan pekerjaan secara bertahap.

| Phase | Scope | Temuan |
|---|---|---|
| Phase 00 | Audit, baseline dan reproduksi | L-01–L-13 |
| Phase 01 | Authentication, branch security dan data exposure | L-01, L-12, L-13 |
| Phase 02 | Security headers dan infrastructure | L-03, L-04, L-08, L-09 |
| Phase 03 | Form validation dan localization | L-02 |
| Phase 04 | Performance dan asset optimization | L-05, L-06 |
| Phase 05 | Error handling dan user experience | L-07, L-10, L-11 |
| Phase 06 | Cross-module regression testing | Seluruh modul terkait |
| Phase 07 | Final verification dan release readiness | L-01–L-13 |

Setiap phase wajib memiliki:

- Root cause analysis.
- Implementation plan.
- Daftar file terdampak.
- Risiko perubahan.
- Acceptance criteria.
- Automated testing.
- Manual verification.
- Bukti pengujian.
- Status penyelesaian.

Jangan melanjutkan pekerjaan yang bergantung pada phase sebelumnya apabila phase tersebut belum memenuhi acceptance criteria.

---

# PHASE 00 — BASELINE AUDIT & REPRODUCTION

Sebelum mengubah kode:

- Periksa git status dan perubahan existing.
- Jangan menimpa pekerjaan developer lain.
- Identifikasi framework dan versi dependency aktual.
- Identifikasi environment pengujian.
- Periksa konfigurasi authentication.
- Petakan seluruh alur login.
- Petakan relasi pengguna dan cabang.
- Reproduksi seluruh 13 temuan.
- Dokumentasikan response status, response header dan payload.
- Periksa browser console dan network request.
- Catat ukuran asset login.
- Catat performa desktop dan mobile.
- Periksa kemungkinan dampak terhadap modul klinis.

Buat laporan baseline untuk membandingkan kondisi sebelum dan sesudah revisi.

Jika temuan tidak dapat direproduksi, gunakan status Cannot Reproduce disertai alasan dan bukti. Jangan langsung menutup temuan.

---

# PHASE 01 — AUTHENTICATION & BRANCH SECURITY

## L-01 — Public Branch Data Exposure

**Severity sumber:** Medium  
**Kategori:** Security & Data Exposure

### Permasalahan

Halaman login mengirimkan objek cabang secara lengkap melalui Inertia props sebelum pengguna melakukan autentikasi.

Data internal yang tidak diperlukan ikut terekspos.

### Instruksi perbaikan

- Audit seluruh public Inertia props.
- Audit shared props dari middleware.
- Terapkan prinsip data minimization.
- Gunakan explicit field allowlist.
- Kirim hanya identifier dan nama cabang apabila dropdown publik memang diperlukan.
- Jangan mengirim company_id, alamat, telepon, email, timezone, audit fields dan metadata internal.
- Filter cabang aktif.
- Jangan menampilkan cabang yang telah dihapus atau dinonaktifkan.
- Gunakan DTO, API Resource atau explicit serialization sesuai arsitektur existing.
- Periksa kemungkinan kebocoran data melalui endpoint publik lainnya.
- Evaluasi apakah pemilihan cabang dapat dilakukan setelah autentikasi untuk mengurangi public exposure.

### Acceptance criteria

- [ ] Public login payload hanya berisi data yang diperlukan.
- [ ] Tidak ada metadata internal cabang yang tidak diperlukan.
- [ ] Cabang nonaktif tidak tersedia.
- [ ] Tidak ada data pasien atau pengguna dalam public props.
- [ ] Login tetap berfungsi.
- [ ] Authorization cabang tetap divalidasi server-side.

### Test cases

- Guest membuka halaman login.
- Guest memeriksa HTML dan Inertia payload.
- Cabang nonaktif tidak muncul.
- Cabang terhapus tidak muncul.
- Manipulasi branch_id melalui request.
- Pemeriksaan seluruh shared props.

---

## L-12 — Password Reset After Failed Login

**Severity sumber:** Low  
**Kategori:** Security & UX

### Instruksi perbaikan

- Kosongkan field password setelah autentikasi gagal.
- Pertahankan identifier apabila sesuai kebutuhan UX.
- Jangan menyimpan password pada localStorage, sessionStorage atau cookie.
- Jangan mengirim password kembali melalui flash data.
- Jangan mencatat password pada application log.
- Pastikan loading state berhenti setelah request selesai.
- Cegah double submission.
- Pastikan password visibility kembali ke kondisi aman.
- Pertahankan dukungan password manager dan autocomplete yang sesuai.

### Acceptance criteria

- [ ] Password kosong setelah login gagal.
- [ ] Password tidak tersimpan pada browser storage.
- [ ] Password tidak muncul pada response payload.
- [ ] Password tidak tercatat dalam log.
- [ ] Pengguna dapat mencoba login kembali.
- [ ] Tidak terjadi duplicate request.

---

## L-13 — Branch Selection & Authorization

**Severity sumber:** Low  
**Kategori:** UX & Authorization

Perlakukan kemungkinan akses lintas cabang sebagai risiko keamanan yang harus diperiksa secara khusus, terlepas dari severity awal.

### Instruksi perbaikan

Audit hubungan:

- User.
- Company.
- Branch.
- Role.
- Permission.
- Active branch context.
- Session.

Jangan menggunakan cabang 01 sebagai default tetap untuk seluruh pengguna.

Implementasikan aturan berikut:

- Cabang wajib dipilih apabila dibutuhkan oleh proses login.
- Branch ID harus valid.
- Cabang harus aktif.
- Cabang harus berada dalam cakupan perusahaan yang diizinkan.
- Pengguna harus memiliki akses terhadap cabang tersebut.
- Cabang terakhir hanya boleh digunakan apabila masih diizinkan.
- Pengguna dengan satu cabang dapat diarahkan otomatis setelah otorisasi.
- Pengguna dengan beberapa cabang hanya dapat memilih cabang yang diizinkan.
- Pengguna tanpa cabang ditangani sesuai aturan bisnis.
- Super Admin mengikuti kebijakan akses yang sudah disetujui.
- Session branch context hanya ditetapkan setelah authorization berhasil.
- Session lama harus ditangani ketika permission cabang dicabut.

Jangan membuka endpoint publik yang dapat digunakan untuk mengetahui daftar cabang milik akun tertentu sebelum autentikasi.

### Filter branch

Pastikan filter mempertimbangkan:

- Active company.
- Active branch.
- User branch membership.
- Role.
- Permission.
- Status aktif.
- Soft delete.
- Tenant isolation.

### Test matrix

| Scenario | Expected result |
|---|---|
| User cabang 01 memilih cabang 01 | Berhasil |
| User cabang 01 memilih cabang 02 tanpa izin | Ditolak |
| User memiliki akses beberapa cabang | Hanya cabang yang diizinkan |
| Branch ID palsu | Ditolak |
| Cabang nonaktif | Ditolak |
| Cabang berbeda perusahaan tanpa izin | Ditolak |
| Cabang terakhir sudah tidak diizinkan | Tidak digunakan |
| Request tanpa branch yang diwajibkan | Validation error |
| Manipulasi branch melalui request | Ditolak |
| Session branch tidak valid | Session ditangani secara aman |

### Acceptance criteria

- [ ] Tidak ada hardcode default cabang 01.
- [ ] Tidak ada unauthorized cross-branch access.
- [ ] Tidak ada unauthorized cross-company access.
- [ ] Branch authorization berjalan di backend.
- [ ] Branch context konsisten setelah login.
- [ ] Filter seluruh modul mengikuti branch context yang sah.

---

# PHASE 02 — SECURITY HEADERS & INFRASTRUCTURE

## L-03 — Missing Security Headers

**Severity sumber:** Medium  
**Kategori:** Infrastructure Security

Audit dan implementasikan security headers sesuai kebutuhan aplikasi.

| Header | Target |
|---|---|
| Strict-Transport-Security | HTTPS production yang sudah diverifikasi |
| Content-Security-Policy | Sumber resource yang diizinkan |
| Permissions-Policy | Pembatasan browser permission |
| X-Content-Type-Options | nosniff |
| Referrer-Policy | Kebijakan referer yang sesuai |
| X-Frame-Options | Sesuai kebutuhan framing |
| CSP frame-ancestors | Pembatasan embedding |

### HSTS

- Pastikan HTTPS berfungsi dengan benar.
- Gunakan target max-age minimal 15552000 detik setelah kesiapan HTTPS diverifikasi.
- Jangan mengaktifkan includeSubDomains sebelum seluruh subdomain diperiksa.
- Jangan mengaktifkan preload tanpa persetujuan dan verifikasi persyaratan.

### Content Security Policy

Mulai dengan Content-Security-Policy-Report-Only.

Audit kebutuhan:

- Vite.
- Inertia.js.
- JavaScript.
- Stylesheet.
- Font.
- Image.
- API connection.
- WebSocket.
- Camera.
- File preview.
- PDF.
- Third-party integration.

Gunakan nonce atau hash apabila diperlukan dan didukung arsitektur.

Hindari unsafe-inline dan unsafe-eval apabila memungkinkan.

Jangan mengaktifkan enforcement sebelum seluruh modul terkait lulus pengujian.

### Permissions Policy

Perhatikan bahwa Rahmie Clinic memiliki kebutuhan kamera pada modul klinis, termasuk ClinicalCameraModal apabila tersedia.

Evaluasi kebijakan:

- camera=(self)
- microphone=()
- geolocation=()

Sesuaikan dengan kebutuhan aktual aplikasi. Jangan memblokir fitur yang memang dibutuhkan.

### Acceptance criteria

- [ ] Security headers terpasang dengan benar.
- [ ] Tidak ada CSP violation yang memblokir fitur sah.
- [ ] Login berfungsi.
- [ ] Kamera klinis berfungsi.
- [ ] Upload dan preview dokumen berfungsi.
- [ ] Asset Vite berhasil dimuat.
- [ ] HTTPS production tervalidasi.

---

## L-04 — Duplicate Security Headers

### Instruksi perbaikan

Identifikasi sumber header dari:

- Cloudflare.
- Nginx.
- Laravel middleware.
- Reverse proxy.
- Infrastructure configuration.

Tentukan satu sumber konfigurasi yang bertanggung jawab untuk setiap header.

Hilangkan duplikasi seperti:

- SAMEORIGIN, SAMEORIGIN.
- nosniff, nosniff.

Hapus atau nonaktifkan X-XSS-Protection yang sudah usang sesuai kebijakan browser modern.

Periksa response normal, redirect, validation error dan error page.

### Acceptance criteria

- [ ] Tidak ada header keamanan yang terduplikasi secara tidak sengaja.
- [ ] Header konsisten pada response yang relevan.
- [ ] Tidak ada konflik Cloudflare, Nginx dan Laravel.
- [ ] Security policy terdokumentasi.

---

## L-08 — Public Build Manifest Exposure

### Instruksi perbaikan

- Audit akses publik terhadap /build/manifest.json.
- Pastikan Laravel tetap dapat membaca manifest dari filesystem.
- Batasi akses HTTP apabila manifest tidak dibutuhkan browser.
- Audit kemungkinan manifest lain dan source map yang terekspos.
- Pastikan file JavaScript dan CSS yang dibutuhkan tetap tersedia.
- Jangan menganggap penyembunyian manifest sebagai pengganti authorization.
- Jangan menyimpan secret dalam frontend build.

Audit juga akses publik terhadap file sensitif yang relevan, seperti:

- .env.
- .git.
- Log.
- Database backup.
- Configuration backup.
- Development artifact.

Lakukan pemeriksaan hanya pada environment yang diotorisasi.

### Acceptance criteria

- [ ] Manifest tidak dapat diakses publik apabila tidak dibutuhkan.
- [ ] File sensitif tidak terekspos.
- [ ] Build frontend tetap berjalan.
- [ ] Login dan dashboard tetap berfungsi.

---

## L-09 — Public Health Check Endpoint

### Instruksi perbaikan

Audit penggunaan endpoint /up.

Identifikasi:

- Uptime monitoring.
- Load balancer.
- Deployment health check.
- Infrastructure monitoring.
- External monitoring service.

Apabila endpoint hanya digunakan internal, batasi akses berdasarkan mekanisme yang sesuai.

Apabila endpoint dibutuhkan monitoring publik, pertahankan respons minimal tanpa informasi sensitif.

Jangan menampilkan:

- Credential.
- Database configuration.
- Environment variable.
- Internal stack trace.
- Server detail yang tidak diperlukan.

### Acceptance criteria

- [ ] Health check tidak membocorkan data sensitif.
- [ ] Monitoring tetap berjalan.
- [ ] Pembatasan akses tidak mengganggu deployment.
- [ ] Keputusan public atau private terdokumentasi.

---

# PHASE 03 — VALIDATION & LOCALIZATION

## L-02 — Login Validation Language

### Instruksi perbaikan

Gunakan Bahasa Indonesia secara konsisten.

Petakan nama field teknis menjadi label yang dipahami pengguna.

| Field | Label |
|---|---|
| identifier | Email / Username |
| password | Password |
| branch_id | Cabang |
| remember | Ingat saya |

### Validation matrix

| Kondisi | Expected result |
|---|---|
| Identifier kosong | Email / Username wajib diisi. |
| Password kosong | Password wajib diisi. |
| Cabang kosong ketika diwajibkan | Silakan pilih cabang. |
| Credential salah | Email / Username atau password tidak sesuai. |
| Branch tidak diizinkan | Login ditolak secara aman. |
| Request tidak valid | Pesan validasi yang jelas. |
| Terlalu banyak percobaan | Pesan pembatasan login. |
| Server gagal | Pesan gangguan sistem tanpa detail internal. |

### Backend validation

- Required validation.
- Data type validation.
- Maximum length sesuai schema.
- Identifier normalization sesuai aturan existing.
- Branch existence validation.
- Branch authorization.
- Active account validation.
- Login throttling.
- CSRF validation.

Jangan menerapkan validasi format email secara mutlak apabila sistem juga menerima username.

Jangan mengubah atau melakukan trim terhadap password secara otomatis.

Gunakan pesan autentikasi yang tidak mempermudah account enumeration.

### Frontend validation

- Field-level error.
- Required indicator.
- Accessible error message.
- Loading state.
- Disabled submit ketika request berjalan.
- Focus management.
- Keyboard submission.
- Error summary apabila diperlukan.

### Acceptance criteria

- [ ] Tidak ada pesan validasi teknis berbahasa Inggris.
- [ ] Pesan sesuai label input.
- [ ] Backend menolak request invalid.
- [ ] Frontend menampilkan pesan secara jelas.
- [ ] Tidak ada account enumeration yang tidak diperlukan.
- [ ] Tidak ada sukses palsu ketika login gagal.

---

# PHASE 04 — PERFORMANCE OPTIMIZATION

## L-05 — Heavy Login Background Image

### Kondisi awal dari laporan

- Asset: /images/clinic-interior.jpg.
- Resolusi: 1376 × 768.
- Ukuran: sekitar 708 KB.
- Gambar dimuat lebih dari sekali dalam DOM.
- Gambar tetap diunduh pada mobile meskipun tidak ditampilkan.

### Instruksi perbaikan

- Audit penggunaan asset.
- Konversi ke WebP atau AVIF.
- Pertahankan kualitas visual.
- Target ukuran asset di bawah 150 KB.
- Gunakan responsive image apabila diperlukan.
- Gunakan srcset dan sizes yang sesuai.
- Hindari duplicate DOM.
- Jangan mengunduh gambar pada breakpoint yang tidak membutuhkannya.
- Hindari layout shift.
- Jangan melakukan lazy loading terhadap gambar LCP apabila justru memperlambat halaman.
- Gunakan caching asset yang sesuai.
- Pertahankan branding Rahmie Clinic.

### Responsive verification

Uji pada viewport:

- 320 px.
- 375 px.
- 390 px.
- 430 px.
- 768 px.
- 1024 px.
- 1280 px.
- 1440 px.
- 1920 px.

### Performance targets

| Metric | Target |
|---|---|
| Background asset | Di bawah 150 KB |
| Duplicate image download | 0 |
| Hidden mobile image download | 0 |
| LCP | Maksimal 2,5 detik |
| CLS | Maksimal 0,1 |
| INP | Maksimal 200 ms |

Target Core Web Vitals merupakan sasaran kualitas tambahan. Ukur menggunakan metode dan kondisi yang terdokumentasi; jangan mengklaim hasil lapangan berdasarkan satu pengujian lokal.

### Acceptance criteria

- [ ] Ukuran asset berkurang.
- [ ] Tidak ada duplicate download.
- [ ] Mobile tidak mengunduh gambar yang tidak diperlukan.
- [ ] Kualitas visual tetap baik.
- [ ] Layout tidak mengalami regresi.

---

## L-06 — Cloudflare Rocket Loader & Vite Conflict

### Instruksi perbaikan

Audit:

- Vite modulepreload.
- ES module.
- crossorigin attribute.
- Script loading.
- Cloudflare Rocket Loader.
- Cache policy.
- Build manifest.
- Dynamic import.
- Inertia navigation.

Identifikasi penyebab:

- credentials mode does not match.
- Preloaded resource tidak digunakan.
- ERR_ABORTED.
- Duplicate app.js request.
- Duplicate Login.js request.

Apabila Rocket Loader terbukti menyebabkan konflik, rekomendasikan penonaktifan atau pengecualian yang sesuai.

Jangan mengubah Cloudflare production tanpa persetujuan.

Jangan menghapus modulepreload tanpa analisis performa.

### Acceptance criteria

- [ ] Tidak ada duplicate transfer JavaScript yang tidak diperlukan.
- [ ] Tidak ada preload credentials mismatch.
- [ ] Tidak ada error JavaScript terkait revisi.
- [ ] Dynamic import tetap berjalan.
- [ ] Production build berhasil.
- [ ] Login dan navigasi Inertia berfungsi.

---

# PHASE 05 — ERROR HANDLING & UI/UX

## L-07 — Custom Error Pages

Buat error handling yang konsisten dengan identitas Rahmie Clinic.

| HTTP status | Pesan |
|---|---|
| 401 | Silakan masuk terlebih dahulu. |
| 403 | Anda tidak memiliki akses ke halaman ini. |
| 404 | Halaman tidak ditemukan. |
| 405 | Metode permintaan tidak diizinkan. |
| 419 | Sesi Anda telah berakhir. |
| 422 | Data yang dimasukkan belum sesuai. |
| 429 | Terlalu banyak permintaan. |
| 500 | Terjadi gangguan pada sistem. |
| 503 | Sistem sedang tidak tersedia. |

Untuk 422, prioritaskan pesan pada form apabila sesuai kontrak request.

### UI requirements

- Logo Rahmie Clinic.
- Bahasa Indonesia.
- Pesan yang mudah dipahami.
- Tombol kembali.
- Tombol menuju login atau dashboard sesuai authentication state.
- Responsive layout.
- Keyboard accessibility.
- Tidak menampilkan stack trace pada production.

### Logout handling

- Logout aktual tetap menggunakan metode yang aman, seperti POST dengan CSRF.
- GET /logout tidak boleh menghapus session pengguna.
- Jika diperlukan, tangani GET /logout melalui halaman informatif atau redirect yang aman.
- Pertahankan status HTTP yang benar sesuai jenis response.

### Acceptance criteria

- [ ] Error page sesuai branding.
- [ ] Guest diarahkan ke tujuan yang tepat.
- [ ] Authenticated user dapat kembali ke dashboard.
- [ ] Tidak ada redirect loop.
- [ ] Tidak ada stack trace pada production.
- [ ] GET request tidak melakukan logout.
- [ ] Error tidak dikonversi menjadi sukses palsu.

---

## L-10 — Initial Page Title

Pastikan judul halaman sudah konsisten sejak initial HTML response.

Target:

Masuk ke Dashboard — Rahmie Clinic

Periksa:

- Root HTML template.
- Inertia Head.
- Server-rendered metadata.
- Page title configuration.

Gunakan pendekatan existing yang paling sederhana. Jangan menambahkan SSR hanya untuk memperbaiki judul halaman apabila tidak diperlukan.

### Acceptance criteria

- [ ] Judul initial HTML benar.
- [ ] Judul setelah hydration konsisten.
- [ ] Tidak ada title flicker yang tidak diperlukan.
- [ ] Judul halaman lain tidak mengalami regresi.

---

## L-11 — Login Autofocus

### Instruksi perbaikan

- Fokuskan field Email / Username pada desktop apabila sesuai.
- Hindari autofocus yang membuka keyboard mobile secara tidak diinginkan.
- Pastikan tab order logis.
- Pastikan focus indicator terlihat.
- Pastikan screen reader dapat membaca label.
- Pastikan tombol password visibility dapat digunakan melalui keyboard.
- Fokuskan field error pertama apabila validasi gagal dan sesuai kebutuhan aksesibilitas.

### Acceptance criteria

- [ ] Autofocus desktop berjalan.
- [ ] Keyboard mobile tidak muncul tanpa kebutuhan.
- [ ] Tab navigation berjalan.
- [ ] Screen reader membaca label dengan benar.
- [ ] Tidak ada focus trap.

---

# 6. ADDITIONAL AUTHENTICATION SECURITY AUDIT

Bagian berikut merupakan pemeriksaan preventif tambahan, bukan klaim bahwa kerentanan tersebut sudah ditemukan.

## 6.1 Authentication

Periksa:

- Password hashing.
- Login rate limiting.
- Brute-force protection.
- Account enumeration.
- Session fixation.
- Session regeneration setelah login.
- Session invalidation setelah logout.
- Remember me.
- Disabled account.
- Deleted account.
- Password reset flow apabila tersedia.
- MFA apabila sudah tersedia.

## 6.2 Session & Cookie

Periksa:

- HttpOnly.
- Secure pada HTTPS production.
- SameSite sesuai kebutuhan.
- Session lifetime.
- Session storage.
- Cookie domain.
- CSRF token.
- Session expiration.
- Trusted proxy.
- HTTPS detection.

Jangan mengubah konfigurasi session tanpa menguji dampaknya terhadap login, logout, multi-tab dan deployment.

## 6.3 Authorization

Periksa:

- Guest middleware.
- Auth middleware.
- Role middleware.
- Permission middleware.
- Policy.
- Company isolation.
- Branch isolation.
- Direct URL access.
- IDOR.
- Request manipulation.
- Session branch manipulation.

Pastikan frontend visibility bukan satu-satunya mekanisme authorization.

## 6.4 Sensitive Data

Pastikan tidak ada data sensitif yang tidak diperlukan pada:

- HTML.
- Inertia props.
- JavaScript bundle.
- Browser storage.
- Network response.
- Error response.
- Application log.
- Public directory.
- Debug output.

---

# 7. GLOBAL FILTER & DATA SCOPE VERIFICATION

Periksa dampak authentication dan active branch terhadap seluruh modul setelah login.

| Filter | Ketentuan |
|---|---|
| Company | Berdasarkan perusahaan yang diizinkan |
| Branch | Berdasarkan cabang aktif dan permission |
| Warehouse | Berdasarkan relasi cabang yang sah |
| User | Berdasarkan role dan akses |
| Doctor | Berdasarkan role, cabang dan status |
| Employee | Berdasarkan company dan branch |
| Patient | Berdasarkan kebijakan akses data pasien |
| Status | Berdasarkan enum yang valid |
| Active record | Sesuai aturan bisnis |
| Soft delete | Tidak tampil tanpa izin khusus |
| Search | Tidak membocorkan data lintas scope |
| Pagination | Mengikuti filter dan authorization |
| Export | Mengikuti filter dan authorization |
| Dashboard | Mengikuti branch context yang sah |

Periksa konsistensi antara:

- Dropdown.
- Data table.
- Summary card.
- Dashboard.
- Report.
- Search result.
- Export.
- Detail page.
- API endpoint.

Jangan mengubah filter global secara membabi buta. Identifikasi kebutuhan akses setiap modul dan aturan bisnis yang berlaku.

---

# 8. UI/UX QUALITY STANDARD

Pertahankan identitas visual Rahmie Clinic.

Gunakan prinsip:

- Professional healthcare interface.
- Clean visual hierarchy.
- Consistent spacing.
- Consistent typography.
- Responsive layout.
- Accessible contrast.
- Clear form labels.
- Predictable interaction.
- Minimal visual distraction.
- Consistent component usage.

Hindari:

- AI-generated visual clutter.
- Gradient berlebihan.
- Shadow berlebihan.
- Card yang tidak diperlukan.
- Animasi berlebihan.
- Perubahan branding tanpa persetujuan.
- Komponen baru yang menduplikasi design system.

Apabila tersedia di environment, baca dan gunakan agent skills:

- Impeccable.
- Baseline UI.
- Gemini Frontend Design.
- UI/UX Pro Max.
- Accessibility skills.
- Laravel security skills.
- Frontend performance skills.

Referensi:

- https://uupm.cc/
- https://impeccable.style/
- https://www.ui-skills.com/skills/ibelick/baseline-ui
- https://www.skills.sh/google-gemini/demolab/gemini-frontend-design

Periksa keberadaan dan instruksi skill aktual sebelum menggunakannya. Jangan mengklaim skill telah digunakan apabila tidak tersedia.

---

# 9. MANDATORY TESTING STRATEGY

## 9.1 Positive Testing

- Login menggunakan email yang valid.
- Login menggunakan username yang valid.
- Login dengan cabang yang diizinkan.
- Login pengguna dengan satu cabang.
- Login pengguna dengan beberapa cabang.
- Remember me apabila tersedia.
- Logout.
- Login ulang setelah logout.
- Navigasi dashboard setelah login.

## 9.2 Negative Testing

- Identifier kosong.
- Password kosong.
- Credential salah.
- Identifier tidak terdaftar.
- Account nonaktif.
- Account terhapus.
- Branch ID palsu.
- Cabang nonaktif.
- Cabang tanpa permission.
- Company tanpa permission.
- CSRF token invalid.
- Session invalid.
- Request tanpa field wajib.
- Input dengan tipe data tidak sesuai.
- Request dengan parameter tambahan yang tidak diizinkan.

## 9.3 Boundary Testing

- Panjang identifier minimum dan maksimum.
- Panjang password sesuai aturan existing.
- Input melebihi batas schema.
- Karakter Unicode.
- Whitespace pada identifier.
- Password dengan karakter khusus.
- Branch ID invalid.
- Request berulang.
- Session mendekati expiration.

## 9.4 Security Testing

- Unauthorized route access.
- Cross-company access.
- Cross-branch access.
- Session fixation.
- CSRF.
- Account enumeration.
- Rate limiting.
- Open redirect.
- XSS prevention.
- Sensitive data exposure.
- Cookie security.
- Security headers.
- Public file exposure.

Gunakan environment pengujian yang diotorisasi dan data sintetis.

## 9.5 Performance Testing

- Cold cache.
- Warm cache.
- Desktop.
- Mobile.
- Slow network.
- Asset size.
- JavaScript request count.
- Duplicate request.
- LCP.
- CLS.
- INP atau pengukuran interaksi yang sesuai.
- Browser console.

## 9.6 Browser Compatibility

Uji apabila environment tersedia:

- Google Chrome.
- Microsoft Edge.
- Mozilla Firefox.
- Safari macOS.
- Safari iOS.
- Chrome Android.

Jika browser tidak tersedia, tandai Not Tested, bukan Passed.

## 9.7 Regression Testing

Pastikan revisi tidak merusak:

- Dashboard.
- Pendaftaran pasien.
- Booking.
- Antrean.
- Pemeriksaan dokter.
- ClinicalCameraModal.
- Upload dokumen.
- Resep.
- Apotek.
- Kasir.
- Pembelian.
- Persediaan.
- Keuangan.
- Marketing.
- E-commerce.
- Laporan.
- Export.
- User management.
- Role dan permission.
- Branch switching.

Fokuskan regression testing pada modul yang terdampak perubahan authentication, session, CSP, asset loading dan active branch.

---

# 10. AUTOMATED TEST REQUIREMENTS

Gunakan testing framework yang sudah tersedia dalam repository.

Periksa dukungan:

- PHPUnit.
- Pest.
- Laravel Feature Test.
- Unit Test.
- Vitest.
- React Testing Library.
- Playwright.
- Browser testing.

Buat atau perbarui test sesuai struktur existing.

Contoh pengelompokan test:

- LoginValidationTest.
- LoginAuthenticationTest.
- LoginBranchAuthorizationTest.
- PublicLoginDataExposureTest.
- LoginRateLimitTest.
- SessionSecurityTest.
- SecurityHeadersTest.
- LogoutTest.
- ErrorPageTest.
- LoginResponsiveTest.

Nama file dapat disesuaikan dengan konvensi repository.

Jangan memasang seluruh testing framework sekaligus apabila tidak diperlukan.

Jalankan test yang relevan pada setiap phase, kemudian jalankan regression suite sebelum finalisasi.

---

# 11. OFFICIAL REVISION REGISTER

Gunakan register berikut untuk monitoring.

| ID | Temuan | Severity sumber | Status awal |
|---|---|---|---|
| L-01 | Public branch data exposure | Medium | Open |
| L-02 | Validation localization | Medium | Open |
| L-03 | Missing security headers | Medium | Open |
| L-04 | Duplicate security headers | Low | Open |
| L-05 | Heavy login background image | Medium | Open |
| L-06 | Rocket Loader dan Vite conflict | Low | Open |
| L-07 | Error page 404 dan 405 | Low | Open |
| L-08 | Public build manifest | Low | Open |
| L-09 | Public health check | Low | Open |
| L-10 | Initial page title | Low | Open |
| L-11 | Login autofocus | Low | Open |
| L-12 | Password tidak dikosongkan | Low | Open |
| L-13 | Default dan authorization cabang | Low | Open |

Gunakan status:

- Open.
- In Progress.
- Blocked.
- Ready for QA.
- QA Failed.
- QA Passed.
- Ready for UAT.
- Selesai.
- Ditolak.

Status Selesai hanya diberikan setelah acceptance criteria terpenuhi dan bukti pengujian tersedia.

---

# 12. MANDATORY DOCUMENTATION OUTPUT

Buat atau perbarui dokumentasi berikut:

docs/revisions/login/MASTER_LOGIN_REVISION.md

docs/revisions/login/REVISION_TRACKER.md

docs/audit/login/BASELINE_AUDIT.md

docs/audit/login/ROOT_CAUSE_ANALYSIS.md

docs/audit/login/SECURITY_AUDIT.md

docs/audit/login/BRANCH_AUTHORIZATION_MATRIX.md

docs/audit/login/PERFORMANCE_AUDIT.md

docs/testing/login/TEST_CASE_MATRIX.md

docs/testing/login/QA_TEST_REPORT.md

docs/testing/login/REGRESSION_TEST_REPORT.md

docs/testing/login/UAT_CHECKLIST.md

docs/deployment/login/DEPLOYMENT_PLAN.md

docs/deployment/login/ROLLBACK_PLAN.md

docs/deployment/login/POST_DEPLOYMENT_CHECKLIST.md

docs/revisions/login/FINAL_REVISION_REPORT.md

Sesuaikan lokasi apabila repository memiliki struktur dokumentasi resmi yang berbeda.

---

# 13. TEST REPORT FORMAT

Setiap test case wajib memiliki:

| Field | Description |
|---|---|
| Test ID | Identifier pengujian |
| Finding ID | L-01 sampai L-13 |
| Module | Modul terkait |
| Environment | Environment pengujian |
| Preconditions | Kondisi awal |
| Test Data | Data pengujian |
| Steps | Langkah reproduksi |
| Expected Result | Hasil yang diharapkan |
| Actual Result | Hasil aktual |
| Status | Pass, Fail, Blocked, Not Tested |
| Evidence | Screenshot, log atau test output |
| Tested By | Pelaksana pengujian |
| Tested At | Waktu pengujian |
| Notes | Catatan tambahan |

Jangan menggunakan data pasien asli sebagai bukti pengujian apabila tidak diperlukan.

Redaksi informasi sensitif sebelum menyimpan screenshot dan log.

---

# 14. DEPLOYMENT & ROLLBACK

Sebelum deployment:

- Periksa git diff.
- Periksa dependency changes.
- Jalankan automated tests.
- Jalankan linting.
- Jalankan type checking apabila tersedia.
- Jalankan production build.
- Periksa migration impact.
- Siapkan backup.
- Siapkan rollback.
- Verifikasi konfigurasi environment.
- Verifikasi konfigurasi Nginx.
- Verifikasi Cloudflare policy.
- Verifikasi HTTPS.
- Verifikasi security headers.
- Dapatkan persetujuan deployment.

Setelah deployment yang telah disetujui:

- Smoke test login.
- Smoke test logout.
- Smoke test branch authorization.
- Periksa response header.
- Periksa browser console.
- Periksa asset loading.
- Periksa health check.
- Periksa application log.
- Periksa modul klinis.
- Periksa kamera klinis.
- Periksa dashboard dan laporan.
- Monitor error rate dan authentication failure.

Apabila terdapat regresi kritis, jalankan rollback sesuai prosedur yang disetujui.

---

# 15. DEFINITION OF DONE

Pekerjaan dinyatakan selesai apabila:

- [ ] Seluruh 13 temuan telah diperiksa.
- [ ] Root cause terdokumentasi.
- [ ] Seluruh temuan memiliki keputusan penyelesaian.
- [ ] Tidak ada data internal yang tidak diperlukan pada public login payload.
- [ ] Tidak ada unauthorized cross-branch access.
- [ ] Tidak ada unauthorized cross-company access.
- [ ] Backend validation berjalan.
- [ ] Frontend validation berjalan.
- [ ] Pesan validasi berbahasa Indonesia.
- [ ] Password ditangani secara aman.
- [ ] Session security tervalidasi.
- [ ] Security headers tervalidasi.
- [ ] Tidak ada duplicate security headers.
- [ ] Asset login telah dioptimalkan.
- [ ] Tidak ada duplicate asset transfer yang tidak diperlukan.
- [ ] Error page berfungsi.
- [ ] Responsive layout tervalidasi.
- [ ] Accessibility tervalidasi.
- [ ] Automated test wajib lulus.
- [ ] Regression test wajib lulus.
- [ ] Tidak ada error baru akibat revisi.
- [ ] Tidak ada fitur existing yang rusak.
- [ ] Deployment plan tersedia.
- [ ] Rollback plan tersedia.
- [ ] Bukti pengujian tersedia.
- [ ] Risiko tersisa terdokumentasi.
- [ ] UAT dan persetujuan release diperoleh sebelum production release.

---

# 16. FINAL REPORT FORMAT

Setelah pekerjaan selesai, tampilkan:

## Executive Summary

- Total temuan: 13.
- Total temuan berhasil diperbaiki.
- Total temuan lulus QA.
- Total temuan gagal QA.
- Total temuan blocked.
- Total temuan belum diuji.
- Total automated test.
- Total regression test.
- Risiko yang masih tersisa.

## Before & After Comparison

Bandingkan:

- Public branch payload.
- Login validation.
- Security headers.
- Authentication behavior.
- Branch authorization.
- Background asset size.
- JavaScript request.
- Browser console.
- Error page.
- Responsive layout.
- Performance metrics.

## Changed Files

Jelaskan setiap file yang diubah, alasan perubahan dan dampaknya.

## Outstanding Decisions

Dokumentasikan keputusan yang membutuhkan persetujuan, termasuk:

- Kebijakan pemilihan cabang sebelum atau setelah login.
- Akses Super Admin.
- HSTS subdomain dan preload.
- CSP enforcement.
- Cloudflare Rocket Loader.
- Public atau private health check.
- Konfigurasi production.

## Release Recommendation

Gunakan salah satu:

- READY FOR UAT.
- READY FOR DEPLOYMENT APPROVAL.
- NOT READY.
- BLOCKED.

Sertakan alasan berdasarkan bukti, bukan asumsi.

---

# 17. EXECUTION COMMAND

Mulai dari Phase 00.

Baca seluruh dokumen dan repository terlebih dahulu.

Lakukan audit dan reproduksi seluruh temuan L-01 sampai L-13 tanpa terkecuali.

Susun implementation plan berdasarkan akar masalah, risiko keamanan dan dependensi antarmodul.

Lanjutkan implementasi secara bertahap sesuai execution roadmap.

Setiap selesai satu phase:

1. Jalankan pengujian.
2. Periksa hasil aktual.
3. Bandingkan dengan acceptance criteria.
4. Periksa regresi.
5. Perbarui revision tracker.
6. Dokumentasikan bukti.
7. Lanjutkan ke phase berikutnya apabila dependensi telah terpenuhi.

Apabila menemukan permasalahan tambahan, catat sebagai finding baru dengan prefix LOGIN-NEW dan jangan mengubah ID temuan asli.

Apabila terdapat blocker, jangan menyembunyikannya. Dokumentasikan penyebab, dampak dan solusi yang dibutuhkan.

Jangan berhenti hanya pada tahap analisis apabila implementasi dapat dilakukan secara aman di environment development.

Jangan melakukan tindakan destruktif atau perubahan production tanpa persetujuan.

Prioritaskan keamanan, validitas data, konsistensi authorization, kualitas implementasi, performa dan stabilitas sistem.

Kerjakan secara sistematis, terukur, detail dan dapat diverifikasi.

END OF MASTER EXECUTION PROMPT.