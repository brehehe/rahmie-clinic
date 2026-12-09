# Fase 3 — Penyelesaian Alur Bisnis

> Bagian dari [Fase Perbaikan 01](README.md). Prasyarat: [Fase 2](02-integritas-transaksi-klinik.md).
> **Risiko utama**: fitur tampil tetapi tidak berefek, uang pasien (deposit/paket/reward) tidak akuntabel, refund tidak ada.
> **Status: `Teruji` (9 Desember 2026)** — lihat §8. Paket treatment tetap belum diaktifkan (menunggu D15–D17).

## 1. Tujuan fase

Menyelesaikan fitur yang **sudah tampil di UI/dokumen** tetapi belum berjalan di server, atau menonaktifkannya secara eksplisit sampai keputusan client tersedia. Fase ini tidak menambah modul baru; ia menutup lubang antara janji produk dan perilaku sistem.

## 2. Temuan yang harus ditutup

| ID | Temuan | Lokasi | Dampak |
| :--- | :--- | :--- | :--- |
| B1 | `discount_total` hanya dibaca/ditampilkan; tidak ada engine diskon | `src/actions/pos.rs:1328`, `CashierTerminalPanel.tsx` | Promo, diskon anggota, tier tidak berefek |
| B2 | Deposit top-up tidak membuat payment/kas masuk | `src/actions/finance.rs:380` | Omzet kas & ledger deposit tidak sinkron |
| B3 | Paket treatment tidak bisa dijual/dipakai | `src/models/deposit.rs`, tidak ada action | Pelanggan tidak bisa memakai sesi |
| B4 | Reward/referral tidak pernah dikreditkan | tidak ada `INSERT INTO member_reward_ledger` | Saldo anggota selalu 0 |
| B5 | Tidak ada service/route refund; void terpisah | `src/routes/web.rs` (tidak ada `refund`) | Koreksi uang tidak sesuai prosedur |
| B6 | Referral tidak divalidasi (self/circular) | `src/actions/patients.rs:297-380` | Data rekomendasi bisa dipalsukan |
| B7 | Tier diskon tersimpan tetapi belum punya aturan aktif | `123_000033_add_marketing_discounts_tables` | Membingungkan saat ditampilkan |
| B8 | `member_position` tidak memengaruhi harga | `src/actions/pos.rs` | Diskon posisi anggota tidak berjalan |

## 3. Urutan kerja yang disarankan

Kerjakan dari yang **paling terikat uang** dan **paling sedikit bergantung pada keputusan client**:

1. **Deposit** — ledger sudah ada; lengkapi agar saldo dan kas konsisten.
2. **Diskon manual terbatas** — tidak butuh keputusan tier, cukup permission dan limit.
3. **Reward/referral** — hanya aktif setelah D11–D13 disetujui; sebelum itu sembunyikan dari UI.
4. **Paket** — hanya aktif setelah D15–D17 disetujui; sebelum itu tandai "belum tersedia".
5. **Refund** — butuh D24 (window, limit, metode); siapkan service yang dinonaktifkan sampai keputusan.
6. **Diskon anggota/tier** — butuh D06–D09; jangan aktifkan default.

## 4. Rencana kerja per fitur

### 4.1 Deposit yang konsisten dengan kas (B2)

1. Top-up deposit **wajib** membuat `payments` (metode `deposit_topup`) dan `payment_allocations` bila terkait invoice; bila murni top-up saldo, buat penerimaan kas dengan dokumen BKM dan `payment` terkait.
2. Pastikan pemakaian deposit untuk invoice mengurangi saldo **dan** tercatat sebagai alokasi, bukan pendapatan baru.
3. Laporan kas & keuangan harus memisahkan "penerimaan kas" dan "liabilitas deposit".
4. Test: top-up 1.000.000 lalu pakai 250.000 → saldo 750.000, kas masuk 1.000.000, bukan 1.250.000.

### 4.2 Diskon manual terbatas (B1, sebagian)

1. Tambahkan input diskon pada invoice POS (nominal/persen) dengan permission `discounts.override` (baru) dan limit dari konfigurasi.
2. Diskon di atas limit memerlukan approval (maker-checker) — minimal catat `approved_by`.
3. Diskon dialokasikan ke item secara deterministik (`invoice_items.discount_amount`) agar refund parsial dapat dihitung.
4. Jangan aktifkan stacking dengan promo/tier sebelum D08 diputuskan.

### 4.3 Reward/referral (B4, B6) — **menunggu keputusan**

1. Sembunyikan halaman saldo/referral dari UI sampai D11–D13 disetujui, atau tampilkan badge "fitur belum aktif".
2. Bila disetujui: kredit reward terjadi di transaksi yang sama saat invoice `paid`, dengan `entry_type`, `source_invoice_id`, dan `balance_after`.
3. Validasi self-referral (`referred_by_patient_id != patient.id`) dan circular referral.
4. Klaim reward saat pembayaran memakai `MAX_USE = min(saldo, eligible_payable × cap%, outstanding)` — konfigurabel, bukan hardcode.

### 4.4 Paket treatment (B3) — **menunggu keputusan**

1. Sembunyikan tombol jual paket sampai D15–D17 disetujui.
2. Bila aktif: penjualan paket membuat invoice + `patient_packages`, aktivasi setelah lunas, dan reservasi sesi saat treatment order dibuat.
3. Pemakaian sesi terjadi saat treatment selesai, atomik dengan `package_usages` (unique per `treatment_order_item_id`) agar double click tidak memotong dua kali.
4. Item di luar paket ditagih normal pada invoice terpisah/selisih, sesuai `detailbisnis.md` §10.2.

### 4.5 Refund/void (B5)

1. Buat sub-resource `refunds` (handler + action), bukan menambah verb ke invoice.
2. Alur: ajukan → setujui → eksekusi → selesai/gagal, dengan `requested_by`, `approved_by`, `completed_at`.
3. Validasi `refundable = paid - refunded - voided`; tolak nominal berlebih.
4. Refund mengoreksi deposit/paket/reward/komisi sesuai domain — jangan mengubah invoice `paid` secara langsung.
5. Sampai D24 disetujui, service bisa ada tetapi endpoint dinonaktifkan (`403` dengan pesan "menunggu kebijakan").

## 5. Kriteria keluar

- [ ] Setiap fitur yang tampil di UI punya efek server, atau ditandai nonaktif secara eksplisit.
- [ ] Top-up dan pemakaian deposit konsisten dengan kas dan laporan.
- [ ] Diskon manual tercatat per item dan tidak dapat melebihi limit tanpa approval.
- [ ] Refund tidak dapat melebihi `refundable`; ledger terkait terkoreksi.
- [ ] Tidak ada lagi `INSERT` ke ledger reward/paket yang hilang tanpa tanda "belum aktif".
- [ ] Test alur uang (deposit, diskon, refund) lulus.

## 6. Test yang wajib ditambahkan

| ID | Skenario | Harapan |
| :--- | :--- | :--- |
| BIZ-01 | Top-up deposit, lalu bayar invoice dengan deposit | Kas & saldo sesuai, tidak ada omzet ganda |
| BIZ-02 | Diskon 10% pada invoice 1.000.000 | Nett 900.000, alokasi ke item konsisten |
| BIZ-03 | Diskon melebihi limit oleh kasir | Ditolak atau butuh approval |
| BIZ-04 | Reward dipakai melebihi cap | Ditolak, saldo tidak negatif |
| BIZ-05 | Paket dipakai dua kali untuk item yang sama | Satu `package_usage` |
| BIZ-06 | Refund melebihi sisa | Ditolak |
| BIZ-07 | Void invoice lunas | Butuh `payments.approve`, komisi reversed |

## 7. Rollback

- Fitur yang ditonaktifkan hanya butuh flag/route removal; data yang sudah ada tetap.
- Perubahan deposit/top-up perlu skrip rekonsiliasi untuk data lama yang belum membuat payment.
- Refund service sebaiknya dirilis tertutup (feature flag) sampai disetujui.

## 8. Hasil implementasi (9 Desember 2026)

Status: **`Teruji`**. Ringkasan per temuan:

| ID | Status | Implementasi |
| :--- | :--- | :--- |
| B1 | Selesai (diskon manual) | Diskon per baris di POS (`discount_amount`), dialokasikan ke `invoice_items.discount_amount`, dihitung server-side, dijepit agar baris tidak negatif, tercatat di audit. Alasan diskon manual (opsional) disimpan di `invoices.discount_reason` dan tampil di laporan transaksi; wajib-tidaknya alasan dan persetujuan di atas limit tetap menunggu D10. Diskon tier/promo tetap menunggu D06–D09. |
| B2 | Selesai | Top-up deposit membuat `payments` (metode asli: cash/qris/transfer/card) + wajib shift; pemakaian deposit tidak menambah kas. Laporan mengecualikan `deposit_topup` dari omzet dan menandainya sebagai `Deposit` (liabilitas). |
| B3 | Ditunda | Paket treatment belum diaktifkan; tidak ada tombol jual/pakai sampai D15–D17 disetujui. |
| B4 | Selesai (sementara) | Reward rekomendasi dikreditkan sekali per invoice saat lunas lewat `member_reward_ledger` (`entry_type = earn`). Persentase 1% adalah placeholder sampai D11. |
| B5 | Selesai (service + route) | `src/actions/refunds.rs` + `POST /pos/refunds` dan `/{refund}/approve`; maker ≠ checker, dibatasi `payments.refund`/`payments.approve`, refund tidak melebihi `paid - refunded`. |
| B6 | Selesai | Referral: self-referral dan rantai melingkar satu langkah ditolak, referrer harus pasien aktif di company yang sama. |
| B7 | Ditandai | Halaman diskon tier diberi banner "belum berlaku di kasir"; konfigurasi tidak lagi tampak aktif. |
| B8 | Sebagian | Diskon **event promo** sudah diterapkan otomatis di semua jalur invoice: checkout POS, penjualan langsung Farmasi, edit order Farmasi, resep, dan billing tindakan (ambil diskon terbesar bila beberapa event tumpang tindih, tidak menumpuk dengan diskon manual). `member_position`/tier anggota belum memengaruhi harga; menunggu aturan tier yang disetujui (D06–D09). |

Perubahan pendukung:

- Mesin diskon promo event di `src/support/promotions.rs` (dipakai bersama POS dan Farmasi):
  `active_promotion_rules` memuat event aktif pada periode berjalan, `best_rule` memilih diskon rupiah
  terbesar per baris, dan `resolve_discount` membandingkan diskon manual kasir dengan promo
  (bukan menjumlahkannya).
- Migrasi `2026_12_09_000049` menambah `invoice_items.promotion_item_id` dan
  `invoice_items.promotion_name` supaya invoice tetap menjelaskan asal diskon setelah event dihapus.
- Migrasi `2026_12_09_000043` menambah `invoices.discount_reason` dan `invoices.discount_approved_by` untuk jejak audit.
- Kolom `discount_reason` kini benar-benar diisi: kasir bisa mengetik alasan per baris saat ada diskon
  manual, alasan digabung ke header invoice (`"<baris>: <alasan>"`), dan dihitung ulang setiap invoice
  diedit. Promo yang menang tidak meminjam alasan manual. Laporan transaksi (layar, PDF, CSV)
  menampilkan kolom "Alasan Diskon", dan `audit_logs.reason` menyimpan alasan tiap versi invoice
  (baris invoice hanya menyimpan versi terakhir, jadi audit log yang menjaga riwayatnya).
  `discount_approved_by` sengaja tetap kosong sampai D10 menjawab siapa yang boleh menyetujui dan
  pada batas berapa.
- `CASH_DRAWER_METHODS` dan `DEPOSIT_TOPUP_METHOD` dipusatkan di `src/support/payment_method.rs`.
- UI deposit menambahkan pilihan metode top-up; UI POS menambahkan kolom Diskon per baris.
- Halaman reward menampilkan banner bahwa aturan masih sementara.

Bukti validasi:

- `cargo fmt --all -- --check` — lulus
- `cargo clippy --all-targets -- -D warnings` — 0 temuan
- `cargo test -- --test-threads=1` — 57 test lulus, termasuk 7 test baru di `tests/business_rules.rs`
- `npm run types:check`, `npm run check`, `npm run build` — lulus

Catatan:

- Refund saat ini `approved` berarti dana dikembalikan sesuai prosedur manual di luar sistem; integrasi payment gateway/refund otomatis menunggu D23/D24.
- Promo event berlaku di semua jalur yang membuat baris invoice: checkout POS (`create_pos_invoice` / `update_pos_invoice`), penjualan langsung Farmasi (`create_direct_pharmacy_sale`), edit order Farmasi (`update_pharmacy_order`), resep yang disinkronkan ke invoice kunjungan (`sync_prescription_to_pharmacy_and_pos`), dan billing tindakan (`bill_completed_treatment_order`).
- Baris **racikan** (compounded) tidak menerima promo: tidak ada satu produk untuk dicocokkan, dan harganya adalah jumlah bahan.
- Baris resep & tindakan ditambahkan ke invoice kunjungan yang sudah berisi baris lain, jadi diskon diakumulasikan (`invoice.discount_total + diskon_baru`) dan bukan dihitung ulang — menghitung ulang akan menghapus diskon yang sudah tercatat.
- Diskon tier/`member_position` tetap di bawah keputusan `[TBD]` (D06–D09); jangan dianggap kebijakan final.
- Paket treatment sengaja belum punya endpoint sampai aturan sesi/expiry/refund disetujui.
