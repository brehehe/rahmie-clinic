# Menu 07 — Kasir & Web POS (Full-Screen)

## Status
`Selesai` — Layar penuh (full-screen viewport) tanpa sidebar untuk transaksi kasir cepat, split/partial payment, deposit pasien, shift kasir, dan cetak struk.

## Route & Handler
- `GET /pos` → `pos::index` (`resources/js/pages/pos/Index.tsx`)
- `POST /pos/invoices/{invoice}/pay` → `pos::store_payment` (mewajibkan shift aktif untuk pembayaran langsung, dan membuka akses penyerahan Apotek ke `ready_for_pickup` saat invoice lunas)
- `POST /pos/deposits` → `deposits::store` untuk top-up dari antrean billing atau detail invoice
- `GET /finance/deposits` untuk saldo dan mutasi. `GET /finance/deposits/patients` untuk pencarian pasien berdasarkan nama atau nomor RM
- `GET /pos/refunds` dan `POST /pos/refunds` membuka pencarian invoice dan pengajuan per pembayaran. `POST /pos/refunds/{refund}/approve` untuk petugas lain yang berizin.
- `POST /pos/sessions/open` → `pos::open_session`
- `POST /pos/sessions/{cashier_session}/close` → `pos::close_session`

## Fitur Lengkap
1. **Full-Screen Split Workspace**:
   - Top bar dengan status shift kasir (`Buka Shift` / `Tutup Shift & Rekonsiliasi`), ringkasan tagihan (`Belum Bayar`, `Sebagian`, `Lunas`, `Terkumpul`), tautan cepat ke `Serah Terima Apotek` dan `← Dashboard`.
   - Panel kiri: Pencarian real-time (`invoice_number`, nama pasien, kode RM), filter status, dan daftar antrean tagihan.
   - Rincian tagihan menampilkan tindakan, apotek, konsultasi, saldo deposit pasien aktif, riwayat pembayaran, dan **Terminal Pembayaran**.
   - Finalisasi konsultasi memasukkan tindakan ke invoice kunjungan bersama resep bila tersedia. Jumlah tindakan ditagihkan satu kali. Tagihan lama yang masih memiliki tindakan tertunda dapat dilengkapi dari POS.
2. **Metode Pembayaran & Split/Partial Payment**:
   - Mendukung pembayaran penuh (`Lunas Penuh`), `Bayar 50%`, maupun nominal kustom (cicilan/sebagian).
   - Metode: `Tunai` (nominal cepat & hitung kembalian otomatis), `QRIS`, `Transfer Bank`, `Kartu EDC`, dan `Deposit Pasien` (via `SelectSearch`).
   - Saldo Anggota berlaku jika fitur dan batas D12 dikonfigurasi. Nominal dibatasi oleh saldo, sisa tagihan, dan sisa kuota pada invoice. Saldo berkurang bersamaan dengan pencatatan pembayaran.
3. **Refund, Struk & Rekonsiliasi Shift**:
   - Refund saldo anggota kembali ke pemilik semula setelah persetujuan. Refund deposit kembali ke akun deposit yang membayar invoice dan mencatat nomor refund pada ledger deposit. Jika pembayaran campuran, tiap sumber punya pengajuan tersendiri.
   - Modal preview struk pembayaran dengan tombol `Cetak Struk` (`window.print()`).
   - Modal tutup shift menghitung kas tunai yang diharapkan (`opening_cash + cash_collected - cash_refunded` untuk refund yang diatribusikan ke shift), selisih kas fisik, dan alasan selisih.

## Alur Deposit Pasien

1. Buka shift di cabang aktif. Dari **Antrean Billing** atau **Detail** invoice pasien, klik **Top-up deposit**, pilih pasien, masukkan nominal, lalu pilih metode penerimaan. Tunai, QRIS, transfer bank, dan kartu EDC dicatat sesuai metode yang dipakai.
2. Buka **Detail** invoice yang terhubung ke pasien tersebut. Pada **Terminal Pembayaran**, pilih **Deposit Pasien** dan akun saldo di cabang invoice. Nominal awal adalah nilai terkecil dari saldo akun dan sisa invoice. Kasir dapat mengurangi nominal itu sebelum mengonfirmasi.
3. Setelah konfirmasi, saldo dan sisa invoice berkurang sesuai nominal pembayaran. Bila invoice masih berstatus **Sebagian Dibayar**, pilih metode lain atau akun deposit lain untuk mencatat pembayaran berikutnya.
4. Periksa mutasi di **Keuangan → Deposit Pasien**. Top-up mencatat penerimaan pada shift sesuai metode yang dipilih. Pemakaian saldo tercatat sebagai pembayaran invoice tanpa menambah penerimaan tunai. Refund pembayaran deposit yang disetujui mengembalikan saldo ke akun asal.

Deposit rupiah dibedakan dari jatah sesi atau Qty. Pembayaran invoice dengan metode Deposit mengurangi saldo rupiah. Perubahan Qty dicatat melalui transaksi penyesuaian oleh petugas berizin.

```mermaid
flowchart TD
    A[Buka shift dan pilih pasien] --> B[Top-up dengan metode penerimaan]
    B --> C[Saldo deposit bertambah dan BKM tercatat]
    C --> D[Pilih Deposit Pasien pada invoice pasien dan cabang yang sama]
    D --> E[Konfirmasi nominal yang tidak melebihi saldo dan sisa invoice]
    E --> F[Saldo terpotong dan pembayaran invoice tercatat]
    F --> G{Invoice lunas?}
    G -->|Belum| H[Bayar sisa dengan metode atau akun lain]
    G -->|Ya| I[Invoice lunas]
    F --> J[Refund deposit yang disetujui]
    J --> K[Saldo kembali ke akun asal dan mutasi tercatat]
```

## Changelog
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Implementasi penuh Kasir / Web POS Full-Screen, manajemen shift kasir (buka/tutup & rekonsiliasi), multi-metode + deposit pasien, partial payment, riwayat pembayaran, dan cetak struk | `Selesai` |
| 2026-12-04 | Penyesuaian UI Web Desktop POS klasik (Desktop Shortcuts, Start Menu bertingkat: `1. Master Aplikasi` → Printer Manager, `2. Master POS`, `3. Cashier` → Open/Close/List Shift & Cashier, `6. Reports` → Sales/Recap/Discount/SSR/Cancel/Product/Komisi, Taskbar bawah, dan Window Manager minimize/maximize/close) | `Selesai` |
| 2026-12-04 | Penambahan CRUD billing langsung di Kasir (`+ Billing Baru`, edit inline item/qty/harga pada tabel `Rincian Item Tagihan`, `Hapus / Void`), format pemisah ribuan titik (`145.000`) pada seluruh input harga/nominal, serta validasi ketat agar qty tidak melebihi stok produk tersedia (frontend & backend) | `Selesai` |
| 2026-12-04 | Optimasi paginasi Sales Report skala jutaan transaksi (`« First`, `‹ Prev`, `Next ›`, `Last »` via backward B-tree scan tanpa `COUNT(*)` penuh, opsi `All (1.000 terbaru)`, dan bar paginasi tetap di bawah) serta export PDF penuh via background queue job (`GeneratePosReportPdf`) dengan polling & auto-download otomatis saat selesai | `Selesai` |
| 2026-12-04 | Optimasi penuh query workspace POS (`get_pos_workspace_data` & `close_cashier_session`): menghapus full-table load `users` dan `product_stocks`, menggabungkan `payment_allocations` + `payments` via `INNER JOIN`, agregasi shift kasir langsung di PostgreSQL, paralelisasi 10 query workspace via `tokio::join!`, serta migrasi indeks (`payments`, `cashier_sessions`, `deposits`, `product_stocks`, `pharmacy_orders`) | `Selesai` |
