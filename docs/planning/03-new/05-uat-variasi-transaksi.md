# Uji variasi transaksi lokal · 15 Desember 2026

**Hasil lokal** · [146 tes Rust](05-hasil-regresi.csv) lulus, 0 gagal, 0 diabaikan. TypeScript, lint, format frontend, build dan pemeriksaan git diff --check lulus. Angka 146 mencakup regresi seluruh proyek. Jumlah itu terpisah dari interaksi browser.

## Cakupan

Pengujian lanjutan A-01 memakai server lokal dan PostgreSQL 17 terpisah dengan data sintetis. Pengujian Chrome melanjutkan data [uji 19 role](04-uat-per-role-a01.md). Untuk pengiriman lintas cabang, akun gudang_pusat dan gudang_cabang juga mendapat akses cabang 02 di database uji. Izin role dari seeder tetap sama. Tes Rust memakai database testing terpisah.

## Hasil transaksi di Chrome dan PostgreSQL

| Alur | Role dan langkah | Bukti hasil |
|---|---|---|
| Racikan | Dokter memfinalisasi resep dua bahan. Apoteker mengonfirmasi tagihan. | Satu invoice Rp485.000 sesuai dua unit produk pertama dan satu unit produk kedua. |
| Pelunasan | Kasir membuka shift dengan kas awal nol. Pembayaran tunai Rp100.000 dan QRIS Rp385.000 dikirim ulang menggunakan kunci transaksi masing-masing. | Hanya dua pembayaran dan dua alokasi. Invoice menjadi paid. |
| Serah terima | Apoteker menyerahkan setelah lunas. | Status handed_over. Stok cabang 01 untuk produk pertama turun dari 20 ke 18 dan produk kedua dari 25 ke 24. |
| Refund | Kasir memilih pembayaran QRIS lalu tunai. Keuangan menyetujui QRIS, admin_cabang menyetujui tunai. | Dua refund approved berjumlah Rp485.000, invoice refunded. Sumber pertama tidak muncul lagi saat mengajukan refund kedua. |
| Tutup shift | Kasir memasukkan kas fisik Rp0 dan menguji alasan kosong, spasi, serta alasan valid. | Kas sistem Rp100.000. Shift tetap terbuka saat alasan hanya spasi. Setelah diberi alasan, shift closed dengan selisih −Rp100.000. |
| Mutasi | Gudang pusat mengirim 4 unit lalu 1 unit dari WH-APK-01 ke WH-APK-02. Admin gudang menyetujui dan gudang cabang menerima. | Dua dokumen received. Total keluar 5, masuk 5, transit akhir 0. |
| Opname | Gudang pusat menghitung setelah pengiriman pertama. Admin gudang menyetujui. | Stok 21 dikoreksi ke 20. Dokumen done dan mutasi penyesuaian −1. |
| Simpan & Pesan PO | Gudang pusat, super admin, gudang cabang dan admin gudang masing-masing membuat satu PO dan LPB. | Empat PO menjadi received dengan total 40 unit masuk. Tidak ada LPB pending yang tersisa. |
| Penolakan bersamaan | Dua akun membuka LPB sama sebelum keputusan. Akun pertama menolak. Akun kedua mengirim penolakan dari halaman lama. | Permintaan kedua mendapat HTTP 409 dan pesan gagal. PO muncul kembali di pilihan LPB. LPB pengganti bisa disetujui tanpa menggandakan stok. |

**Rekonsiliasi stok.** Saldo awal lanjutan 85 unit. Pembelian menambah 40, opname mengurangi 1, racikan mengurangi 3. Mutasi memindahkan 5 unit di antara dua gudang. Total akhir 121 unit dengan nol dalam perjalanan. Refund pembayaran tidak otomatis mencatat barang kembali.

**Rekonsiliasi kas.** Dua petugas pemberi persetujuan tidak memiliki shift aktif. Kedua refund tercatat tanpa ID shift. Karena itu refund tunai tidak mengurangi kas sistem shift kasir penjual. Selisih −Rp100.000 sengaja diuji. Sebelum rilis, pastikan prosedur klinik untuk pengeluaran tunai oleh penyetuju tanpa shift sesuai perilaku ini. Nilai QRIS dan refund merupakan pencatatan internal lokal, tanpa penyelesaian dana eksternal.

## Pengujian A-01

Untuk aksi di bawah, Chrome mencegat POST pertama dan mengembalikan Inertia Error HTTP 500. Pengujian memeriksa pesan gagal, URL tetap, tidak ada event sukses dan tombol dapat digunakan lagi. Setelah intersepsi dilepas, klik ulang mencapai server dan perubahan diverifikasi di database.

- Konfirmasi tagihan resep dan konfirmasi penyerahan. Nama penerima bertahan saat gagal.
- Pengajuan dan persetujuan refund untuk kedua sumber pembayaran.
- Persetujuan, pengiriman, penerimaan mutasi dan persetujuan opname.
- Penolakan dan persetujuan LPB serta penutupan shift.

Pembuatan resep, pembukaan shift, pembayaran, pembuatan mutasi dan opname dijalankan lewat router Inertia dalam sesi pengguna. Pengujian tersebut tidak mencakup semua langkah pengisian formulir secara manual. Percobaan pertama pada penerimaan mutasi melewati batas waktu pengamatan event sesudah server mencatat penerimaan. Transaksi kedua lulus seluruh pemeriksaan browser dan database.

## Perbaikan dan pengujian ulang

- Rute mutasi dan opname memakai nama parameter yang dibutuhkan model StockTransfer dan StockOpname. Sebelum koreksi, persetujuan mutasi menghasilkan HTTP 500. URL yang dikunjungi pengguna tetap sama.
- Penolakan LPB memeriksa hasil pembaruan. Jika dokumen sudah diproses, server mengembalikan HTTP 409. PO gabungan yang masih pending berubah menjadi approved saat LPB ditolak agar bisa diterima ulang. Status PO yang sudah approved atau partially_received dipertahankan. Perbaikan berlaku pada penolakan baru. Data historis tidak dimigrasikan.
- Form tutup shift mewajibkan alasan jika ada selisih kas dan menolak spasi saja. Saat kas sesuai, catatan tetap opsional.

## Tes otomatis yang dapat diulang

Gunakan DATABASE_URL khusus testing. Jalankan dari direktori proyek.

```sh
cargo test --locked -j 3 --no-fail-fast -- --test-threads=1
npm run types:check
npm run check
npm run build
```

| Berkas | Kasus tambahan |
|---|---|
| [uat_e2e.rs](../../../tests/uat_e2e.rs) | Pembayaran sebelum verifikasi ditolak, kasir tidak dapat memverifikasi resep, penyerahan sebelum lunas dan penyerahan kedua ditolak, stok bahan berkurang tepat sekali. |
| [refund_cash_flow.rs](../../../tests/refund_cash_flow.rs) | Pembayaran tunai dan QRIS dengan pengiriman ulang, batas pengembalian per sumber, nominal yang sudah dipesan untuk refund, persetujuan oleh pembuat dan persetujuan ganda. |
| [inventory_integrity.rs](../../../tests/inventory_integrity.rs) | LPB pengganti, penolakan ulang, penolakan setelah disetujui, pengiriman dan penerimaan mutasi berulang. |
| [security_authorization.rs](../../../tests/security_authorization.rs) | Akses tujuan mutasi sebelum dan setelah penugasan cabang, pemisahan pembuat dan penyetuju, persetujuan opname berulang. |

## Batas penerimaan

Hasil berlaku untuk kombinasi yang dicatat. Kebijakan tombol Simpan & Pesan PO masih berbeda dengan pemesanan draft. Jalur gabungan memakai inventory.manage, sementara pemesanan draft memakai inventory.transfer. Pengujian mengikuti aturan yang ada. Tidak ada perubahan izin role. Penerimaan seluruh proses oleh pengguna klinik, seluruh kombinasi lintas cabang dan verifikasi produksi belum dilakukan.
