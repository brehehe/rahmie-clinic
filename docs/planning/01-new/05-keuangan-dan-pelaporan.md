# Fase 5 — Keuangan & Pelaporan

> Bagian dari [Fase Perbaikan 01](README.md). Prasyarat: [Fase 2](02-integritas-transaksi-klinik.md) & [Fase 3](03-penyelesaian-alur-bisnis.md).
> **Risiko utama**: omzet ganda, definisi KPI tidak konsisten, rekonsiliasi belum tuntas, export tanpa jejak.
> **Status: `Teruji` (9 Desember 2026)** — lihat §8. Definisi KPI formal & export server-side penuh menunggu persetujuan.

## 1. Tujuan fase

Menjadikan angka laporan dapat dipertanggungjawabkan: total rekap sama dengan detail pada scope yang sama, penerimaan kas tidak dicampur pendapatan, dan setiap export dapat diaudit.

## 2. Temuan yang harus ditutup

| ID | Temuan | Lokasi | Dampak |
| :--- | :--- | :--- | :--- |
| F1 | Tidak ada pemisahan eksplisit penerimaan kas vs pendapatan diakui | `src/actions/reports.rs` | Laporan bisa mencampur kas dan omzet |
| F2 | Deposit top-up tidak membuat penerimaan kas (lihat Fase 3) | `src/actions/finance.rs` | Omzet/tunai tidak seimbang |
| F3 | Asumsi zona waktu dan ringkasan laporan sedang berubah (working tree) | `src/actions/reports.rs` | Perlu verifikasi ulang setelah Fase 2 |
| F4 | Export hanya di UI; tidak ada endpoint audit | `ReportToolbar.tsx`, `src/http/handlers/pos.rs` | Tidak ada jejak siapa mengunduh apa |
| F5 | Definisi KPI (pasien unik, kunjungan, treatment selesai) belum disetujui | `src/actions/reports.rs` | Angka berbeda antar halaman berisiko |
| F6 | Laporan payroll/absensi menggunakan data turunan, bukan modul HR | `src/actions/reports.rs:1719` | Bisa disalahartikan sebagai payroll final |
| F7 | Ringkasan harian (`report_daily_payments`, `report_daily_invoices`) perlu jaminan rekonsiliasi | migrasi `000039` | Risiko selisih bila trigger gagal |

## 3. Rencana kerja

### 3.1 Definisi KPI yang disetujui (F5)

1. Tetapkan definisi resmi untuk: pasien unik, kunjungan, pasien baru, treatment selesai, omzet kotor, penjualan neto, penerimaan, pendapatan diakui, ATV, repeat rate, margin.
2. Tulis definisi di [08-register-keputusan-dan-gap.md](08-register-keputusan-dan-gap.md) dan menu laporan terkait.
3. Pastikan setiap laporan memakai definisi yang sama (scope cabang, periode, status eligible).
4. Tambahkan test yang membandingkan rekap vs detail pada dataset kecil.

### 3.2 Pemisahan kas dan pendapatan (F1, F2)

1. Klasifikasikan setiap sumber uang: `cash_receipt`, `deposit_liability`, `package_liability`, `revenue_recognized`.
2. Laporan kasir menampilkan penerimaan per metode; laporan keuangan menampilkan pendapatan diakui dan liabilitas.
3. Pastikan top-up deposit tidak muncul sebagai omzet jasa, dan pemakaian deposit tidak menambah kas baru.
4. Test: top-up + redemption tidak menggandakan omzet.

### 3.3 Rekonsiliasi ringkasan (F3, F7)

1. Verifikasi trigger `report_daily_payments`/`report_daily_invoices` terhadap sumber setelah Fase 2 (harga, shift, deposit).
2. Tambahkan job/command rekonsiliasi berkala: bandingkan ringkasan vs sumber dengan `EXCEPT ALL`, catat selisih, jangan perbaiki diam-diam.
3. Dokumentasikan prosedur backfill saat deploy.

### 3.4 Export yang dapat diaudit (F4)

1. Simpan `export_requests` (user, cabang, filter, waktu, status, path file).
2. Endpoint download memeriksa pemilik + cabang (lihat Fase 1, S6).
3. Catat audit log `report.exported`.
4. Terapkan retensi dan hapus file terjadwal.

### 3.5 Batasan laporan payroll/absensi (F6)

1. Ganti label "Payroll" menjadi "Rekap Komisi & Karyawan" sampai modul HR penuh ada.
2. Tandai bahwa angka bukan slip gaji final.
3. Jangan menghitung pajak/BPJS tanpa kebijakan HR.

### 3.6 Kinerja laporan

1. Pertahankan perubahan performa yang sedang berjalan (ringkasan harian, indeks).
2. Tambahkan test regresi untuk zona waktu (WIB/UTC) sebelum merge.

## 4. Kriteria keluar

- [ ] Definisi KPI tertulis dan dipakai konsisten di semua laporan.
- [ ] Kas, deposit, paket, dan pendapatan diakui terpisah di laporan.
- [ ] Rekap = detail pada scope/periode yang sama (test).
- [ ] Setiap export tercatat dan hanya dapat diunduh pemiliknya.
- [ ] Laporan payroll diberi label yang benar.
- [ ] Tidak ada selisih antara ringkasan harian dan sumber pada data uji.

## 5. Test yang wajib ditambahkan

| ID | Skenario | Harapan |
| :--- | :--- | :--- |
| FIN-01 | Top-up deposit + pembayaran jasa | Kas 1x, omzet jasa 1x |
| FIN-02 | Rekap kasir vs detail per metode | Total sama |
| FIN-03 | Export oleh user A, unduh oleh B | Ditolak |
| FIN-04 | Laporan rentang lebar WIB & UTC | Tanggal grafik konsisten dengan definisi |
| FIN-05 | Ringkasan harian vs sumber | Nol selisih |

## 6. Rollback

- Perubahan label dan definisi tidak destruktif.
- Perubahan query laporan harus mempertahankan angka lama sampai disetujui finance; gunakan perbandingan dua arah sebelum mengganti.

## 7. Risiko

- Definisi KPI yang berubah dapat mengubah angka historis di dashboard; beri label periode dan versi definisi.
- Rekonsiliasi otomatis berisiko menghapus selisih nyata; hanya catat dan laporkan.

## 8. Hasil implementasi (9 Desember 2026)

Status: **`Teruji`**. Ringkasan per temuan:

| ID | Status | Implementasi |
| :--- | :--- | :--- |
| F1 | Selesai | Penerimaan kas, top-up deposit (liabilitas), dan pendapatan lain dipisah di ringkasan laporan Keuangan (`invoiceRevenue`, `depositTopupCollected`, `otherIncome`). |
| F2 | Selesai | `payments.is_deposit_topup` menandai top-up; ringkasan harian menyimpannya sebagai `DEPOSIT_TOPUP` sehingga omzet tidak tercampur. |
| F3 | Terverifikasi | Finance & Kasir memakai `report_daily_payments`; residu filter lama dihapus. |
| F4 | Selesai (audit) | Tabel `export_requests` + `POST /reports/export-log`; toolbar mencatat setiap export CSV/PDF (user, cabang, filter, baris) dan audit log `report.exported`. |
| F5 | Sebagian | Definisi KPI inti didokumentasikan di register (`08-...`); laporan rekap/detail sudah konsisten untuk kasir & transaksi. |
| F6 | Selesai | Label halaman payroll/absensi diganti "Rekap Komisi/Keaktifan" + banner bahwa itu bukan slip gaji/absensi HR. |
| F7 | Selesai (tools) | Command `reports:reconcile` membandingkan `report_daily_payments`/`report_daily_invoices` dengan sumber dan hanya melaporkan selisih (dijalankan: 0 selisih). |

Perubahan pendukung:

- Migrasi `000046` membuat `export_requests`.
- Migrasi `000047` menambah `payments.is_deposit_topup` dan backfill.
- Migrasi `000048` memperbarui trigger ringkasan harian + rebuild, sehingga top-up berlabel `DEPOSIT_TOPUP`.

Bukti validasi:

- `cargo fmt --all -- --check` — lulus
- `cargo clippy --all-targets -- -D warnings` — 0 temuan
- `cargo test -- --test-threads=1` — 67 test lulus, termasuk 4 test baru di `tests/finance_ledger.rs`
- `cargo run -- reports:reconcile` — 0 selisih payment & invoice
- `npm run types:check`, `npm run check`, `npm run build` — lulus

Catatan:

- Export CSV/PDF masih dibuat di browser; jejak audit kini ada, tetapi file tidak disimpan server dan tidak punya retensi otomatis.
- Definisi KPI formal (ATV, repeat rate, margin treatment) masih menunggu persetujuan finance; angka di dashboard belum diberi versi definisi.
- `reports:reconcile` sengaja tidak memperbaiki data; selisih harus ditindaklanjuti manual.

### 8.1 Audit ulang: refund akhirnya menggerakkan uang (9 Desember 2026)

Audit ulang menemukan bahwa refund **tidak pernah menggerakkan uang**:

| ID | Temuan | Dampak | Perbaikan |
| :--- | :--- | :--- | :--- |
| F8 | `approve_refund` hanya mengubah status invoice; tidak ada kas keluar dan tidak ada baris refund yang dibaca laporan | Refund tampak selesai padahal uang tidak tercatat; laporan keuangan tidak pernah tahu uang kembali | Refund menyimpan `payment_method`, `cashier_session_id`, `cashier_id`; laporan kasir menampilkan baris `REFUND · <METODE>` negatif |
| F9 | `close_cashier_session` menghitung kas yang diharapkan hanya dari `payments` masuk | Setiap shift yang melakukan refund tunai tutup dengan selisih kas palsu | Kas yang diharapkan = opening + tunai masuk − refund tunai pada shift itu |
| F10 | Tidak ada batas refund berulang selain `paid_amount` yang tidak pernah berkurang | Refund bisa diajukan berkali-kali sampai batas penuh | `refundable_amount` = `paid_amount` − total refund disetujui; sudah dipakai saat request |

Migrasi `2026_12_09_000050` menambah kolom pelacakan kas pada `refunds` dan backfill metode pembayaran dari `payments`.

Keputusan yang **tidak** diambil: refund tunai tetap boleh disetujui meskipun approver tidak punya shift terbuka (atribusi shift kosong), karena memblokirnya adalah kebijakan yang belum disepakati. Bila finance ingin mewajibkan shift terbuka, itu keputusan terpisah.

Bukti: `tests/refund_cash_flow.rs` — 3 test (kas shift berkurang, laporan kasir menampilkan uang keluar, refund tidak melebihi yang dibayar).

Catatan lanjutan yang belum dikerjakan (butuh keputusan):

- Refund belum mengembalikan stok produk ke gudang. Apakah barang retur masuk kembali, karantina, atau dibuang adalah keputusan operasional.
- Ringkasan harian (`report_daily_payments`) masih mengukur uang masuk; refund ditampilkan terpisah di laporan kasir, belum dinetkan ke omzet harian.

#### Koreksi 9 Desember 2026: refund tidak boleh mengurangi "Total Pembayaran Masuk"

Saat menambahkan baris refund ke laporan kasir, baris itu ikut dijumlahkan ke `total_collected`, sehingga
kartu "Total Pembayaran Masuk" turun diam-diam setiap kali ada refund. Angka itu menjadi tidak sama
dengan tabel di bawahnya, yang sudah memisahkan uang masuk dan refund.

Perbaikan: `total_collected` kembali berarti **uang yang masuk**, dan refund punya angka sendiri
(`total_refunded`, kartu "Total Refund"). Test `a_refund_appears_in_the_cashier_report_as_money_out`
sekarang mengunci keduanya: 100.000 masuk dan 25.000 refund, bukan 75.000.

Catatan: temuan audit "top-up deposit dihitung sebagai kas masuk" **tidak terbukti**. Top-up memang
membuat `Payment` dengan `cashier_session_id`, dan migrasi `000048` sudah menyimpannya sebagai baris
`DEPOSIT_TOPUP` terpisah, bukan mencampurnya dengan pendapatan kasir.

#### Koreksi 9 Desember 2026: alasan diskon manual ikut terlihat di laporan

Diskon manual sudah tersimpan per baris, tetapi alasannya tidak pernah ditulis ke mana pun, sehingga
laporan transaksi hanya menampilkan angka potongan tanpa penjelasan. Sekarang:

- Kasir dapat mengetik alasan per baris saat ada diskon manual (opsional — D10 belum diputuskan).
- Alasan digabung ke header invoice (`"<nama baris>: <alasan>"`) dan **dihitung ulang** setiap invoice
  diedit, sehingga catatan lama tidak menggambarkan diskon yang sudah berubah.
- Diskon dari promo tidak meminjam alasan manual: promo menjelaskan dirinya sendiri lewat
  `promotion_name`, dan alasan yang diketik di sebelah promo yang menang akan menyesatkan.
- Laporan transaksi (layar, PDF, CSV) dan laporan diskon POS (termasuk versi cetak) menampilkan
  kolom "Alasan Diskon".
- `audit_logs.reason` menyimpan alasan pada `pos.invoice.created` dan `pos.invoice.updated`. Baris
  invoice hanya menyimpan versi terakhir; audit log yang menjaga riwayatnya.

`discount_approved_by` sengaja tetap kosong: siapa yang boleh menyetujui dan pada batas nominal
berapa adalah D10.

Bukti: `tests/manual_discount_audit.rs` — 11 test.