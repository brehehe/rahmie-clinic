# Menu 03: Data Pasien & Posisi Anggota (`/patients`)

> **Nomor Urut / Tahap**: Tahap 1 — Menu #3  
> **Route Utama**: `GET /patients`, `GET /patients/membership`, `GET /patients/rewards`, `POST /patients`, `POST /patients/{patient}/membership`  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian 1.1 & 5, [DESIGN.md](../../DESIGN.md)  
> **Status Implementasi**: `Selesai & Terverifikasi` (`types:check`, `vp check`, `vp build` lulus; migrasi & `cargo test --locked` dijalankan)

---

## 1. Tujuan & Posisi di Alur Bisnis
Menu **Data Pasien** mengelola master identitas pasien lintas cabang Rahmie Clinic serta skema keanggotaan & saldo rekomendasi:
1. **Identifikasi & Master Pasien**: Mencegah duplikasi data melalui pencarian ID (`PL-xxxxxx`), Nama, atau No. HP.
2. **Posisi Anggota (`member_position`)**: Menetapkan posisi anggota pasien (`Umum`, `Anggota`, `Keluarga`, `Reseller`) serta **Perekomendasi (`referred_by_patient_id`)** sebagai data master. Posisi Anggota, Keluarga, atau Reseller dapat memengaruhi checkout mandiri ketika fitur diskon anggota diaktifkan.
3. **Saldo Anggota (`reward_balance` & `member_reward_ledger`)**: Menampilkan saldo dan riwayat reward yang tercatat. Kredit otomatis bergantung pada flag reward dan koreksi refund, persentase, dan batas kredit per invoice. Secara default keduanya nonaktif. Pemakaian saldo di kasir memakai flag dan batas persentase terpisah. Refund yang disetujui ditambahkan ke saldo pemilik pembayaran asal dengan referensi transaksi di ledger.

---

## 2. Daftar Submenu & Navigasi
| Submenu | Route | Permission Key | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| **Master Data Pasien** | `/patients` | `patients.view` / `patients.create` | Pencarian pasien + filter posisi, tambah pasien baru (Modal), atur posisi anggota |
| **Posisi Anggota & Rekomendasi** | `/patients/membership` | `patients.view` | Halaman khusus posisi anggota (`Anggota`, `Keluarga`, `Reseller`, `Umum`) + perekomendasi + filter posisi |
| **Saldo Anggota / Reward** | `/patients/rewards` | `patients.view` | Halaman khusus saldo reward per anggota & riwayat `member_reward_ledger` + filter jenis mutasi |

---

## 3. Hak Akses Role & Scope Cabang
| Role | Akses (`E` / `V` / `—`) | Scope Cabang | Catatan Khusus |
| :--- | :---: | :--- | :--- |
| **Resepsionis / Front Liner** | **E** | Lintas Cabang | Tambah pasien, tetapkan Posisi Anggota & Perekomendasi |
| **Super Admin / Owner / Admin Cabang** | **V / E** | Lintas Cabang | Pantau master pasien & ringkasan anggota |
| **Dokter / Perawat / Therapist** | **V** | Cabang Aktif | Lihat identitas & posisi anggota saat layanan |
| **Apoteker / Kasir / Keuangan** | **V** | Cabang Aktif | Cek Posisi Anggota & Saldo Anggota saat tagihan |
| **Data Entry** | **E (Izin)** | Cabang Tugas | Input master pasien jika diberi izin |
| **Gudang / IT Admin / HR** | **—** | — | Ditolak server (`403 Forbidden`) |

---

## 4. Informasi, Widget, & Field yang Ditampilkan

### 4.1 Ringkasan KPI (Header)
- **Total Pasien Terdaftar**, **Anggota / Reseller Aktif**, **Total Saldo Reward Beredar**, **Kunjungan Tercatat**.

### 4.2 Form Tambah Pasien & Ubah Posisi Anggota (via Modal)
| Field | Tipe | Wajib / Opsional | Keterangan |
| :--- | :--- | :---: | :--- |
| `Nama Lengkap` | Text | Wajib | Nama pasien |
| `Nomor HP` | Tel | Opsional | Nomor WhatsApp/HP untuk pencarian & struk |
| `Jenis Kelamin` | `SelectSearch` (`Perempuan`, `Laki-laki`) | Opsional | — |
| `Email` | Email | Opsional | — |
| `Posisi Anggota` | `SelectSearch` (`umum`, `anggota`, `keluarga`, `reseller`) | Wajib | Menyimpan klasifikasi anggota. Penerapan tier mengikuti F02-09. |
| `Direkomendasikan Oleh` | `SelectSearch` (Pasien terdaftar) | Opsional | Mengisi `referred_by_patient_id` |

Tujuan pasien bersifat opsional. Bila dipilih, server memeriksa `visits.create` dan membuat pasien serta kunjungan awal dalam satu transaksi. Gunakan [alur BP-01](../02-new/01-alur-dan-diagram.md) untuk melihat handoff ke antrean.

### 4.3 Tabel Per Tab
1. **Tab Master Data Pasien**: `ID Pasien`, `Nama Pasien`, `Posisi Anggota`, `No. HP`, `Total Kunjungan`, `Terakhir Kunjungan`, `Aksi` (`Atur Anggota`).
2. **Tab Posisi Anggota & Rekomendasi**: `ID Pasien`, `Nama Pasien`, `Posisi Anggota`, `Perekomendasi`, `Total Belanja`, `Saldo Reward`, `Aksi` (`Ubah Posisi`).
3. **Tab Saldo Anggota / Reward**: Ringkasan saldo per anggota + tabel riwayat `member_reward_ledger` (`Tanggal`, `Pasien`, `Tipe`, `Nominal`, `Referensi`, `Keterangan`).

---

## 5. Aturan Bisnis & Validasi
1. `patient_code` digenerate otomatis per cabang (`PL-01xxxxxx`).
2. `referred_by_patient_id` tidak boleh menunjuk ke diri sendiri (`patient.id != referred_by_patient_id`).
3. Perubahan Posisi Anggota dan Perekomendasi dicatat ke `audit_logs`.
4. `member_reward_ledger` bersifat append-only (audit-safe); saldo pasien tidak boleh negatif.

---

## 6. Endpoint Backend & Komponen Frontend
- **Migration**: `database/migrations/2026_12_04_000015_add_member_position_and_reward_ledger.rs` (`member_position`, `referred_by_patient_id`, `reward_balance` pada `patients`, serta tabel `member_reward_ledger`).
- **Service**: `src/actions/patients.rs` (`list_patients_data`, `create_patient`, `update_patient_membership`).
- **Handler**: `src/http/handlers/patients.rs` (`index`, `store`, `update_membership`).
- **Frontend**: `resources/js/pages/patients/Index.tsx` — seluruh form & ubah keanggotaan menggunakan **`Modal`**, semua dropdown memakai **`SelectSearch`**, dan notifikasi menggunakan **AlertToast (`toast`)**.

---

## 7. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Spesifikasi lengkap Menu 03 (Master Pasien, Posisi Anggota, Perekomendasi, Saldo Reward, & 3 tab navigasi) | `Selesai` |
| 2026-12-04 | Dipecah menjadi 3 halaman & route submenu mandiri tanpa tab (`/patients`, `/patients/membership`, `/patients/rewards`), masing-masing dengan filter tersendiri | `Selesai` |
| 2026-12-04 | Optimasi penuh query & indexing Menu 03: menghapus full-table load `patients`, memisahkan `list_patients_data` & `list_rewards_data`, agregasi `PatientsSummary` + filter `search`/`position`/`entry_type` + `LEFT JOIN` langsung di PostgreSQL, paralelisasi `tokio::join!`, serta migrasi indeks (`patients`, `member_reward_ledger`) | `Selesai` |
