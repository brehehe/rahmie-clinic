# Menu 00: Halaman Login (`/login`)

> **Nomor Urut / Tahap**: Tahap 0 — Gerbang Masuk Aplikasi  
> **Route Utama**: `GET /login`, `POST /login`  
> **Sumber Bisnis**: [DESIGN.md](../../DESIGN.md) Bagian 5, [detailbisnis.md](../../flow/detailbisnis.md)  
> **Status Implementasi**: `Selesai & Terverifikasi` (`types:check`, `vp check`, `vp build` lulus)

---

## 1. Tujuan & Posisi di Alur Bisnis
Halaman Login adalah gerbang autentikasi untuk seluruh karyawan dan manajemen Rahmie Clinic sebelum masuk ke `/dashboard` atau modul operasional sesuai role dan cabang yang diizinkan.

---

## 2. Daftar Submenu & Navigasi
Tidak memiliki submenu sidebar (halaman publik sebelum autentikasi).

---

## 3. Hak Akses Role & Scope Cabang
- Dapat diakses oleh **tamu (guest)** yang belum login.
- Jika user sudah terautentikasi dan mengakses `/login`, middleware mengarahkan ke `/dashboard`.
- Pemilihan cabang saat login divalidasi oleh server (`user_has_branch_access(user.id, branch_id)`): user tidak dapat masuk ke cabang yang tidak diizinkan untuk akunnya.

---

## 4. Informasi, Widget, & Field yang Ditampilkan

### 4.1 Desktop (`1024px+`, Split 2 Kolom)
- **Panel Kiri (Brand & Visual Klinik)**:
  - Monogram logo `R` + identitas `Rahmie Clinic — Klinik Kecantikan`
  - Headline:"Selamat datang di sistem manajemen klinik kecantikan"*
  - 4 pill kapabilitas: `Multi Cabang`, `Data Pasien Terintegrasi`, `Apotek & POS`, `Laporan Real-time`
  - Foto interior klinik bersih (`/images/clinic-interior.jpg`) dengan gradasi teal (`#0B4249` → `#0F766E`) yang tetap menjaga kontras teks putih ≥ 4.5:1.
- **Panel Kanan (Form Login)**:
  - Kartu putih (`max-w-[440px]`), ikon header, judul `Masuk ke Dashboard`, subjudul `Silakan login untuk melanjutkan`.

### 4.2 Mobile (`320px–1023px`, 1 Kolom Responsif)
- Header bernuansa mint/teal lembut dengan latar foto interior klinik tipis, logo `R` + `Rahmie Clinic — Klinik Kecantikan`, judul `Selamat datang`, dan deskripsi singkat.
- Kartu form login di bawah header dengan ukuran target sentuh minimal `44px` (`min-h-11`) dan font input `16px` pada mobile agar tidak auto-zoom di iOS Safari.

### 4.3 Field & Kontrol Form
| Field / Kontrol | Tipe | Validasi & Aturan | Keterangan |
| :--- | :--- | :--- | :--- |
| `Email / Username` | Text (`autoComplete="username"`) | Wajib diisi | Menerima email atau username; paste diizinkan |
| `Password` | Password + toggle show/hide (`autoComplete="current-password"`) | Wajib diisi | Tombol mata memiliki `aria-label` |
| `Pilih Cabang` | Select tunggal (`branch_id`) | Validasi akses cabang di server | Hanya 1 pemilih cabang (tidak duplikat) |
| `Ingat saya` | Checkbox (`remember`) | Opsional | Memperpanjang sesi login |
| `Lupa password?` | Tombol / Link bantuan | Membuka dialog instruksi reset | Mengarahkan ke prosedur resmi Admin/IT Klinik |
| `Masuk` | Submit Button | Loading state mencegah double submit | Mengirim `POST /login` |

---

## 5. Aturan Bisnis & Validasi
1. Kredensial salah menampilkan pesan umum (*"Email/username atau password tidak sesuai."*) tanpa membocorkan apakah akun ada atau tidak.
2. Akun nonaktif (`is_active = false`) ditolak dengan pesan jelas.
3. Percobaan gagal dicatat ke `audit_logs` (`auth.login_failed`).
4. Setelah login sukses, `active_branch_id` disimpan di session dan user diarahkan ke `/dashboard`.

---

## 6. Endpoint Backend & Komponen Frontend
- **Backend**: `src/http/handlers/auth.rs` (`show_login`, `store`), `src/routes/web.rs`.
- **Frontend**: `resources/js/pages/auth/Login.tsx`, `resources/js/components/layout/auth-layout.tsx`, aset `/images/clinic-interior.jpg`.

---

## 7. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Penyelarasan desain halaman Login Desktop & Mobile responsif sesuai referensi visual dan standar `DESIGN.md` | `Selesai` |
