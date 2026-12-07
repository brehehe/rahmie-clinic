# Menu 02: Pendaftaran & Monitor Antrean TV (`/registrations`)

> **Nomor Urut / Tahap**: Tahap 1 — Menu #2  
> **Route Utama**: `GET /registrations`, `GET /registrations/bookings`, `GET /queue-display`, `POST /registrations`, `POST /registrations/{visit}/call`, `POST /registrations/duty-sessions`, `POST /registrations/bookings`  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian 1.1 & 3, [DESIGN.md](../../DESIGN.md)  
> **Status Implementasi**: `Selesai & Terverifikasi` (`types:check`, `vp check`, `vp build`, dan `cargo test --locked` 17/17 lulus)

---

## 1. Tujuan & Posisi di Alur Bisnis
Menu **Pendaftaran & Monitor Antrean TV** adalah gerbang operasional kunjungan pasien (`BP-01`):
1. **Resepsionis** mendaftarkan pasien (lama maupun baru) ke **Cabang Aktif**, memilih **Poli / Tujuan**, dan memilih **Dokter / Pelaksana** yang aktif pada hari tersebut.
2. Sistem mendukung **Dual-Layer Schedule** untuk fleksibilitas lintas cabang:
   - **Layer 1 (`doctor_schedules`)**: Master jadwal rutin mingguan dokter per cabang.
   - **Layer 2 (`doctor_duty_sessions`)**: Sesi jaga fleksibel (*ad-hoc*) hari ini ketika dokter datang ke cabang di luar jadwal rutinnya, tanpa merusak master jadwal rutin.
3. Saat dokter atau resepsionis siap, klik tombol **"Panggil Pasien"** (`POST /registrations/{visit}/call`) untuk mengubah status ke `in_examination` dan mencatat waktu panggil (`called_at`).
4. **Layar Monitor Antrean TV (`/queue-display`)** di ruang tunggu cabang menampilkan nomor antrean aktif, inisial/nama pasien yang disamarkan privasinya, poli/ruangan, dokter, dan daftar antrean berikutnya secara otomatis (polling 5 detik + WebSocket-ready + mode fullscreen TV).

---

## 2. Daftar Submenu & Navigasi
| Submenu | Route | Permission Key | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| **Pendaftaran & Antrean** | `/registrations` | `visits.view` / `visits.create` | Form pendaftaran (Modal + SelectSearch), filter antrean & status, tambah dokter jaga ad-hoc, tombol **Panggil Pasien** |
| **Daftar Booking Terjadwal** | `/registrations/bookings` | `visits.view` / `visits.create` | Halaman khusus booking terjadwal, filter pasien & status booking, Modal buat booking, aksi **Check-In → Antrean** & **Batal** |
| **Layar Monitor Antrean TV** | `/queue-display` | `visits.view` *(atau role TV/Resepsionis/Dokter)* | Tampilan layar TV ruang tunggu cabang (nomor dipanggil, poli, dokter, masking privasi) |

---

## 3. Hak Akses Role & Scope Cabang
| Role | Akses (`E` / `V` / `—`) | Scope Cabang | Catatan Khusus |
| :--- | :---: | :--- | :--- |
| **Resepsionis / Front Liner** | **E** | Cabang Aktif | Pendaftaran pasien, tambah dokter jaga ad-hoc, panggil pasien, buka Monitor TV |
| **Dokter** | **V / Panggil** | Cabang Aktif | Klik **Mulai Praktik di Cabang Ini** (ad-hoc) & **Panggil Pasien** |
| **Admin Cabang** | **V / E** | Cabang Izin | Pantau antrean cabang & kelola sesi jaga dokter |
| **Super Admin / Owner** | **V** | Semua / Cabang | Pantau antrean lintas cabang |
| **Perawat / Beauty Therapist** | **V** | Cabang Aktif | Lihat antrean poli & persiapan tindakan |
| **Data Entry** | **E (Izin)** | Cabang Tugas | Input pendaftaran jika diberi permission `visits.create` |
| **Role Lain (Gudang, Kasir, Keuangan, IT)** | **—** | — | Ditolak server (`403 Forbidden`) |

---

## 4. Informasi, Widget, & Field yang Ditampilkan

### 4.1 Header & Ringkasan Antrean Hari Ini
- Kartu ringkas: **Menunggu (`waiting`)**, **Sedang Dipanggil / Diperiksa (`in_examination`)**, **Selesai / Lanjut (`completed`/`examined`)**, dan **Dokter Aktif Hari Ini**.
- Tombol CTA: `+ Daftar Kunjungan`, `+ Tambah Dokter Jaga Hari Ini`, `Buka Monitor TV` (`/queue-display`).

### 4.2 Form Pendaftaran Kunjungan
| Field | Tipe | Wajib / Opsional | Keterangan |
| :--- | :--- | :---: | :--- |
| `Pasien Terdaftar` | Select / Search | Opsional | Jika kosong, munculkan input **Pasien Baru** (`Nama`, `No. HP`, `Jenis Kelamin`) |
| `Poli / Tujuan` | Select (`doctor`, `treatment`, `pharmacy`, `general`) + `poli_name` | Wajib | Mis. `Poli Dokter Kecantikan`, `Ruang Facial`, `Poli Umum` |
| `Dokter / Pelaksana` | Select | Opsional | Gabungan **Master Jadwal Hari Ini** + **Sesi Ad-Hoc Aktif** di cabang ini |
| `Sumber Kunjungan` | Select (`offline`, `online`, `booking`) | Wajib | Walk-in vs Booking |

### 4.3 Tabel Antrean Poli & Tombol "Panggil Pasien"
- Kolom: `No. Antrean` (`#1`, `#2`...), `No. Kunjungan`, `Pasien` (`Nama` + `PL-xxxxxx`), `Poli`, `Dokter`, `Status`, `Aksi` (`Panggil Pasien` / `Buka Pemeriksaan`).

### 4.4 Layar Monitor Antrean TV (`/queue-display`)
- Header cabang aktif + jam berjalan + tombol `Fullscreen`.
- Panel utama **"SEDANG DIPANGGIL"**: Nomor antrean besar (`#001`), nama pasien **disamarkan privasinya** (mis. `D*** A***`), nama poli/ruangan, dan nama dokter.
- Panel kanan **"ANTRIAN BERIKUTNYA"**: Daftar 5–8 antrean `waiting` berikutnya.
- Auto-refresh setiap 5 detik tanpa reload penuh (`router.reload({ only: [...] })`).

---

## 5. Aturan Bisnis & Validasi
1. **Validasi Cabang**: Resepsionis hanya dapat mendaftarkan kunjungan pada cabang aktif yang diizinkan (`user_has_branch_access`).
2. **Dual-Layer Dokter**: Menambahkan dokter ke `doctor_duty_sessions` (`type = ad_hoc`, `duty_date = today`) tidak mengubah tabel `doctor_schedules`.
3. **Transisi Status Panggil**: Hanya kunjungan berstatus `registered` atau `waiting` yang dapat dipanggil ke `in_examination` (`VisitStatus::can_transition_to`).
4. **Privasi Monitor TV**: Layar TV ruang tunggu **dilarang** menampilkan keluhan medis atau nama lengkap pasien tanpa masking; gunakan masking inisial nama.

---

## 6. Endpoint Backend & Komponen Frontend
- **Migration**: `database/migrations/2026_12_04_000014_create_doctor_schedules_and_queue_columns.rs` (`doctor_schedules`, `doctor_duty_sessions`, tambah `poli_name` & `called_at` pada `visits`).
- **Service**: `src/actions/registrations.rs` (`list_registrations_data`, `add_adhoc_duty_session`, `call_patient_visit`, `get_queue_display_data`).
- **Handler**: `src/http/handlers/registrations.rs` (`index`, `store`, `call`, `store_duty_session`, `queue_display`).
- **Frontend**: `resources/js/pages/registrations/Index.tsx`, `resources/js/pages/registrations/QueueDisplay.tsx`. Seluruh form (`Daftar Kunjungan`, `Buat Booking Terjadwal`, `Tambah Dokter Jaga Hari Ini`) dan konfirmasi batal dibuka menggunakan **Modal (`Modal`)**, seluruh dropdown pilihan memakai **`SelectSearch`**, dan seluruh notifikasi aksi memakai **AlertToast (`toast`)** tanpa `window.alert` / `window.confirm`.
- **Tests**: `tests/clinical_flows.rs` / `tests/registrations_flows.rs`.

---

## 7. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Spesifikasi Menu 02 (Pendaftaran, Dual-Layer Jadwal Dokter, Panggil Pasien, & Monitor Antrean TV) | `Selesai` |
| 2026-12-04 | Menambahkan **Daftar Booking Terjadwal**, form **Buat Booking**, aksi **Check-In → Masuk Antrean**, dan **Batalkan Booking** pada `/registrations` | `Selesai` |
| 2026-12-04 | Upgrade UX: seluruh form & konfirmasi dibuka via **Modal**, semua dropdown menggunakan **`SelectSearch`**, dan notifikasi aksi menggunakan **AlertToast (`toast`)** tanpa `window.alert` | `Selesai` |
| 2026-12-04 | Dipecah menjadi 3 halaman & route submenu mandiri tanpa tab (`/registrations`, `/registrations/bookings`, `/queue-display`), masing-masing dengan filter tersendiri | `Selesai` |
| 2026-12-04 | Optimasi penuh query & indexing Menu 02: pemisahan `list_registrations_data` & `list_bookings_data`, filter `search`/`status` & agregasi `queue_summary` langsung di PostgreSQL (`LEFT JOIN patients` & `users`), penghapusan full-table load `patients` pada `get_queue_display_data`, paralelisasi `tokio::join!`, serta migrasi indeks (`visits`, `appointments`, `doctor_schedules`, `doctor_duty_sessions`, `patients`) | `Selesai` |
