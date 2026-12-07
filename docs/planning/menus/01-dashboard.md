# Menu 01: Dashboard (`/dashboard`)

> **Nomor Urut / Tahap**: Tahap 1 — Menu #1  
> **Route Utama**: `GET /dashboard`  
> **Sumber Bisnis**: [DESIGN.md](../../DESIGN.md) Bagian 6 & 7, [detailbisnis.md](../../flow/detailbisnis.md)  
> **Status Implementasi**: `Selesai & Terverifikasi` (Sidebar + Submenu, Topbar + Pencarian Cepat, MobileNav, dan Dashboard Data Real PostgreSQL sudah diimplementasikan)

---

## 1. Tujuan & Posisi di Alur Bisnis
Dashboard adalah halaman pendaratan (*landing page*) setelah login.  
Sesuai **DESIGN.md**:
- Dashboard **tidak menampilkan flowchart bisnis**, melainkan menerjemahkan alur klinik menjadi **antrean kerja aktif, KPI terukur, status stok/promo, dan aksi cepat sesuai role**.
- Untuk **Owner / Manajemen / Keuangan**, KPI bisnis dan distribusi cabang didahulukan.
- Untuk **Petugas Operasional (Resepsionis, Dokter, Perawat/Therapist, Apoteker, Kasir, Gudang)**, **daftar tugas / antrean mendesak hari ini** didahulukan di atas grafik.

---

## 2. Hak Akses Role & Scope Cabang
Semua role yang terautentikasi dapat membuka `/dashboard`, tetapi **widget dan datanya difilter otomatis oleh server** sesuai izin role dan cabang yang diizinkan (`user_branches`):

| Role | Scope Cabang | Fokus Tampilan Utama di Dashboard | Batasan Privasi |
| :--- | :--- | :--- | :--- |
| **Owner / Super Admin** | Semua Cabang / Filter per Cabang | KPI Pendapatan, Biaya, Pasien, Treatment, Penjualan Produk + Grafik Tren + Distribusi Cabang + Aktivitas Terakhir + Stok Perlu Perhatian | Tidak otomatis membuka detail catatan klinis/foto medis |
| **Admin Cabang** | Cabang yang Ditugaskan | Ringkasan Antrean Cabang, KPI Cabang Hari Ini, Stok Minim/Expired Cabang, Shift Kasir Aktif, Aksi Cepat | Terbatas pada cabang yang diizinkan |
| **Resepsionis / Front Liner** | Cabang Aktif | Jumlah Pasien Menunggu, Daftar Antrean Hari Ini, Dokter Praktik Hari Ini (Rutin + Ad-Hoc), Aksi Cepat Pendaftaran & Pasien Baru | Tidak melihat laporan keuangan penuh / rekam medis |
| **Dokter** | Cabang Aktif | Antrean Pasien Belum Diperiksa (klik langsung ke Pemeriksaan), Status Jadwal/Sesi Praktik Cabang Ini, Ringkasan Tindakan Dokter Hari Ini | Fokus pasien di cabangnya |
| **Perawat / Beauty Therapist** | Cabang Aktif | Tugas Treatment Ditugaskan Hari Ini, Ringkasan Komisi Rekomendasi Produk Bulan Ini | Tidak melihat keuangan klinik |
| **Apoteker** | Cabang Aktif | Resep Masuk Menunggu Verifikasi, Order Siap Serah (`paid`) vs Belum Bayar (`unpaid`), Stok Obat Minim/Mendekati Expired | Tidak melihat catatan anamnesis penuh selain resep |
| **Kasir** | Cabang Aktif | Status Shift Kasir (`Open`/`Closed`), Tagihan Menunggu Bayar (Kunjungan + Penjualan Langsung), Total Pemasukan Shift Aktif | Fokus transaksi kasir |
| **Gudang / Admin Gudang** | Gudang Pusat / Cabang | Stok Minimum, Barang Mendekati Expired, PO/Penerimaan Berjalan, Mutasi `in_transit`, Stock Opname Menunggu Approval | Tidak melihat data pasien |
| **Keuangan / Akunting** | Semua / Cabang Izin | KPI Pendapatan vs Biaya, Rekap Shift Kasir (`List Open Close`), Saldo Deposit Aktif, Rekonsiliasi Pending | Tidak melihat data rekam medis |
| **Admin Ecommerce** | Gudang/Alokasi Online | Order Online Pending, Stok Alokasi Ecommerce, Promo Aktif | Tidak melihat data pasien klinis |
| **HR / Data Entry / IT Admin** | Sesuai Penugasan | HR: Ringkasan Karyawan & Role per Cabang; Data Entry: Antrean Input; IT Admin: Status Sistem & Audit Log Terbaru | IT Admin tidak melihat data medis pasien |

---

## 3. Informasi, Widget, & Field yang Ditampilkan

### 3.1 Header & Filter Global
- **Judul & Konteks Cabang**: Menampilkan cabang aktif (`activeBranchName`, mis. `01 — Cerme` atau `Semua Cabang` jika diizinkan).
- **Filter Periode**: `Hari Ini`, `7 Hari Terakhir`, `Bulan Ini`, `Custom` (memengaruhi widget KPI & grafik tren; widget antrean hari ini tetap berlabel `Hari Ini`).
- **Aksi Cepat (berdasarkan izin)**:
  - Resepsionis: `+ Daftar Kunjungan`, `+ Pasien Baru`
  - Dokter: `Buka Antrean Pemeriksaan`
  - Apoteker: `Penjualan Langsung`, `Cek Resep Masuk`
  - Kasir: `Buka / Tutup Shift`, `Buka POS`
  - Gudang: `Mutasi Produk`, `Stock Opname`

### 3.2 Kartu KPI (Maksimal 4–6 Kartu, Angka Tabular)
> Aturan `DESIGN.md`: `null` bukan `0`; jangan tampilkan `% pertumbuhan` jika periode pembanding belum tersedia; jangan mencampur jumlah produk dengan jumlah treatment.
1. **Total Kunjungan / Pasien** (periode terpilih + pembanding jika ada).
2. **Pendapatan Kotor / Bersih** (khusus role berizin keuangan/owner/admin cabang).
3. **Total Tindakan (Treatment)** vs **Total Penjualan Produk** (terpisah jelas).
4. **Biaya Operasional** (khusus Keuangan/Owner).
5. **Ringkasan Infrastruktur** (Cabang Aktif, Gudang Aktif, SDM Aktif — sudah ada di baseline, dipertahankan untuk Admin/IT/Owner).

### 3.3 Grafik & Visualisasi (Khusus Role Manajemen/Keuangan/Admin Cabang)
1. **Tren Pendapatan (Line/Area 2 Seri)**: Seri `Treatment` vs seri `Produk` berdasarkan filter periode.
2. **Distribusi per Cabang (Donut / Bar + Tabel Alternatif)**: Hanya menampilkan cabang yang diizinkan user.

### 3.4 Ringkasan Operasional & Antrean Kerja (Prioritas Utama Role Operasional)
Kartu dengan angka klik-langsung ke halaman daftar dengan filter status terkait:
- **Menunggu Dokter** (`waiting`) → ke `/clinical/queue`
- **Dalam Pemeriksaan / Tindakan** (`in_progress`) → ke `/treatments/orders`
- **Resep Menunggu Apotek / Siap Serah** → ke `/pharmacy/orders`
- **Tagihan Menunggu Bayar** (`unpaid`) → ke `/pos`
- **Mutasi `in_transit` / Opname Pending** → ke `/inventory/mutations` atau `/inventory/opnames`

### 3.5 Panel Informasi Pendukung
1. **Stok Perlu Perhatian**: Produk di bawah stok minimum & produk mendekati tanggal kedaluwarsa (nama produk, lokasi gudang/cabang, sisa stok/expired) → klik ke `/inventory/stocks`.
2. **Promo & Diskon Aktif Terdekat**: Nama event/promo aktif, periode berlaku, target (`Produk`/`Treatment`/`Anggota`) → hanya event valid.
3. **Aktivitas Terbaru**: Waktu, tipe aktivitas, nomor referensi, status (dengan **masking nama/ID pasien** sesuai izin role).

---

## 4. Aturan Bisnis & Validasi
1. Data KPI dihitung dari transaksi aktual di database (tidak boleh hardcode).
2. Semua query wajib menerapkan filter `branch_id` sesuai `active_branch_id` di session dan `user_branches` milik user.
3. Jika user belum memiliki izin melihat omzet/keuangan, backend **tidak mengirim** angka pendapatan/biaya dalam Inertia props (bukan sekadar disembunyikan di frontend).

---

## 5. Endpoint Backend & Komponen Frontend
- **Backend**:
  - Service / Action: `src/actions/dashboard.rs` (`build_dashboard_data`, `resolve_branch_scope`, `compute_kpis`, `compute_queues_and_activities`, `fetch_low_stock_alerts`, `fetch_role_counts`, `fetch_calendar_and_promotions`)
  - Controller (Handler): `src/http/handlers/dashboard.rs` (`show`)
  - Route: `GET /dashboard` (`src/routes/web.rs`)
  - Test target: `tests/dashboard_test.rs` (verifikasi scoping cabang & pemisahan props antar role)
- **Frontend**:
  - Page: `resources/js/pages/dashboard/Index.tsx`
  - Reusable Components (`resources/js/components/`): `StatCard`, `TaskCard`, `DataTable`, `EmptyState`, `ErrorState`, `Skeleton`, Chart wrapper.
  - Responsif: `320px` (mobile: antrean kerja mendesak di atas, KPI 1–2 kolom) hingga `1536px+` (desktop: grid 4 kolom).

---

## 6. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Spesifikasi lengkap Dashboard disusun berdasarkan `DESIGN.md` & `detailbisnis.md` | `Selesai` |
| 2026-12-04 | Optimasi query Dashboard skala jutaan transaksi: mengganti seluruh full-table load di Rust dengan agregasi SQL (`SUM`/`COUNT` + filter rentang tanggal), menghapus N+1 query `Patient` pada aktivitas kunjungan (`LEFT JOIN`), paralelisasi via `tokio::join!`, dan penambahan indeks komposit (`payments`, `visits`, `treatment_orders`, `appointments`) | `Selesai` |
| 2026-12-04 | Rebuild penuh Sidebar (14 menu + submenu collapsible + visual klinik), Topbar (search cepat, notifikasi, role badge), MobileNav 5-tab, dan Dashboard (5 KPI real DB, antrean operasional klik-langsung, Kalender Program & Jadwal, Jumlah Karyawan per Role, Stok Perlu Perhatian, Aktivitas Terbaru, Promo Mendatang, Aksi Cepat) | `Selesai` |
| 2026-12-04 | Refaktor controller `handlers/dashboard.rs` agar ramping dengan memecah service query ke `src/actions/dashboard.rs` + menambahkan panel `Stok Perlu Perhatian` | `Selesai` |
