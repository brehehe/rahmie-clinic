# Fase 4 — Persediaan & Pengadaan

> Bagian dari [Fase Perbaikan 01](README.md). Prasyarat: [Fase 1](01-keamanan-dan-otorisasi.md) & [Fase 2](02-integritas-transaksi-klinik.md).
> **Risiko utama**: alur PO/LPB saling bertabrakan, penerimaan tidak sesuai qty, batch/expiry tidak ditegakkan, stok bisa negatif, opname mengabaikan batch.
> **Status: `Teruji` (9 Desember 2026)** — lihat §8. Reservasi stok dan alur manual stock-out ber-approval belum diaktifkan.

## 1. Tujuan fase

Menjadikan stok dan pengadaan dapat dipercaya: setiap pergerakan barang punya dokumen, qty, dan batch yang benar, serta tidak ada saldo negatif atau barang kedaluwarsa yang tetap bisa dijual.

## 2. Temuan yang harus ditutup

| ID | Temuan | Lokasi | Dampak |
| :--- | :--- | :--- | :--- |
| I1 | `submit_purchase_order` set PO `pending` + receipt `pending`; `receive_purchase_order` mensyaratkan PO `draft` | `src/actions/inventory.rs:1867`, `2027` | "Order" lalu "Receive" gagal `409` |
| I2 | Dua jalur penerimaan (`receive_purchase_order`, `create_goods_receipt_from_po` + `approve_goods_receipt`) menambah stok dengan aturan berbeda | `src/actions/inventory.rs:2027`, `2259`, `2328` | Risiko double receive / status tidak konsisten |
| I3 | Penerimaan selalu `qty_received = qty_sent`; `qty_damaged` tidak dipakai | `src/actions/inventory.rs:125-205` | Partial/damaged receipt tidak didukung |
| I4 | `deduct_single_product_stock` memposting `-remaining` hingga `on_hand = 0` | `src/actions/pharmacy_pos.rs:578-700` | Oversell disembunyikan, stok bisa negatif secara logis |
| I5 | Batch/expiry tidak dicek saat jual/dispense | `src/actions/pharmacy_pos.rs:458+` | Barang kedaluwarsa bisa terjual |
| I6 | Opname menyesuaikan satu baris stok per produk, mengabaikan batch | `src/actions/inventory.rs:210-270` | Selisih batch tidak terkoreksi |
| I7 | Reservasi stok (`stock_reservations`, `reserved_qty`) tidak dipakai | `src/actions/inventory.rs`, `pharmacy_pos.rs` | Dua pembeli bisa mengambil stok terakhir |
| I8 | Tidak ada validasi gudang/tujuan terhadap cabang user | handler inventory | IDOR gudang (lihat Fase 1) |
| I9 | `create_stock_transfer` langsung `approved` tanpa alur maker-checker | `src/actions/inventory.rs:1085` | Tidak ada pemisahan tugas |
| I10 | Manual stock movement (`stock-in`/`stock-out`) memungkinkan penyesuaian tanpa approval | `src/actions/inventory.rs:3315` | Selisih stok bisa ditutup tanpa jejak approval |

## 3. Rencana kerja

### 3.1 Satu state machine PO dan penerimaan (I1, I2)

1. Tetapkan status PO final: `draft → approved → sent → partially_received → received → closed / cancelled`.
2. Satu-satunya jalur penambahan stok dari PO adalah **approve goods receipt** (maker-checker). Hapus/arahkan ulang `receive_purchase_order` agar memanggil alur yang sama.
3. `submit_purchase_order` hanya mengubah status PO, tidak membuat receipt. Receipt dibuat eksplisit di `/inventory/receipts/create` atau tombol "Terima".
4. Tambahkan test: order → receive gagal? Tidak. Order → buat receipt → approve berhasil satu kali; retry tidak menambah stok.

### 3.2 Penerimaan partial dan rusak (I3)

1. Tambahkan input `qty_received` dan `qty_damaged` per item pada goods receipt.
2. Approve memposting `on_hand += qty_received`, `quarantined += qty_damaged`, dan sisa PO tetap outstanding.
3. Status berubah `partially_received` bila belum semua item diterima penuh.
4. Batch dibuat dari `qty_received`, bukan qty PO.

### 3.3 Menolak stok kurang dan batch kedaluwarsa (I4, I5)

1. Hapus fallback negatif di `deduct_single_product_stock`; bila stok tidak cukup, batalkan transaksi dengan `409`.
2. Saat jual/dispense, pilih batch FEFO dan lewati batch `expired_date < hari ini`.
3. Bila seluruh batch kedaluwarsa, tolak penjualan dan beri pesan.
4. Update query stok agar `available` tidak menghitung batch kedaluwarsa.

### 3.4 Reservasi stok (I7)

1. Saat invoice/order dibuat (pharmacy, POS, ecommerce), buat `stock_reservations` aktif dan naikkan `reserved_qty`.
2. Saat pembayaran lunas, ubah reservasi menjadi pengurangan `on_hand` dan lepaskan `reserved_qty`.
3. Saat cancel/expired, lepaskan reservasi.
4. Reservasi harus melewati cek `available` yang sama agar dua pembeli tidak oversell.

### 3.5 Opname per batch (I6)

1. Item opname menyimpan `product_batch_id` (migrasi kolom) atau membuat baris per batch.
2. Approve memposting adjustment per batch, bukan menumpuk di satu baris.
3. Perhitungkan movement setelah snapshot (sesuai `detailbisnis.md` §14.3) atau kunci transaksi selama hitung (pilih salah satu, keputusan D30).
4. `STO` posting sekali; approve ulang ditolak.

### 3.6 Transfer dengan maker-checker (I9)

1. `create_stock_transfer` menyimpan `draft`/`submitted` (bukan langsung `approved`).
2. Dispatch hanya oleh user berizin dan setelah approved; receive oleh gudang tujuan.
3. Tambahkan partial receive dan `qty_damaged` pada `stock_transfer_items` (kolom sudah ada, gunakan).
4. Selisih tetap `in_transit` sampai exception ditutup.

### 3.7 Manual stock movement (I10)

1. `stock-in`/`stock-out` manual memerlukan alasan dan, untuk keluar, approval `inventory.approve`.
2. Semua movement memakai `document_number` dari sequence ADJ.
3. Tampilkan jejak: siapa mengajukan, siapa menyetujui.

## 4. Kriteria keluar

- [ ] PO tidak bisa menerima stok tanpa goods receipt yang disetujui.
- [ ] Retry approve receipt tidak menambah stok dua kali.
- [ ] Partial receipt menyisakan outstanding yang terlihat.
- [x] Penjualan barang melebihi stok tersedia ditolak; tidak ada stok negatif.
- [ ] Batch kedaluwarsa tidak dapat dijual/dispense.
- [ ] Opname menghasilkan adjustment per batch dan tidak bisa diposting dua kali.
- [ ] Transfer draft tidak langsung memindahkan stok.

## 5. Test yang wajib ditambahkan

| ID | Skenario | Harapan |
| :--- | :--- | :--- |
| INV-01 | Order PO lalu receive | Receipt `pending`, stok belum bertambah |
| INV-02 | Approve receipt dua kali | Stok hanya bertambah sekali |
| INV-03 | Terima 8 dari 10 | `qty_received=8`, outstanding 2, `partially_received` |
| INV-04 | Dua invoice mengambil stok terakhir | Satu berhasil, satu `409` |
| INV-05 | Jual batch kedaluwarsa | Ditolak |
| INV-06 | Opname beda batch | Adjustment per batch |
| INV-07 | Transfer belum approved lalu dispatch | Ditolak |

## 6. Rollback

- Perubahan status PO/transfer membutuhkan migrasi status data lama; sediakan pemetaan (`received` tetap `received`).
- Reservasi baru tidak boleh menghapus stok lama; hanya menambah `reserved_qty`.
- Migrasi opname per batch harus *additive*.

## 7. Risiko

- Memblokir oversell dapat menghentikan penjualan bila data stok awal tidak akurat. Lakukan stock opname awal sebelum mengaktifkan penolakan keras.
- Alur PO baru mengubah kebiasaan gudang; sediakan panduan singkat dan pesan status yang jelas.

## 8. Hasil implementasi (9 Desember 2026)

Status: **`Teruji`**. Ringkasan per temuan:

| ID | Status | Implementasi |
| :--- | :--- | :--- |
| I1 | Selesai | `submit_purchase_order` hanya mengubah status ke `approved` (tanpa receipt); `receive_purchase_order` = buat receipt `pending`; stok hanya bertambah lewat approve receipt. |
| I2 | Selesai | Satu jalur penerimaan: `create_goods_receipt_from_po` → `approve_goods_receipt`. `receive_purchase_order` didelegasikan ke jalur itu. |
| I3 | Selesai | Tabel `goods_receipt_items` menyimpan qty PO, diterima, rusak, batch, expiry per baris. Approve menerima partial/damaged, sisa PO `partially_received`. |
| I4 | Selesai | Deduksi stok menolak `409` saat stok kurang; tidak ada fallback negatif. |
| I5 | Selesai | FEFO dengan `expired_date >= CURRENT_DATE`; batch kedaluwarsa dilewati, penjualan gagal bila tidak ada stok layak. |
| I6 | Selesai | `stock_opname_items.product_batch_id`; approve menyesuaikan baris stok per batch, movement menyimpan batch. |
| I7 | Belum | Reservasi stok (`stock_reservations`) belum dipakai; penjualan tetap divalidasi saat invoice dan penolakan terjadi di pembayaran. |
| I8 | Selesai (Fase 1) | Scope gudang sudah aktif; endpoint receipt/transfer/opname memvalidasi `require_warehouse_access`. |
| I9 | Selesai | Transfer mulai `draft`; `approve_stock_transfer` (maker ≠ checker, `inventory.approve`); dispatch hanya setelah `approved`. |
| I10 | Sebagian | Manual stock movement tetap memakai `inventory.adjust`; approval terpisah untuk stock-out belum diaktifkan. |

Perubahan pendukung:

- Migrasi `000044` menambah unique index dedupe `stock_movements` dan `stock_opname_items.product_batch_id`.
- Migrasi `000045` membuat `goods_receipt_items`.
- UI: Receipt detail menampilkan qty PO/diterima/rusak; Transfer detail punya tombol Setujui sebelum Kirim.

Bukti validasi:

- `cargo fmt --all -- --check` — lulus
- `cargo clippy --all-targets -- -D warnings` — 0 temuan
- `cargo test -- --test-threads=1` — 63 test lulus, termasuk 6 test baru di `tests/inventory_integrity.rs`
- `npm run types:check`, `npm run check`, `npm run build` — lulus

Catatan:

- Data receipt lama yang belum punya `goods_receipt_items` harus dibuat ulang/di-backfill sebelum approve; approve menolak receipt tanpa baris.
- Reservasi stok dan alur stock-out ber-approval menjadi pekerjaan lanjutan; penolakan oversell saat ini terjadi di pembayaran, bukan saat invoice dibuat.
- Migrasi dedupe `stock_movements` bersifat menambah constraint unik; jika ada duplikat historis, migrasi akan gagal dan perlu pembersihan manual.

### 8.1 Audit ulang (9 Desember 2026)

Audit ulang menemukan bug yang lolos dari fase sebelumnya:

| ID | Temuan | Dampak | Perbaikan |
| :--- | :--- | :--- | :--- |
| I11 | `deduct_single_product_stock` mengurutkan gudang cabang sendiri lebih dulu tetapi tetap mengambil dari gudang cabang lain bila stok cabang sendiri kurang | Stok cabang lain berkurang diam-diam; laporan stok cabang itu salah; cabang tanpa stok tetap bisa menjual | Query dibatasi `w.branch_id = {branch_id}`; stok cabang lain tidak pernah dipakai |
| I12 | `create_direct_pharmacy_sale` tidak memeriksa stok sama sekali | Penjualan langsung bisa melebihi stok; kekurangan baru terlihat di opname | `ensure_branch_stock` menolak `422` sebelum menulis apa pun, memakai definisi "tersedia" yang sama dengan deduksi |
| I13 | `cancel_purchase_order` hanya menerima `draft`/`pending`, padahal `submit_purchase_order` mengubah PO ke `approved` | PO yang sudah disubmit tidak pernah bisa dibatalkan | Filter diperbaiki ke `draft`/`approved`; PO `received` tetap ditolak |
| I14 | `reject_goods_receipt` mencoba mengubah PO ke `draft` dengan filter `status = 'pending'` yang tidak pernah cocok | Penolakan receipt tampak berhasil tetapi status PO tidak berubah sesuai maksud | PO tidak diubah sama sekali: selama receipt masih `pending`, PO memang tetap `approved`/`partially_received` |
| I15 | Ringkasan "Draft PO" menghitung `status IN ('draft','pending')` | Angka draft di UI salah | Hanya `status = 'draft'` |
| I16 | `create_purchase_and_receive` membuat PO langsung `received` dan GR tanpa status, melewati alur approval | Fungsi mati yang bila dipanggil akan membukukan stok tanpa GR disetujui | Dihapus (tidak ada pemanggil) |

Bukti: `tests/branch_stock_isolation.rs` (2 test), `tests/inventory_integrity.rs` (3 test baru). Suite penuh 103 test lulus.

Catatan: I7 (reservasi stok) dan I10 (stock-out ber-approval) tetap menunggu keputusan D25. `quarantined_qty` masih hanya bertambah saat penerimaan rusak dan belum ada alur keluar (release/write-off) — itu keputusan kebijakan, dicatat di [08-register-keputusan-dan-gap.md](08-register-keputusan-dan-gap.md).
