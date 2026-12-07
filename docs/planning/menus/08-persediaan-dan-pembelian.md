# Menu 08: Persediaan, Pembelian (PO), Mutasi, & Stok Opname (`/inventory/stocks`)

> **Nomor Urut / Tahap**: Tahap 2 — Menu #8  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian 2 & 6, [DESIGN.md](../../DESIGN.md)  
> **Status Implementasi**: `Selesai & Terverifikasi`

---

## 1. Daftar Submenu Mandiri Persediaan (Sidebar)
| Submenu | Route List | Route Create / Edit / Detail | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| **Stok Gudang** | `/inventory/stocks` | — | Monitoring stok fisik, reserved, in-transit, karantina, & stok minim per gudang |
| **Produk** | `/inventory/products` | `/inventory/products/create`, `/{product}`, `/{product}/edit` | Master katalog produk skincare & obat, satuan, stok minimum, & flag wajib resep |
| **Harga Jual** | `/inventory/prices` | `POST /inventory/prices/{product}` | Pengaturan harga beli, harga jual (Rp), & margin keuntungan per produk |
| **Supplier** | `/inventory/suppliers` | `/inventory/suppliers/create`, `/{supplier}`, `/{supplier}/edit` | Master pemasok, kontak PIC, alamat, & termin pembayaran (TOP) |
| **Pembelian (PO)** | `/inventory/purchases` | `/inventory/purchases/create`, `/{purchase_order}`, `/{purchase_order}/edit` | Purchase Order (`draft` / `received`), edit draft, terima barang, & batalkan PO |
| **Penerimaan (LPB)** | `/inventory/receipts` | `/inventory/receipts/{receipt}` | Daftar & detail bukti penerimaan barang (`LPB-...`) beserta mutasi stok masuk |
| **Mutasi Produk (BKB)** | `/inventory/mutations` | `/inventory/transfers/create`, `/{transfer}` | Transfer stok antar gudang, kirim (`dispatch`), & terima (`receive`) |
| **Stock Opname (STO)** | `/inventory/opnames` | `/inventory/opnames/create`, `/{opname}` | Hitung fisik persediaan, selisih otomatis, & persetujuan Maker-Checker |
| **Stok Masuk** | `/inventory/stock-in` | `/inventory/stock-in/create` | Riwayat stok masuk & pencatatan penyesuaian masuk manual |
| **Stok Keluar** | `/inventory/stock-out` | `/inventory/stock-out/create` | Riwayat stok keluar & pencatatan barang rusak / expired / penyesuaian keluar |

---

## 2. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan | Status |
| :--- | :--- | :--- |
| 2026-12-04 | Implementasi lengkap Menu 08: stok per gudang, PO, master produk, master supplier, kartu stok, mutasi BKB, opname STO, query paralel `tokio::join!`, dan migrasi indeks performa | `Selesai` |
| 2026-12-04 | Pemisahan menu khusus **Pembelian & Penerimaan (PO/LPB)** dengan halaman dedicated `/inventory/purchases`, `/create`, `/{id}`, `/{id}/edit`, serta tabel `purchase_order_items` | `Selesai` |
| 2026-12-04 | Pemecahan penuh submenu Persediaan menjadi 10 menu mandiri di sidebar (`Stok Gudang`, `Produk`, `Harga Jual`, `Supplier`, `Pembelian (PO)`, `Penerimaan (LPB)`, `Mutasi Produk (BKB)`, `Stock Opname (STO)`, `Stok Masuk`, `Stok Keluar`) lengkap dengan route `/create`, `/edit`, dan `/detail` masing-masing | `Selesai` |
