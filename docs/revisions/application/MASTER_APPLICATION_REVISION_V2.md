MASTER APPLICATION REVISION — SISTEM MANAJEMEN KLINIK
Bug setelah login & modul Dokter | QA remediation | 17 Desember 2026
Status: Instruksi eksekusi revisi; bukan bukti bahwa perbaikan telah dilakukan.
Sumber: Dokumen QA Markdown yang ditempel (1)(5).md — A-01 s.d. A-26 dan D-01 s.d. D-10.
Target: Memperbaiki keseluruhan 36 temuan berdasarkan kode dan skema database aktual, tanpa membangun ulang aplikasi maupun menghilangkan data historis.
1. Role dan mandat coding agent
Bertindak sebagai Principal Software Architect, Senior Laravel Engineer, Senior React/Inertia Engineer, PostgreSQL DBA, QA Automation Engineer, Application Security Engineer, UI/UX Engineer dan analis alur klinik.

Anda bertanggung jawab melakukan audit, reproduksi, analisis penyebab utama, implementasi, regression test dan dokumentasi, bukan sekadar memberi saran, menghasilkan contoh kode, atau menyatakan perbaikan selesai tanpa bukti. Berjalan langsung pada repository aktif.

Gunakan arsitektur, komponen, convention, permission, business service dan stack repository yang sudah ada. Jika repository memakai Laravel PHP, Inertia.js, React, TypeScript/JavaScript, Tailwind CSS, shadcn/ui, PostgreSQL dan Redis, pertahankan stack tersebut. Jangan memaksakan teknologi baru atau mengonversi file hanya untuk menyesuaikan preferensi. Baca AGENTS.md, README, master prompt, skills yang benar-benar tersedia dan aturan repository sebelum mengubah kode. Jika terdapat konflik kebutuhan bisnis, catat dan minta keputusan pada bagian yang berdampak; lanjutkan perbaikan independen yang aman.
2. Aturan non-negotiable
- Audit kode aktual: routes, middleware, policies/gates, FormRequest, controllers, actions/services, model, migrations, casts, enums, database constraints, scopes tenant/company/cabang/gudang, frontend form, flash/error handling, jobs, laporan dan tests.
- Jangan menjalankan migrate:fresh, migrate:refresh, db:wipe, TRUNCATE, DROP data produksi atau seeding destruktif. Jangan menghapus data klinis, transaksi, nomor dokumen, file upload, audit trail, atau perubahan pengguna yang sudah ada.
- Jangan melakukan deploy, rotasi kredensial produksi, perubahan akses klinis global, bulk koreksi historis, atau migrasi production tanpa persetujuan. Siapkan backup, preflight, rehearsal staging dan rollback plan. Jangan menggunakan data pasien asli untuk testing atau mencetak NIK/rekam medis/kredensial ke log.
- Semua validasi bisnis dan otorisasi wajib server-side; UI hanyalah lapisan pengalaman pengguna. Gunakan error bag Inertia sesuai protokol aktual, bukan memalsukan success atau mengubah semua error menjadi 200.
- Terapkan transaction untuk state changes yang saling berkaitan, unique constraint yang sesuai scope, concurrency control/locking saat stok, kas, nomor dokumen, booking, finalisasi dan komisi berubah. Validasi ulang kondisi persisten dalam transaksi. Tangani race condition dengan pesan yang dapat dipahami.
- Jangan memperbaiki query kosong dengan menghapus tenant scope atau membocorkan data lintas cabang. Jangan menonaktifkan middleware/policy demi menghilangkan 403.
- Jangan mengubah nilai tidak valid diam-diam; pertahankan input pengguna ketika gagal, berikan pesan bahasa Indonesia yang jelas, hindari duplikasi saat retry.
- Jangan hardcode ID tenant, cabang, gudang, dokter, harga, status atau contoh data QA sebagai logika produksi. Gunakan enum/master/policy aktual.
- Jangan menganggap seluruh record lama salah. Audit dan keluarkan laporan anomali teranonimkan untuk persetujuan remediasi terpisah. Jangan mengubah riwayat klinis final secara langsung.
- Pertahankan desain aplikasi, navigasi dan alur bisnis yang tidak terdampak; gunakan design system existing, tidak mendesain ulang seluruh aplikasi.
- Setiap temuan memiliki bukti reproduksi, root cause, file perubahan, automated test positif/negatif, serta acceptance criteria. Jangan menggunakan workaround UI untuk menyembunyikan bug backend.
3. Prioritas pengerjaan
Severity	Jumlah	ID
Kritis / P0	4	A-01, A-02, D-01, D-02
Tinggi / P1	9	A-03–A-09, D-03–D-04
Sedang / P2	15	A-10–A-20, D-05–D-08
Rendah / P3	8	A-21–A-26, D-09–D-10
D-07 berseverity asli Sedang, tetapi dapat dijadwalkan lebih awal karena dependensi keselamatan klinis. Gunakan severity asli pada tracker.

Urutan implementasi:
1. Baseline test, pemetaan role dan tenant scope, A-01/A-10/A-11.
2. Inventory PO → LPB → stok, A-02/A-03/A-17/A-21.
3. Clinical safety D-01/D-02/D-03/D-04, diikuti D-05/D-07; audit izin A-09/D-06/D-10 bersama.
4. Validasi pasien/booking/jadwal/SDM A-04/A-06/A-12/A-13/A-26.
5. Harga, promo, kasir dan keuangan A-05/A-07/A-08/A-14/A-15/A-16/A-19/A-20/A-22/A-23.
6. CMS security A-18 (boleh dipercepat jika terpapar publik), UI A-24/A-25/D-09 serta regression seluruh modul.
4. Revisi aplikasi setelah login (A-01–A-26)
A-01 — Kritis | False success pada kegagalan server
- Reproduksi supplier kode duplikat, PO dan form lain. Telusuri exception handler, Inertia response/redirect, toast dan callback onSuccess/onError/onFinish.
- HTTP 500 yang sebenarnya tetap gagal; tampilkan UI error aman tanpa stack trace. Business validation yang diketahui harus menghasilkan field errors/flash error, bukan 500 atau flash sukses. Flash sukses hanya setelah perubahan benar-benar committed. Jangan hanya mengandalkan nama page.component atau callback onSuccess; pastikan kontrak hasil backend benar.
- Lulus: duplikat/invalid gagal dengan pesan dan tetap di form; error server tidak menghasilkan toast sukses atau redirect ke list seolah berhasil; submit valid tersimpan tepat satu kali dan menghasilkan satu toast sukses.
A-02 — Kritis | Rantai PO → LPB → stok terputus
- Audit relasi company/cabang/gudang, gudang aktif, permission, scope, session branch dan warehouse picker di PO, Stok Gudang, Stok Masuk, Alokasi E-commerce. Pastikan pilihan hanya yang sah.
- Trace pembuatan PO dan pembentukan LPB: item, SKU, quantity, harga, satuan, batch/expiry bila berlaku, referensi PO dan gudang harus konsisten. Implementasikan penerimaan parsial bila sudah didukung; jangan mengasumsikan skema baru.
- Approval LPB harus memvalidasi status, kuantitas diterima/toleransi resmi, gudang dan produk, lalu membuat inventory ledger dan update balance atomik. Idempotent: double-click/retry tidak membuat stok ganda. Rollback menyeluruh jika gagal. Dokumen lama LPB kosong dianalisis, bukan diisi tanpa verifikasi.
- Lulus: gudang sah muncul; PO dapat dibuat lewat UI; LPB mengambil item yang tepat; approval menambah stok hanya sekali sebesar penerimaan aktual, tercermin pada laporan dan ledger; kegagalan tidak menyisakan stok parsial.
A-03 — Tinggi | Dokumen tampak kosong meskipun tersedia
- Sinkronkan scope query daftar, count, summary, filters, pagination dan laporan untuk PO, stok gudang, opname, penjualan langsung, mutasi dan alokasi e-commerce. Telusuri relasi, soft delete, status, periode dan active branch.
- Gunakan fixture yang mewakili QA (75 unit, 4 PO di LPB, 5 bill), bukan hardcode angka.
- Lulus: data sah muncul pada list dan ringkasan sesuai definisi/filter yang sama; pengguna cabang lain tidak dapat mengaksesnya; kosong hanya jika memang tidak ada data untuk scope tersebut.
A-04 — Tinggi | Validasi master pasien
- NIK jika diisi harus persis 16 digit, simpan sebagai string dan unik per company sesuai aturan bisnis; abaikan record sendiri saat update. Verifikasi kebijakan pasien tanpa NIK dan soft-deleted record sebelum membuat constraint. Phone hanya format yang disetujui (termasuk kode negara bila berlaku); email valid; tanggal lahir nyata, bukan masa depan, sesuai batas QA (setelah 1900-01-01) dengan kebijakan pengecualian yang jelas. Gender dan member_position harus mengikuti master/enum yang sah.
- Tolak invalid date seperti 31 Februari dan unknown enum; jangan normalisasi diam-diam.
- Lulus: duplikat, NIK pendek/huruf, HP huruf, email salah, 1800/2030 pada konteks QA, tanggal mustahil, gender XYZ dan posisi tidak dikenal ditolak. Pasien valid dan update tanpa perubahan NIK tetap bekerja.
A-05 — Tinggi | Diskon event dan invoice nominal nol
- Tipe hanya percent/nominal, nilai persen 0–100, nominal 0 sampai harga target; unique promo+target sesuai scope. Validasi juga perhitungan final server-side saat harga berubah dan aturan stacking promo yang disetujui.
- Tagihan sah bernilai nol (misalnya promo 100%) harus bisa ditutup secara benar tanpa payment tunai fiktif, dengan audit dan status yang sesuai. Jangan otomatis menutup invoice Rp 0 akibat bug harga.
- Lulus: 150%, negatif, nominal melebihi harga, tipe liar dan duplikat ditolak; invoice valid Rp 0 tidak macet, tidak membuat kas/komisi ganda; invoice normal tetap dibayar seperti biasa.
A-06 — Tinggi | Pergeseran waktu booking -7 jam
- Tetapkan kontrak timezone aplikasi dan cabang; gunakan Asia/Jakarta jika memang WIB. Audit APP_TIMEZONE/config, storage UTC atau tipe DB aktual, serialization, scheduler, query periode, date picker, default time dan format tampilan. Parse input lokal sebagai waktu cabang; konversikan tepat satu kali jika penyimpanan UTC. Jangan gunakan toISOString untuk mengisi waktu lokal.
- Audit data historis terlebih dahulu; jangan menambah 7 jam ke semua row.
- Lulus: fixture 16-12-2026 10:00 WIB tampil kembali 10:00 WIB, 03:00 WIB tidak menjadi hari sebelumnya; default jam lokal, re-open/edit dan dashboard konsisten, termasuk batas tengah malam.
A-07 — Tinggi | Harga/tarif negatif atau nol
- Harga beli non-negatif; harga jual dan tarif wajib angka dengan nilai positif kecuali kategori gratis yang eksplisit disetujui. Field kosong tidak menjadi 0. Validasi precision, skala dan max sesuai kolom DB; hitung margin aman bila pembagi nol. Peringatkan bila harga jual di bawah harga beli dan ikuti kebijakan otorisasi yang sudah ada.
- Lulus: negatif, kosong dan nol yang tidak diizinkan ditolak; harga valid dan laporan margin tetap benar.
A-08 — Tinggi | Tutup shift dengan selisih tanpa alasan
- Hitung expected_cash di backend dari transaksi sah; bandingkan dengan actual_cash menggunakan representasi uang yang tepat. Wajibkan variance_reason yang bermakna jika berbeda, termasuk lebih/kurang; simpan expected, actual, variance, alasan, aktor dan waktu dalam audit shift.
- Lulus: expected Rp491.000 dan actual Rp400.000 tanpa alasan ditolak; dengan alasan yang sah tersimpan selisih -Rp91.000. Shift seimbang dapat ditutup sesuai kebijakan; double submit aman.
A-09 — Tinggi | Super Admin & antrean dokter
- Audit permission matrix, /clinical/queue, menu, guard dan tenant context. Konfirmasi apakah Super Admin boleh melihat antrean, mengelola operasional atau melakukan pemeriksaan. Hak baca/monitor berbeda dengan hak membuat/finalisasi rekam medis.
- Berikan permission minimum yang memang disetujui; dokumentasikan pembatasan yang disengaja. Jangan memakai Gate::before blanket untuk menembus batas data atau mengambil alih identitas dokter.
- Lulus: Admin yang diberi hak dapat mengakses menu dan antrean yang sesuai; Admin tanpa kewenangan klinis tidak dapat melakukan tindakan dokter; pengguna di luar scope tetap ditolak.
A-10 — Sedang | Duplikat/foreign key palsu/overflow → HTTP 500
- Audit unique untuk supplier, SKU produk, kode tindakan/cabang/karyawan; exists dan scope untuk kategori/konsultan; max numerik sesuai precision DB; email valid. Terapkan FormRequest/application validation pada create/update, constraint database dan mapping race duplicate ke field error.
- Lulus: input tersebut ditolak sebagai kesalahan yang dapat diperbaiki, bukan 500 atau false toast; ID valid antar tenant tidak otomatis sah.
A-11 — Sedang | Pesan validasi tidak informatif
- Lokalisasi lang/id/validation.php dan nama atribut, enum tampilan, custom rules. Kegagalan bisnis seperti stok tidak cukup, qty salah, nominal 0 atau gudang sama dikembalikan melalui pola error bag/flash yang tepat; jangan mengubah autentikasi/otorisasi atau HTTP error asli menjadi sukses.
- Lulus: pengguna melihat alasan spesifik dalam bahasa Indonesia dekat input atau alert, input dipertahankan, stack trace tidak terbuka.
A-12 — Sedang | Pendaftaran/booking duplikat dan pasien sampah
- Cek kunjungan aktif pasien pada hari/cabang dan jenis layanan sesuai kebijakan, termasuk submit concurrent. Izinkan kunjungan ulang yang sah dan dokumentasikan pengecualian; jangan melarang semua kunjungan pada hari yang sama secara buta.
- Jika tanpa patient_id, wajib nama yang tidak kosong, prosedur pencocokan pasien dan aturan pembuatan nomor PL; hindari placeholder otomatis "Pasien Baru"/"Pasien Booking". Purpose/source harus dari enum/master. Matching tidak boleh otomatis menggabungkan pasien berbeda.
- Lulus: percobaan duplikasi kunjungan aktif ditolak/diarahkan ke kunjungan existing, nama kosong dan purpose/source palsu gagal; pendaftaran baru sah tidak membuat master ganda saat retry.
A-13 — Sedang | Jadwal dan booking bentrok
- Format jam H:i valid, selesai > mulai bila jadwal satu hari; aturan shift lintas hari harus eksplisit. Deteksi overlap dokter berdasarkan waktu mulai/akhir, tanggal, kapasitas/slot, status aktif, cabang dan kebijakan dokter lintas cabang. Booking baru tidak boleh masa lalu; edit historis mengikuti otorisasi yang sah. Gunakan timezone A-06 dan penguncian yang tepat.
- Lulus: 25:61, selesai sebelum mulai, overlap terlarang, booking dokter pada slot yang sama dan booking tahun 2020 pada konteks QA ditolak. Slot berdampingan dan booking sah bekerja.
A-14 — Sedang | Identitas pelanggan walk-in hilang
- Pastikan customer_name/phone dari order apotek diteruskan secara sah ke invoice atau relasi sumber. Pertimbangkan snapshot identitas saat transaksi agar histori konsisten; bekali fallback untuk data lama tanpa membuat identitas palsu.
- Lulus: fixture "QA-TEST Pembeli Walkin" tampil konsisten pada kasir, laporan transaksi dan laporan apotek; nomor HP terlihat hanya bagi role yang berhak.
A-15 — Sedang | Nomor dokumen terpakai oleh transaksi gagal
- Audit generator invoice/pembayaran/nomor terkait. Lakukan validasi sebelum alokasi; bila bisnis benar-benar membutuhkan nomor tanpa gap akibat rollback, gunakan counter transaksional terkunci dengan scope yang disetujui, bukan mengasumsikan PostgreSQL sequence akan rollback. Pastikan unique constraint dan concurrency safety.
- Jangan menomori ulang dokumen historis atau menggunakan ulang nomor yang sudah diterbitkan/dibatalkan. Catat void/cancel dan gap lama; konfirmasi persyaratan penomoran resmi.
- Lulus: validasi gagal sebelum penerbitan tidak menghabiskan nomor; transaksi sukses paralel tidak duplikat; rollback dan void ditangani sesuai kebijakan audit.
A-16 — Sedang | Ringkasan dashboard/keuangan tidak konsisten
- Definisikan sumber angka, periode/tanggal transaksi, timezone, scope, status approved/paid/pending, jenis pendapatan, refund/void serta perbedaan total pasien unik dan total kunjungan. Satukan reusable query/service bila tepat; jangan menampilkan kedua metrik sebagai hal yang sama.
- Entri masa depan tidak masuk periode saat ini dan ditolak untuk transaksi aktual, tetapi jadwal/forecast yang sah tidak boleh rusak.
- Lulus: dataset QA pendapatan non-POS dengan entri 2030 tidak ikut bulan ini; biaya pending terpisah dari approved; total pasien unik dan kunjungan masing-masing diberi label dan angka yang cocok dengan laporan.
A-17 — Sedang | Mutasi/alokasi e-commerce melebihi stok
- Validasi available stock (on hand dikurangi reservasi sesuai domain), gudang sumber/tujuan dan kuantitas pada create/update sesuai aturan draft, serta ulangi secara atomik pada approval/reservasi. Pastikan ledger konsisten. Draft yang sah terlihat dalam list A-03 dan statusnya jelas.
- Lulus: permintaan 999 unit saat tersedia 25 ditolak disertai informasi stok; dua permintaan bersamaan tidak menghabiskan stok yang sama; mutasi/alokasi sah muncul pada list.
A-18 — Sedang | CMS: URL berbahaya, slug ganda dan XSS
- Validasi skema URL eksternal (HTTPS sesuai QA), tolak javascript/data berbahaya dan obfuscation. Validasi content_type melalui allowlist, slug unik pada scope situs/company dan konflik update. Terapkan escaping default serta sanitizer HTML allowlist pada konten rich text, termasuk data legacy saat render, tanpa merusak rich text yang sah.
- Jika backend mengambil URL dari luar, audit SSRF secara terpisah. CSP dapat menjadi defense-in-depth, bukan pengganti sanitasi.
- Lulus: URL javascript, HTML script/event handler, jenis konten palsu dan slug ganda ditolak atau disanitasi sesuai kontrak; tidak ada eksekusi script di storefront; tautan dan konten sah tetap tampil. Uji dengan fixture inert dan tanpa data nyata.
A-19 — Sedang | Nilai invalid berubah diam-diam
- Tolak TOP negatif, minimum stok negatif, durasi tindakan nol/tidak sah, tanggal biaya mustahil (mis. 2026-13-45), email/telepon supplier yang tidak valid. Gunakan parser kalender ketat dan batas domain; cek casting/default/clamp frontend dan backend.
- Lulus: kesalahan memunculkan pesan validasi; input tidak diam-diam diubah menjadi 0/5 menit/tanggal lain; tanggal dan nilai valid tersimpan persis sesuai kontrak.
A-20 — Sedang | Periode event terbalik
- Validasi end_at > start_at sesuai granularitas dan timezone; bila event satu hari diperbolehkan, representasikan periode secara konsisten dan konfirmasi aturan yang berlaku. Aktivasi promo mengikuti range/status yang sah.
- Lulus: 31 Des sampai 1 Des ditolak; event valid aktif hanya pada rentang semestinya.
A-21 — Rendah | Kalkulasi PO qty nol, diskon dan expired
- Ganti fallback qty || 1 yang menghasilkan subtotal palsu; qty nol tidak boleh diperlakukan sebagai 1. Validasi qty positif, diskon 0–100 dengan pesan (tanpa silent clamp), expiry tidak lampau untuk penerimaan baru bila batch/produk membutuhkan expiry. Samakan kalkulasi UI dan server, termasuk rounding.
- Lulus: qty nol menunjukkan subtotal yang sesuai tetapi tidak dapat disubmit; 150% dan expiry lampau yang tidak sah ditolak; subtotal, total dan server match.
A-22 — Rendah | Harga satuan penjualan langsung seolah editable
- Harga master yang mengikat harus read-only dengan format Rp yang jelas. Jika bisnis mengizinkan perubahan harga, gunakan jalur diskon/override resmi dengan permission dan audit; backend tetap menjadi sumber harga.
- Lulus: kasir tidak mendapat kesan harga modifikasi UI akan tersimpan; tampering payload tidak dapat mengubah harga tanpa izin.
A-23 — Rendah | Referensi pembayaran non-tunai
- Wajibkan reference_no untuk transfer/QRIS/EDC manual, atau referensi resmi dari integrasi payment provider yang setara; validasi format sesuai metode. Jangan mewajibkannya untuk tunai. Hindari auto-generate referensi bank palsu.
- Lulus: metode non-tunai tanpa referensi sah ditolak; metode tunai dan transaksi berreferensi bekerja; nomor tercatat untuk rekonsiliasi.
A-24 — Rendah | Aksesibilitas dan bahasa
- Hubungkan label/input dengan htmlFor/id unik, aria-describedby untuk error, accessible name pada tombol/Qty. Terjemahkan status scheduled/waiting, tujuan Doctor, sumber Online (sesuai istilah produk) dan Open Cashier (Shift). Pertahankan kode enum backend.
- Lulus: form supplier/produk dapat dinavigasi keyboard, label terbaca, pesan dan status berbahasa Indonesia konsisten.
A-25 — Rendah | Layout pada lebar sekitar 800px
- Perbaiki grid PO agar Qty dan Expired tidak terpotong; tabel kasir dengan overflow horizontal yang disengaja atau layout responsif, tombol Detail tetap dapat dijangkau. Gunakan komponen nominal existing, pemisah ribuan id-ID, field numerik asli untuk payload.
- Lulus: audit viewport 800px dan ukuran mobile/tablet/desktop yang relevan; tidak ada overflow halaman tak disengaja atau kontrol yang tidak dapat diakses; format Rp konsisten.
A-26 — Rendah | Nomor panjang, dropdown dokter dan payload pasien
- Pisahkan internal UUID dari display/business number pendek dan unik; rancang scope/format berdasarkan convention existing, gunakan counter aman bila perlu. Jangan mengganti PK/nomor referensi historis atau memutus integrasi.
- Pilihan dokter/pelaksana harus berdasarkan role/kompetensi, jadwal dan cabang sesuai konteks, bukan semua user termasuk Admin Klinik.
- Ganti pengiriman seluruh master pasien ke browser dengan pencarian server-side terotorisasi, debounced, pagination/limit, minimum karakter yang sesuai, minimal fields; hindari NIK/rekam medis mentah, tambahkan indexing berdasarkan query nyata.
- Lulus: nomor baru mudah dibacakan tanpa bentrok; ID lama tetap berfungsi; hanya dokter/pelaksana eligible muncul; network payload tidak membawa seluruh data pasien dan pencarian cepat pada dataset besar.
5. Revisi modul Dokter (D-01–D-10)
D-01 — Kritis | Rekam medis kosong bisa difinalisasi
- Terapkan state machine draft → finalized → mekanisme addendum yang sudah berlaku. Finalisasi hanya untuk aktor berwenang, record dan kunjungan yang benar; cek minimum keluhan utama dan diagnosis (ICD-10 atau teks sesuai aturan klinik), serta field lain yang diwajibkan berdasarkan workflow yang disetujui.
- Finalisasi server-side dilarang jika belum lengkap; UI tampilkan ringkasan, warning bahwa record dikunci, dan konfirmasi eksplisit. Draft tetap dapat disimpan tidak lengkap. Pastikan konkurensi edit/finalisasi tidak merusak record. Hindari menghapus atau membuka paksa riwayat final.
- Lulus: kondisi PDK001/PDK002 dengan keluhan/diagnosis kosong ditolak; cancel dialog tidak mengubah status; valid dan terkonfirmasi mengunci record dengan aktor/waktu; perubahan berikutnya mengikuti addendum berjejak audit.
- Validasi kepatuhan regulasi dan standar dokumentasi harus ditinjau penanggung jawab klinik; jangan menganggap lulus tes teknis berarti sudah memenuhi semua regulasi.
D-02 — Kritis | Resep tidak lengkap dikirim ke apotek
- Bedakan draft, final/kirim dan status penerimaan apotek sesuai model. Buat checklist kelengkapan berbasis tipe racikan/nonracikan: nama obat/racikan, dosis, frekuensi, signa, route bila diwajibkan, bahan racikan beserta detail kuantitas/satuan yang diperlukan. Backend memvalidasi ulang seluruh item sebelum finalisasi/pengiriman; status panel memakai hasil aturan yang sama.
- Beri peringatan nyata bila qty resep melebihi stok; jangan mengubah resep atau dosis otomatis, jangan memotong qty diam-diam. Kebijakan resep stok kurang (boleh diresepkan, obat luar, substitusi atau blocker) harus diputuskan klinik/apotek; dispensing tidak boleh mengurangi stok di luar aturan.
- Lulus: racikan tanpa nama/bahan, obat tanpa dosis dan item belum lengkap tidak terkirim; qty 999 dengan stok 25 memunculkan warning dan mengikuti kebijakan resmi; resep sah terkirim tepat sekali; apotek melihat detail lengkap tanpa data parsial.
D-03 — Tinggi | Status alergi belum dikaji dinyatakan aman
- Sediakan status eksplisit: Belum dikaji, Tidak ada alergi yang diketahui (setelah kaji), Alergi diketahui (rincian yang diperlukan). Default data baru dan unknown historis adalah Belum dikaji, bukan Aman.
- Rekam aktor/waktu pengkajian dan tampilkan konsisten di rekam medis, kartu pasien, resep dan apotek. Wajib kaji pada titik workflow yang disepakati klinik; jangan membuat klaim keselamatan otomatis hanya karena tidak ada data. Lindungi akses data klinis.
- Lulus: pasien tanpa asesmen tampil Belum dikaji dengan indikator jelas; status positif/negatif setelah konfirmasi tercatat; warning/kebutuhan kaji mengikuti SOP klinik; data lama tidak otomatis diasumsikan tanpa alergi.
D-04 — Tinggi | Tanda vital dan kontrol invalid
- Validasi tipe data dan satuan eksplisit, format TD angka/angka, nilai yang tidak mungkin dan tanggal kontrol nyata yang tidak sebelum hari pemeriksaan untuk booking kontrol baru. Gunakan rentang plausibilitas QA sebagai bahan review medis, bukan rentang klinis universal; tetapkan batas dan mekanisme pengecualian/justifikasi berdasar usia, populasi dan SOP yang disetujui tenaga medis.
- Jangan menyimpan berat 0, suhu 99 °C, nadi -10, tinggi 500 cm atau TD abc sebagai data valid. Jangan menyamakan data missing dengan nol. Jika nilai ekstrem nyata dan terkonfirmasi, ikuti prosedur pencatatan khusus; jangan mengoreksi angka otomatis. Jangan mengubah perhitungan dosis klinis tanpa review.
- Lulus: input fixture invalid ditolak dengan alasan; data sah ditampilkan dengan satuan yang benar pada resep; tanggal kontrol masa lampau untuk jadwal baru ditolak. Tidak ada nilai vital fiktif akibat konversi.
D-05 — Sedang | Tindakan selesai tanpa dimulai
- Definisikan transisi Menunggu → Sedang Berlangsung → Selesai (dan cancel sesuai SOP). Mulai mewajibkan pelaksana eligible, timestamp dan aktor; selesai hanya dari in-progress. Hitung komisi sesuai aturan yang sudah ada dan hanya sekali pada state yang tepat, dalam transaksi.
- Lulus: tombol Selesaikan absen saat Menunggu dan direct request juga ditolak; tindakan valid menyimpan start/end dan pelaksana; retry tidak menduplikasi komisi.
D-06 — Sedang | Dokter dapat membuka halaman/aksi di luar hak
- Audit /patients, /registrations, /treatments/master dan endpoints terkait; samakan permission menu, halaman dan aksi sesuai kebutuhan klinis. Terapkan policy backend untuk view, create, update, call, master tariff dan resource scope. Jangan memblokir akses rekam medis yang sah hanya karena halaman tidak ada di menu. Sembunyikan aksi yang tidak diizinkan dan tampilkan error 403 yang ramah tanpa membocorkan data.
- Lulus: user dokter tidak dapat menambah tarif atau memanggil antrean pendaftaran jika bukan kewenangannya, termasuk via URL/request langsung; akses klinis yang disetujui tetap bekerja.
D-07 — Sedang | Antrean dokter dan atribusi pemeriksaan
- Terapkan urutan panggil → periksa sesuai workflow QA; pasien Menunggu tidak dapat langsung diperiksa melalui UI maupun backend, kecuali alur klinis emergensi resmi yang terdokumentasi.
- Filter antrean dokter jaga/assignment dan cabang. Tetapkan dokter penanggung jawab secara atomik ketika tindakan pemeriksaan sah dimulai; dukung antrian belum ditugaskan sesuai SOP dan cegah klaim ganda. Perpindahan dokter harus memiliki otorisasi/audit.
- Lulus: Menunggu tidak dapat langsung Periksa; pasien dipanggil lalu diperiksa oleh dokter eligible; dokter lain tidak mengambil antrean yang bukan haknya; kunjungan tidak lagi tertinggal "Dokter belum dipilih" setelah pemeriksaan.
D-08 — Sedang | Kata sandi dokter lemah
- Terapkan kebijakan password minimal 10 karakter sesuai QA (atau kebijakan organisasi yang lebih kuat), validasi password yang umum/bocor bila tersedia secara aman, hash dengan mekanisme framework, rate limit authentication, reset aman. Wajib ganti pada login pertama untuk password sementara; audit session invalidation setelah reset.
- Inventarisasi akun lemah tanpa mengekspor plaintext. Rencanakan rotasi melalui pemilik sistem, jangan hardcode password default atau mengganti kredensial pengguna produksi tanpa izin. Usulkan 2FA untuk Dokter/Admin melalui rollout terpisah jika belum ada.
- Lulus: password lemah baru ditolak; akun dengan flag must-change tidak dapat mengakses fitur sensitif sebelum mengganti; perubahan password valid tetap berfungsi.
D-09 — Rendah | Label dan layout resep
- Terjemahkan Finalized, doctor, pesan validasi browser/field; rapikan grid supaya Hapus tidak menimpa Frekuensi; label Qty dan tombol aksesibel. Route pemberian default harus berasal dari master produk/aturan klinis yang disetujui; jika tidak tersedia, wajib pilih route yang sah alih-alih auto-default Oral untuk krim/sunscreen.
- Lulus: tampilan resep responsif di 800px dan desktop/mobile, tidak ada overlap, pesan Indonesia jelas, route tidak mengarang nilai dan pilihan tersimpan benar.
D-10 — Rendah | Dashboard dokter memuat aktivitas non-klinis
- Batasi aktivitas dan tautan berdasarkan role, scope, dan tujuan akses: dokter fokus jadwal, antrean, kunjungan, pemeriksaan dan resep yang memang berhak dilihat. Aktivitas mutasi stok, penjualan apotek/nama pelanggan serta tautan pendaftaran disembunyikan bila di luar kewenangan. Filter di server, bukan hanya CSS/menu.
- Lulus: payload dashboard dokter tidak memuat informasi non-klinis yang tidak diotorisasi; Admin/Apotek tetap mendapatkan aktivitas yang relevan.
6. Prosedur eksekusi dan pengamanan data
Fase 0 — Repository discovery dan baseline
1. Catat git status, branch, versi stack, environment, driver database aktual, command build/test/lint yang tersedia, arsitektur domain dan role.
2. Jangan membatalkan perubahan working tree yang bukan milik Anda. Buat baseline tests dan capture kegagalan dengan data sintetik.
3. Petakan setiap ID QA ke route, request, class/service, frontend, table/constraint, permission dan test file. Jika tidak dapat direproduksi, catat langkah, data, hasil dan alasan; jangan klaim fixed.
4. Tentukan dependensi lintas modul, khususnya A-01/A-10/A-11, A-02/A-03/A-17, A-06/A-13 dan A-09/D-06/D-07/D-10.
Fase 1 — Database, tenancy dan migration
- Audit schema, foreign key, unique scope, numeric precision, timezone column, index dan soft deletes. Jalankan query diagnostik read-only di environment yang berwenang, hasil agregat tanpa identitas pasien.
- Jika perlu migration: additive dahulu, backfill terukur hanya dengan aturan terverifikasi, review konflik historical duplicate dan orphan, lalu constraint/index. Pertimbangkan locking, deployment kompatibilitas dan rollback di DB aktual.
- Backup database dan storage yang terdampak sebelum tindakan production, simpan offsite sesuai strategi backup organisasi, validasi restore pada staging. Jangan lakukan operasi production sebagai bagian otomatis prompt ini.
- Tambahkan index hanya bila query dan explain plan membuktikan kebutuhan. Jangan mengubah UUID atau primary key existing.
- Untuk saldo stok/keuangan, uji invariants dan reconcile sebelum/sesudah tanpa mengubah data lama diam-diam.
Fase 2 — Implementasi
- Perbaiki root cause shared terlebih dahulu, lalu setiap domain; gunakan service/validation yang reusable ketika cocok.
- Jalankan targeted tests setiap batch. Pastikan fitur existing yang tidak terdampak tetap jalan.
- Jika keputusan bisnis belum tersedia, gunakan fail-safe untuk kasus tidak valid, dokumentasikan opsi dan tandai item terkait menunggu approval. Jangan menunggu untuk semua item yang independen.
Fase 3 — QA end-to-end dan regression
Gunakan environment test terisolasi dengan tenant/cabang A dan B, gudang aktif/nonaktif, role Super Admin/Admin/Dokter/Apotek/Kasir/Resepsionis bila ada, data pasien dan transaksi sintetik.
Skenario	Bukti minimum
Submit form valid/invalid/500	HTTP/response semantics, pesan, persisted state, tidak ada false success
PO → LPB → inventory	item, ledger, saldo, laporan, partial jika supported, retry, approval paralel, rollback
Scope lintas tenant/cabang	UI list dan direct request tidak bocor; data cabang aktif muncul
Booking, jadwal dan antrean	waktu WIB round-trip, jam batas hari, conflict, duplicate, assignment dokter
Rekam medis dan resep	draft incomplete, final incomplete ditolak, konfirmasi, alergi unknown, pengiriman atomik dan qty warning
Tindakan dan komisi	urutan transisi, aktor, timestamp, retry
Marketing, harga, kasir	diskon invalid, invoice 0 yang sah, price tampering, variance, ref non-tunai
Keuangan/audit	periode, status, void, rollback nomor, identitas walk-in, pasien vs kunjungan
CMS	sanitasi, URL scheme, slug unique, render aman
UI dan aksesibilitas	locale id-ID, keyboard/label, error state, 800px, mobile dan desktop
Tambahkan feature/integration tests framework existing, unit tests untuk kalkulasi/validation/timezone dan E2E browser test bila tersedia. Uji concurrent requests untuk nomor, stok, booking, treatment dan finalisasi. Uji permission positif/negatif pada endpoint, bukan hanya menu. Gunakan DB test dengan perilaku setara produksi untuk constraint/locking; jangan memakai SQLite saja jika tidak mewakili PostgreSQL.

Jalankan command yang diverifikasi tersedia (contoh, bukan asumsi): Laravel test runner, frontend build, typecheck, lint, browser test runner dan migration dry-run/staging. Catat command dan output ringkas aktual, termasuk failed/skipped dan alasan environment bila tidak tersedia. Jangan menandai test pass tanpa menjalankannya.
7. Keputusan bisnis yang perlu dikonfirmasi
- A-04: pasien tanpa NIK, perubahan NIK, soft delete dan duplikat historis.
- A-05/A-07: produk/tindakan gratis, stacking promo, harga jual di bawah harga beli dan konsekuensi komisi.
- A-09/D-06/D-07/D-10: matriks permission; pemisahan admin monitoring dengan aksi klinis; antrean belum ditugaskan dan pengecualian emergensi.
- A-12/A-13: kunjungan ulang, interval/kapasitas booking, dokter lintas cabang, shift lintas hari.
- A-15/A-26: format/scope nomor dan kebijakan audit gap/void; nomor pendek untuk dokumen baru saja.
- A-16: definisi periode, pasien unik, kunjungan, status keuangan, future transactions.
- A-17/A-21: draft/reservasi, partial receiving/over-receipt, batch dan expiry.
- D-01–D-04/D-09: SOP kelengkapan rekam medis/resep, alergi, vital sign, route dan penanganan resep stok kurang; validasi oleh penanggung jawab klinik.
- D-08: rollout kebijakan password, rotasi akun produksi dan 2FA.
Jangan menebak kebijakan yang dapat mengubah otorisasi, uang, rekam medis atau pemberian obat. Tandai blocker di tracker dan lanjutkan perubahan yang tidak tergantung keputusan tersebut.
8. Deliverables yang wajib dihasilkan di repository
Simpan di direktori dokumentasi yang sudah dipakai repository (fallback docs/revisions/clinic-qa/ jika belum tersedia):
1. REVISION_AUDIT.md: pemetaan 36 ID, baseline, lokasi root cause, risiko/dependensi.
2. REVISION_TRACKER.md: matriks seluruh ID dengan severity asli, PIC, status, tanggal selesai, bukti dan blocker.
3. REVISION_TEST_REPORT.md: test command aktual, hasil, data sintetik, evidence E2E dan regression.
4. DATABASE_MIGRATION_AND_ROLLBACK.md: preflight, schema diffs, constraint/index, dampak data, backup/restore dan rollback.
5. REVISION_CHANGELOG.md: file yang diubah, ringkasan per ID, perubahan API/permission/behavior, keputusan bisnis tertunda.
6. Patch kode dan tests yang benar-benar bekerja. Jika repository sudah mempunyai dokumen sejenis, update tanpa duplikasi yang tidak diperlukan.
Format status sesuai QA: Open, In Progress, Selesai, Ditolak. Default Open. Gunakan In Progress bila implementasi/test belum tuntas. Selesai hanya bila acceptance passed, regression terkait lulus dan bukti tersimpan; tanggal aktual dd/mm/yyyy. Ditolak hanya berdasarkan keputusan berwenang beserta alasan, bukan karena sulit atau test gagal. PIC jangan dikarang. Jangan tandai seluruh laporan selesai hanya karena build berhasil.

Format tracker minimum:
ID	Modul	Severity	Root cause	Perbaikan & file	Test/bukti	PIC	Status	Tanggal Selesai	Blocker
9. Definition of Done
- 36 ID telah dipetakan, dinilai dan ditangani sesuai status nyata.
- Kritis: false success tereliminasi; PO→LPB→stok konsisten; rekam medis kosong tidak bisa final; resep incomplete tidak dapat dikirim.
- Tidak ada regression kritis baru, data hilang, data bocor antar tenant, perubahan akses tidak berizin, stok/komisi/payment ganda atau nilai transaksi dimodifikasi diam-diam.
- Test dan build yang relevan lulus; setiap yang belum dijalankan dijelaskan.
- Perubahan database aman dan rencana rollback siap. Temuan data lama dilaporkan, tidak diubah tanpa persetujuan.
- Clinical policy/permission/financial rules yang belum disetujui dinyatakan blocker; jangan klaim aplikasi sepenuhnya siap production.
- Laporan akhir mencantumkan jumlah per severity dan status, perubahan utama, daftar test lulus/gagal/belum berjalan, risiko tersisa dan rekomendasi UAT. UAT per role pada staging sebelum production.
10. Instruksi mulai
Mulai sekarang: baca repository, buat inventory dan tracker, reproduksi bug dengan data sintetik, prioritaskan masalah kritis, lakukan implementasi bertahap dan jalankan test nyata. Sampaikan ringkasan tahap secara jujur dan lanjutkan sampai semua temuan yang dapat diselesaikan secara aman telah dikerjakan. Jangan berhenti hanya pada analisis atau memberi daftar solusi generik. Jangan mengklaim "100% selesai" sebelum seluruh acceptance criteria yang relevan terbukti.