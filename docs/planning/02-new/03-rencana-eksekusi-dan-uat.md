# Rencana eksekusi dan UAT Fase 02

Target penerimaan memakai data sintetis, PostgreSQL, dan pengujian dari rute operasional. Gunakan [register audit](02-audit-fitur-dan-gap.md) untuk penelusuran pekerjaan dan [diagram](01-alur-dan-diagram.md) untuk urutan serah terima.

## 1. Rilis perbaikan dasar · F02-01 dan bagian F02-02

1. Migrasikan foto lama dengan [runbook storage](../../technical/SECURITY.md#foto-klinis). Gunakan volume privat persisten untuk foto. Cocokkan jumlah, izin, dan isi sebelum mematikan lokasi lama. Endpoint aplikasi harus menolak URL publik lama.
2. Uji dokter di cabang yang sesuai unggah melalui form atau kamera lalu buka ulang gambar. Uji JPEG/PNG/WebP, ukuran, jenis media yang tidak sesuai dengan isi, URL/path sebagai input, foto lama, dan hapus foto draft. Verifikasi kasir dan pengguna tanpa cabang ditolak, foto tidak muncul via path statis, dan finalisasi mengunci tambah/hapus. Uji pasien sama di dua cabang dan pastikan riwayat hanya berasal dari cabang berizin.
3. Uji pasien baru tanpa kunjungan, pasien baru dengan kunjungan langsung, walk-in pasien lama, booking check-in, dan booking batal. Gunakan dua petugas untuk cek satu booking bersamaan. Hasil penerimaan adalah satu visit per check-in, satu nomor antrean, dan status booking konsisten. Simulasikan kegagalan pembuatan visit dan pastikan transaksi sebelumnya ikut dibatalkan.
4. Jalankan pengujian PostgreSQL serial, pemeriksaan TypeScript, lint/format, build, dan cek rute sidebar. Lakukan walkthrough operator resepsionis, dokter, apoteker, kasir, gudang, dan keuangan sebelum rilis.
5. Pada browser TV, aktifkan suara lalu uji **Panggil** dan **Panggil ulang** dari antrean dokter. Pastikan satu pengumuman per panggilan dan TV cabang lain tidak ikut menerima. Putuskan Reverb untuk menguji pembaruan berkala. Uji pergantian pukul 00.00 WIB dan pastikan nomor Poli Umum mulai lagi dari `PUM001`.

## 2. Tutup handoff klinik dan stok · F02-03, F02-04, F02-05

Draft dan rollback finalisasi diuji di `tests/uat_e2e.rs`. Skenario kombinasi menagih resep dan tindakan secara terpisah, lalu memeriksa bahwa visit tetap terbuka selama tindakan belum lunas. `tests/promotion_discounts.rs` mencakup edit resep pada invoice gabungan. Langkah berikutnya mencakup rekonsiliasi data lama serta keputusan penutupan konsultasi tanpa tagihan dan alur stok yang tercatat di register.

1. Tetapkan siapa yang menerbitkan order dan kapan order draft tampil. Buat transisi server dan kunci berdasarkan visit/order. Satu klik finalisasi dapat menghasilkan tindakan, resep, keduanya, atau hanya rekam medis.
2. Jalankan handoff yang tercatat dan dapat diulang. Gunakan kunci bisnis per order/baris sumber untuk menyinkronkan invoice. Uji dua pembuatan tagihan paralel, perubahan sebelum bayar, dan tambahan sesudah invoice lunas. Kegagalan dapat dilihat dan dipulihkan tanpa pembayaran ganda.
3. Definisikan aturan tutup visit untuk konsultasi saja, resep saja, tindakan saja, kombinasi, dan pembatalan. Verifikasi invoice lunas tidak meloloskan semua order lain jika masih berjalan. Semua role membaca status dari dokumen yang sama.
4. Setelah D22/D24–D27 disetujui, uji dua order untuk stok terakhir, expired, lunas kemudian stok berubah, partial handover, retur setelah handover, dan refund tanpa barang fisik. Movement, saldo, dan audit harus cocok per cabang/gudang/batch.

### Rekonsiliasi tagihan lama per kunjungan

1. Jalankan `rahmie db:verify --json` pada salinan PostgreSQL untuk mengukur kasus putus. Cocokkan waktu kunjungan, order, invoice dan struk yang ada, termasuk kuitansi POS tanpa pasien. Perintah verifikasi memberikan jumlah kasus. UUID kunjungan diambil dari antrean atau riwayat klinis aplikasi.
2. Jalankan pemeriksaan baca-saja berikut. Hasilnya menampilkan UUID terkait, jumlah baris tertaut, snapshot tindakan, status invoice, dan nominal pembayaran.

   ```sh
   cargo run -- clinical:reconcile-billing --visit <visit-uuid>
   ```

3. Pemulihan otomatis tersedia apabila satu-satunya order aktif adalah tindakan selesai pada kunjungan yang masih terbuka, SOAP final, semua baris belum pernah ditagih, dan snapshot utuh tanpa potongan. Resep aktif, order apotek, invoice pada visit, atau tagihan POS pasien dengan tindakan yang sama sejak check-in mengarahkan kasus ke pemeriksaan manual. Cocokkan nominal yang disepakati dan pastikan tidak ada transaksi POS paralel untuk tindakan yang sama saat menjalankan perintah.

   ```sh
   cargo run -- clinical:reconcile-billing --visit <visit-uuid> \
     --apply-order <order-uuid> --expected-total <nominal-rupiah> --actor <user-uuid>
   ```

4. `--actor` memakai akun aktif yang punya `invoices.create` dan penempatan cabang. Server mengunci kunjungan, memeriksa ulang dokumen, dan menulis invoice serta audit dalam satu transaksi. Tagihan menggunakan snapshot tindakan dan nomor invoice baru. Pembayaran, komisi, stok, dan status kunjungan dikelola oleh tahap operasionalnya masing-masing.
5. Ulangi mode baca-saja untuk mencocokkan hasil. Percobaan pemulihan kedua pada order yang sudah tertaut mengembalikan status tertaut tanpa menerbitkan invoice baru. Resep tanpa order/invoice, baris bertagih sebagian, invoice lama yang void/refund, perbedaan diskon, dan kuitansi POS anonim tetap memerlukan rekonsiliasi manual berdasarkan bukti asli.

`tests/clinical_billing_reconcile.rs` mencakup cek baca-saja, izin akun, nominal snapshot, pengulangan pemulihan, dan tagihan POS yang mungkin sudah mencakup tindakan tersebut. `tests/security_authorization.rs` mencakup pembatasan pelaksana pada tindakan Wajib Dokter.

## 3. Hubungkan dokumen dan transaksi pendukung · F02-06 sampai F02-09

1. Tetapkan sumber stok dan harga ecommerce. Dari alokasi uji order admin, pembayaran sah, pemenuhan, batal, dan pelepasan. Aktivasi kanal publik mengikuti keputusan D23/D31.
2. Terapkan dokumen baru per kebutuhan workflow. Mulai dari siapa yang menambahkan foto setelah SOAP final dan siapa yang bisa membuka lampiran persetujuan atau bukti. Uji unggah, akses ulang, pencabutan hak, backup, dan retensi untuk tiap jenis. Gunakan penyimpanan privat dan URL berizin.
3. Lacak komisi dan pemakaian bahan dari tindakan ke invoice, payment, reversal, dan laporan. Jalankan dengan rate master yang disetujui, termasuk pelaksana berbeda dan pembatalan setelah pembayaran.
4. Tutup selisih deposit, refund, POS, dan laporan untuk pembayaran sebagian, duplikat permintaan, pergeseran tanggal bisnis Jakarta, dan retry. Gunakan ID keputusan Fase 01 untuk tier, paket, reward, pajak, dan bank. Keputusan yang belum disahkan tetap dicatat sebagai dependensi.

### UAT diskon dan saldo anggota · F02-09

1. Buat pasien dengan posisi Anggota, Keluarga, atau Reseller. Dari Marketing pilih posisi yang sama, produk/tindakan, nilai, serta minimum subtotal. Aturan lama yang memakai posisi lain perlu dicocokkan dengan master pasien sebelum dibuat ulang.
2. Uji `FEATURE_MEMBER_DISCOUNTS` mati dan menyala. Saat menyala, simpan billing POS mandiri atau penjualan langsung apotek dengan pasien terdaftar. Minimum dihitung dari subtotal seluruh transaksi sebelum potongan. Nominal dikali qty item. Persentase dihitung atas subtotal baris. Potongan terbesar per baris yang dipakai, dan nilai yang sama mempertahankan promo atau manual yang sudah terpilih.
3. Uji perubahan jumlah sebelum pembayaran, pembayaran sebagian, serta transaksi tanpa pasien. Sumber diskon tampil di rincian POS dan disimpan pada baris invoice. Pada POS mandiri dan penjualan langsung apotek, checkout menolak invoice nol yang terbentuk dari diskon anggota karena jalur pelunasan nol masih perlu keputusan.
4. Uji kredit reward dengan `FEATURE_REFERRAL_REWARD`, `REFERRAL_REWARD_PERCENT`, `REFERRAL_REWARD_MAX_PER_INVOICE`, dan `FEATURE_REFERRAL_REWARD_CLAWBACK` setelah kebijakan disetujui. Persentase dan batas per tagihan harus diisi. Reward dihitung saat lunas dari bagian tagihan yang dibayar di luar saldo anggota setelah dikurangi refund dari sumber tersebut, dibulatkan dua desimal, dan dikredit sekali ke perekomendasi dalam perusahaan yang sama.
5. Jalankan migrasi ledger. Aktifkan `FEATURE_MEMBER_REWARD_REDEEM` pada lingkungan uji dan isi `MEMBER_REWARD_MAX_PERCENT` dengan persentase uji lebih besar dari 0 dan paling tinggi 100. Untuk produksi gunakan nilai D12 yang disetujui. Saat flag mati atau persentase tidak valid, pilihan Saldo Anggota tidak muncul. Refund dari transaksi lama tetap dapat disetujui.
6. Dari shift kasir yang aktif, pilih invoice akhir dengan pasien terdaftar dan saldo tersedia. Batas setiap pembayaran adalah nilai terkecil dari saldo, sisa tagihan, dan sisa kuota dari persentase nilai akhir invoice. Kuota dihitung kumulatif per invoice dan dibulatkan ke bawah sampai dua desimal. Uji pembayaran berulang, pengulangan kunci transaksi, nominal melebihi batas, dan invoice tanpa pasien.
7. Dari riwayat pembayaran, buka Refund POS. Pilih transaksi sumber, masukkan nominal dan alasan, lalu setujui dengan akun lain yang berizin. Uji refund sebagian dan penuh, refund ganda, sumber pada invoice lain, dan refund melebihi sumber. Konfirmasikan debit dan pengembalian saldo pada ledger, serta pemisahannya dari kas fisik dan ringkasan uang masuk di laporan.
8. Uji koreksi reward perekomendasi secara proporsional hanya terhadap refund dari metode di luar saldo anggota. Saldo yang tidak cukup menghasilkan audit `member_reward.clawback_pending`. Validasi bahwa restitusi transaksi saldo berhasil saat fitur pembayaran sudah dimatikan.

### UAT diskon anggota pada tagihan BP-01

1. Jalankan migrasi snapshot potongan awal. Aktifkan `FEATURE_MEMBER_DISCOUNTS` di lingkungan uji. Untuk pasien anggota, gunakan aturan minimum yang belum tercapai oleh resep saja dan tercapai setelah tindakan ditagihkan. Uji juga resep saja dan tindakan saja.
2. Cocokkan hasil di POS dan order apotek. Minimum dihitung dari subtotal bruto tiap invoice, termasuk resep dan tindakan yang ada di invoice itu. Diskon dibandingkan per baris. Promo awal tetap dipakai jika sama atau lebih besar. Baris racikan tanpa produk katalog ikut subtotal tetapi tidak menerima diskon anggota.
3. Turunkan harga atau jumlah resep sebelum pembayaran hingga subtotal di bawah minimum. Pesanan apotek dan invoice harus memakai total baru. Baris lama yang kehilangan diskon anggota kembali ke potongan awal yang tersimpan. Jika diskon anggota akan menghasilkan tagihan nol, BP-01 memakai potongan awal agar handoff klinis tetap berjalan.
4. Bayar sebagian lalu coba edit resep. Perubahan ditolak dan total invoice tetap. Tindakan baru setelah pembayaran ditagih pada invoice berikutnya. POS hanya menampilkan rincian item BP-01, sedangkan perubahan sah mengikuti alur tindakan atau apotek. Pemulihan billing historis tetap memakai snapshot nominal yang disetujui.
5. Matikan flag dan cek billing baru tanpa diskon anggota. Aktivasi tidak menghitung ulang invoice lama secara massal. Invoice yang belum dibayar dinilai ulang ketika sumber tagihannya berubah. Bandingkan nilai akhir invoice dan batas saldo anggota yang ditampilkan di POS.

### UAT deposit dan order ecommerce

1. Top-up deposit dalam shift aktif, lalu bayar satu invoice dengan dua akun deposit. Catat ID pembayaran, pilihan akun, saldo, dan mutasi pemakaian. Ulangi kunci pembayaran dengan akun berbeda dan pastikan percobaan ditolak.
2. Dari Refund POS, pilih salah satu pembayaran deposit. Ajukan sebagian nominal, lalu setujui dengan akun berbeda. Cocokkan saldo akun asal, mutasi bertipe pengembalian, invoice dan laporan kas. Migrasi mengaitkan riwayat lama bila satu invoice punya tepat satu pemakaian dan satu pembayaran deposit yang cocok, tanpa refund yang sudah diproses. Jejak yang ambigu perlu rekonsiliasi manual sebelum restitusi.
3. Simpan order ecommerce admin dengan produk aktif dari perusahaan sendiri. Periksa harga dan nama produk pada baris serta total Decimal. Simulasi produk perusahaan lain dan nilai harga berbeda dari klien. Produk lintas perusahaan ditolak dan harga tersimpan mengikuti master.
4. Uji gagal mengemas sebelum pembayaran tercatat. Catat pembayaran secara manual, lanjutkan ke dikemas, kirim dengan nomor resi, lalu tandai diterima. Coba lompatan status atau pembatalan setelah pembayaran tercatat. Cocokkan bahwa alokasi dan settlement dibiarkan untuk F02-06.

## 4. Perluas administrasi dan validasi operasional · F02-10 sampai F02-12

1. Sepakati integrasi HR terpisah dan uji ekspor data komisi per periode, akses HR, serta jejak settlement. Tentukan sistem pemilik untuk absensi, cuti dan slip gaji.
2. Uji sidebar desktop/mobile dan pencarian menu dengan kasir, dokter, apoteker, petugas gudang, Marketing, Admin Ecommerce, HR, serta role kustom. Buka detail PO dan LPB sebagai pembaca gudang lalu coba tindakan posting tanpa izin. Uji perusahaan berbeda pada data pasien, invoice, role, dan cabang akun. Gunakan [peta master dan role](04-master-data-handoff-dan-role.md) sebagai acuan.
3. Uji BP-03 dari PO hingga LPB parsial, approval, transit, terima, opname, dan posting. Rekonsiliasi stok lokasi. Lakukan restore gabungan DB dan foto privat ke lingkungan uji, lalu cek akses gambar melalui aplikasi.
4. Saat satu item selesai, tautkan hasil uji otomatis dan UAT, perbarui status di audit, sinkronkan langkah dan diagram, lalu cocokkan Roadmap, menu, dan perubahan operasional terkait.

## Bukti uji yang tersedia di repositori

- `tests/security_authorization.rs` menguji izin dan cakupan foto klinis, booking, master pasien, pembatasan role, serta penugasan lintas perusahaan. `tests/inventory_integrity.rs` juga membuktikan batch kedaluwarsa ditolak pada pembuatan invoice dan pembayaran.
- `tests/uat_e2e.rs` mencakup BP-01/BP-02 dan jalur mutasi/opname BP-03.
- `tests/transaction_integrity.rs`, `tests/concurrency.rs`, dan `tests/business_rules.rs` mencakup pembayaran, antrean, saldo, aturan harga, dan idempotensi.
- `tests/inventory_integrity.rs`, `tests/branch_stock_isolation.rs`, dan `tests/inventory_flows.rs` mencakup penerimaan, stok cabang, batch dan transfer.
- `tests/ecommerce_orders.rs` mencakup validasi master harga, perusahaan produk, dan transisi order admin.
- `tests/member_reward_payment.rs` mencakup pembayaran campuran, batas kumulatif, sumber refund, serta rekonsiliasi ledger dan laporan.
- `tests/finance_ledger.rs`, `tests/refund_cash_flow.rs`, `tests/commission_settlement.rs`, `tests/promotion_discounts.rs`, dan tes laporan mencakup handoff keuangan. Bukti walkthrough operasional dan deploy dicatat per lingkungan.
