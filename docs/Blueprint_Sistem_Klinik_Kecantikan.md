Blueprint Sistem Informasi Manajemen Klinik Kecantikan
Referensi: Rahmie Clinic | Versi dokumen: 1.0 | Tanggal: 3 Desember 2026
Jenis: Business Requirements & Functional Specification awal
Pembaca: Owner, business analyst, UI/UX designer, developer, QA, dan tim operasional.
1. Tujuan dan batasan dokumen
Membangun sistem administrasi klinik kecantikan multi-cabang yang menghubungkan registrasi pasien, pemeriksaan dokter, tindakan, resep, penjualan apotek, pembayaran, penyerahan barang, pengadaan dan distribusi stok, keuangan, SDM, promosi, ecommerce, serta pelaporan.

Dokumen ini menggunakan 20 screenshot sistem existing dan PDF Business Process Klinik (3 halaman). Flowchart PDF merupakan acuan proses internal dan tidak perlu ditampilkan pada dashboard admin. Dashboard menampilkan KPI, antrean, pekerjaan yang harus ditindaklanjuti, dan ringkasan aktivitas sesuai role.

> Lihat [audit implementasi Fase 02](planning/02-new/01-alur-dan-diagram.md) untuk status alur yang berjalan saat ini.

Status spesifikasi
- [OBS]: fitur atau data terlihat pada screenshot.
- [PDF]: proses dinyatakan pada diagram bisnis client.
- [USUL]: rancangan untuk implementasi baru; bukan bukti fitur existing.
- [TBD]: memerlukan konfirmasi client karena sumber belum menjelaskan aturan detailnya.
Seluruh field tambahan, hak akses, status teknis, validasi, integrasi otomatis, dan skenario pengujian dalam dokumen ini adalah [USUL] kecuali disebutkan lain. Tidak ada data pasien asli yang disalin. Tidak ada klaim bahwa backend existing telah diuji.
2. Inventaris sumber dan modul existing
ID	Screenshot / halaman	Bukti yang terlihat
S01	admin-dashboard	Ringkasan pendapatan, biaya, kalender promosi, jumlah pengguna per role
S02	appointment-search	Pendaftaran pasien, filter, daftar kunjungan dan status
S03	charges	Biaya Detail, kategori biaya, jenis, kelompok, keterangan, tarif
S04	department	Departemen, jenis cuti, jabatan, tambah/edit/hapus
S05	deposit	Daftar deposit, transaksi layanan, jumlah, terpakai, saldo
S06	discount-events-item	Event, periode, produk, harga, potongan
S07	expense	Daftar biaya, tambah biaya; tabel kosong pada tangkapan
S08	income	Daftar pendapatan, tambah pendapatan; tabel kosong pada tangkapan
S09	itemcategory	Kategori produk dan kode awalan
S10	itemmutation	Mutasi produk, nomor bukti, tanggal, asal dan tujuan
S11	itemstock	Produk, gudang, foto, kategori, pemasok, jumlah, satuan
S12	itemstock-opname	Stok opname, PIC, status, user
S13	patient-search	Master data pasien, membership, riwayat jumlah kunjungan
S14	pharmacy-bill	Penjualan apotek, nomor tagihan/resep, pembayaran, pesanan
S15	pharmacy-billdetailreport	Laporan produk berdasarkan user, lokasi, qty dan diskon
S16	pharmacy-billreport	Laporan transaksi apotek dikelompokkan menurut user
S17	staff	Direktori karyawan, absensi, penggajian, cuti
S18	cashier-backend (desktop)	Antarmuka kasir terpisah, versi v3.42.21
S19	cashier-backend (Start Menu)	Master Aplikasi, Master POS, Cashier, Reports, Shortcut, Logout
S20	schsettings	Daftar perusahaan, logo, Backup/Restore
P01	PDF halaman 1	Pendaftaran pasien, pemeriksaan dan pembayaran
P02	PDF halaman 2	Penjualan barang langsung
P03	PDF halaman 3	Penambahan dan mutasi barang


Menu existing: Pendaftaran, Data Pasien, Apotek, Kasir, Keuangan, SDM, Persediaan, Unduh, Ecommerce CMS, Laporan, Pengaturan. Rincian submenu yang tidak diperlihatkan harus dikonfirmasi.
3. Struktur organisasi dan lokasi
[OBS S20] Tiga lokasi yang terdaftar:
ID	Lokasi	Status
01	Cerme	Head Office
02	Duduk Sampeyan	Branch Office
03	Giri-Kebomas	Branch Office


[OBS S04] Departemen: Admin Management, Akunting, Apotik, Dokter, Ecommerce, Gudang, IT, Keuangan, Perawatan, Resepsionis, SDM, UGD, Umum. Departemen UGD sebagai master data tidak membuktikan layanan UGD aktif.

[USUL] Bedakan perusahaan, cabang, gudang, departemen, jabatan, karyawan, akun pengguna dan role. Satu pengguna dapat ditugaskan ke beberapa cabang melalui izin eksplisit. Gudang merupakan lokasi stok, bukan selalu identik dengan cabang. Owner melihat konsolidasi; pengguna operasional hanya melihat lokasi yang diizinkan.
4. Role, tanggung jawab dan hasil pekerjaan
Role pada S01: Akunting, Dokter, Apoteker, Beauty Therapist, Keuangan, Super Admin, Resepsionis/Front Liner, Gudang, Kasir, Perawat, HR, Data Entry, Admin Gudang, Admin Ecommerce, Operator. S17 juga memperlihatkan label seperti Admin Apps dan IT Admin. Owner, Admin Cabang, Vendor dan Pelanggan dibedakan sebagai peran bisnis/usulan, bukan seluruhnya akun existing.
Role	Pekerjaan utama	Input	Output / handoff	Batas akses
Owner / Management [USUL]	Pantau performa bisnis, target, persetujuan strategis	Laporan seluruh cabang	Keputusan dan approval	Ringkasan bisnis; tidak otomatis berhak membaca rekam medis
Super Admin	Konfigurasi aplikasi, user, role, cabang, master	Permintaan konfigurasi	Pengaturan dan audit	Tidak otomatis boleh mengubah catatan klinis atau transaksi lunas
Admin Cabang [USUL]	Monitoring antrean, karyawan, transaksi, masalah operasional	Data operasional cabang	Eskalasi dan approval sesuai limit	Cabang ditugaskan
Resepsionis / Front Liner [PDF]	Identifikasi pasien, isi/validasi registrasi, jadwalkan kunjungan	Form pasien dan jadwal	Pasien belum diperiksa untuk dokter	Data identitas dan jadwal; bukan diagnosis atau pembayaran
Dokter [PDF]	Buka antrean belum diperiksa, pemeriksaan, daftar tindakan, daftar resep	Kunjungan pasien	Tindakan ke kasir, resep ke apotek	Catatan medis pasien yang ditangani
Beauty Therapist [USUL]	Terima order tindakan yang sesuai kewenangan, catat pelaksanaan	Instruksi tindakan	Catatan pelaksanaan dan pemakaian bahan	Tidak menetapkan diagnosis/resep
Perawat [USUL]	Persiapan pasien, pendampingan, pencatatan sesuai kewenangan	Penugasan klinis	Catatan pendampingan	Akses medis terbatas sesuai tugas
Apoteker [PDF]	Terima resep atau penjualan langsung, cek stok, buat informasi tagihan, serahkan barang setelah bayar	Resep/identitas pembeli, produk, bukti pembayaran	Tagihan ke kasir, bukti penyerahan	Tidak mengubah pembayaran kasir atau resep tanpa prosedur klinis
Kasir [PDF]	Terima daftar biaya klinik/tindakan dan tagihan barang, proses bayar, terbitkan bukti/kwitansi	Tagihan	Status lunas dan bukti pembayaran untuk apotek/pelanggan	Tidak mengubah diagnosis atau stok fisik
Keuangan	Kelola deposit, pendapatan, biaya, rekonsiliasi	Bukti penerimaan/pengeluaran	Rekap dan verifikasi keuangan	Tidak mengubah transaksi sumber tanpa prosedur koreksi
Akunting	Pembukuan dan laporan keuangan [USUL]	Transaksi terverifikasi	Jurnal, buku besar, laporan	Akses finansial sesuai tugas
Gudang Pusat [PDF]	Cek stok, pembelian/repeat order, terima barang vendor, tambah stok, mutasi	Pesanan, barang, permintaan distribusi	Stok pusat dan transfer	Gudang ditugaskan
Gudang Cabang [PDF]	Terima mutasi dan update stok cabang	Barang transfer	Konfirmasi penerimaan	Gudang cabang ditugaskan
Admin Gudang	Validasi dokumen stok, opname, approval adjustment [USUL]	Bukti mutasi/opname	Persetujuan/koreksi	Sesuai limit dan pemisahan tugas
Admin Ecommerce [PDF/USUL]	Update ketersediaan barang ecommerce, kelola katalog/pesanan	Stok yang dialokasikan, order	Pesanan online dan laporan	Lokasi/channel ecommerce
HR	Direktori, departemen, jabatan, absensi, cuti, payroll	Data karyawan	Rekap HR	Data pribadi pegawai; tidak mengakses rekam medis pasien
Data Entry	Input master dan dokumen sesuai penugasan	Dokumen sumber	Data draft/tervalidasi	Tidak approve pekerjaan sendiri yang sensitif
Operator	Operasional sesuai assignment cabang	Tugas yang ditetapkan	Catatan transaksi/tugas	Izin spesifik; tidak otomatis full admin
IT Admin	Pemeliharaan teknis, backup, monitoring [USUL]	Konfigurasi dan log	Sistem berjalan, pemulihan	Akses teknis minimum, akses data sensitif diaudit
Vendor [PDF]	Mengirim barang sesuai pesanan	Pesanan pembelian	Barang dan dokumen pengiriman	Pihak eksternal; portal belum dikonfirmasi
Pelanggan [PDF]	Isi formulir, melakukan pembelian/pembayaran, menerima kwitansi/barang	Identitas dan kebutuhan layanan	Pembayaran dan penerimaan	Bukan akun admin; portal pelanggan [USUL]


4.1 Matriks akses usulan
Legenda: E = eksekusi, V = lihat terbatas, A = approve sesuai otorisasi, — = tidak diberikan secara default. Semua izin dibatasi cabang dan objek yang relevan.
Modul	Admin	Front liner	Dokter	Therapist/Perawat	Apotek	Kasir	Gudang	Finance	HR	Ecommerce
Dashboard	V	V	V	V	V	V	V	V	V	V
Pendaftaran	V	E	V	V	—	V	—	—	—	—
Master pasien	V	E	V	V	V	V	—	V	—	V
Rekam medis	—	—	E	V/E terbatas	V resep	—	—	—	—	—
Tindakan	V	V jadwal	E	E pelaksanaan	—	V tarif	V bahan	V nilai	—	—
Resep	—	—	E	V terbatas	E penyiapan	V tagihan	—	—	—	—
Penjualan apotek	V	—	V terkait	—	E	V	V stok	V	—	—
Pembayaran	V	V status	V status	V status	V status	E	—	V/A	—	—
Deposit	V	V saldo	—	—	—	E pemakaian	—	E/A	—	—
Pendapatan/biaya	V	—	—	—	—	V shift	—	E/A	—	—
Persediaan	V	—	V bahan	V bahan	E lokasi apotek	V	E/A	V nilai	—	V/E lokasi
Purchasing	V/A	—	—	—	V	—	E	V/A	—	—
SDM	V terbatas	V diri	V diri	V diri	V diri	V diri	V diri	V payroll terkait	E/A	V diri
Promo	E/A	V	V	V	V	V	V	V	—	E sesuai izin
Pengaturan	E	—	—	—	—	—	—	E master finance	E master HR	E CMS


Owner mendapatkan laporan konsolidasi; akunting mengakses pembukuan; operator dan data entry memakai permission granular. Izin CRUD, export, print, approve, void, refund, restore dan akses data sensitif harus terpisah. Admin tidak boleh memberikan hak lebih tinggi dari otoritasnya.
5. Alur bisnis resmi client (AS-IS berdasarkan PDF)
5.1 BP-01 — Pendaftaran pasien, pemeriksaan dan pembayaran
Sumber: P01. Trigger: pelanggan mengisi form pendaftaran pasien. Hasil: bukti pembayaran/kwitansi dan barang diterima apabila ada resep barang.
Tahap	Pelaksana	Aktivitas sesuai PDF	Hasil / tujuan
1	Pelanggan	Isi form pendaftaran pasien	Form untuk resepsionis
2	Resepsionis	Pendaftaran pasien terjadwal	Daftar pasien untuk dokter
3	Dokter	Daftar pasien belum diperiksa	Pilih pasien
4	Dokter	Pemeriksaan pasien	Hasil pemeriksaan
5	Dokter	Daftar tindakan	Daftar biaya klinik dan tindakan ke kasir
6	Dokter	Daftar resep	Resep ke apotek
7	Apotek	Informasi tagihan resep	Tagihan barang untuk pembayaran
8	Kasir	Daftar biaya klinik dan tindakan	Komponen tagihan layanan
9	Pelanggan	Pembayaran tagihan	Pembayaran ke kasir
10	Kasir	Bukti pembayaran	Kwitansi pelanggan dan konfirmasi ke apotek
11	Apotek	Penyerahan barang	Barang diterima pelanggan


```mermaid
flowchart TD
 A[Pelanggan: isi form pendaftaran] --> B[Resepsionis: pendaftaran terjadwal]
 B --> C[Dokter: daftar belum diperiksa]
 C --> D[Dokter: pemeriksaan pasien]
 D --> E[Dokter: daftar tindakan]
 E --> F[Kasir: daftar biaya klinik dan tindakan]
 E --> G[Dokter: daftar resep]
 G --> H[Apotek: informasi tagihan resep]
 F --> I[Tagihan siap dibayar]
 H --> I
 I --> J[Pelanggan: pembayaran tagihan]
 J --> K[Kasir: bukti pembayaran]
 K --> L[Pelanggan: kwitansi]
 K --> M[Apotek: penyerahan barang]
 M --> N[Pelanggan: barang diterima]
```
Diagram Mermaid adalah penyederhanaan diagram lintas-role PDF. Titik penggabungan tagihan I adalah rancangan implementasi; PDF menunjukkan dua sumber biaya menuju bukti pembayaran, tetapi tidak menetapkan apakah satu invoice atau beberapa invoice.

[USUL] Detail operasional: resepsionis membuat visit; dokter mengunci hasil pemeriksaan dan menerbitkan order; apotek memvalidasi ketersediaan resep dan menyiapkan tagihan; kasir mengambil komponen biaya yang belum dibayar; setelah pembayaran berhasil, apotek menerima status lunas dan mencatat penyerahan. Sistem menyimpan referensi visit, tindakan, resep, invoice, payment dan handover.

[TBD] Kunjungan walk-in vs terjadwal, pasien tanpa resep, tindakan tanpa produk, waktu pelaksanaan tindakan terhadap pembayaran, penanggung jawab therapist, aturan obat kosong/substitusi, pembayaran sebagian, paket dan deposit. PDF hanya menunjukkan daftar tindakan, bukan kapan tindakan fisik dilakukan. Lane POS ada tetapi tidak berisi aktivitas tersendiri.
5.2 BP-02 — Penjualan barang langsung
Sumber: P02. Tidak melalui dokter atau resepsionis pada diagram. Barang diterima setelah pembayaran.
Tahap	Pelaksana	Aktivitas	Output
1	Pelanggan	Pembelian	Permintaan barang
2	Apotek	Input nama dan no. HP pelanggan dan cek stok barang	Identitas pembeli dan stok valid
3	Apotek	Informasi tagihan barang	Tagihan untuk pelanggan/kasir
4	Pelanggan	Pembayaran tagihan barang	Pembayaran
5	Kasir	Bukti pembayaran	Konfirmasi bayar dan kwitansi
6	Apotek	Penyerahan barang	Barang diterima pelanggan


```mermaid
flowchart LR
 A[Pelanggan membeli] --> B[Apotek: input nama dan HP, cek stok]
 B --> C[Apotek: tagihan barang]
 C --> D[Pelanggan membayar]
 D --> E[Kasir: bukti pembayaran]
 E --> F[Pelanggan: kwitansi]
 E --> G[Apotek: serahkan barang]
 G --> H[Pelanggan: barang diterima]
```
[USUL] Cari pelanggan sebelum membuat data baru, pilih produk dan qty, hitung harga/promo, reservasi stok, kirim tagihan ke kasir, validasi pembayaran dari server, serahkan barang dan kurangi stok sesuai kebijakan posting. Untuk obat yang memerlukan resep, jangan gunakan alur pembelian bebas tanpa validasi kewenangan. [TBD] Kebijakan pelanggan anonim, produk resep, titik posting stok, pembatalan, retur dan split payment.
5.3 BP-03 — Penambahan dan mutasi barang
Sumber: P03. Trigger: Gudang Pusat cek stok barang, pembelian/repeat order. Hasil: stok diperbarui pada lokasi/channel tujuan sehingga barang tersedia untuk pembelian pelanggan.
Tahap	Pelaksana	Aktivitas	Output
1	Gudang pusat	Cek stok barang pembelian/repeat order	Kebutuhan pembelian
2	Vendor	Pengiriman barang sesuai pesanan	Barang diterima pusat
3	Gudang pusat	Tambah stok barang	Stok pusat
4	Gudang pusat	Mutasi stok barang	Distribusi
5a	Gudang cabang	Update stok barang	Stok cabang
5b	Apotek	Update stok barang	Stok apotek
5c	Ecommerce	Update stok barang	Ketersediaan ecommerce
6	Pelanggan	Pembelian	Permintaan dari channel terkait


```mermaid
flowchart TD
 A[Gudang pusat: cek stok dan repeat order] --> B[Vendor: kirim barang sesuai pesanan]
 B --> C[Gudang pusat: tambah stok]
 C --> D[Gudang pusat: mutasi stok]
 D --> E[Gudang cabang: update stok]
 D --> F[Apotek: update stok]
 D --> G[Ecommerce: update stok]
 E --> H[Pelanggan: pembelian]
 F --> H
 G --> H
```
[USUL] Gunakan dokumen penerimaan dan transfer dengan status draft, disetujui, dikirim, diterima, ditutup; catat qty, satuan, batch, expiry, PIC dan lokasi. Stok ecommerce dapat berupa alokasi logis dari gudang fisik, bukan duplikasi stok. [TBD] PO formal, approval, partial receipt, biaya pengiriman, dan apakah ecommerce memiliki gudang tersendiri. PDF tidak menguraikan proses checkout, pengiriman ecommerce atau retur.
6. Sitemap aplikasi target (TO-BE)
Semua submenu tambahan adalah usulan. Menu tampil berdasarkan role, bukan semua menu untuk semua pengguna.
Dashboard
├── Ringkasan operasional / eksekutif
├── Kalender promosi dan jadwal
└── Pekerjaan saya & notifikasi
Pendaftaran
├── Daftar pendaftaran
├── Tambah pendaftaran / booking
└── Antrean pasien
Data Pasien
├── Master pasien
└── Detail pasien, kunjungan, membership, deposit
Pemeriksaan Dokter
├── Pasien belum diperiksa
├── Pemeriksaan / rekam medis
└── Riwayat pemeriksaan
Treatment & Resep
├── Daftar tindakan / pelaksanaan
├── Daftar resep
└── Paket treatment
Apotek
├── Resep masuk
├── Penjualan langsung
├── Daftar tagihan
└── Penyerahan barang / retur
Kasir / POS
├── Tagihan menunggu bayar
├── Pembayaran / kwitansi
├── Riwayat transaksi
└── Shift kasir / refund / void
Keuangan
├── Deposit
├── Pendapatan
├── Biaya
├── Rekonsiliasi / Akuntansi
└── Pengaturan keuangan
SDM
├── Karyawan
├── Departemen / Jabatan
├── Absensi / Jadwal
├── Cuti / Jenis cuti
└── Penggajian / Komisi
Persediaan
├── Stok Produk
├── Stok Opname Produk
├── Mutasi Produk
├── Kategori Produk
├── Gudang / Pemasok
└── Pembelian / Repeat Order
Promo & Marketing
├── Daftar event
├── Diskon by Event Produk
├── Diskon by Event Perawatan
└── Diskon anggota / Membership
Ecommerce CMS
├── Katalog / konten
├── Pesanan / pengiriman
└── Alokasi stok online
Laporan
├── Penjualan Apotek (Rekap)
├── Penjualan Apotek (Detail)
├── Perawatan (Rekap)
└── Laporan operasional, stok, keuangan, SDM, cabang
Unduh
Pengaturan
├── Pengaturan Umum / Perusahaan / Cabang
├── Biaya / Kategori Biaya / Kelompok Biaya
├── User / Role / Permission
├── Metode pembayaran / penomoran
└── Audit Log / Backup & Restore
7. Spesifikasi fitur per modul
Konvensi: daftar field adalah field minimum usulan dan field terlihat bila disebutkan. Semua daftar memiliki pagination, pencarian, filter cabang sesuai izin, empty state, loading, error state dan detail. Export tidak otomatis tersedia bagi semua role.
7.1 Dashboard (DASH)
Sumber: S01. Role: seluruh pengguna, konten berbeda per role.
ID	Fitur	Rincian fungsi dan output
DASH-01	Ringkasan pendapatan dan biaya [OBS]	Total berdasarkan sumber data dan periode yang jelas; klik untuk laporan sumber
DASH-02	Kalender [OBS]	Month/week/day, navigasi hari, event berwarna dan detail periode promo
DASH-03	Statistik role [OBS]	Jumlah akun per role; bedakan akun aktif dan karyawan unik
DASH-04	Filter cabang dan periode	Filter global; cabang tidak berizin tidak muncul
DASH-05	KPI bisnis	Omzet bersih, kunjungan, transaksi, penjualan produk, treatment, biaya
DASH-06	Grafik	Tren pendapatan dan distribusi tiga cabang; periode dan satuan konsisten
DASH-07	Pekerjaan per role	Antrean dokter, resep masuk, tagihan belum bayar, barang siap serah, transfer menunggu penerimaan
DASH-08	Aktivitas terbaru	Nomor referensi, waktu, jenis aktivitas, status, PIC, lokasi
DASH-09	Peringatan stok	Minimum, habis, mendekati kedaluwarsa; link ke lokasi barang
DASH-10	Aksi cepat	Tambah pasien, buka tagihan, penjualan apotek, mutasi, laporan sesuai permission


UI: dashboard standar tanpa flowchart/swimlane; sidebar teal gelap, area konten putih, tipografi Inter/Plus Jakarta Sans, kartu KPI ringkas, grafik, tabel aktivitas dan notifikasi. Jangan gunakan data pasien nyata dalam mockup. Jangan menambahkan cabang keempat yang tidak ada pada sumber.
7.2 Pendaftaran (REG)
Sumber: S02, P01. Role eksekusi: resepsionis.
ID	Fitur	Field / perilaku
REG-01	Daftar pendaftaran [OBS]	Nomor registrasi, nama/ID pasien, tanggal, kontak, jenis kunjungan, tujuan, konsultan, status layanan/pembayaran
REG-02	Pencarian pasien	ID, nama, HP, tanggal lahir; tampilkan kemungkinan duplikasi
REG-03	Registrasi pasien baru	Nama, tanggal lahir, jenis kelamin, kontak, identitas, membership, wali bila diperlukan
REG-04	Registrasi kunjungan	Pasien, cabang, tanggal/jam, dokter tujuan, jenis kunjungan, catatan
REG-05	Jadwal dan antrean	Booking, check-in, nomor antrean, waktu tunggu, penugasan dokter
REG-06	Ubah/batalkan	Alasan perubahan, status, histori; cegah pembatalan sembarang jika sudah ada transaksi
REG-07	Handoff dokter	Registrasi yang valid masuk daftar pasien belum diperiksa


Output: visit ID unik; antrean dokter; status registrasi. Validasi: pasien dan cabang wajib; jadwal valid; duplikasi kunjungan diperingatkan. TBD: aturan nomor antrean, kapasitas dan booking.
7.3 Data pasien (PAT)
Sumber: S13. Role: resepsionis, dokter, apotek, kasir (sesuai cakupan).
ID	Fitur	Field / perilaku
PAT-01	Master pasien [OBS]	Nama, ID, tanggal lahir/jenis kelamin, HP/email, keanggotaan, penjaga, konsultan, terakhir kunjungan, total kunjungan
PAT-02	Profil	Identitas, kontak, preferensi, data wali, cabang asal
PAT-03	Riwayat kunjungan	Tanggal, cabang, jenis layanan, status
PAT-04	Riwayat transaksi	Invoice, produk, tindakan, pembayaran, refund
PAT-05	Rekam medis terbatas	Akses khusus tenaga berwenang, bukan semua role
PAT-06	Deposit dan paket	Saldo uang dan sesi terpisah
PAT-07	Membership	Jenis anggota, status, masa aktif, manfaat sesuai aturan
PAT-08	Follow-up	Jadwal kontrol/pengingat dengan persetujuan komunikasi
PAT-09	Merge data duplikat	Review admin berwenang, pertahankan histori dan audit


7.4 Pemeriksaan dokter dan rekam medis (MED)
Sumber proses: P01; halaman detail tidak terlihat. Role: dokter.
ID	Fitur	Field / perilaku
MED-01	Daftar pasien belum diperiksa [PDF]	Antrean, nama, nomor visit, jadwal, cabang, lama menunggu
MED-02	Pemeriksaan pasien [PDF]	Buka visit; catat anamnesis, pemeriksaan, kondisi kulit, diagnosis, alergi, SOAP [USUL]
MED-03	Daftar tindakan [PDF]	Pilih layanan, qty, instruksi, dokter, estimasi tarif; kirim biaya ke kasir
MED-04	Daftar resep [PDF]	Pilih item obat/produk, jumlah, aturan pakai, instruksi; kirim ke apotek
MED-05	Finalisasi pemeriksaan	Status selesai, tanda identitas dokter, waktu; koreksi melalui addendum
MED-06	Persetujuan tindakan	Dokumen informed consent, versi, waktu persetujuan
MED-07	Foto sebelum/sesudah	Penyimpanan aman, persetujuan, pembatasan akses
MED-08	Jadwal kontrol	Rencana tindak lanjut dan instruksi


Output: hasil pemeriksaan, daftar tindakan untuk kasir, resep untuk apotek. Validasi: hanya dokter berwenang menetapkan diagnosis/resep; resep berisi instruksi yang lengkap; perubahan setelah finalisasi tercatat. TBD: format klinis dan kebutuhan interoperabilitas/rekam medis yang berlaku harus diverifikasi terpisah.
7.5 Treatment / layanan (TRT)
Sumber: S03, P01, menu Perawatan (Rekap). Penugasan therapist dan pelaksanaan tindakan adalah usulan, bukan bagian eksplisit PDF.
ID	Fitur	Field / perilaku
TRT-01	Master treatment	Kode, nama, kategori, tarif, durasi, ketersediaan cabang, status
TRT-02	Treatment order	Visit, dokter, jenis tindakan, instruksi, pelaksana berwenang
TRT-03	Jadwal treatment	Ruangan, alat, therapist/dokter, mulai-selesai
TRT-04	Pelaksanaan	Checklist persiapan, catatan hasil, waktu, PIC, status selesai
TRT-05	Bahan treatment	Produk, batch, qty aktual, lokasi stok, referensi order
TRT-06	Paket treatment	Jenis paket, harga, jumlah sesi, aturan masa berlaku
TRT-07	Pemakaian paket	Kurangi sesi setelah layanan benar-benar selesai, cegah duplikasi
TRT-08	Komisi / costing	Jasa tenaga, biaya bahan, alat, margin; formula disetujui client


TBD: pembayaran sebelum/sesudah tindakan, tindakan yang boleh dikerjakan therapist, aturan pembatalan paket dan komisi.
7.6 Apotek (PHA)
Sumber: S14, P01, P02. Role: apoteker/operator berizin.
ID	Fitur	Field / perilaku
PHA-01	Daftar penjualan [OBS]	Nomor tagihan/resep, tanggal, nama/ID pelanggan, konsultan, total/qty, pembayaran/pesanan, petugas
PHA-02	Resep masuk [PDF]	Visit, dokter, nomor resep, daftar produk, qty dan instruksi
PHA-03	Penjualan langsung [PDF]	Nama dan HP pelanggan, pencarian produk, cek stok, qty
PHA-04	Informasi tagihan [PDF]	Harga, qty, diskon, subtotal, total; referensi order/resep
PHA-05	Reservasi stok	Stok tersedia = stok fisik yang layak jual dikurangi reservasi; cegah overselling
PHA-06	Status pembayaran	Baca status dari kasir, bukan tombol bebas untuk mengubah lunas
PHA-07	Penyerahan barang [PDF]	Validasi bukti pembayaran, item/qty, PIC, waktu; cetak bukti bila perlu
PHA-08	Retur/pembatalan	Alasan, kondisi barang, approval, hubungan ke invoice awal
PHA-09	Harga dan promo	Ambil master yang aktif, simpan snapshot harga pada transaksi


Output: tagihan ke kasir, barang diserahkan setelah konfirmasi bayar. Resep tidak boleh disubstitusi sembarangan. TBD: titik stok berkurang, pembayaran sebagian, penyerahan sebagian, kebijakan retur.
7.7 Kasir / POS (POS)
Sumber: S18–S19, P01–P02. Role: kasir. Existing memiliki menu Master Aplikasi, Master POS, Cashier, Reports, Shortcut dan Logout; submenu belum terlihat.
ID	Fitur	Field / perilaku
POS-01	Daftar biaya klinik/tindakan [PDF]	Nomor visit, tindakan, harga, diskon, total
POS-02	Tagihan resep/barang [PDF]	Nomor order, pasien, item dan total apotek
POS-03	Buat/ambil invoice	Referensi sumber unik; tampilkan biaya dan produk; cegah tagihan ganda
POS-04	Pembayaran [PDF]	Nominal, metode, referensi pembayaran, uang diterima, kembalian
POS-05	Bukti/kwitansi [PDF]	Nomor bukti, waktu, cabang, kasir, rincian pembayaran
POS-06	Konfirmasi ke apotek [PDF]	Setelah pembayaran sukses, transaksi tersedia di antrean penyerahan
POS-07	Deposit / split payment	Gunakan saldo dan beberapa metode hanya bila aturan disetujui
POS-08	Shift kasir	Saldo awal, kas masuk/keluar, penutupan, selisih
POS-09	Refund/void	Alasan, persetujuan, reversal keuangan dan stok sesuai kondisi
POS-10	Riwayat / cetak ulang	Pencarian nomor invoice, cetak ulang tanpa membuat transaksi baru


UI POS: daftar tagihan kiri, detail item tengah, panel ringkasan pembayaran kanan, tombol konfirmasi yang dilindungi dari klik ganda. TBD: tunai, transfer, QRIS, kartu, payment gateway, pembayaran gabungan dan split invoice.
7.8 Keuangan (FIN)
Sumber: S05, S07, S08. Role: keuangan, akunting, kasir terbatas.
ID	Fitur	Field / perilaku
FIN-01	Deposit [OBS]	Nomor transaksi, tanggal, pasien, jenis/transaksi layanan, jumlah, terpakai, saldo
FIN-02	Top-up dan penggunaan deposit	Ledger penambahan/pengurangan, referensi payment, saldo tidak negatif
FIN-03	Refund deposit	Approval, referensi transaksi, reversal, bukti
FIN-04	Daftar pendapatan [OBS]	Nama, faktur nomor, tanggal, pendapatan, jumlah, tambah data
FIN-05	Daftar biaya [OBS]	Nama, faktur nomor, tanggal, jenis biaya, jumlah, tambah data
FIN-06	Pengaturan keuangan [OBS menu]	Kategori pendapatan/biaya, kas/bank, metode pembayaran [USUL]
FIN-07	Rekonsiliasi	Cocokkan POS, pembayaran eksternal, deposit dan pendapatan
FIN-08	Akuntansi	COA, jurnal, buku besar, utang, piutang, neraca, laba rugi, arus kas [USUL]
FIN-09	Konsolidasi	Rekap cabang dan perusahaan, eliminasi perpindahan internal sesuai kebijakan


Kontrol: deposit bukan otomatis omzet layanan; bedakan pengakuan pendapatan, penerimaan kas dan penjualan. Transaksi POS tidak boleh dicatat ulang sebagai pendapatan manual. Periode tutup buku dan basis akuntansi [TBD].
7.9 SDM (HR)
Sumber: S04, S17. Role: HR, manajemen sesuai izin.
ID	Fitur	Field / perilaku
HR-01	Direktori [OBS]	Foto, ID, nama, lokasi, departemen, role; mode kartu/daftar; filter role/kata kunci
HR-02	Tambah/edit karyawan [OBS]	Identitas, kontak, cabang, jabatan, departemen, status, tanggal mulai
HR-03	Departemen [OBS]	Nama, tambah/edit/hapus, pencarian/export
HR-04	Jabatan [OBS menu]	Nama jabatan, departemen dan status [USUL]
HR-05	Absensi [OBS menu]	Shift, check-in/out, keterlambatan, sakit, izin, lembur [USUL]
HR-06	Penggajian [OBS menu]	Periode, gaji pokok, tunjangan, komisi, potongan, net pay [USUL]
HR-07	Cuti dan jenis cuti [OBS menu]	Kuota, pengajuan, approval, sisa cuti [USUL]
HR-08	Komisi	Dasar per tindakan/produk, PIC, tarif, refund reversal, payroll [USUL]
HR-09	Jadwal kerja	Roster per cabang, role dan shift, konflik jadwal


TBD: kebijakan payroll, absensi, pajak/potongan, komisi, jadwal, kuota dan approval. Keberadaan tombol tidak membuktikan detail perhitungan sudah ada.
7.10 Persediaan (INV)
Sumber: S09–S12, P03. Role: gudang pusat/cabang, admin gudang, apotek terbatas.
ID	Fitur	Field / perilaku
INV-01	Stok produk [OBS]	Gudang, nama/kode produk, foto, kategori, pemasok, tersedia, satuan
INV-02	Master produk	SKU, kategori, unit, harga beli/jual, min stok, status, barcode opsional
INV-03	Batch dan expiry	Batch, tanggal kedaluwarsa, qty, lokasi, status layak jual
INV-04	Mutasi produk [OBS/PDF]	Nomor bukti, tanggal, asal, tujuan, keterangan, detail item
INV-05	Penerimaan transfer	Qty dikirim/diterima, selisih, PIC, bukti penerimaan
INV-06	Stok opname [OBS]	No bukti, tanggal, gudang, keterangan, PIC, status, user
INV-07	Detail opname	Stok sistem, fisik, selisih, alasan, approval adjustment
INV-08	Kategori produk [OBS]	Nama kategori, kode awalan, tambah/edit/hapus
INV-09	Gudang [OBS menu]	Kode, nama, cabang, tipe, PIC, status
INV-10	Pemasok [OBS menu]	Kode, nama, kontak, produk, termin
INV-11	Kartu stok	Mutasi masuk/keluar, sumber dokumen, saldo, batch, waktu
INV-12	Barang rusak/expired	Karantina, blokir penjualan, approval penyesuaian
INV-13	Bahan treatment	Pengeluaran berdasarkan order tindakan, qty aktual
INV-14	Alert persediaan	Habis, minimum, expiry, transfer tertunda


Kategori existing (S09): Bleaching (BC), Racikan (RC), Paket (PK), Bedak (BD), Sabun (SB), Obat (OB), Cream (CR), Lotion (LT), Kosmetik (KS), Cairan (CI), Lain-lain (LL), Serum (SR), Milk Cleanser (MC), Refreshing Toner (RT).

Kontrol: mutasi antar gudang tidak menambah total persediaan perusahaan; stok in-transit dicatat terpisah; perubahan saldo harus memiliki ledger; makna warna baris existing [TBD].
7.11 Purchasing / repeat order (PUR)
Sumber: P03 menunjukkan cek stok, repeat order, pengiriman vendor dan tambah stok; PO formal adalah usulan.
ID	Fitur	Field / perilaku
PUR-01	Cek kebutuhan	Produk, stok saat ini, minimum, kebutuhan, reorder qty
PUR-02	Purchase request	Pemohon, cabang/gudang, item, qty, alasan
PUR-03	Purchase order	Vendor, nomor, tanggal, harga, qty, termin, tujuan
PUR-04	Pengiriman vendor [PDF]	Referensi pesanan, surat jalan, item dikirim
PUR-05	Penerimaan/tambah stok [PDF]	Qty aktual, kondisi, batch, expiry, PIC, gudang pusat
PUR-06	Selisih/retur vendor	Barang kurang/rusak, alasan, approval, tindak lanjut
PUR-07	Invoice supplier	Tagihan, PO/receipt, nominal, jatuh tempo, status pembayaran


7.12 Promo dan membership (MKT)
Sumber: S01, S06, S13. Role: admin/marketing berizin.
ID	Fitur	Field / perilaku
MKT-01	Daftar event [OBS menu]	Nama, mulai, akhir, status, deskripsi
MKT-02	Diskon event produk [OBS]	Event, produk, harga normal, nominal potongan, periode
MKT-03	Diskon event perawatan [OBS menu]	Treatment, periode, potongan, syarat [USUL]
MKT-04	Diskon anggota [OBS menu]	Tipe membership, produk/layanan, manfaat [USUL]
MKT-05	Kalender promo [OBS]	Event aktif/akan datang, warna, tanggal
MKT-06	Voucher/bundling/loyalty	Kode, kuota, minimum, batas penggunaan, poin [USUL]
MKT-07	Aturan kombinasi	Prioritas, boleh/tidak ditumpuk, batas diskon, approval
MKT-08	Evaluasi promo	Jumlah pemakaian, omzet, total potongan, margin jika HPP tersedia


7.13 Master biaya dan tarif (CHG)
Sumber: S03. [OBS] 164 record tercantum pada footer screenshot. Tarif jasa berbeda dari pengeluaran operasional.
ID	Fitur	Field / perilaku
CHG-01	Biaya detail [OBS]	Kategori biaya/nama layanan, jenis, kelompok, keterangan, biaya Rp, aksi
CHG-02	Kategori biaya [OBS menu]	Kelompok tarif/klasifikasi sesuai struktur client
CHG-03	Kelompok biaya [OBS menu]	Admin, facial, laser, derma, peeling, injeksi, lab dan lainnya sesuai master
CHG-04	Harga per cabang	Tarif efektif, periode berlaku, alasan revisi
CHG-05	Histori harga	Harga lama tetap pada invoice historis; harga nol perlu validasi tujuan


Contoh layanan pada screenshot: konsultasi dokter umum/gigi/kecantikan, facial, peeling, laser, derma salmon, skin booster, infus, laboratorium. Tarif individual perlu diekspor dari master asli untuk migrasi yang akurat; screenshot bukan sumber lengkap semua 164 tarif.
7.14 Ecommerce CMS (ECM)
Sumber: menu pada screenshot, P03 update stok ecommerce. Detail halaman belum tersedia.
ID	Fitur	Field / perilaku
ECM-01	Katalog	Produk, SKU, foto, deskripsi, harga online, publish status
ECM-02	Update stok [PDF]	Sinkronisasi ketersediaan/alokasi gudang ke channel online
ECM-03	Konten website	Banner, kategori, promo, halaman informasi
ECM-04	Pesanan	Nomor order, pelanggan, item, qty, total, alamat, status
ECM-05	Pembayaran online	Status verifikasi, referensi, rekonsiliasi
ECM-06	Fulfillment	Picking, packing, pengiriman, resi, diterima
ECM-07	Retur/refund	Referensi order, alasan, kondisi, persetujuan


Semua kecuali update stok dan keberadaan menu adalah usulan. TBD: platform ecommerce, API, kepemilikan stok, pembayaran, logistik.
7.15 Laporan (RPT)
Sumber: S15–S16; menu Perawatan (Rekap). Role: sesuai data dan cakupan cabang.
ID	Laporan	Filter dan output
RPT-01	Penjualan apotek per produk [OBS]	Periode, status bayar, lokasi, urut user; kategori, produk/user, satuan, qty, total, potongan, jumlah, subtotal/grand total
RPT-02	Penjualan apotek per transaksi [OBS]	Periode, status pembayaran, user; nomor tagihan, tanggal, pelanggan, layanan, status, total
RPT-03	Perawatan (Rekap) [OBS menu]	Periode, cabang, tindakan, dokter/therapist, qty, omzet, diskon [USUL]
RPT-04	Pendaftaran dan pasien	Kunjungan, baru/lama, status, lama tunggu
RPT-05	Kasir	Shift, metode, pembayaran, refund, outstanding, selisih
RPT-06	Keuangan	Deposit, pendapatan, biaya, laba rugi jika akuntansi tersedia
RPT-07	Persediaan	Saldo, pergerakan, mutasi, opname, expiry, nilai stok
RPT-08	Purchasing	PO, penerimaan, vendor, retur, utang
RPT-09	SDM	Absensi, cuti, payroll, komisi
RPT-10	Marketing/ecommerce	Event, diskon, produk, pesanan, channel
RPT-11	Cabang	Perbandingan penjualan, biaya, jumlah pasien dan target


Rumus: nilai bersih = gross minus diskon minus refund yang relevan; jelaskan perlakuan pajak/biaya tambahan dan pembulatan. Qty penjualan bukan jumlah invoice maupun jumlah tindakan. Gunakan snapshot tanggal transaksi dan status bayar sesuai filter. Setiap agregat dapat ditelusuri ke transaksi sumber.
7.16 Unduh dan export (EXP)
Sumber: menu Unduh serta ikon pada banyak tabel. Format ikon mengarah pada copy, Excel, CSV/teks, PDF, print, pengaturan kolom; detail perilaku belum diuji.
ID	Fitur	Perilaku
EXP-01	Export tabel	Data sesuai filter dan izin kolom/cabang
EXP-02	Excel/CSV/PDF	Header, periode, waktu pembuatan, jumlah baris
EXP-03	Print	Layout yang sesuai untuk laporan/kwitansi
EXP-04	Audit export	User, waktu, jenis data, filter, jumlah record
EXP-05	Masking	Kontak pasien dan data sensitif disamarkan bila tidak diperlukan


7.17 Pengaturan dan multi cabang (CFG)
Sumber: S20, menu Pengaturan Umum, master biaya, event.
ID	Fitur	Field / perilaku
CFG-01	Daftar perusahaan [OBS]	ID, nama, alamat, lokasi, telepon, email, status head/branch office
CFG-02	Logo [OBS]	Logo utama dan kecil, unggah dan preview
CFG-03	User dan role	Akun individual, role, cabang, permission, status aktif
CFG-04	Penomoran	Prefix cabang/dokumen, urutan unik, format tanggal
CFG-05	Metode pembayaran	Nama, akun kas/bank, status, konfigurasi gateway bila ada
CFG-06	Audit log	Aktor, waktu, objek, aksi, perubahan yang aman dicatat, alasan
CFG-07	Backup/Restore [OBS menu]	Jadwal, backup terenkripsi, histori, restore berizin, uji pemulihan [USUL]
CFG-08	Konfigurasi cabang	Jam layanan, gudang, tarif, penugasan, identitas kwitansi


8. Alur tambahan yang direkomendasikan (TO-BE)
Bagian ini bukan alur resmi PDF. Tujuannya menjembatani fitur pada screenshot dan implementasi end-to-end.
Flow	Urutan	Role	Output
BP-04 Booking	Cari pasien → pilih jadwal → konfirmasi → check-in → visit	Front liner	Antrean dokter
BP-05 Treatment	Terima order dokter → cek persetujuan/kesiapan → tindakan → catat hasil dan bahan → selesai	Dokter/therapist/perawat sesuai kewenangan	Sesi tindakan, pemakaian bahan
BP-06 Deposit	Buat top-up → kasir bayar → saldo bertambah → penggunaan pada invoice → saldo berkurang	Kasir/finance	Ledger deposit
BP-07 Paket	Pilih paket → tagihan → bayar → aktifkan hak sesi → treatment selesai → potong sesi	Front liner/kasir/pelaksana	Sisa sesi
BP-08 Transfer	Buat mutasi → approve → kirim → in-transit → terima → rekonsiliasi	Gudang pusat/cabang	Stok tujuan dan ledger
BP-09 Opname	Buat dokumen → snapshot → hitung fisik → selisih → review → approve → adjustment → done	Gudang/admin gudang	Saldo terkoreksi
BP-10 Retur/refund	Cari transaksi → alasan → validasi kondisi → approval → reversal → bukti	Apotek/kasir/finance	Refund dan ledger stok jika layak
BP-11 Biaya	Input faktur → validasi kategori → approve → bayar/posting → laporan	Finance	Pengeluaran tercatat
BP-12 Tutup kasir	Hitung kas fisik → cocokkan sistem → catat selisih → review → tutup shift	Kasir/finance	Rekap shift
BP-13 Promo	Buat event → atur item dan syarat → approve → aktif sesuai periode → evaluasi	Admin marketing	Diskon terkontrol
BP-14 Cuti	Ajukan → cek kuota/jadwal → approve/reject → update kuota	Karyawan/HR	Status cuti
BP-15 Payroll	Tarik absensi/komisi → hitung → review → approve → bayar → slip	HR/finance	Rekap gaji
BP-16 Ecommerce	Publish produk → alokasi stok → order → bayar → fulfillment → kirim/terima	Ecommerce/gudang/finance	Order selesai


9. Status transaksi dan handoff antar role
Status dipisah per domain. Jangan menggunakan satu status umum untuk menyatakan pemeriksaan, pembayaran dan barang sekaligus.
Objek	Status usulan	Pengubah status utama
Booking	Draft, terjadwal, check-in, batal, tidak hadir	Front liner
Visit	Terdaftar, menunggu dokter, dalam pemeriksaan, pemeriksaan selesai, ditutup, batal	Front liner/dokter/sistem
Tindakan	Ordered, dijadwalkan, berlangsung, selesai, batal	Pelaksana berwenang
Resep	Draft, diterbitkan, diterima apotek, disiapkan, batal	Dokter/apotek
Tagihan	Draft, terbit, sebagian dibayar, lunas, void, refund sebagian/penuh	Kasir/finance
Pembayaran	Pending, sukses, gagal, dibatalkan/reversed	Kasir/sistem pembayaran
Penyerahan	Menunggu bayar, siap diserahkan, diserahkan, batal	Sistem/apotek
Transfer stok	Draft, approved, dikirim, diterima sebagian, diterima, selesai, batal	Gudang asal/tujuan
Opname	Draft, penghitungan, review, approved, Done, batal	Gudang/admin gudang
Pembelian	Draft, approved, dipesan, diterima sebagian, diterima, selesai, batal	Purchasing/gudang
Promo	Draft, terjadwal, aktif, berakhir, nonaktif	Admin marketing/sistem


Sumber	Tujuan	Trigger handoff	Data minimum
Resepsionis	Dokter	Registrasi terjadwal/check-in sesuai aturan	Visit, patient ID, jadwal, cabang
Dokter	Kasir	Daftar tindakan diterbitkan	Visit, tindakan, qty, tarif sumber
Dokter	Apotek	Resep diterbitkan	Prescription ID, item, instruksi
Apotek	Kasir	Tagihan resep/barang dibuat	Order ID, item, qty, harga, diskon
Kasir	Apotek	Pembayaran sukses/konfirmasi	Invoice ID, payment status, waktu
Apotek	Pelanggan	Penyerahan barang tercatat	Item/qty, bukti penyerahan
Gudang pusat	Cabang/apotek/ecommerce	Transfer/alokasi disetujui dan diterima	Transfer ID, lokasi, item, qty
POS	Finance/reporting	Posting transaksi	Invoice, payment, discount, refund
Treatment	Inventory/HR	Tindakan selesai	Bahan aktual, PIC, sesi, komisi bila berlaku


10. Spesifikasi dashboard per role
Tidak ada flowchart pada layar dashboard. Flowchart hanya dokumentasi analisis dan implementasi. KPI menampilkan status objek nyata, bukan tanda centang yang memberi kesan seluruh proses telah selesai.
Role	KPI utama	Daftar pekerjaan	Aksi cepat
Owner	Omzet bersih, biaya, laba jika tersedia, transaksi, kunjungan, performa cabang	Anomali dan approval strategis	Lihat laporan cabang
Super Admin/Admin Cabang	Pasien, antrean, tagihan, penyerahan, stok, aktivitas	Task terlambat dan approval	Tambah pasien, laporan, pengaturan sesuai role
Front liner	Registrasi hari ini, booking, check-in, menunggu dokter	Jadwal pasien, kunjungan belum diproses	Pendaftaran baru, cari pasien
Dokter	Belum diperiksa, sedang diperiksa, selesai	Antrean pasien ditugaskan	Mulai pemeriksaan, buat tindakan/resep
Therapist/perawat	Tindakan dijadwalkan, berlangsung, selesai	Order tindakan sesuai kewenangan	Buka tugas, catat pelaksanaan
Apotek	Resep masuk, tagihan menunggu bayar, barang siap serah, stok minimum	Resep dan order siap diproses	Penjualan langsung, cek stok, serahkan barang
Kasir	Tagihan belum bayar, lunas, penerimaan shift	Biaya tindakan dan tagihan barang	Bayar, cetak kwitansi, tutup shift
Gudang pusat	Stok minimum, repeat order, barang masuk, mutasi	Permintaan distribusi, penerimaan vendor	Tambah stok, pembelian, mutasi
Gudang cabang	Transfer masuk, selisih, stok minimum	Barang belum diterima dan opname	Terima transfer, stok opname
Finance/akunting	Penerimaan, biaya, saldo deposit, selisih	Rekonsiliasi, approval, posting	Input biaya, laporan keuangan
HR	Kehadiran, cuti, payroll	Pengajuan dan penggajian	Tambah karyawan, rekap absensi
Ecommerce	Stok online, order, pembayaran, fulfillment	Pesanan belum diproses	Kelola katalog, proses order
IT/admin teknis	Backup terakhir, error, audit keamanan	Gangguan sistem	Log, backup, konfigurasi
Data entry/operator	Draft, tugas masuk, selesai	Dokumen ditugaskan	Input sesuai izin


10.1 Layout dashboard admin umum
- Header: logo/nama klinik, collapse sidebar, pencarian global, notifikasi, akun, cabang aktif.
- Header konten: judul Dashboard, keterangan periode, filter cabang dan tanggal.
- Row 1: KPI pendapatan, biaya, pasien, transaksi, treatment, penjualan produk (maksimal 4–6 kartu desktop; beri periode pada setiap KPI).
- Row 2: grafik tren pendapatan dan distribusi cabang (Cerme, Duduk Sampeyan, Giri-Kebomas).
- Row 3: ringkasan pekerjaan berdasarkan role, misalnya Dokter: 8 menunggu; Apotek: 5 siap diserahkan; Kasir: 6 belum bayar.
- Row 4: tabel aktivitas/transaksi terbaru, stok perlu perhatian, jadwal promo terdekat.
- Aksi cepat berdasarkan permission. Pada mobile, kartu dan grafik bertumpuk, tabel scroll horizontal.
10.2 Pola halaman dan komponen UI
Tipe halaman	Komponen
Daftar data	Breadcrumb, title, tambah data, filter, tabel, badge status, pagination, export sesuai izin
Form master	Label, field wajib, validasi inline, simpan/batal, konfirmasi perubahan
Detail pasien	Header identitas minimum, tab kunjungan/transaksi/medis/deposit sesuai akses
Workspace dokter	Antrean di kiri, detail pasien dan form pemeriksaan, panel tindakan/resep
Workspace apotek	Tab resep masuk, penjualan langsung, menunggu bayar, siap serah
POS	Daftar tagihan, detail item, ringkasan biaya, metode pembayaran, cetak kwitansi
Transfer gudang	Header dokumen, asal/tujuan, item, qty/batch, status dan histori approval
Laporan	Filter, ringkasan, tabel/grafik, drilldown, export
Pengaturan	Submenu, tabel master, form/modal sesuai kompleksitas


Design system usulan: primary #0F766E, dark #134E4A, accent #D4B88C, background #F5F7FA, surface #FFFFFF. Warna status konsisten, selalu disertai teks; target kontras yang memadai; keyboard navigation dan focus indicator. Hindari efek dekoratif berlebihan, gambar interior klinik pada sidebar, atau tabel terlalu rapat. Desain pada desktop 1440 px sebagai titik awal, responsif untuk tablet/laptop.
11. Aturan bisnis dan validasi
ID	Aturan implementasi usulan
BR-01	Patient ID unik lintas cabang; pencarian sebelum membuat data baru
BR-02	Visit, order, resep, invoice, payment, mutasi memiliki identitas dan referensi unik
BR-03	Satu visit dapat memiliki beberapa tindakan, resep dan tagihan sesuai aturan client
BR-04	Dokter berwenang menerbitkan tindakan/resep; kasir tidak mengubah instruksi medis
BR-05	Handoff ke kasir membawa biaya tindakan dan tagihan barang tanpa duplikasi
BR-06	Apotek menyerahkan barang hanya setelah pembayaran dikonfirmasi [PDF]
BR-07	Status bayar berasal dari transaksi pembayaran yang valid; tidak ditentukan hanya dari UI
BR-08	Pembayaran dan posting stok tahan retry/klik ganda (idempotent)
BR-09	Harga dan diskon disimpan sebagai snapshot transaksi
BR-10	Diskon hanya berlaku selama periode/syarat aktif; nilai total tidak negatif
BR-11	Kuantitas penjualan positif kecuali reversal/retur yang didokumentasikan
BR-12	Stok yang tidak layak jual, rusak atau expired diblokir
BR-13	Stok tersedia tidak boleh terjual melebihi saldo yang dapat digunakan
BR-14	Transfer mengurangi asal dan menambah tujuan sesuai tahap; in-transit tidak dihitung dua kali
BR-15	Setiap perubahan stok memiliki ledger dan referensi sumber
BR-16	Penyesuaian opname harus memiliki alasan, PIC dan approval
BR-17	Saldo deposit tidak negatif, setiap penggunaan dapat ditelusuri
BR-18	Deposit uang dan paket berbasis sesi adalah entitas berbeda
BR-19	Sesi paket berkurang satu kali sesuai pelaksanaan yang valid
BR-20	Transaksi lunas tidak dihapus; koreksi melalui void/refund/reversal yang sah
BR-21	Retur stok hanya menambah stok layak jual setelah pemeriksaan kondisi
BR-22	Pendapatan tidak tercatat dua kali dari POS dan input manual
BR-23	Komisi menggunakan aturan efektif pada tanggal transaksi; refund dapat memicu koreksi
BR-24	Permission dicek di server, termasuk cabang, objek, field dan aksi
BR-25	Data medis hanya diakses sesuai kewenangan; foto pasien memiliki perlindungan khusus
BR-26	Export, approval, refund, perubahan harga, restore dan akses sensitif dicatat
BR-27	Penghapusan master yang memiliki transaksi historis diganti nonaktif jika diperlukan
BR-28	Rekap laporan dapat ditelusuri ke sumber; pembulatan dan periode konsisten
BR-29	Status pembayaran, pelayanan dan penyerahan dipisahkan
BR-30	Proses pengiriman/penyerahan sebagian, pembatalan dan kegagalan harus ditangani eksplisit sesuai kebijakan client


12. Rancangan database konseptual
Rancangan usulan, bukan schema existing. PK menggunakan ID unik; FK menghubungkan objek. Simpan created_at, updated_at, actor, branch_id jika relevan. Nilai uang menggunakan decimal atau integer rupiah, bukan float. Gunakan transaction dan locking untuk payment/stock/deposit.
Domain	Entitas utama
Organisasi	companies, branches, warehouses, departments, positions
Akses	users, roles, permissions, user_roles, role_permissions, user_branches
Pasien	patients, memberships, appointments, visits, queues, patient_followups
Medis	medical_records, medical_record_addenda, patient_allergies, patient_consents, patient_photos
Tindakan	treatments, treatment_categories, treatment_orders, treatment_order_items, treatment_sessions, treatment_materials, treatment_material_usages
Resep	prescriptions, prescription_items
Apotek	pharmacy_orders, pharmacy_order_items, handovers, handover_items
Kasir	invoices, invoice_items, payments, payment_allocations, cashier_sessions, refunds, refund_items
Deposit/paket	deposits, deposit_transactions, treatment_packages, patient_packages, package_usages
Keuangan	incomes, expenses, income_categories, expense_categories, accounts, journal_entries, journal_details, bank_accounts
Produk	products, product_categories, product_units, product_batches, product_prices, suppliers
Stok	product_stocks, stock_reservations, stock_movements, stock_transfers, stock_transfer_items, stock_receipts, stock_receipt_items, stock_opnames, stock_opname_items
Pembelian	purchase_requests, purchase_orders, purchase_order_items, goods_receipts, goods_receipt_items, purchase_returns, supplier_invoices
Promo	promotions, promotion_products, promotion_treatments, promotion_memberships, vouchers, voucher_usages, loyalty_transactions
SDM	employees, employee_shifts, attendances, leave_types, leave_requests, payrolls, payroll_details, commissions
Ecommerce	online_orders, online_order_items, online_stock_allocations, shipments, cms_contents
Sistem	audit_logs, notifications, document_sequences, system_settings, backup_runs


```mermaid
erDiagram
 COMPANY ||--o{ BRANCH : owns
 BRANCH ||--o{ WAREHOUSE : has
 PATIENT ||--o{ VISIT : attends
 BRANCH ||--o{ VISIT : hosts
 VISIT ||--o{ MEDICAL_RECORD : documents
 VISIT ||--o{ TREATMENT_ORDER : generates
 VISIT ||--o{ PRESCRIPTION : generates
 PRESCRIPTION ||--o{ PRESCRIPTION_ITEM : contains
 PATIENT ||--o{ PHARMACY_ORDER : buys
 PRESCRIPTION o|--o{ PHARMACY_ORDER : references
 PHARMACY_ORDER ||--o{ PHARMACY_ORDER_ITEM : contains
 PATIENT ||--o{ INVOICE : billed
 VISIT o|--o{ INVOICE : references
 INVOICE ||--o{ INVOICE_ITEM : contains
 INVOICE ||--o{ PAYMENT_ALLOCATION : settles
 PAYMENT ||--o{ PAYMENT_ALLOCATION : allocates
 PHARMACY_ORDER ||--o{ HANDOVER : fulfills
 PRODUCT ||--o{ PRODUCT_BATCH : has
 WAREHOUSE ||--o{ PRODUCT_STOCK : holds
 PRODUCT ||--o{ PRODUCT_STOCK : stored
 PRODUCT ||--o{ STOCK_MOVEMENT : moves
 PATIENT ||--o{ DEPOSIT_TRANSACTION : owns
 PATIENT ||--o{ PATIENT_PACKAGE : owns
 PATIENT_PACKAGE ||--o{ PACKAGE_USAGE : redeems
```
Relasi invoice-item ke order/tindakan harus eksplisit untuk mencegah billing ganda. Relasi payment-allocation memungkinkan satu pembayaran dialokasikan ke tagihan sesuai aturan client. ERD konseptual belum mencakup seluruh tabel dan constraint.
13. Keamanan, kualitas dan integrasi
Area	Kebutuhan
Autentikasi	Login individual, password hashing, MFA akun sensitif, session timeout
Otorisasi	RBAC + scope cabang/objek; least privilege; separation of duties
Privasi	Enkripsi komunikasi dan data sensitif, masking, akses foto/rekam medis terkontrol
Audit	Log perubahan, approval, export, void/refund, akses sensitif; hindari data medis mentah di log
Konsistensi	Transaksi atomik, idempotency key, locking stok, validasi server-side
Ketersediaan	Backup terenkripsi, restore test, monitoring, RPO/RTO ditentukan client
UI	Responsif, loading/empty/error, aksesibilitas, status tekstual, timezone Asia/Jakarta
Integrasi	API POS, inventory, ecommerce, payment gateway, notifikasi; seluruh interface aktual perlu diverifikasi
Performa	Pagination server-side, indeks pencarian, query laporan terukur, export besar sesuai izin
Migrasi	Pemetaan ID pasien, produk, cabang, saldo, harga, invoice, deposit dan stok; uji rekonsiliasi
Kepatuhan	Verifikasi kebutuhan perlindungan data dan rekam medis Indonesia bersama pihak berwenang; dokumen ini bukan analisis hukum


14. Skenario UAT minimum
ID	Skenario	Hasil yang diharapkan
UAT-01	Front liner registrasi pasien existing	Visit baru, tidak membuat pasien duplikat
UAT-02	Dokter membuka pasien belum diperiksa	Hanya pasien sesuai assignment/cabang
UAT-03	Dokter menerbitkan tindakan dan resep	Kasir menerima biaya tindakan; apotek menerima resep
UAT-04	Apotek buat tagihan resep	Kasir menerima tagihan yang dapat ditelusuri
UAT-05	Pelanggan membayar	Payment sukses, kwitansi tersedia, status lunas terkonfirmasi
UAT-06	Apotek coba serahkan barang belum dibayar	Ditolak dengan alasan jelas
UAT-07	Apotek serahkan barang lunas	Bukti penyerahan, stok tercatat sekali
UAT-08	Penjualan langsung tanpa kunjungan dokter	Input nama/HP, stok valid, tagihan, bayar, serahkan
UAT-09	Dua user menjual stok terakhir	Tidak ada overselling
UAT-10	Callback pembayaran berulang	Satu pembayaran dan posting yang valid
UAT-11	Pembayaran gagal	Tidak lunas dan tidak membuka penyerahan
UAT-12	Vendor mengirim barang	Gudang pusat menerima dan menambah stok sesuai qty aktual
UAT-13	Transfer pusat ke cabang	Asal/tujuan/in-transit benar dan total tidak bertambah
UAT-14	Penerimaan transfer selisih	Selisih tercatat dan butuh penyelesaian
UAT-15	Update stok ecommerce	Alokasi tidak menduplikasi stok fisik
UAT-16	Opname fisik berbeda	Review dan adjustment yang diaudit
UAT-17	Promo di luar periode	Tidak diterapkan
UAT-18	Ubah harga master	Invoice historis tetap sama
UAT-19	Deposit tidak cukup	Pemakaian melebihi saldo ditolak
UAT-20	Pemakaian paket berulang untuk sesi sama	Tidak mengurangi sesi dua kali
UAT-21	Refund transaksi	Approval dan reversal yang tepat; status dapat ditelusuri
UAT-22	Laporan apotek per produk vs transaksi	Agregat sesuai sumber dan definisi filter
UAT-23	Operator cabang A akses data cabang B tanpa izin	Ditolak server-side
UAT-24	Kasir mencoba baca diagnosis	Ditolak, tetap dapat melihat informasi tagihan minimum
UAT-25	Export tanpa permission	Ditolak dan dicatat sesuai kebijakan
UAT-26	Tutup shift dengan selisih	Selisih dan alasan tercatat, approval bila diperlukan
UAT-27	Restore backup pada lingkungan uji	Data dapat dipulihkan dan direkonsiliasi
UAT-28	Dashboard role dokter	Antrean dokter, bukan seluruh data finance/HR
UAT-29	Dashboard admin umum	KPI, grafik, pekerjaan per role, aktivitas; tidak menampilkan flowchart


15. Temuan existing dan pertanyaan untuk client
15.1 Temuan screenshot
- S01 menampilkan pendapatan/biaya 0, sedangkan S16 memiliki penjualan apotek; belum diketahui apakah definisi dan periode sama. Bukan kesimpulan bug.
- S16 menampilkan grand total Rp17.595.002 untuk kelompok operator Cerme (Rp9.440.002), Duduk Sampeyan (Rp6.100.000), Giri (Rp2.055.000). Angka pada tangkapan bukan omzet final harian. Footer memperlihatkan angka 72 dan 71; definisi keduanya perlu diperiksa.
- S15 menampilkan total Cerme Rp9.440.002 dan qty 85; terdapat harga Rp1 dan qty 0 yang perlu dikonfirmasi sebagai kemungkinan bonus/koreksi/konfigurasi khusus.
- S11 memiliki warna baris stok berbeda; arti warna belum diketahui.
- S18–S19 menunjukkan POS terpisah; teknologi, API dan sinkronisasi belum diverifikasi.
- S20 memuat tiga cabang dan menu backup/restore; efektivitas backup tidak dapat disimpulkan dari menu.
15.2 Keputusan yang wajib dikonfirmasi sebelum implementasi
Topik	Pertanyaan keputusan
Registrasi	Walk-in dan booking, format ID, aturan antrean, pasien lintas cabang?
Dokter	Field wajib pemeriksaan, format resep, tanda tangan, koreksi rekam medis?
Treatment	Siapa pelaksana tiap layanan, kapan dilakukan relatif ke pembayaran?
Billing	Gabungan jasa+produk atau terpisah, split invoice, pembayaran sebagian?
Apotek	Titik stok keluar, penyerahan sebagian, substitusi resep, produk yang wajib resep?
POS	Metode pembayaran, gateway, printer, shift, otorisasi refund/void?
Deposit	Saldo uang atau uang muka layanan tertentu, expiry, refund, lintas cabang?
Paket	Jumlah sesi, masa berlaku, pindah cabang, pembatalan?
Gudang	PO formal, approval, stok in-transit, partial receipt, batch/expiry, costing?
Ecommerce	Platform, alokasi stok fisik, sinkronisasi, fulfillment, retur?
Promo	Diskon nominal/persen, kombinasi, membership, kuota dan harga nol?
HR	Role aktual, jadwal, payroll, formula komisi, approval?
Finance	Definisi omzet, basis pembukuan, pajak, COA, tutup buku, konsolidasi?
Keamanan	Hak akses per aksi/cabang, retention, export, backup, RPO/RTO?
Migrasi	Akses database/export asli, data historis, saldo awal, rekonsiliasi?


16. Tahapan implementasi yang direkomendasikan
Tahap	Scope	Kriteria selesai
1	Fondasi: login, role, cabang, pasien, produk, tarif, audit	Master valid, akses cabang teruji
2	BP-01: registrasi, pemeriksaan, tindakan, resep	Handoff dokter → kasir/apotek teruji
3	BP-02: apotek, invoice, POS, pembayaran, penyerahan	Tidak ada penyerahan sebelum bayar; transaksi konsisten
4	BP-03: pembelian, penerimaan, mutasi, stok opname	Saldo pusat/cabang/apotek/ecommerce direkonsiliasi
5	Keuangan, deposit, SDM, promo, laporan existing	Rekap sumber konsisten dan approval teruji
6	Paket, CRM, ecommerce lanjutan, akuntansi, BI	Scope tambahan disetujui client dan UAT lulus


17. Definisi selesai keseluruhan
- Tiga alur resmi PDF dapat dijalankan end-to-end oleh role masing-masing.
- Semua fitur existing yang masuk scope telah dipetakan ke halaman dan permission.
- Dashboard standar menampilkan statistik dan pekerjaan, tanpa flowchart.
- Invoice, pembayaran, kwitansi, penyerahan dan perubahan stok dapat ditelusuri.
- Hak akses, konsistensi data, kegagalan transaksi, refund dan backup diuji.
- Semua keputusan TBD yang memengaruhi implementasi telah disetujui client.
- Migrasi dan rekonsiliasi data dilakukan tanpa membuka data pasien kepada pihak tidak berwenang.
Catatan akhir: Dokumen ini adalah blueprint analisis dan spesifikasi fungsional awal yang dapat diturunkan menjadi backlog, wireframe Figma, ERD fisik, kontrak API dan test case rinci. Ia tidak mengklaim seluruh fitur rekomendasi telah ada pada aplikasi Rahmie Clinic. Sumber utama tetap screenshot original dan tiga diagram client dalam Business Process Klinik.pdf.