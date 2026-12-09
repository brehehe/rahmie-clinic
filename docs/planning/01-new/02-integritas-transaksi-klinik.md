# Fase 2 — Integritas Transaksi Klinik & Kasir

> Bagian dari [Fase Perbaikan 01](README.md). Prasyarat: [Fase 1](01-keamanan-dan-otorisasi.md).
> **Risiko utama**: nomor antrean ganda, pembayaran tanpa shift, harga diubah kasir, kelebihan bayar, deposit pasien lain, nomor dokumen tabrakan, komisi dibayar sebelum lunas.
> **Status: `Teruji` (9 Desember 2026)** — kode, 13 test baru, fmt, clippy, typecheck, lint, dan build lulus. Lihat §8.

## 1. Tujuan fase

Memastikan setiap transaksi klinik dan kasir menghasilkan angka yang benar dan tidak dapat dipalsukan lewat request langsung. Fase ini mengubah *service*, sehingga semua test alur yang ada harus diperbarui dan ditambah.

## 2. Temuan yang harus ditutup

| ID | Temuan | Lokasi | Dampak |
| :--- | :--- | :--- | :--- |
| T1 | Nomor antrean memakai `MAX(queue_number)+1` tanpa lock/unique | `src/actions/clinical.rs:85` | Dua resepsionis bersamaan mendapat nomor sama |
| T2 | Pembayaran tidak mewajibkan shift aktif | `src/http/handlers/pos.rs:135`, `src/actions/pharmacy_pos.rs:160` | Kas tidak terkait laci; rekonsiliasi shift tidak utuh |
| T3 | Harga tagihan diambil dari nilai kiriman client | `src/actions/pos.rs:1191`, `src/actions/pharmacy_pos.rs:36` | Kasir dapat mengubah harga master |
| T4 | Tidak ada validasi sisa tagihan | `src/actions/pharmacy_pos.rs:285` | `paid_amount` bisa melampaui `grand_total` |
| T5 | Deposit tidak divalidasi kepemilikannya | `src/actions/pharmacy_pos.rs:211-247` | Deposit pasien lain dapat dipakai |
| T6 | Komisi 5% hardcode, dibuat saat `completed` | `src/actions/treatments.rs:345-366` | Komisi dibayar sebelum lunas; tidak ada reversal |
| T7 | Visit tidak pernah menjadi `completed` | `src/actions/clinical.rs:523` | Laporan kunjungan selesai selalu 0 |
| T8 | Penomoran PO/LPB/BKB/STO memakai suffix timestamp | `src/actions/inventory.rs:862`, `1103`, `1240`, `1748` | Format tidak sesuai `detailbisnis.md` §23; risiko tabrakan |
| T9 | `sale_type` tidak konsisten (`"direct"` vs `"direct_sale"`) | `src/actions/pharmacy_pos.rs:86` vs `src/http/handlers/pharmacy.rs:388` | Blokir obat wajib resep tidak berjalan di alur edit |
| T10 | Konversi uang melalui `f64` | POS, apotek, inventory | Selisih pembulatan pada nilai besar/desimal |
| T11 | Tahun/bulan nomor dokumen hardcode `2026, 12` | beberapa pemanggilan `next_document_number` | Nomor dokumen salah setelah pergantian periode |

## 3. Rencana kerja

### 3.1 Antrean atomik (T1)

1. Buat tabel `visit_queue_sequences` (branch, poli, business_date, last_number) atau gunakan `document_sequences` dengan `doc_type = 'QUEUE'`.
2. Alokasikan nomor di dalam transaksi yang sama dengan pembuatan visit, memakai `INSERT ... ON CONFLICT DO UPDATE ... RETURNING` seperti `next_document_number`.
3. Tambahkan unique index `(branch_id, poli_name, business_date, queue_number)`.
4. Perbarui `register_visit` dan check-in booking agar memakai alokasi baru.
5. Simpan `business_date` eksplisit pada visit agar antrean lintas tengah malam konsisten.

### 3.2 Shift kasir wajib (T2)

1. Pisahkan aturan: tunai **wajib** shift aktif; non-tunai mengikuti keputusan client (D20) — default tahap ini: wajib untuk semua metode kecuali diputuskan lain.
2. `process_invoice_payment` menerima `cashier_session_id` non-optional dan memverifikasi sesi `open`, milik pengguna, dan cabang invoice.
3. Handler `store_payment` menolak `409` bila tidak ada shift aktif, dengan pesan yang jelas di UI.
4. Tutup shift menolak pembayaran baru setelah `closed` (pengecekan sudah ada di query sesi; pastikan juga di pembayaran).
5. Catat `cash_movements` untuk cash-in/cash-out bila ditambahkan kemudian; bukan bagian fase ini.

### 3.3 Harga server-side (T3)

1. `create_pos_invoice`/`update_pos_invoice` mengabaikan `unit_price` dari client; hitung dari master (`products.sell_price`, `treatments.base_price`) dengan snapshot.
2. Bila kasir diberi wewenang diskon manual, gunakan jalur diskon eksplisit (permission + limit + approval), bukan dengan mengubah `unit_price`.
3. Penjualan langsung apotek: `unit_price` dihitung dari `products.sell_price`; jangan pakai nilai form.
4. Tambahkan test: request dengan `unit_price` rendah tetap ditagih sesuai master.

### 3.4 Pembayaran dan deposit (T4, T5)

1. Hitung `outstanding = grand_total - paid_amount - refunded_amount`; tolak bila `amount > outstanding` (`422`).
2. Untuk deposit: verifikasi `deposit.patient_id == invoice.patient_id` (bila invoice punya pasien) dan `deposit.branch_id` sesuai aturan cabang (D14); blokir lintas pasien.
3. Validasi `cash_received >= amount` untuk metode tunai; simpan kembalian.
4. Idempotency key tetap; pastikan retry mengembalikan payment yang sama tanpa alokasi ganda.

### 3.5 Siklus visit dan komisi (T6, T7)

1. Tambahkan transisi `examined → in_treatment` saat treatment pertama dimulai, dan `in_treatment → completed` saat seluruh treatment wajib selesai dan invoice terkait lunas (atau aturan D02 yang disetujui).
2. Visibilitas status harus konsisten di registrasi, antrean TV, dan laporan.
3. Komisi:
   - Buat komisi saat **pembayaran lunas** (bukan saat completed), dengan `source_type`, `source_id`, dan snapshot rate.
   - Rate diambil dari master komisi (tabel baru atau konfigurasi), bukan `5.0` hardcode.
   - Saat void/refund, buat entri `reversed` yang merujuk earning asli; jangan menghapus.
   - Komisi rekomendasi produk dihitung dari item invoice yang eligible saat lunas.

### 3.6 Nomor dokumen (T8, T11)

1. Ganti generator di inventory agar semua dokumen memakai `next_document_number` dengan `DocumentType` yang sesuai (`GoodsReceipt` → BTB, `StockTransferOut` → BKB, `StockOpname` → STO, `StockAdjustment` → ADJ, tambahkan `PurchaseOrder` → PO jika diperlukan).
2. Turunkan tahun/bulan dari tanggal bisnis (Asia/Jakarta), bukan konstanta.
3. Pastikan `document_sequences` unik per `(branch, doc_type, year, month)` dan nomor tidak didaur ulang setelah cancel.
4. Hapus format `LPB-123456`; migrasikan tampilan dokumen lama bila perlu (histori tetap terbaca).

### 3.7 Uang desimal (T10)

1. Gunakan operasi `Decimal` langsung (`+`, `-`, `*` dengan `Decimal::from(i32)`), hapus pola `to_string().parse::<f64>()`.
2. Bila perlu konversi untuk agregasi laporan, lakukan di SQL `numeric`, bukan di Rust `f64`.
3. Tambahkan test dengan nilai besar dan sen (mis. `0.01`) untuk memastikan tidak ada drift.

### 3.8 `sale_type` (T9)

1. Tetapkan satu nilai kanonik (`direct_sale`) di konstanta bersama.
2. Perbarui data lama atau dukung kedua nilai saat baca, lalu hapus dukungan lama setelah migrasi.
3. Tambahkan test: edit penjualan langsung tidak bisa menyisipkan produk wajib resep.

## 4. Kriteria keluar

- [ ] Dua registrasi paralel menghasilkan nomor antrean berbeda (test konkurensi).
- [ ] Pembayaran tunai tanpa shift ditolak `409`; setelah buka shift berhasil.
- [ ] Tagihan memakai harga master meskipun client mengirim harga lain.
- [ ] `amount > outstanding` ditolak; `paid_amount` tidak pernah melebihi `grand_total`.
- [ ] Deposit pasien lain ditolak.
- [ ] Komisi tidak muncul sebelum lunas; void menghasilkan entri `reversed`.
- [ ] Visit mencapai `completed` dan laporan menghitungnya.
- [ ] Semua nomor dokumen mengikuti format `detailbisnis.md` §23.
- [ ] Tidak ada konversi uang `f64` pada jalur transaksi.

## 5. Test yang wajib ditambahkan

| ID | Skenario | Harapan |
| :--- | :--- | :--- |
| TRX-01 | 10 registrasi paralel cabang 01 poli sama | 10 nomor unik, tanpa gap palsu |
| TRX-02 | Bayar invoice tanpa shift | `409`, invoice tetap `issued` |
| TRX-03 | Bayar dengan `unit_price` lebih rendah | Tagihan sesuai master |
| TRX-04 | Bayar melebihi sisa tagihan | `422` |
| TRX-05 | Deposit milik pasien lain | `404`/`422`, saldo tidak berubah |
| TRX-06 | Retry idempotency key sama | Satu payment, satu alokasi |
| TRX-07 | Complete treatment lalu void invoice | Komisi `reversed`, bukan dihapus |
| TRX-08 | Treatment terakhir selesai + invoice lunas | Visit `completed` |
| TRX-09 | Buat PO/LPB/BKB/STO | Format nomor sesuai, unik |
| TRX-10 | Total dengan pecahan 0.01 × banyak qty | Tidak ada drift Desimal |

## 6. Rollback

- Perubahan service dan migrasi nomor dokumen tidak destruktif; nomor lama tetap tersimpan.
- Bila antrean baru bermasalah, fallback ke alokasi lama **hanya** untuk cabang yang belum dimigrasikan.
- Perubahan komisi memerlukan skrip rekonsiliasi: komisi lama yang sudah `earned` sebelum lunas harus ditandai agar tidak dibayar ganda.

## 7. Risiko

- Perubahan status visit memengaruhi tampilan antrean, TV, dan laporan; uji semua halaman terkait.
- Pembayaran wajib shift dapat menghambat operasional bila kasir lupa buka shift; sediakan pesan dan pintasan buka shift di layar POS.
- Rekonsiliasi komisi lama harus disetujui finance sebelum dijalankan.

## 8. Hasil implementasi (9 Desember 2026)

Status: **`Teruji`**. Ringkasan per temuan:

| ID | Status | Implementasi |
| :--- | :--- | :--- |
| T1 | Selesai | Tabel `visit_queue_counters` + `next_queue_number` (upsert serial) dan unique index `(branch_id, poli, business_date, queue_number)`; `MAX+1` dihapus |
| T2 | Selesai | `process_invoice_payment` mewajibkan shift `open` milik kasir di cabang invoice (`409` bila tidak ada) |
| T3 | Selesai | `create/update_pos_invoice` dan penjualan langsung mengambil harga dari master (`products.sell_price`, `treatments.base_price`); `unit_price` dari client dihapus |
| T4 | Selesai | `amount > outstanding` ditolak `422`; `paid_amount` tidak melampaui `grand_total` |
| T5 | Selesai | Deposit harus milik pasien & cabang invoice (`404`) |
| T6 | Selesai | Komisi dibuat `pending` saat tindakan selesai, `earned` saat invoice lunas, `reversed` saat void |
| T7 | Selesai | Visit `examined → in_treatment` saat tindakan mulai, `completed` saat semua treatment selesai dan invoice lunas |
| T8 | Selesai | PO/BTB/BKB/STO memakai `document_sequences` (`PO`, `BTB`, `BKB`, `STO`) |
| T9 | Selesai | Konstanta `SALE_TYPE_DIRECT = "direct_sale"`; data lama dimigrasikan |
| T10 | Selesai (jalur transaksi) | Total POS/penjualan langsung memakai operasi `Decimal`; konversi `f64` tersisa di laporan agregat |
| T11 | Selesai | Tahun/bulan nomor dokumen dari tanggal bisnis Asia/Jakarta (`clinic_date_now` + `document_period`) |

Perubahan pendukung:

- `visits.business_date` ditambahkan (backfill dari `checked_in_at` di zona Asia/Jakarta).
- `invoice_items` unik per invoice (bukan global), sehingga produk/tindakan yang sama dapat dijual di invoice berbeda.
- `visit_number` memakai UUID heksadesimal penuh (prefix 8 karakter bertabrakan dalam milidetik yang sama).

Bukti validasi:

- `cargo fmt --all -- --check` — lulus
- `cargo clippy --all-targets -- -D warnings` — 0 temuan
- `cargo test -- --test-threads=1` — 51 test lulus, termasuk 13 test baru di `tests/transaction_integrity.rs`
- `npm run types:check`, `npm run check`, `npm run build` — lulus

Catatan:

- Pembayaran non-tunai juga mewajibkan shift (default tahap ini); menunggu keputusan D20 bila ingin dilonggarkan.
- Rate komisi masih `5%` tetap; pemindahan ke master komisi masuk Fase 3/HR.
- Testing wajib serial (`--test-threads=1`) karena seluruh test berbagi satu database.
