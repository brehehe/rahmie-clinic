# Register Keputusan & Fitur yang Ditunda

> Bagian dari [Fase Perbaikan 01](README.md). Dua bagian: **(A)** yang sengaja belum ditambahkan, **(B)** keputusan `[TBD]` yang masih terbuka.
> Jangan mengaktifkan fitur di bagian A atau menjawab `[TBD]` di bagian B tanpa persetujuan yang tercatat (tanggal, approver, bukti).

## A. Fitur yang belum perlu ditambahkan sekarang

Kriteria "belum perlu": tidak memblokir alur klinik inti, belum ada keputusan client, atau butuh modul lain yang belum ada. Tabel/UI parsial tetap boleh ada asalkan **dinonaktifkan dengan jelas**, bukan tampil seolah berfungsi.

| Fitur | Kondisi saat ini | Keputusan | Alasan ditunda |
| :--- | :--- | :--- | :--- |
| Modul HR penuh (shift, absensi, cuti, payroll) | Laporan turunan saja (`reports.rs:1719`) | Tunda | `detailbisnis_hr.md` masih konsep; aturan pajak/BPJS belum ada |
| Double-entry accounting (jurnal, COA, closing) | Tidak ada | Tunda | Scope akuntansi belum disetujui (D32); cukup ledger + rekonsiliasi dulu |
| Payment gateway / callback provider | Tidak ada | Tunda | Belum ada integrasi sah (D23); jangan auto-confirm |
| Portal pelanggan & booking publik | Tidak ada | Tunda | Usulan, bukan kebutuhan fase inti |
| Storefront ecommerce publik | Hanya CMS + order manual | Tunda | Belum ada keputusan kanal/stok online (D31) |
| Notifikasi WhatsApp/SMS/email | `.env` ada, kode belum | Tunda | Butuh persetujuan marketing dan penyedia |
| Racikan sebagai produksi batch | Resep racikan dicatat, produksi tidak | Tunda | D28 belum diputuskan |
| E-commerce fulfilment & shipping tracking | Status manual | Tunda | Belum perlu untuk operasional klinik |
| Akuntansi multi-badan hukum | Single company | Tunda | Belum ada kebutuhan |

### A.1 Gap yang ditemukan audit ulang (masih terbuka)

Audit kode 9 Desember 2026 menemukan sisa celah yang **tidak** bisa ditutup tanpa keputusan bisnis. Semuanya sudah ditandai, bukan ditebak:

| Gap | Kondisi sekarang | Butuh keputusan |
| :--- | :--- | :--- |
| Rate komisi rekomendasi produk | Baris komisi dibuat dengan `base_amount = 0`, `commission_rate = 0`; komisi tindakan memakai 5% hardcoded di `src/actions/treatments.rs` | D18–D19: rate per peran/tindakan dan apakah rekomendasi produk dibayar |
| `quarantined_qty` tidak pernah berkurang | Bertambah saat penerimaan rusak, tidak ada alur release/write-off | D27: kebijakan karantina (release, lelang, musnah) |
| Refund tidak mengembalikan stok | Refund hanya mencatat uang keluar | D24: apakah barang retur kembali ke stok, karantina, atau dibuang |
| Persetujuan diskon manual | Alasan diskon manual kini **disimpan** (`discount_reason`, opsional, tampil di laporan transaksi), tetapi `discount_approved_by` tetap kosong dan tidak ada batas nominal | D10: apakah alasan wajib dan/atau perlu persetujuan di atas limit |
| Reservasi stok | `stock_reservations`/`reserved_qty` tidak pernah ditulis | D25: kapan stok fisik berkurang |
| Refund tunai tanpa shift terbuka | Diizinkan, tetapi tidak teratribusi ke shift | D20: apakah refund tunai wajib lewat shift kasir |
| Pajak penjualan tidak pernah dihitung | `invoices.tax_total` default `0` dan tidak pernah ditulis; **0 dari 2.001 invoice** punya pajak > 0, padahal laporan POS dan struk menampilkan kolom TAX | Belum ada ID keputusan: apakah klinik memungut PPN, berapa tarifnya, dan apakah harga master sudah termasuk pajak |

## B. Keputusan `[TBD]` yang memblokir aktivasi

Dirujuk dari [detailbisnis.md](../../flow/detailbisnis.md) §25. Hanya yang relevan dengan Fase 1–6.

| ID | Keputusan | Default aman selama belum diputuskan | Fase terkait |
| :--- | :--- | :--- | :--- |
| D02 | Treatment wajib bayar sebelum tindakan | Konfigurasi per treatment; blokir yang belum sah | 2 |
| D06 | Tier reseller per order atau akumulasi | Nonaktifkan diskon tier | 3 |
| D07 | Batas tier dan transaksi di atas cap | Jangan aktifkan tabel usulan | 3 |
| D08 | Stack diskon event/member/voucher | Jangan stack | 3 |
| D09 | Produk/treatment eligible & dasar qty | Konfigurasi eksplisit | 3 |
| D10 | Limit diskon manual | Tolak override di atas limit | 3 |
| D11–D13 | Reward, cap, clawback | Jangan kredit otomatis | 3 |
| D14 | Deposit lintas cabang/refund/expiry | Blokir lintas cabang | 3 |
| D15–D17 | Paket expiry/freeze/refund/alokasi | Sembunyikan paket | 3 |
| D18–D19 | Komisi eligibility/basis/rate/trigger | Belum auto-pay; rate dari master | 2 |
| D20 | Shift wajib untuk non-tunai | Wajib untuk tunai; non-tunai ikuti keputusan | 2 |
| D21 | Partial/split payment | Tunda partial; split tervalidasi | 2 |
| D22 | Partial fulfillment & gate per item | Jangan serah sebelum lunas | 2 |
| D24 | Refund/void/retur window & metode | Endpoint refund dinonaktifkan | 3 |
| D25 | Kapan stok fisik berkurang | Saat handover/paid, reservasi sebelumnya | 4 |
| D26 | HPP FIFO/average | Tahan valuasi final | 4 |
| D27 | Batch, expiry, recall, quarantine | Blokir expired | 4 |
| D30 | Opname freeze atau snapshot | Pilih sebelum posting | 4 |
| D32 | Double-entry & pengakuan pendapatan | Pisahkan kas vs pendapatan, jangan klaim akuntansi final | 5 |
| D34 | Pajak, rounding, nomor faktur | Konfigurasi setelah validasi | 2, 5 |
| D38 | KPI & status eligible | Label jelas, validasi silang | 5 |

## C. Template pencatatan keputusan

Setiap keputusan yang disetujui dicatat di bawah ini agar bisa ditelusuri:

```markdown
### D-XXX — <judul keputusan>
- Tanggal: YYYY-MM-DD
- Approver: <nama/jabatan>
- Bukti: <tautan dokumen/rapat>
- Aturan: <ringkasan yang bisa langsung diimplementasikan>
- Mulai berlaku: YYYY-MM-DD
- Modul terdampak: <fase/fitur>
- Cara menonaktifkan kembali: <flag/konfigurasi>
```

## D. Yang boleh dikerjakan tanpa menunggu keputusan

Agar tim tidak berhenti total, pekerjaan berikut **tidak** bergantung pada `[TBD]` dan boleh dimulai lebih dulu:

1. Seluruh [Fase 1](01-keamanan-dan-otorisasi.md) (keamanan & otorisasi).
2. Antrean atomik, harga server-side, nomor dokumen, uang desimal ([Fase 2](02-integritas-transaksi-klinik.md) kecuali bagian komisi/partial payment).
3. Deposit yang konsisten dengan kas ([Fase 3 §4.1](03-penyelesaian-alur-bisnis.md)).
4. Penolakan stok kurang, batch kedaluwarsa, alur PO/LPB ([Fase 4](04-persediaan-dan-pengadaan.md)).
5. Label laporan, audit export, rekonsiliasi ([Fase 5](05-keuangan-dan-pelaporan.md)).
6. Scheduler idempotent, dokumentasi, guard command ([Fase 6](06-kualitas-dan-observabilitas.md)).
