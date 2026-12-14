# Menu 02: Pendaftaran & Monitor Antrean TV (`/registrations`)

> **Nomor Urut / Tahap**: Tahap 1 — Menu #2  
> **Route Utama**: `GET /registrations`, `GET /registrations/bookings`, `GET /queue-display`, `POST /registrations`, `POST /registrations/{visit}/call`, `POST /registrations/duty-sessions`, `POST /registrations/bookings`  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian 1.1 & 3, [DESIGN.md](../../DESIGN.md)  
> **Status Implementasi**: `Selesai & Terverifikasi` (`types:check`, `vp check`, `vp build`, dan `cargo test --locked` 17/17 lulus)

---

> [Fase 02](../02-new/01-alur-dan-diagram.md#bp-01--pendaftaran-pemeriksaan-tindakan-dan-resep) memperbarui kontrak check-in dan alur visit.

## 1. Tujuan & Posisi di Alur Bisnis
Menu **Pendaftaran & Monitor Antrean TV** adalah gerbang operasional kunjungan pasien (`BP-01`):
1. **Resepsionis** mendaftarkan pasien (lama maupun baru) ke **Cabang Aktif**, memilih **Poli / Tujuan**, dan memilih **Dokter / Pelaksana** yang aktif pada hari tersebut.
2. Sistem mendukung **Dual-Layer Schedule** untuk fleksibilitas lintas cabang:
   - **Layer 1 (`doctor_schedules`)**: Master jadwal rutin mingguan dokter per cabang.
   - **Layer 2 (`doctor_duty_sessions`)**: Sesi jaga fleksibel (*ad-hoc*) hari ini ketika dokter datang ke cabang di luar jadwal rutinnya, tanpa merusak master jadwal rutin.
3. Saat dokter atau resepsionis siap, klik tombol **"Panggil Pasien"** (`POST /registrations/{visit}/call`) untuk mengubah status ke `in_examination` dan mencatat waktu panggil (`called_at`).
4. **Layar Monitor Antrean TV (`/queue-display`)** menampilkan nomor antrean aktif, poli atau ruangan, dokter jika tersedia, dan daftar antrean berikutnya. Reverb mengirim panggilan ke monitor cabang untuk diumumkan dengan suara.

---

## 2. Daftar Submenu & Navigasi
| Submenu | Route | Permission Key | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| **Pendaftaran & Antrean** | `/registrations` | `visits.view` / `visits.create` | Form pendaftaran (Modal + SelectSearch), filter antrean & status, tambah dokter jaga ad-hoc, tombol **Panggil Pasien** |
| **Daftar Booking Terjadwal** | `/registrations/bookings` | `visits.view` / `visits.create` | Halaman khusus booking terjadwal, filter pasien & status booking, Modal buat booking, aksi **Check-In → Antrean** & **Batal** |
| **Layar Monitor Antrean TV** | `/queue-display` | `visits.view` atau `medical_records.view` | Tampilan layar TV ruang tunggu cabang (nomor dipanggil, poli, dokter jika tersedia) |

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
- Nomor antrean muncul sebagai `PUM001` untuk Poli Umum, `PDK001` untuk Poli Dokter Kecantikan, `PGG001` untuk Poli Gigi, `RPF001` untuk Ruang Perawatan / Facial, dan `APT001` untuk Apotek. Urutan dimulai dari 001 setiap tengah malam WIB untuk masing-masing cabang dan poli.
- Resepsionis di `/registrations` dan dokter di `/clinical/queue` bisa memanggil dan memanggil ulang. Membuka **Periksa** hanya membuka ruang kerja rekam medis.

### 4.4 Layar Monitor Antrean TV (`/queue-display`)
- Header menampilkan cabang aktif, tanggal, dan jam WIB. Tombol **Layar penuh** ada di bagian bawah.
- Panel utama **Sedang dipanggil** menonjolkan nomor antrean dan tujuan layanan. Panggilan lain tetap terlihat di bawahnya.
- Panel **Antrean berikutnya** menampilkan empat nomor dan tujuan layanan per halaman. Jika ada lebih dari empat, monitor berganti halaman setiap 10 detik.
- Pilih **Aktifkan suara** pada browser TV sekali setelah membuka atau menyegarkan halaman. Panggilan menyebut kode antrean, nama depan pasien jika tersedia, dan tujuan dalam bahasa Indonesia. Suara tersedia di browser yang mendukung sintesis suara.
- Setelah panggilan disimpan, Reverb mengirim kode, nama depan, dan tujuan lewat kanal privat cabang. Monitor juga membaca ulang antrean setiap 5 detik, termasuk ketika koneksi Reverb putus. Panggilan yang diterima melalui kedua jalur dibacakan sekali. Daftar antrean berikutnya hanya memuat nomor dan tujuan layanan.

### 4.5 Menjalankan Reverb

- Atur `BROADCAST_CONNECTION=reverb` dan isi `REVERB_APP_ID`, `REVERB_APP_KEY`, serta `REVERB_APP_SECRET` di `.env`. Jalankan `cargo run -- reverb:start` bersama server aplikasi. Panggilan antrean dikirim langsung setelah berhasil disimpan.
- Untuk TV yang memakai perangkat lain di jaringan lokal, gunakan alamat Reverb yang dapat dijangkau TV pada `VITE_REVERB_HOST` dan `VITE_REVERB_PORT`. Atur `VITE_REVERB_SCHEME=https` jika browser membuka halaman melalui HTTPS. Mulai ulang Vite atau build ulang aset setelah mengubah konfigurasi `VITE_*`. [Dokumentasi Laravel Rust WebSockets](https://laravel.com/rust/docs/websockets)

---

## 5. Aturan Bisnis & Validasi
1. **Validasi Cabang**: Resepsionis hanya dapat mendaftarkan kunjungan pada cabang aktif yang diizinkan (`user_has_branch_access`).
2. **Dual-Layer Dokter**: Menambahkan dokter ke `doctor_duty_sessions` (`type = ad_hoc`, `duty_date = today`) tidak mengubah tabel `doctor_schedules`.
3. Kunjungan hari ini berstatus `registered` atau `waiting` berpindah ke `in_examination` saat dipanggil. Panggil ulang menyimpan waktu panggilan yang baru pada kunjungan yang sedang diperiksa.
4. **Privasi Monitor TV**: Monitor memakai nomor antrean dan tujuan layanan. Data layar tidak memuat nama, inisial, atau keluhan pasien.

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
