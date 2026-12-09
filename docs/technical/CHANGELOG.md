# Changelog — Rahmie Clinic

## [0.7.0] — 2026-12-09 — Fase 6: Kualitas, Operasional & Observabilitas

Rencana lengkap: [docs/planning/01-new/06-kualitas-dan-observabilitas.md](../planning/01-new/06-kualitas-dan-observabilitas.md).

### Safety Guards
- `dummy:transactions` dan `dummy:transactions:clear` menolak berjalan bila `APP_ENV` bukan `local`/`testing`; `--force` tidak bisa melewatinya.
- Flag `FEATURE_REFERRAL_REWARD` (default `false`) menahan aturan reward referral yang rate-nya masih placeholder sampai D11–D13 diputuskan. Test membuktikan ledger tidak bergerak saat flag mati.

### Scheduler
- `reports:reconcile` dijadwalkan 02:15 setiap hari.
- Command baru `exports:prune` (default 7 hari) menghapus PDF/JSON export kedaluwarsa tanpa menyentuh audit trail `export_requests`; dijadwalkan 03:00.

### CI
- Workflow kini menetapkan `APP_ENV=testing`, menjalankan `migrate --force`, dan memakai `cargo test -- --test-threads=1`. Sebelumnya test berjalan paralel di satu database.

### Documentation
- `ROADMAP.md`: status tiap menu disesuaikan dengan kode (menu 4, 7, 9, 11, 12, 14 selesai; 8, 10, 13 sebagian) beserta tautan dokumen menu yang benar.
- `REPOSITORY_AUDIT.md`: ditandai snapshot Phase 0, temuan baseline dipetakan ke fase penutupnya, dan tabel kondisi sekarang ditambahkan.
- `database/schema/` dihapus beserta pendaftaran `with_schema(...)` yang menunjuk direktori kosong.

### Concurrency Tests
- `tests/concurrency.rs`: 5 test QA-01/QA-02 — registrasi paralel (nomor antrean, `visit_number`, kode pasien unik), replay pembayaran satu key, 8 pembayaran paralel key berbeda, upsert antrean & `document_sequences` tanpa transaksi pembungkus, top-up deposit paralel.
- Task konkurensi memakai `laravel::task::spawn` agar konteks aplikasi ikut terbawa; `tokio::spawn` kehilangan `laravel::db::manager()`.

### Promotion Engine (B8)
- Mesin promo dipindah ke `src/support/promotions.rs` agar dipakai bersama POS dan Farmasi: `active_promotion_rules` memuat event aktif pada periode berjalan, `best_rule` memilih diskon rupiah terbesar per baris, `resolve_discount` membandingkan diskon manual dengan promo.
- Diskon event promo diterapkan otomatis di checkout POS, penjualan langsung Farmasi (`create_direct_pharmacy_sale`), edit order Farmasi (`update_pharmacy_order`), sinkronisasi resep ke invoice kunjungan (`sync_prescription_to_pharmacy_and_pos`), dan billing tindakan (`bill_completed_treatment_order`).
- Baris racikan tidak menerima promo (tidak ada satu produk yang bisa dicocokkan).
- Diskon pada invoice kunjungan diakumulasikan, bukan dihitung ulang, agar diskon yang sudah tercatat tidak terhapus saat baris baru ditambahkan.
- Bila beberapa event tumpang tindih, diskon terbesar yang dipakai (tidak ditumpuk). Diskon manual kasir dan promo juga dibandingkan, bukan dijumlahkan.
- Migrasi `2026_12_09_000049`: `invoice_items.promotion_item_id` dan `invoice_items.promotion_name` agar invoice tetap menjelaskan asal diskon setelah event dihapus.
- Diskon tier/`member_position` tetap nonaktif (menunggu D06–D09).

### Backup & Restore (QA-04)
- Command `db:verify [--json]` menghitung 12 tabel kritikal dan memeriksa 4 konsistensi internal.
- `scripts/restore-drill.sh`: uji restore end-to-end ke database terpisah, membandingkan laporan sebelum dan sesudah restore.
- `BACKUP_RESTORE.md` diperluas: prosedur otomatis, prosedur manual, verifikasi storage privat, jadwal, dan hasil uji terukur.

### Audit Perbaikan (Desember 2026)
Audit ulang kode menemukan beberapa bug yang tidak tertangkap dokumen. Yang diperbaiki:

- **Stok antar-cabang bocor.** `deduct_single_product_stock` mengurutkan gudang cabang sendiri lebih dulu tetapi tidak berhenti di situ, sehingga penjualan di satu cabang bisa menghabiskan stok cabang lain. Penjualan langsung Farmasi juga tidak memeriksa stok sama sekali. Kini pengurangan dibatasi ke gudang cabang penjual dan `create_direct_pharmacy_sale` menolak penjualan melebihi stok cabang (`ensure_branch_stock`).
- **Refund tidak menggerakkan uang.** `approve_refund` hanya mengubah status invoice: tidak ada kas keluar, `paid_amount` tidak berkurang, dan tabel `refunds` tidak dibaca laporan mana pun. Kini refund menyimpan metode pembayaran dan (bila ada) shift kasir yang mengeluarkan uang; laporan kasir menampilkan baris `REFUND · <METODE>` negatif; dan `close_cashier_session` mengurangi kas yang diharapkan sebesar refund tunai pada shift itu. Migrasi `2026_12_09_000050`.
- **Purchase order yang sudah disubmit tidak bisa dibatalkan.** `submit_purchase_order` memindahkan PO ke `approved`, tetapi `cancel_purchase_order` hanya menerima `draft`/`pending` — status yang tidak pernah dipakai PO. Filter diperbaiki ke `draft`/`approved`; PO yang sudah `received` tetap tidak bisa dibatalkan. `reject_goods_receipt` juga tidak lagi mencoba mengubah status PO dengan filter `pending` yang tidak pernah cocok.
- **Hitungan "Draft PO" salah.** Ringkasan menghitung `status IN ('draft','pending')`; kini hanya `draft`.
- **Fungsi mati yang melewati approval dihapus.** `create_purchase_and_receive` membuat PO langsung `received` dan GR tanpa status, melewati alur "stok hanya lewat GR yang di-approve". Tidak ada pemanggil; dihapus.
- **Guard edit invoice diperjelas.** `update_pos_invoice` kini menyatakan status yang boleh diedit secara positif (`draft`/`issued` dengan `paid_amount = 0`), sehingga invoice `refunded`/`voided` tidak bisa menjadi editable lagi bila penanganan `paid_amount` berubah.
- **Guard penomoran migrasi.** `tests/migration_naming.rs` menolak prefix migrasi baru yang bentrok, mengunci empat prefix ganda historis yang tidak boleh di-rename, dan memastikan migrasi baru berurut setelah `000049`.

- **Alasan diskon manual kini tersimpan dan terlihat.** `invoices.discount_reason` ada sejak migrasi `000043` tetapi tidak pernah diisi, sehingga potongan harga 100% pun tidak meninggalkan jejak. Sekarang kasir dapat mengetik alasan per baris, alasan digabung ke header invoice dan dihitung ulang saat invoice diedit, promo yang menang tidak meminjam alasan manual, dan laporan transaksi (layar/PDF/CSV) menampilkan kolom "Alasan Diskon". `discount_approved_by` tetap kosong sampai D10 diputuskan.
- **Refund tidak lagi mengurangi "Total Pembayaran Masuk".** Baris refund negatif ikut dijumlahkan ke `total_collected`, sehingga kartu ringkasan laporan kasir turun diam-diam setiap ada refund dan tidak cocok dengan tabel di bawahnya. `total_collected` kini hanya uang masuk; refund dilaporkan sebagai `total_refunded` dan kartu "Total Refund" tersendiri.
- **`db:verify` kini diuji deteksinya.** Pemeriksaan konsistensi diekstrak ke `consistency_problems()` dan `tests/db_verify_detection.rs` merusak satu baris per pemeriksaan untuk membuktikan laporan yang tepat muncul. Sebelumnya deteksi hanya divalidasi manual sekali.
- **Migrasi dari database kosong dibuktikan.** `scripts/fresh-migration-check.sh` membuat database baru, menjalankan 57 migrasi, membandingkan skema dengan `pg_dump -s`, seed, `db:verify`, lalu seluruh test. Hasil: 57/57 migrasi, skema identik, 0 selisih, 120 test lulus. CI menjalankan jalur migrasi-dari-nol yang sama dan memeriksa jumlah migrasi tercatat = jumlah berkas.

### Tests
- `tests/manual_discount_audit.rs`: 11 test — alasan diskon manual tersimpan, alasan kosong tidak jadi spasi, promo tidak meminjam alasan manual, alasan dihitung ulang saat invoice diedit, alasan hilang saat diskon dihapus, alasan beberapa baris terkumpul, laporan transaksi maupun laporan diskon POS menampilkannya, dan audit log menyimpan alasan tiap versi (termasuk setelah invoice diedit).
- `tests/db_verify_detection.rs`: 6 test — database bersih tanpa masalah, total invoice berubah, payment tanpa alokasi, saldo deposit tidak sesuai ledger, baris invoice dihapus, dan sanity check nominal invoice.
- `tests/promotion_discounts.rs`: 17 test promo event (persen, nominal, event kedaluwarsa/nonaktif, target lain, tumpang tindih, interaksi dengan diskon manual, jepit harga baris, reprice saat update, invoice lunas tidak berubah, penjualan langsung Farmasi, edit order Farmasi, resep, billing tindakan, akumulasi diskon di invoice kunjungan).
- `tests/business_rules.rs`: 2 test baru (reward aktif tepat sekali, reward mati tidak menulis ledger).
- `tests/security_authorization.rs`: test guard `allows_bulk_writes` untuk local/testing vs staging/production/preview.
- `tests/branch_stock_isolation.rs`: 2 test — penjualan satu cabang tidak mengurangi stok cabang lain; cabang tanpa stok tidak bisa menjual dengan mengambil stok cabang lain.
- `tests/refund_cash_flow.rs`: 3 test — refund tunai mengurangi kas yang diharapkan pada shift, refund muncul di laporan kasir sebagai uang keluar, dan refund tidak bisa melebihi yang sudah dibayar.
- `tests/inventory_integrity.rs`: 3 test baru — PO yang sudah disubmit bisa dibatalkan, PO yang sudah diterima tidak bisa dibatalkan, dan reject GR pending tidak mengubah status PO.
- `tests/commission_settlement.rs`: 1 test — komisi tindakan dan rekomendasi produk sama-sama `pending` lalu menjadi `earned` setelah invoice lunas (membantah temuan audit yang menyatakan komisi rekomendasi tidak pernah settle).
- `tests/migration_naming.rs`: 3 test penjaga penomoran migrasi.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --test-threads=1` (120 test) lulus.

## [0.6.0] — 2026-12-09 — Fase 5: Keuangan & Pelaporan

Rencana lengkap: [docs/planning/01-new/05-keuangan-dan-pelaporan.md](../planning/01-new/05-keuangan-dan-pelaporan.md).

### Cash vs Revenue
- `payments.is_deposit_topup` menandai top-up deposit; backfill untuk data lama.
- Ringkasan harian menyimpan top-up sebagai `DEPOSIT_TOPUP` (trigger diperbarui), sehingga omzet mengecualikannya.
- Laporan Keuangan menampilkan `depositTopupCollected` terpisah sebagai liabilitas; banner "Kas ≠ Pendapatan" ditambahkan.

### Export Audit
- Tabel `export_requests` mencatat user, cabang, laporan, format, filter, dan jumlah baris.
- Endpoint `POST /reports/export-log` (permission `reports.export`) dan audit log `report.exported`; semua halaman laporan mengirim jejak saat export.

### Reconcile
- Command `reports:reconcile` membandingkan `report_daily_payments`/`report_daily_invoices` dengan sumber dan hanya melaporkan selisih.

### Labels
- Halaman payroll/absensi diganti menjadi "Rekap Komisi & Insentif" / "Rekap Aktivitas Operasional" dengan banner bahwa itu bukan slip gaji atau absensi HR.

### Tests
- `tests/finance_ledger.rs`: 4 test (top-up bukan omzet, jejak export, isolasi pemilik, ringkasan = sumber).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --test-threads=1` (67 test), `npm run types:check`, `npm run check`, `npm run build` lulus.

## [0.5.0] — 2026-12-09 — Fase 4: Persediaan & Pengadaan

Rencana lengkap: [docs/planning/01-new/04-persediaan-dan-pengadaan.md](../planning/01-new/04-persediaan-dan-pengadaan.md).

### Purchase Orders
- `submit_purchase_order` hanya mengubah status PO menjadi `approved`; tidak lagi membuat goods receipt.
- `receive_purchase_order` membuat receipt `pending`; stok hanya bertambah lewat approval receipt.
- Receipt hanya bisa dibuat untuk PO `approved/sent/partially_received`.

### Goods Receipt
- Tabel baru `goods_receipt_items` menyimpan qty PO, diterima, rusak, batch, expiry per baris (dibekukan saat receipt dibuat).
- Approve memposting `on_hand += qty_received` dan `quarantined += qty_damaged`; PO menjadi `partially_received` bila masih ada sisa.
- Unique index `stock_movements` mencegah posting dobel saat approve/retry.

### Stock Safety
- Deduksi stok menolak `409` saat stok kurang (tidak ada lagi fallback negatif).
- FEFO memilih batch terdekat kedaluwarsa dan melewati batch yang sudah kedaluwarsa.

### Transfer & Opname
- Stock transfer dimulai `draft`; `approve_stock_transfer` (maker ≠ checker, `inventory.approve`) wajib sebelum dispatch.
- `stock_opname_items.product_batch_id` memungkinkan adjustment per batch.

### UI
- Receipt detail menampilkan qty PO/diterima/rusak per baris.
- Transfer detail menampilkan tombol Setujui sebelum Kirim.

### Tests
- `tests/inventory_integrity.rs`: 6 test (PO→receipt→approve, retry, partial/damaged, transfer approval, expired batch, oversell).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --test-threads=1` (63 test), `npm run types:check`, `npm run check`, `npm run build` lulus.

## [0.4.0] — 2026-12-09 — Fase 3: Penyelesaian Alur Bisnis

Rencana lengkap: [docs/planning/01-new/03-penyelesaian-alur-bisnis.md](../planning/01-new/03-penyelesaian-alur-bisnis.md).

### Deposit & Cash
- Top-up deposit kini membuat `payments` (metode cash/qris/transfer/card) dan mewajibkan shift terbuka; pemakaian deposit tidak menambah kas.
- Laporan keuangan & kasir mengecualikan `deposit_topup` dari omzet dan menandainya sebagai `Deposit` (liabilitas) di ledger.

### Discount
- Diskon manual per baris di POS: dihitung server-side, dialokasikan ke `invoice_items.discount_amount`, dijepit agar baris tidak negatif.
- Migrasi `000043` menambah `invoices.discount_reason` dan `invoices.discount_approved_by`.

### Reward & Referral
- Reward rekomendasi dikreditkan sekali per invoice lunas lewat `member_reward_ledger` (persentase 1% sementara).
- Referral menolak self-referral dan rantai melingkar; referrer harus pasien aktif di company yang sama.
- UI reward dan diskon tier menampilkan banner bahwa aturan belum final.

### Refund
- Modul `src/actions/refunds.rs` + route `POST /pos/refunds` dan `POST /pos/refunds/{refund}/approve`.
- Refund dibatasi `payments.refund`/`payments.approve`, maker ≠ checker, tidak melebihi `paid - refunded`, dan menandai invoice `refunded` saat lunas dikembalikan.

### Tests
- `tests/business_rules.rs`: 7 test (deposit–kas, diskon per baris & clamp, reward sekali per invoice, refund limit & maker-checker).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --test-threads=1` (57 test), `npm run types:check`, `npm run check`, `npm run build` lulus.

## [0.3.0] — 2026-12-09 — Fase 2: Integritas Transaksi Klinik & Kasir

Rencana lengkap: [docs/planning/01-new/02-integritas-transaksi-klinik.md](../planning/01-new/02-integritas-transaksi-klinik.md).

### Transactions
- Nomor antrean atomik: tabel `visit_queue_counters`, upsert serial dalam transaksi, plus unique index `(branch, poli, business_date, queue_number)`. `MAX(queue_number)+1` dihapus.
- `visits.business_date` menyimpan tanggal bisnis Asia/Jakarta; visit dicatat dengan tanggal itu.
- Pembayaran mewajibkan shift kasir `open` (semua metode), sisa tagihan divalidasi, tunai harus menutup nominal, deposit harus milik pasien & cabang invoice.
- Harga tagihan POS dan penjualan langsung dihitung dari master product/treatment; `unit_price` dari browser tidak dipakai lagi.
- `invoice_items` kini unik per invoice, bukan global — produk/tindakan yang sama dapat dijual di invoice berbeda.
- `visit_number` memakai UUID heksadesimal penuh (sebelumnya prefix 8 karakter, bisa tabrakan).

### Documents
- PO, BTB/LPB, BKB, STO memakai `document_sequences` (`PO`, `BTB`, `BKB`, `STO`) dan format `NNNNN/BRANCH/TYPE/ROMAN/YEAR`.
- Tahun/bulan nomor dokumen diturunkan dari tanggal bisnis, bukan konstanta `2026, 12`.
- `sale_type` diseragamkan menjadi `direct_sale`; data lama dimigrasikan.

### Commissions & visits
- Komisi dibuat `pending` saat tindakan selesai, `earned` saat invoice lunas, `reversed` saat invoice di-void.
- Visit berpindah `examined → in_treatment` saat tindakan dimulai dan `completed` saat semua treatment selesai serta invoice lunas.

### Tests
- `tests/transaction_integrity.rs`: 13 test (antrean unik, shift wajib, harga server, kelebihan bayar, deposit lintas pasien, komisi pending→earned→reversed, replay idempotensi, desimal).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --test-threads=1` (51 test), `npm run types:check`, `npm run check`, `npm run build` lulus.

## [0.2.0] — 2026-12-08 — Fase 1: Keamanan & Otorisasi

Rencana lengkap: [docs/planning/01-new/](../planning/01-new/README.md).

### Security
- Permission baru: `marketing.manage`, `ecommerce.manage`, `treatments.manage`, `inventory.manage`, `finance.manage`, `finance.approve`.
- Marketing tidak lagi memakai `dashboard.view`; Ecommerce tidak lagi memakai `inventory.view`.
- `treatments.execute` kini ditegakkan untuk mulai/selesai tindakan; master tindakan memakai `treatments.manage`.
- Inventory: `inventory.manage` untuk master/PO, `inventory.adjust` untuk opname & stok manual, `inventory.receive`/`inventory.transfer` untuk penerimaan/mutasi.
- Keuangan: `finance.manage` untuk pendapatan/biaya, `finance.approve` untuk approve/tolak biaya, `deposits.manage` untuk top-up.
- `super_admin` tidak lagi otomatis mendapat `treatments.execute` (melengkapi BR-25 untuk rekam medis).
- Seeder idempoten: role tanpa baris matriks tidak menyimpan grant lama di luar `dashboard.view`.

### Scope & Privacy
- Helper `require_permission`, `require_branch_access`, `warehouse_ids_for_user`, `require_warehouse_access` di `src/actions/rbac.rs`.
- Inventory: semua daftar difilter gudang yang diizinkan; endpoint `warehouse_id`/detail memvalidasi akses gudang (`404` untuk cabang lain).
- Marketing & Ecommerce: seluruh query difilter `company_id`; aksi ID tertentu menolak data company lain.
- Foto klinis dipindah ke storage privat dan disajikan lewat `GET /clinical/photos/{photo}` (izin klinis + cabang).
- Export PDF POS kini mencatat `owner_id`/`branch_id`; status dan download hanya untuk pembuatnya.
- Menghapus middleware contoh (`example_middleware`) yang tidak melakukan apa pun.

### Tests
- `tests/security_authorization.rs`: 12 test negatif/positif untuk permission, scope gudang, foto klinis, kepemilikan export, BR-25, dan kelengkapan katalog permission.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run build` lulus.

## [0.1.0] — 2026-12-03

### Added (Implemented & Compiled/Tested)
- **Phase 0 (Audit & Baseline)**: Audit repository `laravel-rust 0.1.5` di `docs/technical/REPOSITORY_AUDIT.md` dan dokumen perencanaan lengkap di `docs/planning/`.
- **Phase 1 (Infrastructure)**: Aktivasi fitur `reverb` di `Cargo.toml`, konfigurasi Redis (`src/config/redis.rs`), helper scoping key `src/support/cache_keys.rs`, otorisasi channel `users.{user}`, `docker-compose.yml`, dan multi-stage `Dockerfile`.
- **Phase 2 (Database Foundation)**: Migrasi UUID v7 (`companies`, `branches`, `warehouses`, `departments`, `positions`, `document_sequences`), model & seeder 3 cabang resmi (`01` Cerme, `02` Duduk Sampeyan, `03` Giri-Kebomas), 4 gudang, 13 departemen, serta generator nomor dokumen atomik (`PL`, `APK`, `RES`, `BKM`, `BKB`, `BTB`, `ADJ`, `STO`, `INV`).
- **Phase 3 (Security & RBAC)**: Migrasi `users` & `sessions` ke UUID v7, RBAC 19 role + granular permissions, `user_branches`, login email/username dengan `Throttle`, isolasi cabang (`/branch-switch` & private channels), serta `audit_logs` append-only dengan redaksi rekursif data sensitif.
- **Phase 4 (Frontend Design System & Shell)**: `resources/css/tokens.css` (`DESIGN.md`), komponen reusable di `resources/js/components/` (`ui`, `layout`, `forms`, `tables`, `cards`, `feedback`, `shared`), halaman `auth/Login.tsx` (Desktop 50/50 & Mobile), dan `dashboard/Index.tsx` berbasis role tanpa flowchart PDF.
- **Phase 5 (Clinical Operations)**: Migrasi & model `patients`, `appointments`, `visits`, `medical_records`, `treatments`, `treatment_orders`, `prescriptions`; transaksi `register_visit` & `save_examination`; event Reverb `VisitAssigned`, `TreatmentOrdered`, `PrescriptionCreated`; serta halaman Inertia Pendaftaran, Pasien, Antrean Dokter, Pemeriksaan SOAP, dan Order Tindakan.
- **Phase 6 (Pharmacy & Integrated POS)**: Migrasi & model `pharmacy_orders`, `handovers`, `cashier_sessions`, `invoices`, `payments` (idempoten), `deposits` (anti-negatif), `treatment_packages`; hard-gate penyerahan barang hanya setelah `invoice.status == paid`; serta halaman Apotek, Web POS, dan Deposit.
- **Phase 7 (Inventory & Purchasing)**: Migrasi & seeder 14 kategori produk (`BC`..`RT`), model stok terpisah (`on_hand`, `reserved`, `in_transit`, `quarantined`), transaksi transfer `BKB` (`dispatch` & `receive`), serta Stok Opname `STO` dengan Maker-Checker approval.
- **Phase 8 (Supporting Modules & Reporting)**: Migrasi, model, handler, dan halaman untuk Keuangan (`Incomes`, `Expenses`), SDM (`Employees` Kartu/Daftar), Promo (`Events`), Ecommerce (`Allocations`), dan Laporan Apotek Rekap.
- **Phase 9 (Production Hardening)**: CI/CD workflow `.github/workflows/ci.yml` dan runbook `BACKUP_RESTORE.md`.

### Pending Client / Runtime Verification
- Eksekusi `laravel migrate` & `laravel db:seed` terhadap PostgreSQL + Redis aktif dan verifikasi UAT end-to-end (`UAT-01` s/d `UAT-29`) bersama client.
- Penutupan daftar keputusan `TBD` di `docs/planning/FLOW_ANALYSIS_COMPLETE.md` (partial payment, aturan substitusi obat, integrasi payment gateway, dan PPN).
