# Fase 02 · Sinkronisasi alur operasional Rahmie Clinic

Audit kode dan dokumen per 10 Desember 2026, berdasarkan commit `96a731c` dan perubahan fase ini. Fase 02 melanjutkan [Fase 01](../01-new/README.md), dengan fokus pada hasil yang berpindah dari satu petugas atau modul ke petugas berikutnya.

1. Mulai dari [diagram dan langkah operasional](01-alur-dan-diagram.md) untuk mengikuti BP-01, BP-02, BP-03, dan alur pendukung.
2. Gunakan [audit fitur dan gap](02-audit-fitur-dan-gap.md) untuk melihat hubungan antara menu, rute aktif, hasil yang tersimpan, dan langkah yang belum tersambung.
3. Gunakan [urutan pengerjaan dan kriteria penerimaan](03-rencana-eksekusi-dan-uat.md) untuk menutup gap. ID `F02-xx` menghubungkan pekerjaan, diagram, dan pengujian.
4. Cocokkan [master data, titik serah terima, dan pembagian role](04-master-data-handoff-dan-role.md) sebelum menambah fitur yang berpindah antarbagian.

[Business Process Klinik](../../../public/pdf/Business%20Process%20Klinik.pdf) halaman 1–3 menjadi acuan BP-01, BP-02, dan BP-03. [Detail bisnis](../../flow/detailbisnis.md) dan [Blueprint](../../Blueprint_Sistem_Klinik_Kecantikan.md) memuat rancangan tambahan. [Register keputusan](../01-new/08-register-keputusan-dan-gap.md) menyimpan ID Dxx dan aturan yang masih perlu persetujuan. Untuk status fitur dan rute, gunakan audit ini bersama [Roadmap](../ROADMAP.md), `src/routes/web.rs`, handler, action, dan tes terkait.

- **Ada** berarti rute dan operasi inti ditemukan di kode. Status ini dapat berdampingan dengan gap pada cabang alur tertentu.
- **Parsial** berarti satu langkah, transisi, atau sambungan ke modul berikutnya masih terbuka.
- **Belum ada** berarti fungsi operasional belum tersedia. Tabel, konsep, atau label UI saja belum memenuhi kriteria fitur.
- **Diperbaiki di fase ini** berarti perubahan tersedia di workspace. Rilis dan migrasi berkas per lingkungan mengikuti [prosedur deployment storage](../../technical/SECURITY.md#foto-klinis).

Perubahan awal mencakup upload foto privat, pemindahan file lama, galeri Progress, scope riwayat klinis, check-in booking, dan transaksi pembuatan pasien dengan kunjungan pertama, serta penyamaan pratinjau dan hasil tutup shift saat ada refund tunai. Form master pasien dan deposit telah disesuaikan agar hanya menawarkan data yang diproses server. Gap Dxx tetap mengikuti keputusan bisnis yang tercatat.

Iterasi handoff klinis menambahkan transaksi tunggal untuk finalisasi resep dan penyelesaian tindakan, mempertahankan total invoice gabungan saat order apotek diedit, serta menyelaraskan penutupan visit dengan pembayaran dan penyerahan. Pemeriksaan `db:verify` membantu menemukan sambungan yang putus pada data lama.

Iterasi sinkronisasi deposit pasien menyamakan form modal `Tambah Transaksi Keuangan` antara `/pos` dan `/finance/deposits`, menambahkan pemilihan rencana deposit di Pendaftaran (`/registrations`, tabel `visit_planned_deposits`), penandaan serta tombol cepat masukkan tindakan/resep dari deposit di Konsultasi (`/clinical`), pencocokan item/nominal dan tombol potong cepat di POS (`/pos`), pemotongan `remaining_qty` secara atomik saat pembayaran deposit, serta pengembalian `remaining_qty` saat refund deposit disetujui.
