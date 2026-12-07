# Menu 07 — Kasir & Web POS (Full-Screen)

## Status
`Selesai` — Layar penuh (full-screen viewport) tanpa sidebar untuk transaksi kasir cepat, split/partial payment, deposit pasien, shift kasir, dan cetak struk.

## Route & Handler
- `GET /pos` → `pos::index` (`resources/js/pages/pos/Index.tsx`)
- `POST /pos/invoices/{invoice}/pay` → `pos::store_payment` (otomatis mengaitkan `cashier_session_id` aktif jika ada, dan membuka Hard Gate Apotek ke `ready_for_pickup` saat invoice lunas)
- `POST /pos/sessions/open` → `pos::open_session`
- `POST /pos/sessions/{cashier_session}/close` → `pos::close_session`

## Fitur Lengkap
1. **Full-Screen Split Workspace**:
   - Top bar dengan status shift kasir (`Buka Shift` / `Tutup Shift & Rekonsiliasi`), ringkasan tagihan (`Belum Bayar`, `Sebagian`, `Lunas`, `Terkumpul`), tautan cepat ke `Serah Terima Apotek` dan `← Dashboard`.
   - Panel kiri: Pencarian real-time (`invoice_number`, nama pasien, kode RM), filter status, dan daftar antrean tagihan.
   - Panel kanan: Rincian item tagihan (`Tindakan`, `Apotek`, `Konsultasi`), saldo deposit pasien aktif, riwayat pembayaran, dan **Terminal Pembayaran**.
2. **Metode Pembayaran & Split/Partial Payment**:
   - Mendukung pembayaran penuh (`Lunas Penuh`), `Bayar 50%`, maupun nominal kustom (cicilan/sebagian).
   - Metode: `Tunai` (nominal cepat & hitung kembalian otomatis), `QRIS`, `Transfer Bank`, `Kartu EDC`, dan `Deposit Pasien` (via `SelectSearch`).
3. **Struk & Rekonsiliasi Shift**:
   - Modal preview struk pembayaran dengan tombol `Cetak Struk` (`window.print()`).
   - Modal tutup shift menghitung kas tunai yang diharapkan (`opening_cash + cash_collected`), selisih kas fisik, dan alasan selisih.

## Changelog
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Implementasi penuh Kasir / Web POS Full-Screen, manajemen shift kasir (buka/tutup & rekonsiliasi), multi-metode + deposit pasien, partial payment, riwayat pembayaran, dan cetak struk | `Selesai` |
| 2026-12-04 | Penyesuaian UI Web Desktop POS klasik (Desktop Shortcuts, Start Menu bertingkat: `1. Master Aplikasi` → Printer Manager, `2. Master POS`, `3. Cashier` → Open/Close/List Shift & Cashier, `6. Reports` → Sales/Recap/Discount/SSR/Cancel/Product/Komisi, Taskbar bawah, dan Window Manager minimize/maximize/close) | `Selesai` |
| 2026-12-04 | Penambahan CRUD billing langsung di Kasir (`+ Billing Baru`, edit inline item/qty/harga pada tabel `Rincian Item Tagihan`, `Hapus / Void`), format pemisah ribuan titik (`145.000`) pada seluruh input harga/nominal, serta validasi ketat agar qty tidak melebihi stok produk tersedia (frontend & backend) | `Selesai` |
| 2026-12-04 | Optimasi paginasi Sales Report skala jutaan transaksi (`« First`, `‹ Prev`, `Next ›`, `Last »` via backward B-tree scan tanpa `COUNT(*)` penuh, opsi `All (1.000 terbaru)`, dan bar paginasi tetap di bawah) serta export PDF penuh via background queue job (`GeneratePosReportPdf`) dengan polling & auto-download otomatis saat selesai | `Selesai` |
| 2026-12-04 | Optimasi penuh query workspace POS (`get_pos_workspace_data` & `close_cashier_session`): menghapus full-table load `users` dan `product_stocks`, menggabungkan `payment_allocations` + `payments` via `INNER JOIN`, agregasi shift kasir langsung di PostgreSQL, paralelisasi 10 query workspace via `tokio::join!`, serta migrasi indeks (`payments`, `cashier_sessions`, `deposits`, `product_stocks`, `pharmacy_orders`) | `Selesai` |
