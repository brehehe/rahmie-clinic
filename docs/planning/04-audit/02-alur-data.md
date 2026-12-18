# Alur data dan batas transaksi

Skema aktual ada di [katalog PostgreSQL](03-katalog-skema.md). Garis pada diagram juga mencakup relasi bisnis yang diimplementasikan oleh kode, seperti `invoice_items.source_id` yang polimorfik.

```mermaid
flowchart LR
    P[Pasien] --> A[Booking]
    P --> V[Kunjungan]
    A --> V
    V --> M[Rekam medis]
    M --> T[Order tindakan]
    M --> R[Resep dan order apotek]
    T --> I[Invoice dan item]
    R --> I
    I --> L[Alokasi pembayaran]
    S[Shift kasir] --> Y[Pembayaran]
    Y --> L
    L --> F[Refund dan pemulihan saldo]
    D[Ledger deposit atau reward] --> Y
    F --> D
    Y --> H[Serah terima apotek]
    H --> K[Mutasi stok]
    Q[PO dan LPB] --> K
    X[Transfer dan opname] --> K
    K --> B[Saldo gudang dan batch]
    Y --> Z[Laporan]
    F --> Z
```

## 1. Matriks kepemilikan data

| Batas | Entitas dan aturan | Bukti kode |
|---|---|---|
| Perusahaan | `companies` menaungi cabang, master pasien, katalog, struktur dan master tertentu. Identitas pasien dapat dipakai cabang perusahaan yang sama sesuai izin. | [RBAC](../../../src/actions/rbac.rs) · [Pasien](../../../src/actions/patients.rs) |
| Cabang | `visits`, jadwal, order, POS dan transaksi finance biasanya dibatasi cabang. Pengguna memiliki akses cabang lewat `user_branches`. Cabang aktif pada sesi menjadi konteks operasi baru. Resource yang sudah ada memiliki cabangnya sendiri. | [Middleware Inertia](../../../src/http/middleware/handle_inertia_requests.rs) · [Pindah cabang](../../../src/http/handlers/branch_switches.rs) |
| Gudang dan batch | `warehouses` dapat terikat cabang atau berada di bawah perusahaan. `product_stocks` merekam saldo per gudang, produk, dan batch. Akses ke dokumen gudang harus mengikuti gudang yang ditugaskan. | [RBAC gudang](../../../src/actions/rbac.rs) · [Persediaan](../../../src/actions/inventory.rs) |
| Personel | `users` adalah akun, `employees` adalah data penempatan kerja, `user_roles` dan `role_permissions` menentukan hak. Cakupan kerja tetap dipadukan dengan cabang dan resource. | [Seeder RBAC](../../../database/seeders/rbac.rs) · [SDM](../../../src/actions/hr.rs) |
| File | Rekam medis menyimpan metadata dan jalur file, foto berada pada storage privat. PDF ekspor memakai metadata pemilik/cabang dan file hasil job. | [Klinik](../../../src/actions/clinical.rs) · [Job ekspor](../../../src/jobs/pos_report_export.rs) |

## 2. BP-01 dari resepsionis ke dokter, apotek, dan kasir

1. **Registrasi.** `register_visit` membuat atau mengambil pasien, menaikkan counter `visit_queue_counters` per cabang/poli/tanggal bisnis, membuat `visits`, lalu memperbarui statistik kunjungan pasien. Bagian ini menggunakan transaksi dan menerbitkan event setelah commit. Penyimpanan pilihan `visit_planned_deposits` dilakukan dari handler setelah registrasi.
2. **Booking.** `appointments` merekam waktu yang dipilih dan status `scheduled`. Check-in memindahkan status sebelum membuat kunjungan dalam transaksi yang sama. Batal juga memakai syarat status awal. Pembuatan pasien baru dan pembuatan booking adalah tahap tulis terpisah.
3. **Pemeriksaan.** `medical_records.visit_id` unik. Draft dapat memuat perubahan SOAP, rencana tindakan dan resep. Finalisasi mengunci visit dan membuat data yang dibutuhkan modul berikutnya. `medical_record_photos` dan `medical_record_addenda` berelasi dengan rekam medis. File fisik memiliki lifecycle penyimpanan tersendiri.
4. **Tindakan.** `treatment_orders` serta `treatment_order_items` menyimpan layanan yang direncanakan, pelaksana, kuantitas, dan tarif snapshot. Selesai tindakan membuat/memperbarui baris invoice. `commissions` memakai status, berubah menjadi earned setelah invoice relevan lunas, dengan jalur reversal sesuai aturan.
5. **Resep.** `prescriptions` dan `prescription_items` menjadi sumber `pharmacy_orders` dan `pharmacy_order_items`. Konfirmasi billing dan persetujuan rencana bahan apotek mengatur kesiapan pembayaran/penyerahan. Billing resep ditautkan ke visit yang sama dan tetap dapat ditemukan saat invoice memuat tindakan.
6. **Billing.** `invoices` adalah header dan `invoice_items` menautkan sumber dengan `item_type` dan `source_id`. Tindakan, produk, dan baris order apotek punya sumber berbeda. Migrasi membatasi duplikat item dalam invoice, sementara kode menjaga hubungan antardokumen dan menolak revisi yang tak sesuai setelah pembayaran mulai.
7. **Selesai.** `complete_visit_if_settled` memeriksa seluruh visit. Tindakan dan billing aktif harus selesai/lunas, lalu resep dan produk apotek harus diserahkan atau dibatalkan sesuai status. Konsultasi tanpa dokumen penagihan dapat tetap berstatus `examined`.

[Pendaftaran](../../../src/actions/registrations.rs) · [Pemeriksaan](../../../src/actions/clinical.rs) · [Tindakan](../../../src/actions/treatments.rs) · [Apotek](../../../src/actions/pharmacy.rs) · [Pembayaran dan penyerahan](../../../src/actions/pharmacy_pos.rs)

## 3. BP-02 penjualan langsung dan serah terima

1. Apotek memvalidasi produk tanpa resep, harga master, kontak pelanggan, dan stok layak jual dari gudang cabang. `patient_id` dapat kosong untuk walk-in. `customer_name` dan `customer_phone` disimpan pada order apotek.
2. Pembuatan order, item apotek, invoice, dan item tagihan berjalan bersama. Order mulai `waiting_payment` dan invoice mulai `issued`.
3. Pelunasan menulis pembayaran/alokasi, mengubah status invoice, dan memotong produk biasa. Penguncian baris stok berjalan dalam transaksi pembayaran. Batch dipilih dari kedaluwarsa terdekat untuk stok yang masih layak jual.
4. Apotek menyerahkan barang setelah invoice lunas. `handovers` menyimpan bukti penyerahan. Alur handover menangani pengurangan stok yang belum tercatat dan bahan racikan sesuai rencana. Pemakaian bahan racikan dapat gagal saat penyerahan bila stok sudah tidak cukup.
5. Refund menggunakan sumber payment dan menulis koreksi finansial. Pergerakan balik, inspeksi batch, dan keputusan apakah barang layak kembali dijual masih memerlukan alur retur.

[Order dan pembayaran](../../../src/actions/pharmacy_pos.rs) · [Refund](../../../src/actions/refunds.rs) · [Uji BP-01/BP-02](../../../tests/uat_e2e.rs)

## 4. BP-03 pengadaan, batch, transfer, dan ecommerce

1. **PO.** `purchase_orders` dan `purchase_order_items` menyimpan gudang, supplier, kuantitas, harga, diskon, dan pajak. Submit dari draft menjadikan PO `approved` tanpa LPB. Submit langsung membuat PO `pending` bersama LPB `pending` dan menyalin item PO ke LPB.
2. **LPB.** `goods_receipts` dan `goods_receipt_items` menyimpan kuantitas diterima/rusak dan batch. Jalur terima terpisah menghitung sisa dari PO dan LPB yang sudah disetujui. Approval membuat/perbarui batch dan saldo, mencatat `stock_movements`, dan memajukan pemenuhan PO menjadi parsial atau penuh. Reject mempertahankan jejak LPB.
3. **Mutasi.** `stock_transfers` dan item menyimpan asal/tujuan. Dispatch mengurangi asal. Receive menaikkan tujuan. Penerimaan berulang dijaga oleh transisi status dan transaksi. Jalur opname/adjustment mencatat sebab perubahan tanpa melewati ledger mutasi.
4. **Kelayakan.** Stok layak dihitung dari kuantitas on hand dikurangi reserved dan karantina. Penjualan juga mengecualikan batch kedaluwarsa dan gudang yang tidak sesuai. Kebijakan release dari karantina, retur supplier, dan valuasi akhir belum lengkap.
5. **Ecommerce.** `online_stock_allocations` menetapkan angka per gudang/produk. Order administratif dan item ada di `online_orders` dan `online_order_items`. Status lunas/dikirim dapat tercatat di order. Belum ada debit saldo gudang, konsumsi alokasi, atau payment allocation dari order tersebut.

[Pengadaan dan mutasi](../../../src/actions/inventory.rs) · [Alokasi dan order ecommerce](../../../src/actions/ecommerce.rs) · [Uji persediaan](../../../tests/inventory_integrity.rs)

## 5. Uang, saldo, harga, dan tanggal bisnis

| Data | Sumber dan cara penghitungan | Pemeriksaan pada rekonsiliasi |
|---|---|---|
| Tagihan | Master dan kebijakan harga menghasilkan snapshot di `invoice_items`. Header menyimpan subtotal, diskon, pajak, grand total dan paid amount. | Cocokkan jumlah item, total, komponen pajak jika dipakai, dan outstanding. Riwayat perubahan harga harus tetap terlihat di snapshot. |
| Pembayaran | `payments` menyimpan metode, nominal, shift, dan idempotency key. `payment_allocations` menghubungkan pembayaran ke invoice. | Cocokkan alokasi per payment dan akumulasi per invoice. Ulang permintaan sama tidak boleh menulis payment baru. |
| Kas fisik | `cashier_sessions`, pembayaran metode cash termasuk top-up, dan refund cash. Pembukaan, penerimaan bersih, uang keluar, aktual, serta alasan selisih menjadi angka tutup shift. | Bandingkan rekap POS dengan pembayaran/alokasi. Deposit debit dan saldo anggota harus ditandai sebagai pemakaian saldo. |
| Deposit | `deposits` menyimpan ringkasan saldo dan sisa kuantitas. `deposit_transactions` merekam top-up, pemakaian, penyesuaian dan pengembalian. Rencana deposit di visit merupakan pilihan operasional. | Cocokkan saldo dengan ledger, qty dengan item tagihan dan sumber refund. Rencana di resepsionis belum mengurangi saldo. |
| Reward | `member_reward_ledger` merekam kredit referral, redemption dan pemulihan/reversal. `patients.reward_balance` adalah saldo tersaji. | Cocokkan ringkasan dengan ledger, pemilik saldo, dan transaksi yang menimbulkan mutasi. Keputusan aktivasi diatur lewat feature flag. |
| Pemasukan/pengeluaran non-POS | `incomes` dan `expenses` menggunakan `recorded_on`. Biaya memiliki status persetujuan. | Bedakan cash flow yang disetujui dan antrean biaya. Samakan batas periode antarhalaman. |
| Ringkasan harian | `report_daily_payments` dan `report_daily_invoices` menyimpan rollup yang dibaca laporan. Tabel sumber tetap pembayaran dan invoice. | `reports:reconcile` membandingkan rollup dengan sumber. Uji hari transaksi pada pergantian tanggal WIB dan zona sesi DB. |
| Nomor dokumen | `document_sequences` menyimpan counter. Sebagian dokumen memakai UUID/format sendiri. Beberapa nomor diambil sebelum transaksi dokumennya. | Bedakan keunikan internal dari kebutuhan penomoran tanpa celah. Verifikasi per cabang, periode dan gagal ulang. |

[Sumber angka POS](../../../src/actions/pos.rs) · [Sumber angka finance](../../../src/actions/finance.rs) · [Laporan](../../../src/actions/reports.rs) · [Tanggal bisnis WIB](../../../src/support/business_date.rs)

## 6. Pekerjaan latar dan pemulihan

- Event pendaftaran, resep, tindakan, invoice, pembayaran, penyerahan dan stok memberi sinyal pembaruan ke kanal cabang. Periksa cakupan kanal dan handler secara terpisah untuk data yang dibatasi izin tindakan.
- Ekspor PDF POS membuat status job, membangun dokumen, dan melayani unduhan berdasarkan pemilik serta cakupan. Scheduler menjalankan rekonsiliasi laporan pukul 02.15 dan pembersihan ekspor pukul 03.00 menurut konfigurasi scheduler. Bukti audit ini menjalankan rekonsiliasi secara langsung.
- `db:verify` memeriksa total invoice terhadap item, payment sukses tanpa alokasi, saldo deposit, visit tanpa pasien, serta tindakan/resep final tanpa billing. Pemeriksaan internal bisa diperluas ke kuantitas stok dan movement, alokasi nominal pembayaran, saldo reward, file foto, dan status silang.
- Migrasi forward-only dan terdaftar dalam aplikasi. Uji downgrade bisnis dilakukan lewat pemulihan backup dan prosedur rilis. Drill PostgreSQL dan drill storage privat memiliki objek pemulihan berbeda.

[Kanal](../../../src/routes/channels.rs) · [Scheduler](../../../src/console/mod.rs) · [Pemeriksaan database](../../../src/console/db_verify.rs) · [Runbook backup](../../technical/BACKUP_RESTORE.md)
