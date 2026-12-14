# Roadmap Implementasi & Perbaikan Menu — Rahmie Clinic

> **Referensi Wajib**:
> - Alur Bisnis Utama: [detailbisnis.md](../flow/detailbisnis.md)
> - Konsep HR Terpisah: [detailbisnis_hr.md](../flow/detailbisnis_hr.md)
> - Standar UI/UX: [DESIGN.md](../DESIGN.md) & [AGENTS_UI_UX.md](../AGENTS_UI_UX.md)
> - Standar Backend & Keamanan: [AGENTS_BACKEND.md](../AGENTS_BACKEND.md)
>
> **Status 10 Desember 2026** mengacu pada [Fase 02](02-new/README.md). Gunakan [diagram](02-new/01-alur-dan-diagram.md) untuk urutan operasional dan [register pekerjaan](02-new/02-audit-fitur-dan-gap.md) untuk gap per modul. [Fase 01](01-new/README.md) dan [Changelog](../technical/CHANGELOG.md) memuat riwayat.
---

## 1. Cara Kerja Bertahap (Menu-by-Menu)

Agar setiap menu benar-benar **berfungsi end-to-end**, sesuai role, dan mudah Anda review satu per satu:
1. **Kita kerjakan berurutan dari Tahap 1 (Utama) → Tahap 4 (Lanjutan)**.
2. **Setiap menu memiliki 1 file markdown detail** di folder `docs/planning/menus/` (menggunakan template [_TEMPLATE.md](./menus/_TEMPLATE.md)).
3. **Alur per menu**:
   - Sebelum/saat membangun atau menyempurnakan sebuah menu, saya membuat/memperbarui dokumen markdown menu tersebut (daftar widget, kolom tabel, field form, hak akses role, aturan bisnis, dan alur handoff).
   - Saya mengimplementasikan backend (migration, model, validasi, policy, audit log, test) + frontend (`DESIGN.md` compliant, desktop + mobile) + verifikasi.
   - Jika Anda mengecek menu tersebut dan merasa ada informasi/kolom/aksi yang kurang (misal di Dashboard), kita tambahkan ke kode **dan langsung update markdown menu tersebut** agar dokumentasi selalu sinkron dengan sistem aktual.

---

## 2. Struktur Menu & Submenu Lengkap (Sesuai `detailbisnis.md` & Referensi)

Peta ini mencantumkan rute aktif. Aksi dalam halaman seperti buka/tutup shift memakai endpoint tersendiri. Izin tiap aksi mengikuti pemeriksaan di server.

| No | Menu Induk | Submenu di Dalamnya | Route / Target |
| :---: | :--- | :--- | :--- |
| 1 | **Dashboard** | • Ringkasan Operasional & KPI *(adaptif per role)* | `/dashboard` |
| 2 | **Pendaftaran** | Pendaftaran dan antrean, booking, monitor TV | `/registrations`, `/registrations/bookings`, `/queue-display` |
| 3 | **Data Pasien** | • Master Data Pasien<br>• Posisi Anggota & Perekomendasi<br>• Saldo Anggota / Reward Rekomendasi | `/patients`<br>`/patients/membership`<br>`/patients/rewards` |
| 4 | **Pemeriksaan** | • Antrean Pasien Dokter *(tombol Panggil Pasien)*<br>• Rekam Medis (SOAP) & Foto Before–After<br>• Riwayat Kunjungan & Addendum | `/clinical/queue`<br>`/clinical/visits/{visit}`<br>`/clinical/history` |
| 5 | **Tindakan / Treatment** | • Antrean Pelaksanaan Tindakan<br>• Master Tindakan & Tarif<br>• Rekap Komisi Tindakan & Rekomendasi Produk | `/treatments/orders`<br>`/treatments/master`<br>`/treatments/commissions` |
| 6 | **Apotek** | • Antrean Resep Masuk<br>• Penjualan Langsung *(Tanpa Konsultasi — BP-02)*<br>• Penyerahan Barang *(Hard Gate wajib `paid`)* | `/pharmacy/orders`<br>`/pharmacy/direct-sales`<br>`/pharmacy/handovers` |
| 7 | **Kasir / POS** | Billing, pembayaran, buka/tutup shift, riwayat dan laporan POS | `/pos`, aksi `/pos/sessions/*` |
| 8 | **Keuangan** | Deposit pasien (BKM), pendapatan non-POS, biaya, ringkasan keuangan | `/finance/deposits`, `/finance/incomes`, `/finance/expenses`, `/reports/finance` |
| 9 | **Persediaan** | Stok, PO, LPB, mutasi, opname, produk, harga, pemasok, stok masuk/keluar | `/inventory/stocks`, `/inventory/purchases`, `/inventory/receipts`, `/inventory/mutations`, `/inventory/opnames`, `/inventory/products`, `/inventory/prices`, `/inventory/suppliers`, `/inventory/stock-in`, `/inventory/stock-out` |
| 10 | **Promo & Diskon** | Event, diskon event, konfigurasi diskon posisi anggota | `/marketing/events`, `/marketing/event-discounts`, `/marketing/member-discounts` |
| 11 | **Laporan & Unduh** | Laporan klinik, kasir, persediaan, keuangan, dan SDM operasional. Ekspor PDF POS melalui job | `/reports/*`, `/pos/reports/pdf-export` |
| 12 | **SDM Operasional** | Karyawan, role dan penempatan, cabang, jadwal dokter | `/hr/employees`, `/hr/roles`, `/branches`, `/hr/schedules` |
| 13 | **Pengaturan** | Matriks hak akses cabang | `/branches/permissions` |
| 14 | **Ecommerce CMS** | Admin alokasi, order manual, dan konten | `/ecommerce/allocations`, `/ecommerce/orders`, `/ecommerce/cms` |
| 15 | **Sistem HR Lanjutan** *(Terpisah)* | • Shift/Roster, Absensi, Cuti, Payroll & Integrasi Komisi *(lihat [detailbisnis_hr.md](../flow/detailbisnis_hr.md))* | *Modul terpisah (Tahap 4)* |

---

## 3. Prioritas Menu (Dari yang Utama Hingga Semua Terakomodir)

### Tahap 1 — Fondasi & Alur Klinis Utama (`BP-01` & `BP-02`)
Pendaftaran mengirim visit ke dokter. Tindakan dan resep membentuk dua jalur billing. Kasir memproses pembayaran dan apotek menyerahkan barang setelah tagihan lunas.

| No | Menu / Modul | Route Utama | Role Utama (`E`/`V`/`A`) | Status Kode Saat Ini | Dokumen Detail |
| :---: | :--- | :--- | :--- | :--- | :--- |
| 0 | **Halaman Login** | `/login` | Publik (Guest) | Selesai (`auth-layout.tsx`, `Login.tsx`, `/images/clinic-interior.jpg`) — responsif Desktop & Mobile | [00-login.md](./menus/00-login.md) |
| 1 | **Dashboard** | `/dashboard` | Semua role (tampilan adaptif per role) | Selesai (`dashboard.rs` real DB + `Index.tsx` + Sidebar Submenu + Topbar + MobileNav) | [01-dashboard.md](./menus/01-dashboard.md) |
| 2 | **Pendaftaran & Monitor Antrean TV** | `/registrations`, `/queue-display` | Resepsionis (`E`), Dokter (`V`/Panggil), Admin Cabang (`V/E`), Data Entry (`E` izin) | Selesai (`registrations.rs` service+handler, `doctor_schedules` + `doctor_duty_sessions`, `Panggil Pasien`, & `QueueDisplay.tsx`) | [02-pendaftaran-dan-monitor-antrean.md](./menus/02-pendaftaran-dan-monitor-antrean.md) |
| 3 | **Data Pasien & Posisi Anggota** | `/patients` | Resepsionis (`E`), Dokter (`V`), Perawat/Therapist (`V`), Apoteker (`V`), Kasir (`V`), Admin Cabang (`V`) | Selesai (`patients.rs` service+handler, `member_position`, `referred_by_patient_id`, `member_reward_ledger`, 3 tab + Modal + SelectSearch + AlertToast) | [03-data-pasien-dan-anggota.md](./menus/03-data-pasien-dan-anggota.md) |
| 4 | **Pemeriksaan Dokter, Rekam Medis & Foto Before–After** | `/clinical/queue`, `/clinical/visits/{visit}` | Dokter (`E`), Perawat/Therapist (`V/E` terbatas), Apoteker (`V` resep) | SOAP, galeri privat, riwayat, dan addendum tersedia. Penutupan visit dan foto setelah finalisasi masih F02-04 dan F02-07. | [Alur BP-01 dan foto](02-new/01-alur-dan-diagram.md) |
| 5 | **Tindakan / Treatment & Komisi Rekomendasi** | `/treatments/orders`, `/treatments/master`, `/treatments/commissions` | Dokter (`E`), Perawat/Beauty Therapist (`E`), Admin Cabang (`V`) | Parsial. Antrean, pelaksanaan, tarif, dan rekap komisi tersedia. Rekonsiliasi kasus lama yang ambigu, tarif komisi, dan pemakaian bahan masih F02-03 dan F02-08. | [05-tindakan-dan-komisi-perawat.md](./menus/05-tindakan-dan-komisi-perawat.md) |
| 6 | **Apotek & Penjualan Langsung (`BP-02`)** | `/pharmacy/orders`, `/pharmacy/direct-sales`, `/pharmacy/handovers` | Apoteker (`E`), Kasir (`V`), Admin Cabang (`V`) | Order resep, penjualan langsung, dan penyerahan setelah lunas tersedia. Reservasi, retur fisik, dan pemulihan stok kurang masih F02-05. | [06-apotek-dan-penjualan-langsung.md](./menus/06-apotek-dan-penjualan-langsung.md) |
| 7 | **Kasir Shift & POS** | `/pos` | Kasir (`E`), Admin Cabang (`V/A`), Keuangan (`V/A`) | Selesai (`pos.rs` + `pharmacy_pos.rs`, shift open/close, tagihan dokter+apotek, diskon per baris, split payment, saldo anggota dengan flag, refund maker-checker per sumber, deposit, kwitansi, export PDF) | [07-kasir-pos.md](./menus/07-kasir-pos.md) |

---

### Tahap 2 — Keuangan, Persediaan (`BP-03`), & Promo Anggota

| No | Menu / Modul | Route Utama | Role Utama (`E`/`V`/`A`) | Status Kode Saat Ini | Dokumen Detail |
| :---: | :--- | :--- | :--- | :--- | :--- |
| 8 | **Keuangan (Deposit, Paket, Pendapatan, Biaya, Rekonsiliasi)** | `/finance/deposits`, `/finance/incomes`, `/finance/expenses` | Keuangan/Akunting (`E/A`), Admin Cabang (`V`), Kasir (`E` pakai), Resepsionis (`V` saldo) | Sebagian — top-up Deposit (BKM), Pendapatan, Biaya (maker-checker), dan rekonsiliasi kasir sudah jalan. **Belum ada**: Paket Perawatan (menunggu D15–D17) dan halaman rekonsiliasi bank | [07-kasir-pos.md](./menus/07-kasir-pos.md) (deposit) |
| 9 | **Persediaan, Pembelian & Penerimaan (`BP-03`)** | `/inventory/stocks`, `/inventory/mutations`, `/inventory/opnames` | Gudang/Admin Gudang (`E/A`), Apoteker (`E` apotek), Keuangan (`V`) | Selesai (`inventory.rs`, PO → BTB/LPB dengan batch/expiry, BKB, transfer antar gudang, Stock Opname maker-checker, harga jual). **Belum ada**: Master Kategori Produk & Master Gudang | [08-persediaan-dan-pembelian.md](./menus/08-persediaan-dan-pembelian.md) |
| 10 | **Promo & Diskon by Posisi Anggota** | `/marketing/events` | Super Admin (`E/A`), Admin Cabang (`V`), Kasir (`V`), Admin Ecommerce (`E` izin) | Promo event tersedia. Diskon posisi anggota siap diaktifkan pada POS mandiri, penjualan langsung apotek, dan BP-01. Saldo anggota sudah bisa dipakai di POS setelah batas D12 disetujui dan flag diaktifkan. Tagihan BP-01 mengunci harga sejak pembayaran pertama. | [10-promo-dan-marketing.md](./menus/10-promo-dan-marketing.md) |

---

### Tahap 3 — Laporan Lengkap, SDM Operasional, & Pengaturan Role-Menu

| No | Menu / Modul | Route Utama | Role Utama (`E`/`V`/`A`) | Status Kode Saat Ini | Dokumen Detail |
| :---: | :--- | :--- | :--- | :--- | :--- |
| 11 | **Laporan & Unduh Lengkap** | `/reports/...` | Owner/Super Admin (`V/E`), Keuangan (`V/E`), Admin Cabang (`V/E`), plus laporan spesifik per role | Selesai (`reports.rs`, 15 laporan: penjualan apotek, tindakan, kasir/shift, komisi, persediaan, keuangan, absensi, payroll, log export) + export CSV/PDF dengan audit trail di `export_requests` | [12-laporan-dan-analitik.md](./menus/12-laporan-dan-analitik.md) |
| 12 | **SDM Operasional (User, Role, Jadwal Dokter, Cabang)** | `/hr/employees` | Super Admin (`E`), HR (`E`), IT Admin (`E`), Admin Cabang (`V` cabang) | Selesai (`hr.rs`, CRUD karyawan/akun user, 19 role, penempatan cabang `user_branches`, master cabang, jadwal dokter + sesi jaga) | [09-sdm-dan-karyawan.md](./menus/09-sdm-dan-karyawan.md) |
| 13 | **Hak Akses dan Audit** | `/branches/permissions` | Admin berizin | Parsial. Matriks hak akses dan penulisan audit log tersedia. Halaman Pengaturan Umum dan penelusuran audit masih F02-11. | [Audit Fase 02](02-new/02-audit-fitur-dan-gap.md) |

---

### Tahap 4 — Modul Lanjutan & Sistem HR Terpisah

| No | Menu / Modul | Route Utama | Role Utama (`E`/`V`/`A`) | Status Kode Saat Ini | Dokumen Detail |
| :---: | :--- | :--- | :--- | :--- | :--- |
| 14 | **Ecommerce CMS** | `/ecommerce/allocations` | Admin Ecommerce dengan izin | Parsial. Admin aktif. Handoff stok dan settlement masih F02-06. | [11-ecommerce-dan-cms.md](./menus/11-ecommerce-dan-cms.md) |
| 15 | **Sistem HR Penuh (Terpisah)** | Modul/Layanan Terpisah | HR (`E`), Owner (`V/A`) | Hanya dokumen konsep di [detailbisnis_hr.md](../flow/detailbisnis_hr.md) — **tidak diimplementasikan** di fase klinik inti | [detailbisnis_hr.md](../flow/detailbisnis_hr.md) |

---

## 4. Aturan Penting Lintas Semua Menu
1. **Keamanan & Otorisasi Server**: Menyembunyikan menu di sidebar bukan kontrol keamanan; setiap endpoint wajib memeriksa permission di server (`403 Forbidden`) dan memvalidasi `branch_id` sesuai cabang yang diizinkan user.
2. **Privasi Rekam Medis**: Role non-klinis (termasuk IT Admin, Keuangan, Gudang, Kasir, Resepsionis) **tidak boleh** mengakses detail catatan klinis/rekam medis dan Foto Before–After.
3. **Hard Gate Apotek**: Apoteker **tidak bisa** menyerahkan barang sebelum status tagihan di Kasir berstatus `paid`.
4. **Satu Sistem UI**: Semua komponen reusable wajib di `resources/js/components/` sesuai [DESIGN.md](../DESIGN.md) dan responsif dari `320px` (mobile) hingga desktop lebar.
