# Master data, perpindahan data, dan hak akses

Gunakan dokumen ini bersama [diagram proses](01-alur-dan-diagram.md) dan [register pekerjaan](02-audit-fitur-dan-gap.md). Pemilik master adalah petugas yang memelihara data sumber. Role contoh mengikuti seeder awal. Izin server dan penempatan akun menentukan akses yang benar-benar berlaku.

## Batas perusahaan, cabang, dan gudang

- **Perusahaan.** Identitas pasien, posisi anggota, saldo reward, master tarif, produk, dan aturan promo memakai perusahaan. Pasien boleh kembali di cabang lain pada perusahaan yang sama. Cabang asal pasien menunjukkan tempat pertama terdaftar. Kunjungan baru memakai cabang pelayanan.
- **Cabang aktif.** Kunjungan, resep, tindakan, shift, invoice, dan deposit memakai cabang dokumen. Cabang yang ditampilkan sebagai pilihan harus aktif dan tercatat pada penempatan akun. Mengganti cabang aktif mengubah konteks kerja. Membuka dokumen tertentu tetap memerlukan pemeriksaan terhadap cabang dokumen.
- **Gudang.** Gudang cabang mengikuti penempatan cabang. Gudang tingkat perusahaan dapat digunakan sesuai izin gudang pada perusahaan yang sama. Persediaan memerlukan gudang dan, untuk barang yang dilacak, batch serta tanggal kedaluwarsa.
- **Karyawan dan akun.** Cabang kerja pada master karyawan terpisah dari daftar cabang login. Edit profil karyawan menyimpan nama, status, departemen, jabatan, dan cabang kerja. Hak login dan default cabang dikelola di **Role & Penempatan Cabang**. Default harus merupakan salah satu cabang yang diberikan ke akun.

## Sumber data dan titik serah terima

```mermaid
flowchart LR
    CO["Perusahaan"] --> PM["Pasien dan posisi anggota"]
    CO --> CT["Produk, tindakan, tarif, dan promo"]
    CO --> BR["Cabang"]
    CO --> HR["Akun dan role"]
    HR --> A["Penempatan aktif dan cabang default"]
    BR --> A
    PM --> BK["Booking atau kunjungan langsung"]
    A --> BK
    BK --> V["Kunjungan dan nomor antrean"]
    V --> SOAP["SOAP final"]
    SOAP --> RX["Resep dan order apotek"]
    SOAP --> TR["Order tindakan selesai"]
    CT --> RX
    CT --> TR
    RX --> INV["Invoice dan rincian sumber"]
    TR --> INV
    CT --> INV
    BR --> SH["Shift kasir"]
    SH --> PAY["Pembayaran dan alokasi"]
    INV --> PAY
    PAY -->|"Lunas"| HAND["Serah barang, komisi, dan cek penutupan visit"]
    PAY -->|"Refund disetujui"| REF["Catatan pengembalian per pembayaran"]
    BR --> WH["Gudang dan batch"]
    WH --> MOV["Movement stok"]
    PAY -->|"Produk biasa lunas"| MOV
    HAND -->|"Bahan racikan saat serah"| MOV
    PAY --> REP["Laporan dari dokumen dan ledger"]
    REF --> REP
    MOV --> REP
```

1. **Booking dan kunjungan.** Resepsionis memilih master pasien serta opsi dokter dari cabang. Booking adalah rencana kedatangan. Check-in membuat satu visit dan satu nomor antrean. Kunjungan langsung masuk ke visit tanpa booking.
2. **SOAP, resep, dan tindakan.** Dokter menerbitkan rencana dari SOAP final. Resep menjadi order apotek dan baris invoice. Tindakan menghasilkan baris invoice saat selesai. Rincian invoice menunjuk ke baris order sumber, sehingga kasir dapat menagih dan pembayaran dapat diteruskan ke apotek dan komisi. Pilihan produk, bahan racikan yang memakai ID, dan tindakan berasal dari master aktif dalam perusahaan. Harga master dipakai saat membentuk rincian. Tagihan memakai snapshot, dan pembayaran pertama mengunci nilai invoice.
3. **Apotek langsung.** Apoteker memilih produk bebas resep dari master dan pasien perusahaan atau pelanggan langsung. Order dan invoice diterbitkan bersama. Daftar stok POS dan validasi invoice mandiri memakai stok layak jual pada gudang cabang aktif. Stok diperiksa kembali ketika pembayaran melunasi invoice. Pembayaran lunas memposting stok produk biasa dan membuka serah terima. Produk wajib resep dilayani dari alur resep dokter.
4. **Pengadaan dan stok.** Supplier, produk, gudang, jumlah dan batch mengalir dari PO ke LPB. LPB yang disetujui menghasilkan movement masuk. Transfer mengurangi stok sumber saat dikirim dan menambah stok tujuan saat diterima. Opname menghasilkan penyesuaian saat diposting setelah approval.
5. **Laporan dan bukti.** Invoice adalah sumber tagihan, pembayaran dan alokasinya sumber pelunasan, mutasi deposit atau reward sumber perubahan saldo, dan movement sumber stok. Laporan membaca sumber tersebut. Foto klinis memiliki metadata di rekam medis dan isi berkas di storage privat. Pengambilan lewat rute berizin.
6. **Ecommerce dan HR lanjutan.** Order ecommerce admin memakai harga master dan status manual yang bertahap. Alokasi stok online dan CMS tersedia. Hubungan otomatis order ke alokasi, stok, dan settlement masih pekerjaan F02-06. Jadwal rutin dan sesi jaga mengisi pilihan operasional. Rekap aktivitas serta komisi mendukung operasi klinik. Absensi resmi, cuti, payroll, serta pembayaran komisi lintas sistem masih F02-10.

## Pembagian akses per pekerjaan

- **Resepsionis dan admin cabang** menangani pasien, booking dan kunjungan sesuai `patients.*` serta `visits.*`. Pasien dapat dicari pada perusahaan yang sama. **Riwayat kunjungan** membutuhkan `patients.view` dan `visits.view`, dengan hasil terbatas pada cabang yang ditugaskan. Dokumen klinis tetap mengikuti izin rekam medis dan cabang.
- **Dokter** membuka antrean dan riwayat klinis, menulis SOAP, serta menerbitkan resep dan tindakan sesuai `medical_records.*` dan izin klinis terkait. Tindakan Wajib Dokter memerlukan dokter aktif yang ditempatkan di cabang kunjungan.
- **Perawat dan Beauty Therapist** melihat antrean tindakan serta mencatat tindakan dengan `treatments.execute`. Perubahan tarif memakai `treatments.manage`. Penugasan yang sah dan aturan Wajib Dokter tetap diperiksa di server.
- **Apoteker** memeriksa resep dan membuat penjualan langsung dengan `prescriptions.verify`. Penyerahan memerlukan `prescriptions.dispense` dan invoice terkait sudah lunas. Akun dengan izin penyerahan saja dapat masuk melalui menu Penyerahan Barang.
- **Kasir** bekerja di POS dengan `payments.collect`, menerima pembayaran pada shift, dan dapat mengajukan refund dengan `payments.refund`. **Admin Cabang atau Keuangan** dengan `payments.approve` dapat menyetujui refund yang diajukan orang lain tanpa perlu akses meja kasir. Izin void dan persetujuan void masih perlu kebijakan terpisah di F02-09.
- **Gudang** membaca PO dan LPB di gudang yang dapat diakses dengan `inventory.view`. Membuat atau mengubah PO memakai `inventory.manage`, mengirim PO memakai `inventory.transfer`, dan menerima atau memutuskan LPB memakai `inventory.receive`. Approval transfer dan opname memakai `inventory.approve`.
- **Keuangan dan Akunting** bekerja berdasarkan `deposits.*`, `finance.manage`, `finance.approve`, dan `reports.*` sesuai tugas. Deposit merupakan saldo per pasien dan cabang. Reward merupakan saldo anggota pada perusahaan. Paket sesi masih perlu aturan penerbitan dan pemakaian hak. Ketiganya mempunyai sumber data dan rekonsiliasi berbeda.
- **HR dan administrator akses** memakai `users.manage` untuk master akun dan karyawan, serta `roles.manage` untuk penugasan role, cabang login dan matriks izin. Penugasan memeriksa akun, role, dan cabang berasal dari perusahaan yang sama. Izin untuk mengelola role memberikan kewenangan administratif pada perusahaan tersebut.
- **Marketing dan Admin Ecommerce** memakai `marketing.manage` dan `ecommerce.manage` masing-masing. Izin melihat laporan atau inventaris tidak memberikan akses ke konfigurasi Marketing atau Ecommerce.
- **Owner, IT Admin, Data Entry, dan Operator.** Owner mempunyai izin pantau dan laporan sesuai seeder. IT Admin mempunyai izin audit pada katalog, sementara halaman audit terpusat belum tersedia. Data Entry dan Operator mendapat akses dasar dashboard dari seeder; pekerjaan tambahan memerlukan izin eksplisit.

## Sambungan yang perlu keputusan berikutnya

1. **Prioritas 1, setelah uang atau barang berpindah.** Tentukan pencairan top-up deposit, rekonsiliasi refund lama yang sumbernya ambigu, dan retur fisik yang merujuk movement serta batch. Tetapkan siapa mengajukan, siapa menyetujui, dan ledger mana yang berubah. F02-05 dan F02-09.
2. **Prioritas 1, penutupan klinis.** Tetapkan cara menutup konsultasi tanpa invoice dan cara membatalkan visit yang telah punya resep, tindakan, pembayaran, atau penyerahan. F02-02 dan F02-04.
3. **Prioritas 2, master lanjutan.** Tetapkan pemilik tarif komisi, bahan baku tindakan, paket, dan gudang sumber ecommerce. Tentukan reservasi, pelepasan alokasi, dan rekonsiliasi pembayaran sebelum memakai alokasi ecommerce sebagai stok siap jual. F02-06, F02-08, F02-09 dan F02-12.
4. **Prioritas 2, pemisahan peran.** Tinjau pemisahan izin saldo anggota dari izin pasien umum, pembatasan laporan berdasarkan domain, dan cakupan master lama yang masih memakai katalog luas, termasuk jadwal dan pengelolaan cabang. Matriks role yang sudah tersimpan dapat berbeda dari seeder, sehingga tiap lingkungan perlu walkthrough dengan akun operasional. F02-10 dan F02-11.
