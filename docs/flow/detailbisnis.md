Detail Bisnis & Spesifikasi Fungsional Rahmie Clinic ERP
Versi: 2.0 — rancangan konsolidasi untuk validasi client
Tanggal: 4 Desember 2026
Target: Sistem Informasi Manajemen Klinik Kecantikan Multi-Cabang
Pembaca: Owner, manajemen, tenaga klinis, operasional, business analyst, developer Laravel Rust, UI/UX designer, QA.
0. Cara menggunakan dokumen ini
Dokumen ini menggabungkan tiga alur resmi PDF, screenshot existing, naskah detail bisnis terbaru yang diberikan pengguna, dan pendalaman spesifikasi yang telah dibahas. Dokumen ini bukan bukti bahwa fitur telah diimplementasikan atau disetujui client.

> Lihat [audit implementasi Fase 02](../planning/02-new/01-alur-dan-diagram.md) untuk status alur yang berjalan saat ini.

Penanda	Arti
[PDF]	Alur eksplisit dalam Business Process Klinik.pdf, halaman 1–3
[OBS]	Tampilan yang teramati pada 20 screenshot awal
[INPUT]	Ketentuan dari naskah detail bisnis terbaru pengguna; status persetujuan client belum diketahui
[USUL]	Rancangan implementasi yang direkomendasikan
[TBD]	Keputusan bisnis yang wajib dikonfirmasi sebelum mengaktifkan fitur terkait


Urutan otoritas: keputusan client yang terdokumentasi > PDF resmi untuk proses yang dicakup > aturan existing yang telah diverifikasi > naskah INPUT > rancangan USUL. Konflik tidak boleh diselesaikan diam-diam oleh coding agent. Semua aturan tambahan pada Bagian I merupakan [USUL] kecuali diberi penanda lain. Bagian II mempertahankan naskah INPUT sebagai referensi, bukan persetujuan final. Bagian III mempertahankan blueprint awal sebagai inventaris dan baseline fitur; jika terdapat perbedaan, gunakan register keputusan pada Bagian I dan jangan menganggap teks lama otomatis berlaku.

Sumber: Business Process Klinik.pdf (3 halaman); 20 screenshot awal; Teks yang ditempel (1)(20261203-202001).txt; Blueprint_Sistem_Klinik_Kecantikan.md; pembahasan dashboard dan DESIGN.md. Referensi Gambar 1–3 tambahan yang disebut naskah INPUT belum diperiksa secara independen dalam penyusunan ini. detailbisnis_hr.md disebut tetapi belum diberikan; HR di sini adalah cakupan dasar dan usulan integrasi, bukan pengganti aturan payroll final.
Daftar isi
- Bagian I — Spesifikasi operasional terperinci, aturan lintas modul, keputusan client dan pengujian.
- Bagian II — Naskah detail bisnis pengguna (baseline INPUT lengkap).
- Bagian III — Blueprint awal (inventaris screenshot, spesifikasi 17 modul dan referensi historis).
BAGIAN I — Spesifikasi bisnis terintegrasi V2
1. Prinsip operasional dan ruang lingkup
Sistem mengelola tiga cabang existing: 01 Cerme (pusat), 02 Duduk Sampeyan, 03 Giri–Kebomas. Cabang tambahan ditambahkan melalui master, bukan hardcode. Entitas perusahaan, cabang, gudang, poli, ruangan, jabatan, departemen, karyawan, akun, dan role harus dibedakan. Satu pasien memiliki identitas perusahaan yang unik, kunjungan dan transaksi memiliki cabang asal; akses lintas cabang dibatasi sesuai tugas dan kewenangan klinis. Owner hanya memperoleh ringkasan yang dibutuhkan; Super Admin tidak otomatis memperoleh akses medis.

Alur PDF tidak ditampilkan sebagai flowchart pada dashboard. Implementasinya diwujudkan melalui antrean, status, handoff, tugas per role, pembatasan aksi, dan notifikasi. Dashboard umum mengikuti desain teal sebelumnya: KPI, kalender program, jumlah pengguna per role, aktivitas, serta aksi cepat; dashboard role hanya menampilkan pekerjaan yang berwenang.
1.1 Peta ketergantungan
Domain	Input utama	Output utama
Identitas dan akses	User, role, branch	Konteks otorisasi
Pelayanan	Pasien, jadwal, visit	Pemeriksaan, order, resep
Billing	Order tindakan, resep, produk	Invoice dan alokasi harga
Pembayaran	Invoice, metode, shift	Payment dan bukti lunas
Fulfillment	Payment, resep, order	Serah barang, tindakan selesai
Inventory	PO, batch, order, transfer	Movement ledger dan saldo
Loyalty	Invoice, member, aturan	Diskon dan reward ledger
HR	Karyawan, shift, komisi	Absensi dan payroll
Keuangan	Transaksi posted	Rekonsiliasi dan jurnal
Reporting	Transaksi dan ledger	KPI per scope


2. Alur resmi client dan percabangan implementasi
BP-01 — Pendaftaran, pemeriksaan, pembayaran [PDF halaman 1]
```mermaid
flowchart TD
 A[Pelanggan isi form] --> B[Resepsionis pendaftaran terjadwal]
 B --> C[Dokter daftar belum diperiksa]
 C --> D[Pemeriksaan]
 D --> E[Daftar tindakan]
 E --> F[Kasir daftar biaya klinik dan tindakan]
 E --> G[Daftar resep]
 G --> H[Apotek informasi tagihan resep]
 F --> I[Pembayaran pelanggan]
 H --> I
 I --> J[Kasir bukti pembayaran]
 J --> K[Kwitansi pelanggan]
 J --> L[Apotek penyerahan barang]
 L --> M[Barang diterima]
```
PDF tidak menentukan bentuk invoice gabungan atau terpisah dan waktu pelaksanaan tindakan fisik. Lane POS tidak memiliki aktivitas tersendiri. Implementasi usulan: biaya klinik dan resep ditautkan ke visit yang sama; masing-masing charge hanya dapat ditagih sekali. Jika tidak ada resep, jalur apotek dilewati; jika tidak ada tindakan, hanya biaya relevan yang ditagih. Status visit tidak menjadi pengganti status payment atau treatment.
BP-02 — Penjualan barang langsung [PDF halaman 2]
```mermaid
flowchart TD
 A[Pelanggan membeli barang] --> B[Apotek input nama dan HP]
 B --> C[Cek stok]
 C --> D[Informasi tagihan barang]
 D --> E[Pembayaran pelanggan di kasir]
 E --> F[Bukti pembayaran]
 F --> G[Kwitansi pelanggan]
 F --> H[Apotek serahkan barang]
 H --> I[Barang diterima]
```

Hard gate: tidak menyerahkan produk sebelum status pembayaran yang relevan terkonfirmasi. Penjualan langsung hanya untuk produk yang diizinkan tanpa resep. Kasir tidak menggantikan validasi klinis oleh apoteker. Jika stok kurang, tawarkan jumlah yang tersedia atau pembatalan; substitusi obat memerlukan prosedur klinis yang sah.
BP-03 — Penambahan dan mutasi barang [PDF halaman 3]
```mermaid
flowchart TD
 A[Gudang pusat cek stok dan repeat order] --> B[Vendor kirim sesuai pesanan]
 B --> C[Gudang pusat tambah stok]
 C --> D[Mutasi stok]
 D --> E[Gudang cabang update stok]
 D --> F[Apotek update stok]
 D --> G[Ecommerce update stok]
 E --> H[Pembelian pelanggan]
 F --> H
 G --> H
```
Usulan implementasi: PO, penerimaan barang, verifikasi batch, transfer dispatched/received, serta reservasi. PDF tidak menetapkan apakah ecommerce gudang fisik tersendiri atau alokasi virtual. Jangan menggandakan saldo stok jika channel berbagi gudang.
3. Patient journey dan manajemen identitas
ID	Skenario	Alur/hasil yang diharapkan
PJ-01	Pasien baru konsultasi	Cari duplikat, buat profil, registrasi, dokter, billing, fulfillment
PJ-02	Pasien lama kontrol	Gunakan ID yang sama, visit baru dan riwayat klinis berizin
PJ-03	Beli produk saja	BP-02 tanpa visit dokter jika bukan produk wajib resep
PJ-04	Facial langsung	Validasi kewenangan, indikasi dan kebutuhan pemeriksaan sebelum treatment
PJ-05	Gunakan paket	Validasi hak sesi, reservasi, potong saat treatment selesai
PJ-06	Gunakan deposit	Validasi saldo, alokasi pembayaran, ledger debit
PJ-07	Kontrol pascatindakan	Link visit awal; dokter menentukan tindak lanjut
PJ-08	Booking website	Slot, konfirmasi, check-in; portal bersifat usulan
PJ-09	Booking WhatsApp	Petugas mencatat sumber dan konfirmasi, bukan duplikasi pasien
PJ-10	Lintas cabang	Cek izin dan aturan paket/deposit; visit tetap milik cabang pelaksana
PJ-11	Cancel	Batalkan order yang masih dapat dibatalkan; lepaskan reservasi
PJ-12	No-show	Status no_show; aturan biaya/sesi menunggu keputusan
PJ-13	Beli paket baru	Payment confirmed, entitlement dan ledger tercatat
PJ-14	Paket + tambahan	Sesi paket dan item tambahan dipisahkan dalam billing
PJ-15	Keluhan pascatindakan	Catat keluhan dan eskalasi ke tenaga klinis; jangan otomatis menjadwalkan tindakan baru


Form master pasien: nomor bisnis PL, nama, tanggal lahir, jenis kelamin, HP, email opsional, alamat, wali bila relevan, posisi anggota, perekomendasi, status aktif. Data kontak dinormalisasi tetapi HP bukan unique mutlak karena anggota keluarga dapat berbagi nomor. Cari kandidat duplikat berdasarkan kombinasi identitas; merge hanya oleh petugas berizin dengan mapping referensi, audit dan tanpa menghapus histori medis. Perubahan member tidak mengubah transaksi historis. Perekomendasi tidak dapat menunjuk diri sendiri; perubahan setelah transaksi pertama memerlukan aturan dan approval. Profil menampilkan tab identitas, visit, produk, saldo, paket dan rekam medis sesuai permission. Export dibatasi dan diaudit.

Acceptance: pasien baru tidak dibuat ulang karena perubahan cabang; konflik identitas tidak digabung otomatis; pengguna tanpa izin tidak melihat data sensitif melalui search/API/export.
4. Booking, jadwal, antrean dan display TV
4.1 Jadwal dua lapis
[INPUT] doctor_schedules menyimpan pola mingguan; doctor_duty_sessions menyimpan sesi aktual rutin/ad-hoc. Jadwal booking mendatang menggunakan master rutin dan exception; pilihan petugas saat check-in menggunakan ketersediaan aktual. Dokter dapat mulai sesi ad-hoc hanya pada cabang yang diizinkan; resepsionis/admin dapat menambah dokter jaga jika memiliki permission. Dokter tidak dapat aktif di dua cabang pada waktu bertabrakan. Perubahan jadwal memberi daftar appointment terdampak; transfer/reschedule harus dikonfirmasi, bukan menghapus booking.

Master tambahan: jadwal therapist, poli, ruang, alat, kapasitas slot, durasi layanan, cuti, maintenance, hari libur. Booking mengunci slot yang diperlukan dalam transaksi; pengecekan konflik harus atomik. Waktu simpan UTC, tanggal bisnis Asia/Jakarta. Sesi melewati tengah malam menggunakan tanggal bisnis yang ditetapkan.
4.2 State machine antrean
Dari	Aksi / actor	Ke	Syarat
booked	Check-in / resepsionis	waiting	Identitas dan slot valid
waiting	Panggil / dokter atau petugas berizin	called	Sesi praktik aktif
called	Panggil ulang	called	Catat call event baru
called	Mulai pemeriksaan / dokter	in_examination	Pasien hadir
called	Lewati	skipped	Alasan dan histori
skipped	Kembali antrean	waiting	Kebijakan prioritas
waiting/called	Transfer	waiting	Tujuan valid, referensi antrean lama
waiting/called	Hold	on_hold	Alasan
on_hold	Lanjut	waiting	Ketersediaan
in_examination	Selesai pemeriksaan	examined	Catatan final atau aturan draft
booked/waiting	Cancel/no-show	cancelled/no_show	Alasan, tidak ada tindakan final


Koreksi terhadap baseline INPUT: tombol Panggil tidak langsung menjadikan pasien in_examination. Nomor antrean unik per cabang, poli, tanggal bisnis; alokasi nomor menggunakan counter atomik, bukan COUNT+1. Prioritas klinis ditentukan petugas berwenang, bukan nominal belanja. Estimasi tunggu hanya perkiraan.
4.3 Monitor TV
Device pairing dengan token terbatas cabang dan display; nomor antrean, poli, ruang dan inisial jika disetujui, tanpa diagnosis, resep, nomor HP atau nilai pembayaran. Event PatientCalled memicu audio sekali per event ID, pemanggilan ulang menghasilkan event ID baru. Reconnect mengambil snapshot server dan tidak memutar ulang seluruh histori. Browser mungkin memerlukan aktivasi suara oleh petugas. Monitor menampilkan status offline dan waktu sinkronisasi. Admin dapat revoke perangkat. Acceptance: dua TV cabang berbeda tidak menerima antrean satu sama lain; dokter memanggil dua kali menghasilkan dua panggilan yang disengaja; reconnect tidak menduplikasi audio.
5. Dokter, rekam medis dan resep
Aktor: dokter berwenang, perawat sesuai delegasi, apoteker hanya membaca informasi resep yang diperlukan. Input: visit, riwayat alergi, keluhan, pemeriksaan, dokumentasi foto, persetujuan tindakan. Output: rekam medis, daftar tindakan, resep, instruksi follow-up.
- SOAP: subjective, objective, assessment, plan; simpan draft dengan versi, finalisasi oleh dokter, koreksi melalui addendum yang mengacu pada rekam medis final. Tidak overwrite catatan final.
- Riwayat alergi/kontraindikasi ditampilkan sebelum tindakan/resep. Sistem membantu dokumentasi; tidak menggantikan keputusan klinis.
- Resep: produk/racikan, jumlah, satuan, aturan pakai, dosis sesuai dokter, catatan, identitas prescriber; apoteker verifikasi dan menghubungi dokter bila tidak sesuai atau stok kurang. Jangan otomatis mengganti obat.
- Foto before/after: private storage, akses per visit, catat pengunggah dan tujuan. Persetujuan penggunaan klinis dipisahkan dari izin publikasi pemasaran. Tidak otomatis memasukkan foto pasien ke katalog.
- Consent: versi formulir, tindakan, pasien/wali, tenaga klinis, waktu, bukti persetujuan; penolakan membatalkan tindakan yang mensyaratkan consent.
- Finalisasi medis bukan bukti pembayaran atau selesainya tindakan. Pembatalan visit setelah catatan final menggunakan status dan addendum, bukan penghapusan.
UI: dokter melihat antrean, workspace SOAP, alergi, tab riwayat, order, resep, foto dan finalisasi. Save draft tidak menerbitkan tagihan final tanpa aturan yang jelas; order yang diterbitkan tidak berubah diam-diam setelah billing. Acceptance: apoteker dapat melihat resep yang ditugaskan tanpa akses seluruh SOAP; record final tidak dapat diedit melalui endpoint update biasa.
6. Treatment, bahan dan paket layanan
Master treatment: UUID, code, kategori, nama, tarif, durasi, cabang, kompetensi petugas, requires_doctor, requires_consent, requires_prepayment, package_eligible, kebutuhan ruangan/alat, BOM versi, status aktif. Harga dan BOM yang berlaku disnapshot ke order. Tarif master berbeda dari biaya operasional.
Tahap	Actor	Gate / output
ordered	Dokter/petugas berizin	Order valid dan referensi visit
waiting_payment	Billing	Jika layanan wajib bayar dahulu
waiting	Sistem	Gate klinis dan pembayaran terpenuhi
assigned	Koordinator	Pelaksana kompeten, slot tidak bentrok
preparing	Pelaksana	Ruang/alat siap, bahan tersedia
in_progress	Pelaksana	Consent dan pemeriksaan sesuai aturan
on_hold	Pelaksana	Alasan dan waktu
completed	Pelaksana berizin	Catatan, bahan aktual, hasil, waktu selesai
cancelled	Petugas berizin	Alasan, evaluasi biaya dan reservasi


Penyelesaian treatment memposting penggunaan bahan aktual tepat satu kali; bila paket digunakan, debit entitlement tepat satu kali dalam transaksi yang sama atau mekanisme durable yang menjaga konsistensi. Jika bahan tidak cukup atau tindakan tidak selesai, gunakan alur exception klinis dan operasional; jangan mencatat selesai fiktif. BOM standar vs aktual digunakan untuk analisis variance. Unit ml/gram menggunakan decimal. HPP berasal dari metode valuasi yang disetujui. Biaya langsung mencakup bahan, jasa klinis, komisi relevan, alokasi alat sesuai kebijakan. Margin kontribusi = pendapatan diakui - biaya langsung, bukan laba bersih.

Contoh fiktif: facial Rp350.000, bahan Rp45.500, jasa dokter Rp35.000, therapist Rp25.000, overhead teralokasi Rp15.000 → biaya Rp120.500 dan margin Rp229.500 (65,57%).

Acceptance: treatment wajib consent ditolak jika belum ada; pengguna tidak kompeten tidak dapat mengeksekusi; double click selesai tidak menggandakan stok atau sesi.
7. Apotek, resep dan penjualan langsung
Antrean apotek: resep masuk, perlu klarifikasi, siap tagih, menunggu bayar, siap serah, selesai, batal. Status resep dan fulfillment dipisah. Apoteker memilih batch yang layak, cek stok aktual, buat reservasi, kalkulasi melalui pricing engine, terbitkan charge resep. Penjualan langsung mencatat pelanggan/nama dan HP sesuai kebijakan, produk, jumlah, petugas dan rekomendasi bila sah. Produk wajib resep diblokir tanpa resep valid. Tagihan dari dokter/apotek memiliki source_line_id unik sehingga tidak terduplikasi ketika dikirim ulang.

Fulfillment: pilih item yang sudah memenuhi gate pembayaran; validasi batch/expiry, jumlah dan penerima; serahkan, catat waktu dan petugas; release reservasi dan posting pengeluaran fisik atomik. Jika pembayaran telah lunas tetapi stok tidak dapat dipenuhi, buat exception untuk refund atau penggantian yang disetujui; tidak mengubah resep sembarangan. Penyerahan sebagian dan pembayaran sebagian adalah [TBD], default tidak diaktifkan. Cetak label dan bukti serah jika diperlukan.

UI: filter cabang/status/periode, detail resep, cek stok per batch, tombol buat tagihan, status pembayaran read-only dari server, tombol Serahkan hanya aktif jika gate terpenuhi. Acceptance: request langsung ke endpoint dispense sebelum lunas ditolak; retry tidak membuat movement kedua; resep yang dibatalkan tidak dapat diserahkan.
8. Billing, pembayaran dan shift kasir
8.1 Billing engine
Invoice header: nomor bisnis, UUID, cabang, customer, visit opsional, status, currency IDR, timestamp, snapshot aturan harga. Item: sumber charge, produk/treatment, qty, satuan, unit price, gross, diskon, pajak bila berlaku, net, referensi batch/entitlement bila relevan. Semua perhitungan server-side menggunakan decimal/integer unit uang, bukan float. Invoice draft dapat diperbarui; setelah diterbitkan koreksi menggunakan versi dokumen, credit note atau reversal sesuai aturan. Jangan menagih source line yang sama dua kali. Jika harga berubah saat checkout, tampilkan konfirmasi ulang.
Gross = sum(qty × unit_price)
Net sales = Gross - allocated discounts
Total payable = Net sales + approved taxes/fees
Outstanding = Total payable - confirmed payment allocations + reversed allocations
Deposit dan saldo anggota adalah alat pelunasan atau pengurang sesuai kebijakan akuntansi, bukan diskon otomatis. Penggunaan paket perlu nilai alokasi historis untuk revenue recognition walaupun payable item saat redemption nol. Pajak, rounding dan format invoice [TBD]. Diskon invoice dialokasikan ke item secara deterministik agar partial refund dapat dihitung tanpa selisih.
8.2 Pembayaran dan shift
[INPUT] Open Cashier, Cashier, Close Cashier, List Open Close Cashier. Usulan: tambah pending bills, hold, riwayat, cash-in/out, refund/void dan cetak ulang. Shift terkait cabang, terminal/laci dan petugas; satu shift aktif per laci kecuali kebijakan shared drawer disetujui. Semua penerimaan kas fisik wajib shift aktif; apakah non-tunai juga wajib shift [TBD].
Metode	Validasi
Tunai	Nominal tendered, kembalian, uang diterima neto
Transfer	Referensi dan verifikasi bank/manual berizin
QRIS/kartu	Konfirmasi provider atau verifikasi yang sah; screenshot bukan bukti otomatis
Deposit	Saldo dan scope, debit ledger atomik
Saldo anggota	Batas penggunaan dan reward ledger
Paket	Hak sesi, bukan uang bebas
Split	Total alokasi tepat sama dengan nilai pembayaran terkonfirmasi


Status payment attempt: initiated, pending, confirmed, failed, expired, reversed. Invoice: draft, issued, partially_paid (jika diaktifkan), paid, voided, partially_refunded, refunded. Jangan mengubah invoice paid dari event frontend. Callback provider harus signature verified, idempotent, jumlah/currency cocok dan referensi benar. Jika timeout, cek status transaksi lama sebelum retry. Payment confirmation memposting alokasi dan ledger, lalu event setelah commit. Struk ulang memakai nomor bukti yang sama, dengan label salinan bila diperlukan.
8.3 Closing
Expected cash = opening cash + seluruh penerimaan tunai neto (termasuk top-up jika tunai) + cash in - cash out - refund tunai. Non-tunai/deposit redemption tidak menambah laci. Catat denominasi atau total aktual, selisih, alasan, pemeriksa, waktu. Selisih bukan otomatis expense; keuangan menindaklanjuti sesuai kebijakan. Shift closed tidak menerima transaksi baru; refund setelah close menggunakan shift aktif sesuai aturan, bukan mengedit shift lama.

Contoh: modal 500.000 + cash 8.500.000 + cash in 200.000 - cash out 300.000 - refund 150.000 = 8.750.000; aktual 8.700.000 → selisih -50.000.

Acceptance: double click bayar tidak membuat pembayaran ganda; pembayaran gagal tidak membuka gate apotek; kasir tidak bisa mengubah harga master; laporan shift dapat ditelusuri ke payment allocations.
9. Discount engine, membership dan promo
[INPUT] Posisi Umum, Anggota, Keluarga, Reseller; Anggota Rp5.000 per qty, Keluarga Rp15.000 per qty; tier reseller tercantum lengkap pada Bagian II. Batas tier lama bertumpang tindih. Usulan interval berikut menggunakan batas bawah inklusif dan batas atas eksklusif, dengan cap tertinggi dan penyederhanaan tier sama hanya jika client setuju.
Mulai (Rp)	Sampai sebelum (Rp)	Rate
1	750.000	0%
750.000	2.000.000	25%
2.000.000	5.000.000	27,5%
5.000.000	10.000.000	30%
10.000.000	20.000.000	32,5%
20.000.000	30.000.000	35%
30.000.000	50.000.000	37,5%
50.000.000	10.000.000.001	40%


Tabel ini belum disetujui. Nilai di atas batas maksimum harus memiliki rule eksplisit. Basis tier (satu invoice atau akumulasi), periode, produk eligible, treatment dan transaksi refund [TBD]. Tidak boleh mengasumsikan diskon reseller berlaku seluruh barang.
9.1 Konfigurasi aturan
Rule version: type, scope produk/kategori/treatment, posisi anggota, cabang/channel, start/end, rate/nominal, min/max spend, per-item/per-qty/per-invoice, priority, stacking group, quota, cap, exclusion, approval, status. Promo aktif menurut timestamp dan timezone bisnis. Perubahan rule berlaku untuk transaksi baru; histori menyimpan rule version dan alokasi diskon. Preview harga dan final checkout menggunakan engine yang sama; perubahan eligibility harus dikonfirmasi ulang.

Urutan usulan: tentukan harga dasar dan eligibility → evaluasi rule → pilih kombinasi sesuai policy → alokasi diskon invoice → hitung payable → payment allocation → reward/komisi sesuai eligibility. Default aman sebelum keputusan: jangan stack rule yang belum diizinkan dan jangan mengaktifkan tier ambiguous. Kasir hanya dapat memberi diskon manual dalam limit yang disetujui; angka 10% pada INPUT adalah contoh, bukan limit final. Approval menggunakan akun approver tersendiri, bukan PIN bersama.

Contoh 10 × Rp150.000 = Rp1.500.000; Anggota Rp50.000, event 10% Rp150.000. Best discount menghasilkan Rp1.350.000; stacking aditif menghasilkan Rp1.300.000. Kedua hasil hanya alternatif, bukan kebijakan final. Nilai diskon tidak melebihi harga eligible, rounding residual dialokasikan konsisten.

Acceptance: uji setiap batas tier ±1 rupiah, qty 0/negatif, diskon > gross, event expired, timezone, kuota simultan, perubahan membership dan refund sebagian.
10. Deposit uang, paket treatment dan saldo anggota
Ketiganya adalah domain yang berbeda. Jangan menggunakan satu kolom saldo untuk semua jenis hak pasien.
Jenis	Satuan	Sumber	Pemakaian	Histori
Deposit	IDR	Top-up terkonfirmasi	Pelunasan invoice yang eligible	Deposit ledger
Paket	Sesi per jenis layanan	Pembelian paket terkonfirmasi	Treatment selesai	Entitlement ledger
Saldo anggota	IDR reward	Aturan referral/loyalty	Pelunasan/potongan sesuai policy	Reward ledger


10.1 Deposit
Aktor: kasir menerima top-up, finance memverifikasi koreksi, pasien memiliki saldo. Top-up membuat dokumen BKM dan payment reference; saldo ditambah setelah payment confirmed. Penggunaan debit deposit ditautkan ke invoice dan payment allocation; refund atas transaksi menggunakan metode asal sesuai kebijakan. Refund deposit yang belum terpakai harus dibedakan dari refund penjualan. Transfer saldo antar pasien, expiry dan lintas cabang [TBD]; default ditolak sampai diizinkan.

Saldo = sum kredit posted - sum debit posted; reservasi sementara mengurangi saldo tersedia, bukan saldo buku. Setiap entry memiliki UUID, account_id, amount, currency, direction, reason, reference_type/id, idempotency_key, actor, timestamp dan cabang. Reversal mengacu entry awal dan tidak dapat melebihi nilai awal yang belum dibalik. Lock akun dan invoice dalam urutan konsisten; tidak boleh terjadi saldo negatif.

Contoh: top-up Rp1.000.000, penggunaan Rp250.000 → saldo Rp750.000; refund invoice Rp100.000 yang dialokasikan kembali ke deposit → Rp850.000, bila metode refund tersebut diizinkan. Pembayaran deposit tidak mencatat cash-in baru.
10.2 Paket treatment
Master package memiliki version, nama, price, daftar entitlement per treatment, qty, alokasi nilai per sesi, masa berlaku, cabang eligible, aturan booking, transfer, freeze, refund, upgrade dan status. Harga paket yang berubah tidak memodifikasi hak pasien existing. Paket aktif setelah pembayaran dan syarat aktivasi terpenuhi. Satu pembelian dapat memberi beberapa treatment berbeda, misalnya 3 facial + 2 laser.
Tahap	Aksi	Dampak
sold_pending	Invoice paket diterbitkan	Belum dapat digunakan
active	Pembayaran terkonfirmasi	Entitlement tercatat
reserved	Booking/treatment order	Sesi ditahan, tidak dipotong dua kali
consumed	Treatment selesai	Debit sesi dan posting revenue allocation
released	Batal sebelum pemakaian	Lepaskan reservasi
expired/frozen	Sesuai kebijakan	Blokir penggunaan baru
refunded	Refund disetujui	Tutup entitlement yang direfund dan catat koreksi


Status di atas mencakup status paket dan status reservasi/pemakaian; simpan secara terpisah. Satu paket aktif dapat memiliki beberapa reservasi. Pemakaian di luar paket ditagih normal sebagai item tersendiri. Paket campuran memerlukan alokasi harga berdasarkan metode yang disetujui, tidak selalu dibagi rata.

Contoh paket lima sesi sejenis Rp1.000.000: jika nilai dibagi rata, satu sesi selesai mengurangi hak menjadi empat dan mengakui Rp200.000 pendapatan. Refund sisa sesi tidak otomatis Rp800.000 karena ketentuan kontrak, diskon, biaya pembatalan dan pajak belum ditentukan. Sistem menghitung preview dan memerlukan approval sesuai policy.

[TBD] tanggal mulai expiry, perpanjangan, freeze, penggunaan keluarga, transfer, no-show, refund parsial, penggantian jenis layanan, cross-branch, penggunaan saat partial payment, dan alokasi nilai sesi. Jangan mengaktifkan aturan otomatis tanpa keputusan.
10.3 Saldo anggota/referral
Aktor: resepsionis mencatat perekomendasi; pricing menentukan eligibility; kasir menggunakan saldo; finance memverifikasi reversal. [INPUT] saldo perekomendasi dikredit setelah transaksi paid, batas penggunaan dapat dikonfigurasi dalam persen. Naskah belum menjelaskan apakah reward berasal dari diskon yang diterima pembeli atau anggaran reward terpisah; keduanya tidak boleh disamakan otomatis.

Usulan rule: source event, member position, eligible line, base after/before discount, rate/nominal, beneficiary, validity, cap, minimum spend, stacking, available_after, expiry. Larang self-referral dan circular referral bila struktur berjenjang tidak disetujui. Tidak boleh ada pencairan uang, perpindahan saldo, atau bonus multi-level tanpa kebijakan eksplisit.

MAX_USE = min(available_reward, eligible_payable × max_percent / 100, outstanding). Jika cap dihitung dari subtotal yang berbeda, dokumentasikan secara eksplisit. Contoh saldo Rp150.000, eligible payable Rp400.000, cap 30% → maksimal Rp120.000. Pembayaran Rp280.000 dengan metode lain. Saldo tersisa Rp30.000. Ini contoh kebijakan, bukan angka default produksi.

Reward ledger: pending, available, redeemed (alokasi debit), expired, reversed. Status ledger dan saldo akun dipisah. Saat refund, hitung reward yang semestinya berdasarkan item yang benar-benar direfund. Jika reward sudah dipakai, jangan sembarang membuat saldo negatif; blokir penggunaan lanjutan atau buat recovery balance sesuai kebijakan yang disetujui. Reward yang dikembalikan kepada pembeli karena refund berbeda dari clawback perekomendasi.

Acceptance: dua kasir menggunakan deposit/reward yang sama secara bersamaan tidak dapat melampaui saldo; treatment selesai dua kali hanya mengurangi satu sesi; payment event replay tidak menerbitkan entitlement/reward ganda; transaksi refund dapat ditelusuri sampai entry asli.
11. Commission engine dan jasa tenaga klinis
[INPUT] field recommended_by_employee_id, per produk atau kategori, earned saat paid, reversal saat refund/void. Perlu dipisahkan komisi rekomendasi, penjualan, pelaksanaan tindakan, jasa konsultasi, bonus target dan payroll. Jangan menganggap semua kategori atau semua tenaga klinis otomatis berhak atas insentif; validasi etika dan kebijakan profesi sebelum mengaktifkan komisi yang terkait rekomendasi medis.

Master rule: code, version, recipient role, eligibility, source line, basis (gross/net/margin/fixed/qty), rate, tier, cap, branch, effective period, trigger (paid/completed/both), split weights, approval. Snapshot rule dan beneficiary pada transaksi. Jika beberapa penerima diperbolehkan, pastikan alokasi sesuai rule dan tidak menggandakan payout.
Status	Kondisi
pending	Source transaksi ada, syarat belum lengkap
earned	Syarat payment/performance terpenuhi
approved	Diverifikasi finance/HR
paid	Dibayar melalui payroll atau payout yang disetujui
reversed	Entri koreksi merujuk earning asli


Komisi = eligible base × rate atau nominal tetap sesuai rule. Contoh Rp500.000 net × 10% = Rp50.000; refund Rp100.000 dari basis yang sama → koreksi Rp10.000 jika rule proporsional. Jika telah dibayar, adjustment periode berikutnya memerlukan approval dan kebijakan yang sah; jangan mengubah slip gaji final.

UI: master rule, preview per invoice, personal commission statement, approval batch, payroll export, reconciliation. Report: earned, approved, paid, reversed per petugas/cabang/periode. Karyawan hanya melihat komisi sendiri kecuali izin pengawasan. Acceptance: refund partial membalik komisi sesuai item; replay tidak menambah earning; perubahan rule tidak mengubah histori; total payout sama dengan batch yang disetujui.
12. Refund, void, cancel, retur dan reversal
Operasi	Kondisi	Dampak
Cancel	Dokumen belum selesai	Lepaskan reservasi, simpan histori
Void	Pembatalan transaksi sesuai aturan	Reversal dan approval bila sudah posted
Refund	Pengembalian dana	Refund record dan alokasi ke payment asal
Return	Barang fisik kembali	Inspeksi, quarantine atau disposition
Reversal	Koreksi posting	Entry baru dengan referensi asli
Adjustment	Koreksi administratif	Alasan, bukti, maker-checker


Flow usulan: petugas mengajukan → sistem menghitung eligible remaining amount/qty → approver memeriksa → executor memproses refund → provider mengonfirmasi bila eksternal → posting koreksi → event setelah commit → pelanggan menerima bukti. Status: requested, approved, rejected, processing, completed, failed, cancelled. Approval tidak sama dengan uang sudah kembali. Jangan membuka gate pembayaran/fulfillment dari refund yang masih pending.
Domain	Dampak ketika refund selesai
Invoice	Refunded amount bertambah, paid history dipertahankan
Payment	Alokasi reversal/refund, metode asal sesuai kebijakan
Deposit	Kembalikan bagian yang dibayar via deposit jika sesuai
Paket	Koreksi entitlement yang belum digunakan sesuai policy
Reward	Clawback reward yang dihasilkan dan/atau restorasi reward yang dipakai
Komisi	Koreksi earning sesuai item/rule historis
Inventory	Tidak otomatis restock; hanya movement berdasarkan retur dan inspeksi
Accounting	Credit note/reversal dan jurnal sesuai kebijakan
Audit	Alasan, actor, approver, bukti, correlation ID


Refund tidak boleh melampaui net paid yang masih refundable. Partial refund mempertahankan alokasi diskon historis; evaluasi ulang promo threshold hanya jika rule refund menyatakannya. Produk yang telah diserahkan tidak otomatis masuk stok layak jual. Barang rusak, terbuka, kedaluwarsa atau tidak aman diproses ke karantina/disposal sesuai ketentuan. Pembatalan treatment yang telah dilaksanakan tidak menghapus rekam medis atau pemakaian bahan yang memang terjadi.

Maker ≠ checker untuk aksi sensitif. Limit nominal, peran approver, metode pengembalian, waktu refund, biaya pembatalan dan produk non-returnable [TBD]. Bukti refund dan retur dipisah. Acceptance: refund bersamaan tidak melebihi pembayaran; gagal provider tidak menghasilkan refund final; refund tanpa barang kembali tidak menaikkan stok; refund setelah payroll menghasilkan correction entry.
13. Product master, gudang, batch dan stock ledger
[OBS] 14 kategori: Bleaching BC, Racikan RC, Paket PK, Bedak BD, Sabun SB, Obat OB, Cream CR, Lotion LT, Kosmetik KS, Cairan CI, Lain-lain LL, Serum SR, Milk Cleanser MC, Refreshing Toner RT. Master lain: gudang, pemasok, foto, SKU, qty dan satuan. Kode kategori digunakan untuk nomor bisnis bila disetujui, UUID tetap primary key.

Master produk: SKU unik sesuai scope, barcode, nama, brand, kategori, base unit, purchase unit, sale unit, conversion factor, harga beli/jual, pricing per cabang, minimum/maximum/reorder point, batch/expiry flags, requires_prescription, sellable, consumable, active. Produk dapat digunakan sebagai bahan sekaligus dijual jika kebijakan mengizinkan. Produk nonaktif tidak dapat dipilih untuk transaksi baru, tetapi tetap dapat dibaca di histori.

Konversi: 1 karton = 12 box = 120 pcs jika 1 box = 10 pcs. Semua ledger menggunakan base unit dengan precision sesuai jenis produk. Snapshot faktor konversi pada dokumen transaksi; perubahan master tidak mengubah qty lama. HPP menggunakan FIFO atau weighted average sesuai kebijakan finance [TBD]; FEFO merupakan aturan pemilihan batch fisik dan tidak otomatis sama dengan metode HPP.
13.1 Model saldo
Definisi usulan: on_hand mencakup seluruh fisik di lokasi termasuk reserved dan quarantined; reserved dan quarantined saling eksklusif; available = on_hand - reserved - quarantined; in_transit merupakan saldo terpisah yang tidak termasuk on_hand gudang sumber/tujuan. Expired harus dipindah ke kategori tidak tersedia. Contoh 150 on_hand - 20 reserved - 10 quarantined = 120 tersedia; 30 in_transit tidak ditambahkan sampai penerimaan. Semua invariant diuji per product/warehouse/batch.

Ledger append-only: movement_id, product_id, warehouse_id, batch_id, direction, qty_base, valuation, type, document_id/line_id, effective_at, posted_at, actor, correlation_id, reversal_of. Perpindahan fisik diposting dalam transaksi; snapshot balance dapat digunakan untuk read performance tetapi ledger tetap dapat direkonsiliasi.
Kode usulan	Peristiwa	Efek
BTB	Penerimaan supplier	+ on_hand lokasi penerima
BKB/TRF	Transfer dispatch	- on_hand sumber, + in_transit
TRR	Transfer receive	- in_transit, + on_hand tujuan
RSV	Reservasi	+ reserved
RLS	Release	- reserved
SAL	Penyerahan penjualan	- on_hand dan - reserved bila ada
TRT	Pemakaian treatment	- on_hand aktual
RTN	Retur pelanggan	+ quarantine setelah diterima
RTS	Retur supplier	- stok terkait
ADJ	Adjustment	+/- sesuai hasil approval
EXP/DMG	Expired/rusak	Quarantine atau pengeluaran sesuai tahap
MIX	Racikan	Konsumsi bahan dan output produksi yang ditautkan


Jangan membuat movement fisik saat reservasi; representasi ledger reservasi dapat dipisahkan. Satu source line hanya menghasilkan posting yang dimaksud sekali. Lock baris saldo secara deterministik dan cek available sebelum reservasi/penjualan. Rekonsiliasi saldo tidak boleh memperbaiki perbedaan dengan overwrite diam-diam.
14. Purchasing, penerimaan, transfer dan stock opname
14.1 Purchasing
Aktor: gudang cabang/pusat mengajukan PR, purchasing membuat PO (role dapat ditetapkan pada gudang pusat), approver menyetujui, vendor mengirim, gudang menerima, finance memeriksa invoice dan membayar. PO: supplier, warehouse, currency, item, unit conversion, qty, price, diskon, pajak jika berlaku, estimasi kedatangan, termin, catatan. Status PR draft/submitted/approved/rejected/converted; PO draft/approved/sent/partially_received/received/closed/cancelled.

Penerimaan BTB mencatat PO line, qty diterima, qty ditolak, batch, expiry, kondisi, bukti, penerima. Partial receipt menambah stok hanya sejumlah yang diterima dan lolos pemeriksaan; sisa PO tetap outstanding. Over-receipt di luar toleransi dan harga berbeda memerlukan approval. Barang bonus memiliki valuasi yang ditetapkan finance. Retur supplier memiliki referensi receipt, alasan, qty, credit note dan koreksi biaya. Three-way matching PO vs receipt vs supplier invoice sebelum pembayaran; mismatch menjadi task, bukan otomatis lunas.
14.2 Mutasi gudang
Status: draft → submitted → approved → dispatched → partially_received (jika diaktifkan) → received → closed. Cancel sebelum dispatch dapat release reservasi; sesudah dispatch gunakan return transfer atau exception settlement. Dokumen mencatat asal/tujuan, item, qty, batch, PIC pengirim/penerima, waktu dan bukti. Sumber dan tujuan berbeda dan diotorisasi; stock availability dicek saat dispatch. Selisih penerimaan tidak boleh langsung hilang: qty sisa in_transit, investigasi dan keputusan retur/adjustment. Transfer antar gudang perusahaan yang sama bukan revenue penjualan.
14.3 Stock opname
STO: pilih gudang dan cut-off; tetapkan apakah transaksi dibekukan atau snapshot dengan rekonsiliasi pergerakan selama hitung [TBD]. Buat count sheet, catat qty fisik per batch, variance dan alasan; blind count/recount bila perlu; maker submit, checker approve, post ADJ sekali. Posting harus memperhitungkan movement setelah snapshot. Jangan menggunakan variance lama tanpa revalidasi. Status draft/counting/submitted/recount/approved/posted/cancelled. Dokumen posted tidak diedit, koreksi melalui adjustment baru.

Contoh snapshot 100, fisik 95 tanpa movement antara waktu snapshot dan hitung: variance -5. Jika unit cost Rp45.000, nilai estimasi -Rp225.000. Nilai aktual mengikuti metode valuasi. Acceptance: PO diterima dua kali hanya memposting satu receipt jika key sama; mutasi 10 unit dengan penerimaan 8 menyisakan 2 in_transit sampai exception ditutup; opname posted tidak dapat diapprove ulang; expired tidak eligible untuk jual/dispense.
15. Racikan dan produksi terbatas
[TBD] Apakah kategori RC adalah produk jadi pemasok, racikan individual atas resep, atau produksi batch internal? Jangan mengaktifkan alur produksi tanpa verifikasi kewenangan dan prosedur klinik. Jika produk jadi, gunakan inventory normal. Jika diracik, buat master formula yang disetujui pihak berwenang, version, input material, unit, output target dan prosedur quality control. Dokumen ini tidak menentukan formula medis atau cara meracik obat.

Flow administratif: order sah → validasi formula dan kewenangan → reservasi bahan → pencatatan konsumsi aktual → pencatatan hasil/batch/yield → QC release atau quarantine → penyerahan sesuai aturan resep dan pembayaran. Catat lot bahan, petugas, tanggal produksi, batas penggunaan yang ditentukan tenaga berwenang, loss/waste, HPP. Racikan individual ditautkan ke resep, tidak otomatis menjadi stok jual umum. Batch recall harus dapat menelusuri sumber dan penerima produk. Acceptance: hasil belum lolos QC tidak tersedia; input/output konsisten dengan ledger; bahan expired diblokir.
16. Keuangan, akuntansi dan konsolidasi cabang
[OBS] menu Deposit, Pendapatan, Biaya dan Pengaturan Keuangan. [INPUT] transaksi POS tidak diinput ulang sebagai Pendapatan manual. Usulan pisahkan penerimaan kas, penjualan neto, pendapatan diakui, piutang, deposit liability, package liability, reward liability, utang komisi dan HPP. Scope double-entry masih [TBD]; bila belum disetujui, tetap siapkan source references dan rekonsiliasi tanpa mengklaim laporan akuntansi lengkap.

Master: COA, rekening kas/bank, kategori pemasukan non-POS dan biaya, metode bayar, cost center, fiscal period, approval limit. Pendapatan/biaya manual: nomor dokumen, pihak, tanggal, kategori, cabang, nominal, metode, lampiran, alasan, status draft/submitted/approved/posted/reversed. Finance memverifikasi bukti dan menghindari duplikasi transaksi POS. Akunting melakukan rekonsiliasi dan jurnal.

Contoh jurnal ilustratif, belum menjadi kebijakan final:
Kejadian	Debit	Kredit
Top-up deposit	Kas/Bank	Liabilitas deposit
Pemakaian deposit untuk layanan yang telah diberikan	Liabilitas deposit	Pendapatan layanan
Beli paket	Kas/Bank	Liabilitas paket
Sesi paket selesai	Liabilitas paket	Pendapatan treatment
Penjualan produk telah diserahkan	Kas/Bank/Piutang atau akun clearing	Pendapatan produk
HPP barang terjual	HPP	Persediaan
Penerimaan supplier kredit	Persediaan	Utang/clearing penerimaan
Komisi earned	Biaya komisi	Utang komisi
Bayar komisi	Utang komisi	Kas/Bank


Jika pembayaran terjadi sebelum fulfillment, gunakan akun liability/clearing sesuai kebijakan pengakuan. Jangan memposting jurnal contoh secara langsung tanpa mapping peristiwa yang disetujui. Jurnal posted wajib balance debit/kredit, satu source event unik, tidak diedit atau dihapus; koreksi reversal. Closing period mengunci posting lama; reopen hanya role berizin dengan audit. Rekonsiliasi bank mencocokkan payment reference, gross, fee, settlement amount dan tanggal; perbedaan menjadi exception.

Lintas cabang: simpan selling_branch, servicing_branch, payment_branch dan warehouse bila relevan. Contoh beli paket Cerme, digunakan di Giri: alokasi pendapatan, biaya bahan, jasa pelaksana, komisi penjual dan clearing cabang harus diputuskan. Laporan konsolidasi tidak menggandakan transfer internal. Jika badan hukum berbeda, perlakuan pajak dan intercompany perlu kebijakan tersendiri.

Laporan: penerimaan per metode, cash flow operasional, deposit dan paket outstanding, utang supplier, piutang, laba rugi/neraca/buku besar jika scope akuntansi disetujui. Acceptance: top-up tidak otomatis dihitung omzet jasa; redemption tidak dihitung cash-in baru; transfer internal tidak menambah omzet; jurnal posted selalu balance.
17. Ecommerce, marketing dan customer relationship
[OBS] menu Ecommerce CMS; detail checkout belum terlihat. [PDF] stok ecommerce diperbarui dari mutasi. Usulan domain: katalog online, harga/channel, banner, event promo, voucher, customer identity, order, payment, reservation, packing, pickup/shipping, tracking, return/refund. Produk wajib resep tidak otomatis boleh dijual bebas melalui website.
```mermaid
flowchart TD
 A[Katalog dan keranjang] --> B[Checkout dan reservasi]
 B --> C{Payment confirmed?}
 C -->|Gagal atau expired| D[Release reservation]
 C -->|Ya| E[Picking dan packing]
 E --> F[Pickup atau kirim]
 F --> G[Konfirmasi diterima]
 G --> H[Completed]
```
Status order, payment dan fulfillment terpisah. Reservasi memiliki expiry; race antara payment callback dan expiry diselesaikan melalui lock dan revalidasi, bukan oversell. Jika callback terlambat saat stok dilepas, buat exception dan refund bila tidak dapat dipenuhi. Harga, promo dan ongkir disnapshot. Stok online menggunakan warehouse/pool yang eksplisit. Payment/shipping webhook idempotent dan diverifikasi. Tidak ada fake status paid dari frontend.

Marketing: kalender event, promo produk/perawatan, member discount, segmentasi pelanggan, voucher, reminder booking, repurchase reminder jika disetujui. Promo lifecycle draft/approved/scheduled/active/expired/cancelled. Aktivasi mengikuti waktu dan kuota; scheduler membantu tetapi eligibility selalu divalidasi pada transaksi. Notifikasi marketing mengikuti persetujuan dan opt-out; pesan tidak membocorkan informasi klinis.
18. SDM, jadwal kerja dan integrasi payroll
[OBS] direktori, departemen, jabatan, absensi, penggajian, cuti. [INPUT] detail HR lanjutan berada di dokumen lain yang belum tersedia. Scope dasar usulan: employee master, branch assignment, department, position, employment status, role akun, shift, attendance, leave, commission integration, payroll draft/approval/posted, slip gaji private. Karyawan nonaktif kehilangan akses melalui proses deprovisioning tanpa menghapus histori tugas.

Bedakan shift kerja HR dengan cashier shift dan doctor duty session; absensi tidak otomatis mengotorisasi tindakan medis atau kasir. Approval cuti memperbarui ketersediaan jadwal, bukan membatalkan booking tanpa proses reschedule. Payroll menggunakan earning approved dan adjustment yang disetujui; tidak mengubah slip final. Gaji, lembur, pajak, BPJS, cuti dan kebijakan ketenagakerjaan harus mengikuti dokumen HR yang telah divalidasi; jangan menebak rumus.
19. Role, workspace dan handoff operasional
Role	Dashboard dan pekerjaan utama	Aksi yang tidak otomatis diberikan
Owner	KPI konsolidasi, kalender, target, approval strategis	Rekam medis detail, mengubah transaksi posted
Super Admin	User/role/cabang/master, audit, konfigurasi	Otorisasi klinis dan approval finansial tanpa izin terpisah
Admin Cabang	Antrean, jadwal, exception, approval dalam limit	Cabang lain atau rekam medis penuh
Resepsionis	Pasien, booking, check-in, antrean	Diagnosis, resep, confirm payment
Dokter	Daftar belum diperiksa, panggilan, SOAP, order, resep	Refund, adjustment stok tanpa izin
Perawat	Pendampingan klinis dan order yang ditugaskan	Diagnosis/resep mandiri tanpa kewenangan
Beauty Therapist	Jadwal treatment, persiapan, bahan, completion	Mengubah diagnosis atau resep
Apoteker	Resep masuk, validasi, cek stok, tagihan, siap serah	Menandai lunas tanpa kasir, mengganti resep tanpa prosedur
Kasir	Open/close shift, pending bills, payment, struk	Mengubah data klinis dan stok fisik
Keuangan	Deposit, biaya, penerimaan, refund dan rekonsiliasi	Menghapus transaksi final
Akunting	COA, jurnal, closing, laporan	Mengubah data sumber diam-diam
Gudang Pusat	PR/PO, BTB, dispatch, stok pusat	Receive palsu atas nama gudang tujuan
Gudang Cabang	Receive, stok lokal, opname, permintaan barang	Akses semua gudang tanpa assignment
Admin Gudang	Verifikasi dokumen/adjustment dalam limit	Approve pekerjaan sendiri yang sensitif
HR	Karyawan, absensi, cuti, komisi/payroll	Rekam medis dan penjualan pasien detail
Admin Ecommerce	Katalog, order, packing, channel stock	Mengonfirmasi pembayaran tanpa bukti
Data Entry	Input draft berdasarkan tugas	Approve, refund, export sensitif tanpa izin
Operator	Pekerjaan operasional sesuai assignment	Full admin otomatis
IT Admin	Maintenance, health, backup, perangkat TV	Akses medis/keuangan default
Vendor	Pengiriman sesuai PO, dokumen supplier	Akses dashboard internal tanpa portal resmi
Pelanggan	Pendaftaran, pembayaran, penerimaan barang	Akses data pelanggan lain


19.1 Granular RBAC
Permission key berbentuk resource.action, scope terpisah: own, assigned, department, branch, assigned_branches, company. Semua backend action wajib authorization resource-level. Role mengelompokkan permission; policy menentukan konteks, cabang, hubungan pasien dan status transaksi. Permission UI hanya membantu navigasi. Owner/Super Admin tidak diberikan bypass medis. IT memakai akses teknis minimum; akses darurat bila dibutuhkan harus disetujui, dibatasi dan diaudit.
Domain	Contoh permission
Pasien	patients.view/create/update/archive/restore/export/view_sensitive/merge
Booking/queue	appointments.create/reschedule/cancel; queues.call/recall/skip/transfer/start
Clinical	medical_records.view/create/finalize/amend; prescriptions.create/verify
Treatment	treatment_orders.create/assign; treatment_sessions.start/complete/cancel
Pharmacy	pharmacy.sales.create; prescriptions.prepare/dispense
Billing/POS	invoices.issue; cashier.open/close; payments.collect/verify; receipts.reprint
Refund	refunds.request/approve/execute; returns.inspect/post
Deposit/package	deposits.topup/redeem/adjust; packages.sell/redeem/extend
Reward/komisi	rewards.configure/redeem/reverse; commissions.approve/pay
Inventory	inventory.view; transfers.create/approve/dispatch/receive; opnames.count/approve/post
Purchasing	purchase_requests.create/approve; purchase_orders.create/approve; receipts.receive
Finance	incomes.create; expenses.create/approve/post; journals.post/reverse; periods.close
HR	employees.manage; attendance.correct; leaves.approve; payroll.approve/post
Marketing	promotions.create/approve; discounts.override
System	roles.manage; permissions.manage; branches.manage; audit.view; exports.request/download


19.2 Approval matrix (usulan; nilai limit TBD)
Aksi	Maker	Checker	Executor
Diskon manual di atas limit	Kasir	Admin cabang/manajemen	Kasir
Refund	Kasir/finance	Finance/manajemen berizin	Finance/kasir berizin
Deposit adjustment	Finance	Approver finance	Sistem/finance
Stock adjustment	Gudang	Admin gudang	Sistem/petugas posting
PO	Purchasing/gudang	Manajemen sesuai limit	Purchasing
Expense	Finance	Approver sesuai limit	Finance
Payroll	HR	Finance/manajemen	Finance
Perubahan role sensitif	Admin	Admin berotoritas terpisah	Admin/sistem


Approver tidak boleh memperluas hak sendiri melewati otoritasnya. Semua approval mencatat snapshot dokumen yang disetujui; perubahan material setelah approval membatalkan approval lama. Matriks awal V/E/A di Bagian II menjadi referensi, tetapi implementasi harus memakai permission eksplisit di atas dan pembatasan objek.
20. Realtime, notifikasi dan queue
PostgreSQL sumber kebenaran; event setelah commit menginformasikan perubahan. Reverb private channel dibatasi branch/user dan role; gunakan payload minimum berupa ID yang aman, status, timestamp, version/correlation ID. Untuk event klinis, jangan broadcast diagnosis, nomor HP, foto atau resep detail. Receiver mengambil data melalui endpoint terotorisasi. Channel TV hanya payload display yang telah diminimalkan.
Event	Trigger committed	Receiver	Aksi UI
PatientRegistered	Visit created	Dokter/resepsionis	Refresh antrean
PatientCalled	Call event persisted	TV poli	Tampilkan nomor dan audio
ExaminationCompleted	Finalisasi sesuai aturan	Resepsionis	Refresh status
TreatmentOrdered	Order issued	Therapist/perawat	Task baru
PrescriptionCreated	Resep submitted	Apotek	Task verifikasi
PrescriptionBillCreated	Charge issued	Kasir	Pending bill
PaymentConfirmed	Payment allocated	Apotek/treatment/finance	Refresh gate/status
TreatmentCompleted	Completion posted	Petugas terkait	Refresh tindakan/paket
ProductHandedOver	Fulfillment posted	Apotek/resepsionis	Refresh status
StockLowDetected	Threshold check	Gudang	Alert deduped
StockTransferDispatched	Transfer posted	Gudang tujuan	Incoming transfer
StockTransferReceived	Receipt posted	Gudang sumber	Refresh mutasi
RefundRequested	Request saved	Approver	Approval task
RefundCompleted	Refund confirmed	Finance dan domain terkait	Refresh balance/report
PromotionActivated	Rule effective	Role terkait	Refresh eligibility


Critical business data ditulis secara atomik atau melalui transactional outbox dengan deduplication. Queue: broadcasts, notifications, exports, reports, integrations, maintenance. Retry bounded dengan backoff; dead letter/failed jobs, monitoring dan replay terotorisasi. Tidak menunda integrity checks payment/stock ke job background. Scheduler: reminder, expiry reservasi, promo, low stock, rekonsiliasi, backup orchestration. Job idempotent dan branch-scoped; jangan mengirim data sensitif dalam payload atau log. Reconnect browser fetch snapshot authoritative, ignore stale event version. Jika Redis/Reverb offline, transaksi yang tidak bergantung langsung pada layanan tersebut tetap dapat diselesaikan secara aman; status realtime tampil degraded dan refresh manual tersedia.
21. Dashboard, halaman, komponen dan responsivitas
Dashboard admin umum mempertahankan desain referensi pertama dengan isi utama dari existing: KPI pendapatan/biaya/pasien/treatment/produk (jika definisinya tersedia), kalender program bulan/minggu/hari, jumlah pengguna per role, aktivitas terbaru dan aksi cepat. Grafik pendapatan dan performa cabang dapat menjadi panel tambahan, bukan flowchart bisnis. Jumlah akun per role bukan jumlah unik karyawan aktif apabila user mempunyai beberapa role; label dan definisinya harus jelas. Tidak menambahkan cabang Menganti atau angka desain mockup sebagai data nyata.

Role dashboard menggunakan daftar pekerjaan pada Bagian 19; tiap KPI dapat membuka daftar yang sama dengan filter aktif, jika permission mengizinkan. Kalender promo dan booking dibedakan kategorinya. Filter tanggal/cabang disertakan pada setiap query dan export. Tampilkan last updated, loading, empty, error, forbidden dan offline states. Global search hanya mengembalikan data sesuai izin.

Semua halaman mengikuti DESIGN.md, AGENTS_UI_UX.md dan reusable components dalam resources/js/components/ (ui, layout, forms, tables, cards, charts, feedback, shared, clinic). Form label di atas, required/error jelas, validasi server, disable submit saat processing, konfirmasi unsaved changes. Table server pagination, sorting/filter allowlist, actions berizin, export terkontrol. Mobile 320px ke atas: navigasi drawer/bottom nav sesuai role, form satu kolom, record list atau scroll lokal tabel, chart full width, target sentuh memadai, keyboard dan safe area. Desktop/tablet grid fleksibel, sidebar sesuai breakpoint. Jangan menampilkan data pasien asli di mockup. Motion hanya untuk interaksi yang berguna dan menghormati reduced motion.
22. Laporan, export dan definisi KPI
KPI	Definisi usulan / sumber
Pasien unik	distinct patient_id dari visit yang memenuhi status dan periode
Kunjungan	count visit_id; cancelled/no_show dipisah
Pasien baru	kunjungan eligible pertama perusahaan; versi per cabang diberi label berbeda
Treatment selesai	count session completed berdasarkan completed_at, bukan order
Omzet kotor	sum gross item eligible sebelum diskon/retur
Penjualan neto	gross - diskon teralokasi - credit/return yang diakui
Penerimaan	confirmed receipts - cash refunds, metode dan tanggal settlement jelas
Pendapatan diakui	posting sesuai kebijakan akuntansi, bukan seluruh penerimaan
ATV	penjualan neto / jumlah invoice eligible; jika nol tampil N/A
Repeat rate	pasien eligible periode yang memiliki riwayat eligible sebelumnya / pasien unik periode
Margin produk	penjualan neto produk - HPP terkait
Margin treatment	pendapatan treatment - biaya langsung sesuai policy
Utilisasi therapist	menit treatment aktual / menit jadwal tersedia
Refund rate	nilai refund / basis penjualan yang didefinisikan; period vs cohort dibedakan
Stock turnover	HPP periode / rata-rata nilai stok periode; metode rata-rata didokumentasi


Dimensi laporan: cabang, gudang, periode bisnis, role/user, customer segment, kategori, SKU, treatment, metode bayar, status. Pisahkan sales per invoice dan per item sehingga join tidak menggandakan jumlah pembayaran. Laporan rekap dapat drill-down ke detail sesuai permission; totals harus sama dengan scope yang sama. Laporan snapshot historical menggunakan harga/rule/branch transaction snapshots. Export besar melalui queue; file private, expiration, authorization saat request dan download, audit dan notifikasi. Format Rupiah, timezone Asia/Jakarta, tanggal bisnis konsisten; akses terhadap identitas pasien diminimalkan.

Laporan wajib baseline: penjualan apotek rekap/detail, perawatan rekap, shift kasir, pembayaran per metode, void/refund, saldo deposit/reward/paket, komisi, stok per gudang/batch, kartu stok, mutasi, opname, expiry/minimum stock, PO/receipt, pendapatan/biaya, konsolidasi cabang, SDM, ecommerce. Definisi KPI disetujui finance/owner sebelum dijadikan target. Perbedaan count 72/71 dan nilai Rp1 pada screenshot lama adalah temuan verifikasi, bukan bukti bug.
23. Nomor dokumen dan database impact
UUID v7 (jika didukung Laravel Rust versi terpasang) merupakan identitas teknis; nomor dokumen bisnis unik dan tidak didaur ulang setelah cancel. Prefix usulan: PL, REG, RSP, INV, PAY, BKM, PO, BTB, BKB, STO, ADJ, RFD, SHIFT. Contoh INV/01/202612/000001. Scope nomor per jenis/cabang/periode atau global ditentukan client; gunakan counter transaksional/sequence yang aman dan unique constraint. Gap nomor tidak disembunyikan; persyaratan legal/akuntansi nomor harus dikonfirmasi.
Domain	Entitas konseptual utama
Org/RBAC	companies, branches, users, roles, permissions, user_roles, role_permissions, user_branches
Pasien/jadwal	patients, memberships, appointments, visits, queues, queue_calls, doctor_schedules, doctor_duty_sessions, rooms, equipment
Klinik	medical_records, medical_record_addenda, patient_allergies, patient_consents, patient_photos, prescriptions, prescription_items
Treatment	treatments, treatment_materials, treatment_orders, treatment_order_items, treatment_sessions, treatment_consumptions
Billing/POS	invoices, invoice_items, charge_sources, payments, payment_allocations, cashier_sessions, cash_movements, refunds, refund_items, fulfillments
Loyalty	deposits, deposit_transactions, treatment_packages, package_items, patient_packages, package_reservations, package_usages, reward_accounts, member_reward_ledger, promotions, discount_rules, discount_allocations
Komisi/SDM	employees, departments, positions, commission_rules, commissions, commission_adjustments, shifts, attendances, leaves, payrolls
Stok	products, categories, units, unit_conversions, warehouses, suppliers, product_batches, stock_balances, stock_movements, stock_reservations
Pengadaan	purchase_requests, purchase_orders, purchase_order_items, goods_receipts, goods_receipt_items, supplier_invoices, stock_transfers, stock_transfer_items, stock_opnames, stock_opname_items
Racikan	formulas, formula_versions, production_orders, production_inputs, production_outputs, quality_checks (jika scope sah)
Finance	accounts, bank_accounts, incomes, expenses, journal_entries, journal_details, fiscal_periods, reconciliations
Ecommerce	online_orders, online_order_items, shipments, returns
Sistem	audit_logs, approvals, state_transitions, document_sequences, outbox_events, idempotency_records, notifications, export_requests


Ini bukan ERD final. Gunakan tabel/relasi existing bila setara; jangan membuat tabel duplikat berdasarkan variasi nama di blueprint lama. UUID native PostgreSQL, FK matching types, RESTRICT untuk histori kritis, CHECK/unique constraints untuk invariant, index berbasis query scope/status/date/FK, partial unique index untuk master soft-deleted bila sesuai. Soft deletes hanya master mutable; ledger, medical final, pembayaran dan audit menggunakan reversal/addendum/status. Status machine ditegakkan di service dan constraint sesuai kebutuhan. Hindari polimorphic reference tanpa kontrol integritas; untuk transaksi kritis gunakan FK atau mekanisme validasi yang jelas.

Optimasi N+1: load relationship secara batch, aggregate KPI di query terukur, paginasi server, tidak query dalam loop, test query count dengan dataset representatif. Redis cache branch-scoped; invalidasi setelah commit; database tetap authoritative. Laravel Rust feature/API harus diverifikasi dari Cargo.toml/Cargo.lock dan dokumentasi versi terpasang; jangan memakai sintaks PHP tanpa kompatibilitas.
24. Matriks status independen dan business invariants
Domain	Status utama	Invariant
Visit	registered/waiting/in_examination/examined/completed/cancelled	Completion hanya jika task wajib selesai atau exception disetujui
Queue	waiting/called/skipped/on_hold/served/cancelled	Called bukan pemeriksaan
Medical record	draft/finalized/amended	Finalized tidak overwrite
Treatment	ordered/waiting_payment/assigned/in_progress/completed/cancelled	Gate klinis dan pembayaran sesuai layanan
Prescription	draft/submitted/verified/prepared/dispensed/cancelled	Validasi resep dan fulfillment
Invoice	draft/issued/partially_paid/paid/partially_refunded/refunded/voided	Derived dari alokasi payment dan refund
Payment	initiated/pending/confirmed/failed/expired/reversed	Provider confirmation atau bukti sah
Fulfillment	pending/ready/partially_fulfilled/fulfilled/cancelled	Tidak serah sebelum paid gate
Stock transfer	draft/approved/dispatched/partially_received/received/closed/cancelled	Saldo in_transit tidak hilang
Opname	draft/counting/submitted/approved/posted/cancelled	Posting sekali
Refund	requested/approved/processing/completed/failed/rejected	Approval bukan completion


Daftar status adalah rancangan dan perlu dinormalisasi dalam enum/state machine final; jangan menyalin setiap istilah dari baseline lama tanpa mapping. Setiap transition memeriksa actor, current state, version, scope dan prerequisites. State transition log mencatat from/to, actor, reason, timestamp, correlation ID. Endpoint command-specific, bukan update status bebas. Retry sama harus aman; stale state ditolak sebagai conflict dan UI refresh.
25. Register keputusan client (TBD) — wajib sebelum fitur terkait production
ID	Keputusan	Default aman / tindakan sementara	Penanggung jawab konfirmasi
D01	Invoice gabungan atau terpisah	Link semua charge ke visit, cegah tagihan ganda	Operasional + finance
D02	Treatment wajib bayar sebelum tindakan	Konfigurasi per treatment; blokir layanan yang rule-nya belum sah	Dokter/manajemen
D03	Treatment tanpa konsultasi dan kewenangan	Jangan mengizinkan tanpa aturan klinis yang jelas	Dokter
D04	Booking prioritas/no-show/cancel	Catat status; jangan potong sesi/biaya otomatis	Operasional
D05	Jadwal ad-hoc dan approval	Batasi cabang dan cek konflik	Operasional/HR
D06	Tier reseller per order atau akumulasi, periode	Nonaktifkan rule ambigu	Marketing/finance
D07	Batas tier dan transaksi di atas cap	Gunakan tabel usulan hanya setelah approval	Marketing
D08	Stack diskon event/member/voucher	Jangan stack tanpa izin	Marketing/finance
D09	Produk/treatment eligible dan dasar qty	Konfigurasi eksplisit	Marketing/apotek
D10	Limit diskon manual	Tolak override tanpa permission/limit	Owner/finance
D11	Formula reward, beneficiary, double benefit	Jangan credit otomatis hingga rule disetujui	Owner/finance
D12	Cap, expiry, pencairan dan transfer reward	Blokir payout/transfer	Owner/finance
D13	Clawback reward yang sudah digunakan	Buat exception, jangan debit negatif sembarang	Finance
D14	Deposit lintas cabang, refund, expiry	Blokir lintas cabang/refund otomatis sampai policy jelas	Finance
D15	Paket expiry/freeze/transfer/no-show	Tidak ada potong sesi otomatis untuk no-show	Operasional
D16	Paket refund/upgrade/downgrade	Preview manual + approval	Finance/operasional
D17	Alokasi nilai paket campuran	Jangan asumsikan rata-rata	Akunting
D18	Komisi eligibility, basis, rate, trigger	Belum auto-pay	HR/finance/klinis
D19	Komisi multi-recipient dan koreksi payroll	Butuh rule version dan approval	HR/finance
D20	Shift wajib untuk pembayaran non-tunai	Tunai wajib shift; non-tunai mengikuti keputusan	Finance
D21	Partial/split payment dan credit sales	Partial disabled sampai disetujui; split tervalidasi	Finance
D22	Partial fulfillment dan gate per item/invoice	Jangan serah sebelum invoice lunas	Apotek/finance
D23	Provider payment, fee, callback	Tidak auto-confirm tanpa integrasi sah	IT/finance
D24	Refund/void/retur window, limit, metode	Approval dan inspeksi wajib	Finance/apotek
D25	Kapan stok fisik berkurang	Usulan saat handover; reserve sebelumnya	Gudang/apotek
D26	HPP FIFO/average, treatment costing	Tahan posting valuasi final hingga metode jelas	Akunting
D27	Batch, expiry, recall, quarantine	Blokir expired/unsafe	Apoteker/gudang
D28	Racikan jadi atau produksi	Tidak aktifkan produksi tanpa konfirmasi	Apoteker
D29	Over/partial receipt dan toleransi	Exception dan approval	Purchasing
D30	Opname freeze atau snapshot	Pilih prosedur sebelum posting	Gudang
D31	Ecommerce stok fisik/virtual, pickup	Pool eksplisit; jangan double count	Ecommerce/gudang
D32	Double-entry dan recognition policy	Pisahkan cash receipt dan revenue; jangan klaim akuntansi final	Akunting
D33	Cabang penjual vs pelaksana paket	Simpan kedua cabang; alokasi laporan pending	Owner/akunting
D34	Pajak, rounding, nomor faktur	Konfigurasi setelah validasi	Akunting
D35	Detail payroll, absensi, cuti	Ikuti detailbisnis_hr.md setelah tersedia	HR
D36	Akses medis lintas cabang dan consent	Minimum necessary, deny default	Dokter/manajemen
D37	Retention/backup/RPO/RTO	Kebijakan sebelum produksi, uji restore	IT/manajemen
D38	KPI, status eligible dan cut-off	Label jelas, validasi silang laporan	Owner/finance
D39	Migrasi data dan nomor historis	Mapping dan reconciliation, tanpa destructive migration	IT/operasional
D40	Poli dan jenis layanan aktif	Jangan menyimpulkan UGD/umum/gigi aktif dari master	Manajemen/klinis


Setiap keputusan perlu tanggal, approver, bukti persetujuan, versi rule, tanggal efektif dan modul terdampak. Perubahan kebijakan tidak mengubah histori transaksi tanpa prosedur koreksi. Coding agent dapat mengerjakan fondasi dan fitur yang tidak tergantung keputusan yang masih terbuka; tidak mengarang default produksi.
26. Acceptance criteria dan UAT minimum
Semua data pengujian sintetis. Gunakan PostgreSQL/Redis nyata untuk integration dan concurrency test yang bergantung pada keduanya. Setiap kasus berisi precondition, aksi, hasil UI, hasil database/ledger dan audit. Berikut matriks minimum; blueprint lama berisi skenario pelengkap.
ID	Skenario	Hasil yang wajib dibuktikan
U01	Registrasi pasien baru	Satu patient dan satu visit dengan nomor unik
U02	Pasien lama di cabang lain	ID sama, branch visit benar, akses dibatasi
U03	Dua resepsionis mendaftar bersamaan	Nomor antrean unik, tidak race
U04	Kandidat duplikat dengan HP keluarga	Tidak auto merge atau menolak identitas sah
U05	Dokter ad-hoc di cabang berizin	Muncul di daftar aktual, master rutin tidak berubah
U06	Dokter aktif dua cabang bertabrakan	Ditolak atau diselesaikan secara eksplisit
U07	Panggil, recall, reconnect TV	Called berbeda dari in_examination; audio tidak duplikat tanpa recall
U08	TV cabang lain	Tidak menerima event yang tidak berizin
U09	Finalisasi SOAP lalu edit biasa	Ditolak; addendum mencatat histori
U10	Apotek membuka SOAP penuh	Ditolak jika hanya punya permission resep
U11	Treatment wajib consent	Start ditolak tanpa persetujuan
U12	Treatment wajib prepayment	Start ditolak sebelum gate lunas
U13	Treatment selesai dua kali	Satu konsumsi bahan/sesi/earning sesuai rule
U14	Kunjungan tanpa resep	Jalur apotek dilewati tanpa membuat task fiktif
U15	Penjualan langsung produk wajib resep	Ditolak tanpa resep valid
U16	Apotek mencoba serah sebelum bayar	Backend menolak meski request manual
U17	Charge dikirim ulang	Tidak membuat item invoice ganda
U18	Pembayaran gagal	Invoice tidak lunas, gate tidak terbuka
U19	Callback payment duplikat	Satu payment dan satu posting
U20	Callback nominal tidak cocok	Exception, tidak otomatis paid
U21	Split cash + transfer	Alokasi tepat; hanya cash masuk laci
U22	Cetak ulang struk	Nomor sama, tidak ada payment baru
U23	Close shift selisih	Expected/actual/difference tercatat
U24	Pembayaran tunai tanpa shift	Ditolak
U25	Tier reseller tepat di batas	Hanya satu tier sesuai rule disetujui
U26	Promo berakhir saat checkout	Revalidasi dan konfirmasi harga
U27	Dua pengguna kuota promo terakhir	Tidak melampaui kuota
U28	Dua kasir memakai saldo deposit terakhir	Hanya alokasi yang valid berhasil
U29	Pembelian paket dan tambahan	Entitlement dan item tambahan terpisah
U30	Dua treatment memakai sesi terakhir	Tidak negatif atau double redemption
U31	Reward replay dan self-referral	Tidak credit ganda; self-referral ditolak
U32	Reward cap 30% contoh	Penggunaan tidak melampaui rule dan saldo
U33	Refund reward sudah digunakan	Exception sesuai policy, tidak saldo negatif sembarang
U34	Komisi partial refund	Reversal teralokasi ke earning asli
U35	Komisi sudah dibayar	Correction entry, slip final tetap
U36	Refund tanpa retur fisik	Tidak menambah on_hand
U37	Dua refund bersamaan	Total refund tidak melebihi refundable
U38	Refund provider gagal	Status failed/pending yang tepat, tidak mengklaim selesai
U39	Refund setelah shift closed	Shift lama immutable, koreksi sesuai aturan
U40	Dua pembeli stok terakhir	Tidak oversell
U41	Batch expired	Tidak dapat dijual/dispense
U42	Transfer dispatch	Sumber berkurang, in_transit bertambah, tujuan belum bertambah
U43	Receive sebagian	Sisa in_transit dapat direkonsiliasi
U44	Receive retry	Tidak menambah stok dua kali
U45	Opname variance	Approval dan adjustment sekali
U46	PO receipt partial	Sisa PO outstanding, stok sesuai accepted qty
U47	Supplier invoice mismatch	Payment approval ditahan sesuai policy
U48	Racikan gagal QC (jika scope aktif)	Tidak eligible untuk penjualan
U49	Ecommerce payment terlambat setelah reserve expiry	Exception/refund, tidak oversell
U50	Deposit top-up dan redemption	Tidak terjadi double revenue/cash receipt
U51	Jurnal unbalanced (jika akuntansi aktif)	Posting ditolak
U52	Laporan rekap vs detail	Total sama pada scope dan definisi sama
U53	Cross-branch IDOR dengan UUID valid	Ditolak backend
U54	Export data tanpa permission	Ditolak request/download
U55	Akses foto medis URL langsung	Ditolak tanpa authorization
U56	Maker approve sendiri	Ditolak pada aksi yang memerlukan separation
U57	Soft delete master dan transaksi lama	Tidak selectable baru, histori tetap terbaca
U58	Restore master dengan unique conflict	Ditolak dan error jelas
U59	Reverb unauthorized subscription	Ditolak; tidak bocor payload
U60	Queue gagal/retry	Tidak menduplikasi efek bisnis
U61	Redis/Reverb offline	Data committed tetap benar, UI degraded jelas
U62	N+1 list 10 vs 100 record	Query count tidak tumbuh linear karena relasi
U63	Mobile 320/390/tablet/desktop	Tidak ada page overflow, aksi utama terjangkau
U64	Backup restore pada environment uji	Data dan attachment dapat dipulihkan dan diverifikasi
U65	Migrasi histori existing	Jumlah record, saldo, ledger dan mapping ID direkonsiliasi


27. Tahapan implementasi dan Definition of Done
P0 fondasi repository, UUID/FK/index, authentication, RBAC, branch scope, audit, validation, queue/Redis/Reverb, testing. P1 master dan clinical workflow, antrean TV, jadwal, rekam medis. P2 inventory minimum dan billing/payment/discount/deposit/package/reward/refund/commission yang diperlukan untuk transaksi end-to-end; inventory foundation harus siap sebelum penjualan produk live. P3 purchasing, transfer/opname, batch dan valuasi, racikan bila disetujui. P4 finance/accounting, HR, marketing dan ecommerce. P5 dashboard/KPI/reporting lanjutan, hardening, migration dan UAT. Urutan dapat disesuaikan berdasarkan dependency aktual, bukan menjalankan seluruh modul sekaligus tanpa verifikasi.

Selesai hanya jika aturan bisnis disetujui, form/table/card/chart reusable, API/authorization/branch scope bekerja, database constraints ada, transaksi dan idempotency benar, status machine teruji, audit tercatat, N+1/performance diverifikasi, mobile/tablet/desktop diuji, build dan tests lulus, dokumentasi sesuai implementasi, dan data pasien terlindungi. Jika ada fitur TBD, status harus pending/disabled dan dicatat; jangan dinyatakan production-ready. Dokumen teknis dan UI/UX tetap menjadi referensi pendamping, bukan alasan mengubah flow PDF.
BAGIAN II — Baseline detail bisnis pengguna [INPUT]
Bagian ini dipertahankan lengkap sebagai sumber penelusuran. Penamaan status, batas tier, kebijakan komisi, dan akses broad V/E/A yang berbeda dengan rancangan Bagian I harus divalidasi melalui register keputusan. Secara khusus, jangan mengeksekusi definisi Panggil = in_examination, tier yang overlap, atau akses administratif luas tanpa koreksi/approval. Pernyataan “business truth” dalam naskah asli adalah framing dokumen pengguna, bukan hasil verifikasi persetujuan client.
Detail Bisnis & Alur Operasional Lengkap — Rahmie Clinic
Sumber: public/pdf/Business Process Klinik.pdf, Referensi Gambar 1 (Diskon by Posisi Anggota), Gambar 2 (Role SDM), Gambar 3 (Menu Kasir Shift), serta konsep operasional Rahmie Clinic.
Catatan: Dokumen ini adalah spesifikasi bisnis matang (business truth) yang menghubungkan alur PDF resmi dengan kebutuhan operasional klinik kecantikan multi-cabang. Untuk sistem HR lanjutan, lihat dokumen terpisah [detailbisnis_hr.md](./detailbisnis_hr.md).

1. Alur Utama Konsultasi Klinik (BP-01: Pendaftaran → Dokter → Kasir → Apoteker)
Alur resmi mengikuti Business Process Klinik.pdf halaman 1 dengan standar operasional klinik kecantikan:
1.1 Pendaftaran & Monitor Antrean (Resepsionis + Display TV Poli)
1. Identifikasi Pasien: Resepsionis mencari pasien berdasarkan ID (PL-xxxxxx), Nama, No. HP, atau Tanggal Lahir untuk mencegah duplikasi data. Jika pasien baru, isi data identitas, Posisi Anggota (Umum, Anggota, Keluarga, Reseller), dan Perekomendasi (bila ada).
2. Pemilihan Cabang, Poli, & Dokter:
   - Cabang otomatis mengikuti cabang aktif tempat resepsionis bertugas (01 Cerme, 02 Duduk Sampeyan, 03 Giri-Kebomas, atau cabang baru dari Master Cabang).
   - Resepsionis memilih Poli / Tujuan (Poli Dokter Kecantikan, Poli Umum/Gigi, Ruang Perawatan/Facial, atau Apotek) dan Dokter/Pelaksana yang aktif pada hari tersebut.
   - Sistem menerbitkan Nomor Antrean Poli (mis. A-001, B-001) dengan status waiting.
3. Pemanggilan Pasien & Monitor Antrean (Seperti Rumah Sakit):
   - Di ruang praktik, dokter melihat daftar Pasien Belum Diperiksa.
   - Ketika dokter siap, dokter cukup klik tombol "Panggil Pasien".
   - Sistem mengirim sinyal real-time (WebSocket/Reverb) ke Layar Monitor Antrean (TV Display) di ruang tunggu cabang tersebut: menampilkan Nomor Antrean, Nama/Inisial Pasien (dengan masking privasi), Nama Poli/Ruangan, dan suara panggilan, serta menandai status in_examination.
   - Setelah dokter selesai memeriksa, layar/sistem mengarahkan rute pasien berikutnya:
     - Jika ada tindakan tanpa bayar di muka -> Ruang Tindakan -> Kasir.
     - Jika harus bayar dulu -> Kasir -> Apotek (ambil obat) / Ruang Tindakan.
1.2 Konsultasi, Rekam Medis, & Foto Before–After (Dokter)
1. Anamnesis & Keluhan: Dokter menginput keluhan utama (Subjective), riwayat alergi, dan riwayat perawatan sebelumnya.
2. Pemeriksaan Fisik & Kondisi Kulit: Input kondisi kulit (Objective), diagnosis (Assessment), dan rencana terapi (Plan).
3. Foto Before & After:
   - Dokter/perawat yang berwenang mengunggah Foto Before sebelum tindakan dan Foto After sesudah tindakan.
   - Disimpan pada Private Storage (tidak boleh diakses lewat URL publik bebas) dan hanya dapat dibuka oleh tenaga klinis berizin.
4. Input Daftar Tindakan & Resep:
   - Dokter memilih tindakan dari Master Tindakan (mis. Facial, Peeling, Laser, Skin Booster, Injeksi) -> masuk ke tagihan Kasir dan antrean pelaksanaan (Dokter/Perawat/Beauty Therapist).
   - Dokter menulis Daftar Resep (produk/racikan + dosis + aturan pakai) -> masuk ke Apotek untuk dicek stok & disiapkan tagihan resepnya.
   - Dokter klik Finalisasi Pemeriksaan sehingga rekam medis terkunci (koreksi selanjutnya hanya melalui addendum yang tercatat di audit log).
1.3 Pembayaran (Kasir) & Penyerahan (Apoteker)
1. Kasir menerima gabungan komponen tagihan dari Daftar Biaya Klinik & Tindakan (Dokter) dan Informasi Tagihan Resep (Apotek) pada kunjungan yang sama tanpa penagihan ganda.
2. Pelanggan membayar tagihan (Tunai, Transfer, QRIS, Kartu, Deposit/Paket, atau Saldo Anggota).
3. Kasir menerbitkan Bukti Pembayaran / Kwitansi dan sistem mengirim konfirmasi status Lunas (paid) ke Apotek.
4. Apoteker memverifikasi status lunas dan menyerahkan barang ke pelanggan (Hard Gate: sistem menolak penyerahan barang bila status pembayaran belum lunas).
2. Penjualan Langsung Tanpa Konsultasi (BP-02)
Untuk pelanggan yang datang hanya untuk membeli produk skincare/obat bebas tanpa konsultasi dokter:
1. Pelanggan datang ke Apotek / Kasir menyebutkan produk yang dibeli.
2. Petugas menginput Nama & No. HP Pelanggan (dicocokkan dengan master pasien untuk mencari histori & Posisi Anggota bila terdaftar).
3. Petugas mengecek ketersediaan stok (sistem memblokir penjualan bebas untuk produk bertanda wajib resep dokter).
4. Petugas membuat tagihan penjualan langsung -> pelanggan membayar di Kasir (bisa memakai Diskon Keseluruhan, Diskon Event, Diskon Anggota, atau Saldo Anggota) -> Apotek menyerahkan barang setelah status tagihan paid.
3. Master Jadwal Dokter & Fleksibilitas Lintas Cabang (Solusi Arsitektur)
Menjawab kebutuhan: "Jika ada Master Jadwal Dokter yang sudah ditentukan, tapi dokter tetap bisa fleksibel datang ke cabang mana saja":
Masalah Jika Hanya Mengandalkan Jadwal Statis
Jika sistem mengunci dokter hanya bisa dipilih di cabang sesuai jadwal rutinnya, maka saat Dokter A (yang jadwal rutinnya di Cerme) datang menggantikan atau melayani pasien di Duduk Sampeyan / Giri, resepsionis tidak bisa memilih Dokter A.
Solusi Matang: Dual-Layer Schedule (Master Rutin + Sesi Praktik Fleksibel)
1. Layer 1 — Master Jadwal Rutin (doctor_schedules):
   - Berisi pola jadwal mingguan standar: doctor_id, branch_id, poli_name, day_of_week (Senin–Minggu), start_time, end_time, is_active.
   - Digunakan resepsionis untuk booking/pendaftaran terjadwal jauh hari dan ditampilkan sebagai informasi jadwal praktik resmi klinik.
2. Layer 2 — Hak Lintas Cabang (user_branches) & Sesi Praktik Ad-Hoc (doctor_duty_sessions):
   - Akun dokter didaftarkan memiliki akses ke semua cabang yang diizinkan (01, 02, 03).
   - Saat dokter datang fleksibel ke cabang mana pun di luar jadwal rutinnya:
     - Opsi A (Mandiri oleh Dokter): Dokter login, memilih cabang tempat ia berada di topbar, lalu klik "Mulai Praktik di Cabang Ini" -> sistem membuat doctor_duty_sessions (type = ad_hoc, status active) untuk hari ini.
     - Opsi B (Oleh Resepsionis / Admin Cabang): Resepsionis klik "Tambah Dokter Jaga Hari Ini" dan memilih dokter tersebut.
   - Hasilnya: Daftar dokter yang muncul di form Pendaftaran Resepsionis dan Monitor Antrean TV adalah gabungan dari Master Jadwal Hari Ini + Sesi Ad-Hoc Aktif, tanpa merusak Master Jadwal Rutin mingguan!
4. Deposit Pasien, Paket Perawatan, & Tambahan di Luar Paket
1. Deposit Uang & Paket Perawatan (BKM):
   - Pasien dapat melakukan top-up deposit uang atau membeli Paket Treatment (mis. Paket Facial 5x, Paket Injeksi 85k).
   - Saldo uang (deposits.balance) dan sisa sesi paket (patient_packages.remaining_sessions) disimpan terpisah dan dilindungi lock transaksi agar tidak pernah minus.
2. Pemakaian Saat Kunjungan Berikutnya:
   - Saat pasien datang kembali untuk menggunakan paket/depositnya, resepsionis mendaftarkan kunjungan seperti biasa.
   - Dokter tetap memeriksa dan mengeksekusi tindakan paket (memotong 1 sesi paket saat tindakan selesai).
3. Fleksibilitas Produk/Resep di Luar Paket:
   - Jika dalam kunjungan yang sama dokter meresepkan obat tambahan atau pasien menambah produk/tindakan di luar paket depositnya, sistem tetap mengizinkan penagihan item tambahan tersebut ke Kasir sebagai tagihan terpisah atau selisih bayar pada invoice yang sama (item paket bernilai Rp 0 karena memotong sesi, sedangkan item tambahan ditagih normal).
5. Skema Diskon & Saldo Anggota / Rekomendasi (Gambar 1)
Berdasarkan Gambar 1 (Diskon by Posisi Anggota) dan konsep saldo rekomendasi:
5.1 Master Posisi Anggota & Aturan Potongan
Pada saat pendaftaran pasien baru/edit pasien, pasien dapat ditetapkan Posisi Anggota-nya:
1. Umum (tanpa potongan khusus anggota).
2. Reseller — Potongan berjenjang (tiering) berdasarkan Total Akumulasi/Nilai Order (per Produk: No / berlaku pada total belanja):
   - Rp 1 – Rp 750.000 → 0,00%
   - Rp 750.000 – Rp 2.000.000 → 25,00%
   - Rp 2.000.000 – Rp 5.000.000 → 27,50%
   - Rp 5.000.000 – Rp 10.000.000 → 30,00%
   - Rp 10.000.000 – Rp 20.000.000 → 32,50%
   - Rp 20.000.000 – Rp 30.000.000 → 35,00%
   - Rp 30.000.000 – Rp 50.000.000 → 37,50%
   - Rp 50.000.000 – Rp 100.000.000 → 40,00%
   - Rp 100.000.000 – Rp 200.000.000 → 40,00%
   - Rp 200.000.000 – Rp 10.000.000.000 → 40,00%
3. Anggota — Potongan nominal tetap Rp 5.000 (per Produk: Yes / dihitung per qty produk).
4. Keluarga — Potongan nominal tetap Rp 15.000 (per Produk: Yes / dihitung per qty produk).
5. Diskon Keseluruhan (Manual Kasir/Promo) & Diskon by Event Produk/Perawatan: Tetap tersedia di kasir dengan batas otorisasi role (mis. kasir maks 10%, di atas itu butuh PIN/approval Admin Cabang).
5.2 Mekanisme Saldo Anggota / Reward Rekomendasi
1. Perolehan Saldo (member_reward_ledger):
   - Ketika pasien yang terdaftar memiliki Perekomendasi (referred_by_patient_id) atau termasuk kategori anggota yang berhak atas cashback/potongan menjadi saldo:
   - Saat transaksi pasien lunas (paid) di kasir, sistem menghitung nilai potongan/reward sesuai aturan Posisi Anggota dan mengkreditkannya ke Saldo Anggota si perekomendasi (bukan sebelum lunas, agar tidak ada saldo fiktif dari transaksi batal).
2. Penggunaan Saldo Saat Pembayaran di Kasir (Konfigurasi Persentase Maksimal):
   - Di Master Pengaturan Promo/Anggota, admin dapat mengatur Persentase Maksimal Pemakaian Saldo per transaksi (misal: maksimal 30% atau 50% atau 100% dari Total Belanja).
   - Saat anggota tersebut melakukan pembayaran di kasir, kasir dapat memilih "Gunakan Saldo Anggota": sistem otomatis menghitung batas maksimal MAX_USE = min(saldo_anggota, total_belanja * max_percent / 100), atau kasir dapat menginput persentase/nominal pemakaian selama tidak melebihi batas setting tersebut.
6. Sistem Kasir (Gambar 3) & Keuangan
Mengadopsi struktur menu Gambar 3 (3. Cashier) ke dalam Web POS Terintegrasi:
1. Open Cashier (Shift): Kasir wajib membuka shift setiap mulai bertugas dengan menginput Modal Awal Kas (opening_cash) dan cabang aktif. Tanpa shift terbuka, transaksi pembayaran tunai diblokir.
2. Cashier (Layar POS):
   - Memanggil tagihan dari Antrean Kunjungan Dokter, Antrean Apotek, atau Penjualan Langsung.
   - Mendukung metode: Tunai (hitung kembalian), QRIS, Transfer Bank, Kartu Debit/Kredit, Deposit/Paket, Saldo Anggota, serta Split Payment.
   - Cetak Kwitansi Pembayaran dan otomatis memberi sinyal Lunas ke Apotek.
3. Close Cashier (Shift): Di akhir shift, kasir menghitung uang fisik laci (actual_cash), sistem membandingkan dengan expected_cash (modal awal + total tunai masuk - refund tunai), mencatat selisih & alasan.
4. List Open Close Cashier: Daftar riwayat seluruh shift kasir (siapa yang buka/tutup, jam, modal, total transaksi, dan selisih) untuk diaudit oleh Keuangan / Admin Cabang / Owner.
5. Keuangan (Pendapatan, Biaya, Rekonsiliasi):
   - Pemasukan POS otomatis masuk ke rekap kasir & rekonsiliasi bank (tidak diinput ulang sebagai Pendapatan manual agar omzet tidak ganda).
   - Menu Pendapatan dipakai untuk pemasukan non-POS; menu Biaya dipakai untuk pengeluaran operasional cabang.
7. Komisi Perawat / Beauty Therapist yang Merekomendasikan Produk
1. Pencatatan Rekomendasi:
   - Pada saat Dokter membuat resep/order, atau saat Apoteker/Kasir menginput penjualan langsung, terdapat field opsional "Direkomendasikan Oleh (Perawat / Therapist / Konsultan)" (recommended_by_employee_id).
2. Perhitungan Komisi Otomatis:
   - Aturan persentase/nominal komisi produk diatur di master (bisa per kategori produk atau per produk).
   - Saat invoice berstatus paid, sistem otomatis mencatat entri komisi berstatus earned pada tabel commissions untuk perawat/therapist tersebut.
   - Jika terjadi Refund / Void, sistem otomatis membuat entri koreksi/clawback komisi (reversed) agar komisi tidak dibayarkan untuk transaksi batal.
8. Persediaan, Pembelian, Penerimaan, & Laporan Lengkap (BP-03)
1. Master & Stok:
   - Kategori Produk (14 kategori existing: BC, RC, PK, BD, SB, OB, CR, LT, KS, CI, LL, SR, MC, RT), Gudang, Pemasok, Produk (SKU, satuan, harga beli/jual, stok minimum, batch & expiry).
   - Stok Produk: Pemisahan on_hand, reserved, in_transit, quarantined (rusak/expired).
2. Pembelian & Penerimaan:
   - Gudang Pusat cek stok minimum -> buat Purchase Order (PO) ke Pemasok -> Vendor kirim barang -> Gudang Pusat catat Penerimaan Barang (BTB) beserta nomor batch & tanggal kedaluwarsa -> stok pusat bertambah.
3. Mutasi Produk (BKB) & Stock Opname (STO):
   - Mutasi dari Gudang Pusat ke Gudang Cabang / Apotek / Alokasi Ecommerce melalui status dispatched (in_transit) -> received di tujuan.
   - Stock Opname (STO) per gudang dengan Maker-Checker Approval sebelum memposting penyesuaian (ADJ).
4. Laporan Lengkap:
   - Laporan Penjualan Apotek (Rekap per User/Cabang & Detail per Produk).
   - Laporan Perawatan / Tindakan (Rekap per Layanan, Dokter, Perawat/Therapist).
   - Laporan Kasir & Shift (List Open Close Cashier, per Metode Pembayaran, Diskon, Void/Refund).
   - Laporan Komisi Perawat/Therapist & Dokter.
   - Laporan Persediaan (Kartu Stok, Stok Minim, Mendekati Expired, Mutasi, Opname, Nilai Stok).
   - Laporan Keuangan (Deposit, Pendapatan, Biaya, Rekonsiliasi, Perbandingan Cabang).
9. Pemecahan Menu & Hak Akses per Role (Dapat Di-Setting)
Seluruh menu dan sub-menu dikontrol dari database (roles, permissions, role_permissions) sehingga admin/owner dapat mengatur hak akses tiap role tanpa ubah kode. Berikut pemetaan standar untuk seluruh role pada Gambar 2 + role manajemen:
Menu / Submenu	Super Admin / Owner	Admin Cabang	Resepsionis	Dokter	Perawat / Therapist	Apoteker	Kasir	Keuangan / Akunting	Gudang / Admin Gudang	Admin Ecommerce	HR	Data Entry / Operator	IT Admin
Dashboard	V (All)	V (Cab)	V	V	V	V	V	V	V	V	V	V	V
Pendaftaran & Monitor Antrean	V	V/E	E	V (Panggil)	V	—	—	—	—	—	—	E (Izin)	—
Data Pasien & Posisi Anggota	V	V	E	V	V	V	V	V	—	V	—	E (Izin)	—
Pemeriksaan, Rekam Medis, Foto Before/After	— (Privasi)	—	—	E	V/E (Terbatas)	V (Resep)	—	—	—	—	—	—	—
Tindakan / Treatment	V	V	V	E	E	—	—	—	—	—	—	—	—
Apotek (Resep, Penjualan Langsung, Serah Barang)	V	V	—	—	—	E	V	—	—	—	—	—	—
Kasir / POS (Open/Close Shift, Cashier, List Shift)	V	V/A	—	—	—	—	E	V/A	—	—	—	—	—
Keuangan (Deposit, Paket, Pendapatan, Biaya)	V/A	V	V (Saldo)	—	—	—	E (Pakai)	E/A	—	—	—	—	—
Persediaan (Stok, Opname, Mutasi, Kategori, Gudang, Pemasok, Pembelian)	V	V	—	—	—	E (Apotek)	—	V	E/A	E (Alokasi)	—	E (Izin)	—
Promo & Diskon Anggota	E/A	V	—	—	—	—	V	V	—	E (Izin)	—	—	—
Ecommerce CMS	V	—	—	—	—	—	—	—	—	E	—	—	—
Laporan & Unduh	V/E	V/E	—	V (Tindakan)	V (Komisi)	V (Apotek)	V (Shift)	V/E	V (Stok)	V (Online)	V (SDM)	—	—
SDM (User, Role, Jadwal, Cabang)	E	V (Cab)	—	—	—	—	—	—	—	—	E	—	E
Pengaturan & Audit Log	E	V	—	—	—	—	—	E (Keu)	—	—	—	—	E


Keterangan: E = Eksekusi/CRUD, V = Lihat, A = Approval (Maker-Checker), — = Tidak tampil & ditolak di server (403 Forbidden).

BAGIAN III — Blueprint awal dan inventaris fitur [REFERENSI HISTORIS]
Blueprint awal dipertahankan agar cakupan semua screenshot, modul, dan fitur tidak hilang. Bagian I memperinci atau mengoreksi rancangan yang masih ambigu; angka pada screenshot bukan data seed. Istilah atau nama tabel yang berbeda perlu dimapping, bukan dibuat rangkap.
Blueprint Sistem Informasi Manajemen Klinik Kecantikan
Referensi: Rahmie Clinic | Versi dokumen: 1.0 | Tanggal: 3 Desember 2026
Jenis: Business Requirements & Functional Specification awal
Pembaca: Owner, business analyst, UI/UX designer, developer, QA, dan tim operasional.
1. Tujuan dan batasan dokumen
Membangun sistem administrasi klinik kecantikan multi-cabang yang menghubungkan registrasi pasien, pemeriksaan dokter, tindakan, resep, penjualan apotek, pembayaran, penyerahan barang, pengadaan dan distribusi stok, keuangan, SDM, promosi, ecommerce, serta pelaporan.

Dokumen ini menggunakan 20 screenshot sistem existing dan PDF Business Process Klinik (3 halaman). Flowchart PDF merupakan acuan proses internal dan tidak perlu ditampilkan pada dashboard admin. Dashboard menampilkan KPI, antrean, pekerjaan yang harus ditindaklanjuti, dan ringkasan aktivitas sesuai role.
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