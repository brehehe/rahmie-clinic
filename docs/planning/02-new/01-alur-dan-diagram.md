# Alur operasional dan diagram

Per 10 Desember 2026. Diagram ini memetakan kode aktif setelah perbaikan fase ini. Garis putus-putus menandai pekerjaan yang masih terbuka dan merujuk ke ID di [audit fitur](02-audit-fitur-dan-gap.md). Diagram proses resmi tetap ada di [PDF halaman 1–3](../../../public/pdf/Business%20Process%20Klinik.pdf).

Lihat [peta master data dan role](04-master-data-handoff-dan-role.md) untuk hubungan antardokumen dan batas akses berdasarkan perusahaan, cabang, serta gudang.

## BP-01 · Pendaftaran, pemeriksaan, tindakan, dan resep

```mermaid
flowchart TD
    A["Resepsionis · cari atau buat pasien"] --> B{"Cara datang"}
    B -->|"Walk-in"| D["Buat visit waiting dan nomor antrean"]
    B -->|"Booking"| C["Appointment scheduled"]
    C -->|"Check-in dalam satu transaksi"| D
    C -->|"Batal saat scheduled"| X["Appointment cancelled"]
    D --> E["Dokter atau resepsionis panggil · in_examination"]
    E --> TV["Reverb privat cabang · TV tampilkan kode dan umumkan tujuan"]
    E --> F["Dokter simpan SOAP dan rencana sebagai draft"]
    F --> G["Finalisasi SOAP dan terbitkan order"]
    G -->|"Jika ada resep"| J["Order apotek dan billing resep dalam transaksi finalisasi"]
    G -->|"Jika ada tindakan"| HD{"Ada item Wajib Dokter?"}
    HD -->|"Ya"| H["Dokter berizin di cabang menjalankan tindakan"]
    HD -->|"Tidak"| HN["Pelaksana berizin di cabang menjalankan tindakan"]
    HN --> I
    H --> I["Selesaikan tindakan, komisi pending, dan billing dalam satu transaksi"]
    J -->|"Gagal di transaksi"| F
    I -->|"Gagal di transaksi"| W1["Tindakan kembali ke status sebelumnya"]
    I --> BIL["Susun ulang total invoice belum dibayar dan nilai diskon anggota"]
    J --> BIL
    J -->|"Jika resep perlu diubah sebelum bayar"| AP["Apotek perbarui baris resep"]
    AP --> BIL
    BIL --> K["Kasir · invoice dan shift aktif"]
    K --> LOCK["Pembayaran pertama mengunci harga invoice"]
    LOCK --> L{"Invoice lunas?"}
    L -->|"Pembayaran sebagian"| K
    L -->|"Lunas, stok produk diposting bila ada"| N["Invoice paid · bukti pembayaran"]
    N -->|"Jika ada komisi terkait"| O["Komisi earned"]
    N -->|"Jika ada order apotek"| P["Apotek serahkan barang dan catat penerima"]
    N --> V{"Semua kewajiban visit selesai?"}
    P --> V
    V -->|"Tindakan belum selesai, tagihan belum lunas, atau barang belum diserahkan"| W["Visit tetap terbuka"]
    V -->|"Terpenuhi"| S["Visit completed"]
    G -->|"Tanpa tindakan, resep, atau tagihan"| Q["SOAP final · visit examined"]
    Q -.->|"F02-04 · aturan konsultasi saja"| S
```

1. Akun masuk lewat `/login` dan bekerja dengan izin serta cabang aktif. Resepsionis memilih pasien lama atau membuat pasien dari `/registrations`. Form `/patients` juga bisa membuat visit hari ini jika tujuan dipilih dan petugas berizin.
2. Booking `/registrations/bookings` membuat appointment `scheduled`. Check-in mengubah status menjadi `checked_in` dan membuat visit `waiting`. Pembatalan berlaku saat `scheduled`. Kunjungan walk-in langsung masuk antrean. Nomor seperti `PUM001` mengikuti urutan per cabang, poli, dan tanggal bisnis WIB.
3. Dokter atau resepsionis menekan **Panggil** untuk mengubah visit menjadi `in_examination`. Setelah penyimpanan, kanal privat Reverb memperbarui `/queue-display` di cabang tersebut. Monitor membacakan kode dan tujuan jika suara diaktifkan serta mengecek data setiap lima detik. Dokter membuka halaman pemeriksaan untuk mengisi SOAP, menyimpan draft, dan memfinalisasi.
4. Simpan draft untuk menyunting rencana tindakan dan resep. Order draft belum muncul di antrean pelaksana dan belum membuat tagihan. Baris draft yang dikosongkan dibatalkan. Finalisasi menerbitkan tindakan dan, jika terdapat resep, membuat order apotek dan billing pada transaksi yang sama.
5. Mulai tindakan memilih pelaksana berizin pada cabang kunjungan. Bila satu order memuat item Wajib Dokter, pelaksana awal harus dokter. Penyelesaian juga memeriksa dokter yang tercatat pada item Wajib Dokter, atau dokter yang menyelesaikan jika pelaksana belum tercatat. Penyelesaian tindakan, komisi pending, dan penambahan billing dilakukan bersama. Server mengunci visit, lalu invoice yang masih `issued`. Invoice yang sudah dibayar tetap dipertahankan, dan biaya baru masuk tagihan berikutnya. Jika penulisan gagal, tindakan atau pemeriksaan kembali ke status sebelumnya sehingga petugas dapat mengulangi aksi. Edit apotek hanya mengganti baris resep milik order tersebut. Jika diskon anggota diaktifkan, subtotal bruto invoice menjadi dasar untuk menilai ulang kelayakan seluruh baris sebelum pembayaran. Promo atau potongan awal baris yang dipertahankan disimpan, sehingga dapat dipulihkan bila kelayakan berubah.
6. Kasir mengambil invoice di `/pos` dan membayar dengan shift aktif. Rincian BP-01 dibaca dari resep dan tindakan serta terkunci sejak pembayaran pertama. Pada lunas, server memposting stok produk biasa bila ada, mengubah order apotek menjadi siap serah, dan menyelesaikan komisi terkait. Apotek mencatat serah terima dan stok bahan racikan bila ada.
7. Pembayaran dan serah terima memeriksa seluruh visit. Visit selesai jika tindakan tuntas dan tertagih lunas, tagihan aktif lunas, serta resep dan order apotek sudah dipenuhi atau dibatalkan. Konsultasi saja tetap `examined` sambil menunggu aturan penutupan yang disepakati di F02-04.

### Pemulihan billing historis

```mermaid
flowchart TD
    A["db:verify · hitung sambungan billing yang putus"] --> B["clinical:reconcile-billing · periksa satu visit"]
    B --> C{"Satu order tindakan selesai tanpa riwayat tagihan?"}
    C -->|"Tidak atau ambigu"| D["Cocokkan struk, resep, dan invoice secara manual"]
    C -->|"Ya"| E["Konfirmasi nominal snapshot dan petugas berizin"]
    E --> F{"Pemeriksaan ulang dalam transaksi"}
    F -->|"Riwayat tidak sesuai"| D
    F -->|"Sudah tertaut"| G["Laporkan hasil tanpa penerbitan ulang"]
    F -->|"Syarat terpenuhi"| H["Tulis invoice dan audit dari snapshot"]
    H --> B
```

Lihat [prosedur rekonsiliasi](03-rencana-eksekusi-dan-uat.md#rekonsiliasi-tagihan-lama-per-kunjungan).

## BP-02 · Penjualan langsung apotek

```mermaid
flowchart TD
    A["Apotek · pelanggan dan pilihan produk"] --> B{"Produk bebas resep dan stok tersedia?"}
    B -->|"Tidak"| C["Tolak baris dan minta koreksi"]
    C --> A
    B -->|"Ya"| D["Buat pharmacy_order + invoice POS"]
    D --> E["Kasir bayar di shift aktif"]
    E --> F{"Pembayaran membuat invoice lunas?"}
    F -->|"Pembayaran sebagian"| E
    F -->|"Ya"| H{"Stok masih tersedia saat pelunasan?"}
    H -->|"Ya"| G["Tulis movement stok, invoice paid, dan struk"]
    H -->|"Tidak"| J["Pelunasan dibatalkan oleh server"]
    J -.->|"F02-05 · kebijakan reservasi dan tindak lanjut"| K["Penyelesaian order dengan stok tidak cukup"]
    G --> I["Apotek serahkan barang dan catat penerima"]
```

1. Apoteker membuka `/pharmacy/direct-sales`, mengisi pelanggan, memilih produk, dan mengecek jumlah. Harga server dan promo yang berlaku membentuk nilai invoice. Produk wajib resep ditolak.
2. Order dan invoice muncul untuk kasir. Pembayaran sebagian menyisakan saldo tagihan. Invoice lunas membuka antrean penyerahan di `/pharmacy/handovers`.
3. Pelunasan memeriksa dan memotong stok. Apoteker mencatat penerima dan menutup order. Untuk invoice lama tanpa movement, server memposting movement pada serah terima. Refund finansial berjalan lewat maker-checker POS. Aturan barang kembali ke stok, karantina, atau dimusnahkan masih F02-05 / D24.

## BP-03 · Pusat, cabang, apotek, dan ecommerce

```mermaid
flowchart TD
    A["Gudang · stok dan kebutuhan pembelian"] --> B["PO draft lalu approved"]
    B --> C["Vendor kirim · catat LPB pending"]
    C --> D{"Pemeriksa LPB"}
    D -->|"Tolak"| E["LPB rejected · stok tetap"]
    D -->|"Setuju"| F["LPB approved · movement, batch dan expiry"]
    F --> G{"Sisa PO?"}
    G -->|"Ada"| H["PO partially_received"]
    H --> C
    G -->|"Habis"| I["PO received"]
    F --> J["Stok pusat · saldo fisik dan karantina"]
    J --> K["Mutasi · setujui, kirim, terima"]
    K --> L["Saldo gudang tujuan · cabang atau apotek"]
    J --> M["STO · snapshot, hitung, persetujuan"]
    L --> M
    M --> N["Adjustment dan laporan mutasi"]
    J --> O["Alokasi ecommerce dicatat di admin"]
    L --> O
    O -.->|"F02-06 · stok berwenang saat order"| P["Order online dan pemenuhan"]
```

1. Gudang memilih pemasok dan produk di `/inventory/purchases`, membuat PO, lalu mengajukan pesanan. PO saja belum menambah stok.
2. Penerimaan di `/inventory/receipts` mencatat LPB, qty baik/rusak, batch, dan expiry. Approval memposting stok dengan jejak movement. Sisa sah mempertahankan PO `partially_received`, dan penolakan LPB tidak memposting stok.
3. Mutasi dijalankan melalui `/inventory/mutations` dan detail `/inventory/transfers/{transfer}`. Dispatch mengeluarkan stok sumber ke status transit. Receive menambah stok gudang tujuan. Opname memposting penyesuaian setelah approval dan dibaca di laporan persediaan.
4. `/ecommerce/allocations`, `/ecommerce/orders`, dan `/ecommerce/cms` adalah aktivitas admin. Pembuatan order dan perubahan status manual belum memutakhirkan ledger stok atau pembayaran POS. Alokasi adalah catatan ketersediaan, dengan kontrak konsumsi stok yang masih F02-06.

## Foto klinis dan ruang lingkup akses

```mermaid
flowchart TD
    A["Dokter · pilih file atau kamera"] --> B{"Izin, cabang, status draft, format dan ukuran"}
    B -->|"Ditolak"| C["Tidak menyimpan foto"]
    B -->|"Lolos"| D["File di storage/app/private/clinical"]
    D --> E["Baris foto menyimpan kunci relatif"]
    E --> F["Galeri Before, After, Progress dan riwayat"]
    F -->|"GET /clinical/photos/id"| G{"Izin rekam medis dan cabang foto?"}
    G -->|"Lolos"| H["Baca storage privat · no-store"]
    G -->|"Ditolak"| I["403 atau 404"]
    J["Deploy · clinical:photos-migrate"] -->|"Verifikasi byte dan keluarkan dari public"| D
    K["URL statis lama"] --> I
```

Foto yang ditambahkan bersamaan dengan finalisasi berasal dari draft yang sedang disimpan. Setelah rekam medis final, operasi unggah/hapus tersendiri ditolak. Addendum saat ini berupa teks. Pencatatan foto hasil tindakan atau kontrol setelah finalisasi perlu aturan tersendiri pada F02-07.

## Alur lintas modul

```mermaid
flowchart TD
    A["Akun, role, cabang dan jadwal dokter"] --> B["Dashboard, pendaftaran dan antrean cabang"]
    C["Master pasien dan posisi anggota"] --> B
    C --> D["Saldo deposit pasien"]
    E["Top-up pada shift aktif"] --> D
    E --> F["Ledger kas masuk"]
    D -->|"Saldo dipakai · simpan ID pembayaran"| G["Pembayaran invoice POS"]
    G -->|"Refund sumber deposit disetujui"| DR["Catat pengembalian ke akun deposit asal"]
    DR --> D
    H["Promo event aktif"] --> I["Hitung nilai invoice di server"]
    C -->|"Jika diaktifkan · posisi pasien dan minimum subtotal"| I
    I --> G
    G -->|"Tunai pada shift"| F
    G -->|"Invoice paid dan ada komisi"| J["Komisi earned"]
    G --> K["Laporan transaksi dan pendapatan"]
    L["Refund tunai pada shift"] --> M["Tutup shift · kas masuk dikurangi refund"]
    F --> M
    M --> K
    D --> K
    J --> N["Rekap komisi dan laporan operasional SDM"]
    N -.->|"F02-10 · integrasi penggajian"| O["Payroll HR dan pembayaran komisi"]
    K --> P["Ekspor berizin dan rekonsiliasi"]
```

1. **Deposit dan rekonsiliasi.** Top-up di `/finance/deposits` atau POS menambah ledger deposit serta membuat pembayaran pada shift. Pembayaran tagihan memakai saldo pasien yang sama. Top-up adalah uang masuk. Pemakaian dan refund deposit muncul sebagai mutasi saldo, tanpa efek pada kas shift. Refund melalui Refund POS merujuk pembayaran dan akun deposit asal. Biaya operasional melewati persetujuan; pemasukan non-POS masuk melalui menu tersendiri. Refund uang tunai pada shift mengurangi ekspektasi kas.
2. **Promo dan anggota.** Keanggotaan dan perekomendasi disimpan di Data Pasien. Saat fitur anggota diaktifkan, server memilih potongan terbesar di tiap baris yang memenuhi syarat pada POS mandiri, penjualan langsung apotek, dan invoice BP-01. Setelah tagihan diterbitkan, kasir dapat memakai saldo anggota jika konfigurasi D12 aktif. Reward rujukan dihitung setelah lunas dari bagian yang dibayar dengan metode lain. Refund dipilih per pembayaran dan baru mengubah saldo setelah disetujui petugas lain.
3. **SDM dan komisi.** Akun, role, cabang, dan jadwal dokter mengalir ke login, antrian, dan penugasan. Penyelesaian tindakan menyiapkan komisi. Pembayaran terkait membuatnya `earned`. Halaman laporan payroll dan attendance membaca data operasional; roster, cuti, absensi resmi, dan slip gaji lengkap masih F02-10.
4. **Pelaporan dan operasi.** Domain klinik, stok, dan keuangan menulis transaksi sumber dan ledger. Laporan membaca data dengan izin dan scope. Ekspor POS PDF memakai job dan akses pemilik. Scheduler memeriksa rekonsiliasi dan memangkas file ekspor. Pemulihan perlu pengujian gabungan basis data dan storage privat.


### Diskon transaksi dan ledger reward

```mermaid
flowchart TD
    A["Pasien terdaftar dan posisi anggota"] --> B["POS mandiri atau penjualan langsung apotek"]
    B --> C["Hitung subtotal bruto per invoice dan nilai aturan anggota jika aktif"]
    N["BP-01 · terbitkan resep, selesaikan tindakan, atau perbarui resep sebelum pembayaran"] --> C
    D["Promo event atau diskon manual yang berlaku"] --> E["Pilih satu potongan terbesar per baris"]
    C --> E
    E --> F["Simpan nilai dan sumber potongan pada invoice"]
    F --> P["Pembayaran POS mengunci harga sejak pembayaran pertama"]
    P -->|"Saldo diaktifkan dan tersedia"| M["Batas saldo, sisa tagihan, dan persentase nilai akhir"]
    M --> O["Catat pembayaran dan debit saldo dalam satu transaksi"]
    P -->|"Metode lain"| R["Catat pembayaran"]
    O --> S{"Tagihan lunas?"}
    R --> S
    S -->|"Belum"| P
    S -->|"Lunas dan kredit reward aktif"| H["Kredit perekomendasi dari bagian di luar pembayaran saldo"]
    H --> I["Ledger dan saldo perekomendasi"]
    O --> J["Pilih sumber pembayaran dan ajukan refund"]
    R --> J
    J --> Q{"Petugas lain menyetujui"}
    Q -->|"Pembayaran saldo anggota"| T["Kembalikan ke ledger dan saldo pemilik semula"]
    Q -->|"Pembayaran deposit"| VD["Kembalikan ke akun deposit asal"]
    Q -->|"Pembayaran uang"| U["Catat pengembalian dengan metode asal"]
    U -->|"Koreksi reward aktif dan ada kredit awal"| K["Debit proporsional sampai saldo tersedia"]
    VD -->|"Koreksi reward deposit aktif dan ada kredit awal"| K
    K --> I
    K -->|"Saldo kurang"| L["Audit koreksi tersisa"]
```

### Order ecommerce administratif

```mermaid
flowchart LR
    A["Produk aktif perusahaan dan harga master"] --> B["Order admin · pembayaran dan pengiriman menunggu"]
    B -->|"Batal sebelum pembayaran"| C["Order dibatalkan"]
    B -->|"Admin mencatat pembayaran"| D["Pembayaran tercatat manual"]
    D --> E["Dikemas"]
    E -->|"Simpan nomor resi"| F["Dikirim"]
    F --> G["Diterima"]
    H["Alokasi stok online"] -.->|"F02-06 · gudang sumber dan reservasi"| E
    D -.->|"F02-06 · rekonsiliasi pembayaran"| I["Settlement kas atau gateway"]
```
