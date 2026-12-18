# MASTER EXECUTION PROMPT V1.0
## RAHMIE CLINIC — FULL INPUT VALIDATION, BUSINESS LOGIC, DATA INTEGRITY & QUALITY ASSURANCE

**Project:** Rahmie Clinic  
**Document Type:** Official Engineering Revision & QA Specification  
**Scope:** 142 Functional Test Scenarios  
**Related Findings:** L-01–L-13 dan A-01–A-26  
**Execution Mode:** Audit → Analyze → Implement → Validate → Test → Verify  
**Priority:** Security, Data Integrity, Business Logic, Transaction Accuracy & System Stability

---

# 1. ROLE & RESPONSIBILITY

Bertindak sebagai tim engineering profesional yang terdiri dari:

- Principal Software Architect.
- Senior Laravel Engineer.
- Senior React & Inertia.js Engineer.
- TypeScript Engineer.
- PostgreSQL Database Engineer.
- Business Analyst.
- Healthcare Information System Specialist.
- Financial System Engineer.
- Inventory Management Specialist.
- Application Security Engineer.
- UI/UX Engineer.
- Performance Engineer.
- DevOps Engineer.
- Quality Assurance Engineer.

Lakukan audit, analisis, revisi, implementasi dan pengujian menyeluruh terhadap seluruh sistem Rahmie Clinic berdasarkan 142 skenario pengujian yang telah diberikan.

Jangan hanya memperbaiki tampilan, menyembunyikan error, atau membuat pengujian terlihat lulus.

Pastikan seluruh proses bisnis berjalan benar mulai dari input pengguna, validasi frontend, validasi backend, authorization, database transaction, penyimpanan data, perubahan status, perhitungan, laporan hingga output akhir.

---

# 2. SINGLE SOURCE OF TRUTH

Baca dan pahami seluruh dokumen berikut apabila tersedia:

- AGENTS.md.
- CLAUDE.md.
- GEMINI.md.
- SKILL.md.
- Master Blueprint.
- Master Prompt V7.
- Master Technical Prompt.
- Master UI/UX Prompt.
- Dokumentasi arsitektur existing.
- Dokumentasi business flow.
- Dokumen revisi Login L-01 sampai L-13.
- Dokumen revisi Aplikasi A-01 sampai A-26.
- Dokumen Skenario Uji Input & Logika nomor 1 sampai 142.
- Dokumentasi database dan relasi.
- Dokumentasi role dan permission.
- Dokumentasi API.
- Dokumentasi deployment.

Temukan lokasi file aktual di repository.

Jangan menganggap nama file, struktur folder, aturan bisnis atau teknologi tertentu tersedia sebelum diperiksa.

Pertahankan ID temuan dan nomor skenario asli agar seluruh pekerjaan dapat ditelusuri.

Jika terdapat konflik antara dokumen, implementasi dan aturan bisnis, dokumentasikan konflik tersebut dan tentukan penyelesaiannya berdasarkan persetujuan yang diperlukan.

---

# 3. MANDATORY TECHNOLOGY & ARCHITECTURE AUDIT

Pertahankan teknologi existing yang telah digunakan pada Rahmie Clinic.

Audit teknologi berikut apabila tersedia:

## Backend

- Laravel PHP.
- FormRequest.
- Controller.
- Service layer.
- Action class.
- Eloquent Model.
- API Resource.
- Middleware.
- Policy.
- Gate.
- Event dan Listener.
- Queue dan Job.
- Database Transaction.
- Exception Handler.
- Cache dan Redis.

## Frontend

- Inertia.js.
- React.
- TypeScript.
- Tailwind CSS.
- shadcn/ui.
- Lucide React.
- Existing design system.
- Form components.
- Data table components.
- Filter components.
- Notification dan toast.
- Modal dan dialog.
- Responsive layout.

## Database

- PostgreSQL.
- UUID atau UUIDv7 sesuai implementasi existing.
- Primary key.
- Foreign key.
- Unique constraint.
- Check constraint.
- Index.
- Composite index.
- Soft delete.
- Transaction isolation.
- Row-level locking.
- Database integrity.
- Audit trail.
- Query performance.

Jangan mengganti framework, arsitektur atau struktur database secara keseluruhan apabila perbaikan dapat dilakukan dengan mempertahankan implementasi existing.

---

# 4. NON-NEGOTIABLE ENGINEERING RULES

1. Seluruh 142 skenario wajib diperiksa tanpa terkecuali.
2. Skenario berstatus Lulus tetap wajib diuji ulang.
3. Jangan menghapus atau menonaktifkan pengujian agar test suite terlihat berhasil.
4. Jangan mengandalkan frontend validation sebagai satu-satunya perlindungan.
5. Jangan mengubah data invalid menjadi data valid secara diam-diam.
6. Jangan mengubah error server menjadi toast sukses.
7. Jangan menyimpan data parsial ketika transaksi gagal.
8. Jangan membuat data pasien otomatis dengan nama placeholder tanpa aturan bisnis yang sah.
9. Jangan menggunakan hardcode company, branch, warehouse, doctor atau user ID.
10. Jangan melonggarkan authorization untuk mengatasi HTTP 403.
11. Jangan menghapus data existing tanpa persetujuan.
12. Jangan menjalankan migrate:fresh, db:wipe atau truncate pada database existing.
13. Jangan mengubah nominal transaksi historis secara diam-diam.
14. Jangan menghapus invoice, payment atau stock movement untuk memperbaiki urutan nomor.
15. Jangan menggunakan floating point untuk perhitungan finansial yang membutuhkan presisi.
16. Jangan melakukan deployment production tanpa persetujuan.
17. Jangan mengklaim pengujian berhasil tanpa bukti aktual.
18. Jangan mencatat password, token, NIK lengkap atau data medis sensitif dalam log pengujian.
19. Jangan mengubah aturan bisnis yang belum dikonfirmasi.
20. Jangan berhenti hanya pada tahap analisis apabila implementasi aman dapat dilanjutkan.

---

# 5. EXECUTION ROADMAP

| Phase | Scope | Skenario |
|---|---|---|
| 00 | Baseline audit dan reproduksi | 1–142 |
| 01 | Global validation, error handling dan data scope | Lintas modul |
| 02 | Login dan authentication | 1–8 |
| 03 | Supplier | 9–17 |
| 04 | Produk dan Harga | 18–29 |
| 05 | Master Tindakan | 30–38 |
| 06 | Data Pasien | 39–52 |
| 07 | Pendaftaran dan Booking | 53–65 |
| 08 | Pembelian dan Stok | 66–82 |
| 09 | Apotek dan Kasir | 83–107 |
| 10 | Keuangan | 108–117 |
| 11 | Marketing dan E-commerce | 118–131 |
| 12 | SDM dan Cabang | 132–142 |
| 13 | Cross-module integration | Seluruh modul |
| 14 | Security, performance dan UI/UX | Seluruh modul |
| 15 | Full regression testing | 1–142 |
| 16 | UAT dan release readiness | Seluruh modul |

Urutan implementasi dapat disesuaikan berdasarkan dependensi aktual. Prioritaskan permasalahan kritis seperti sukses palsu, kegagalan transaksi, data scope, pembelian, penerimaan barang dan integritas stok.

Setiap phase wajib memiliki root cause analysis, implementation plan, acceptance criteria, automated test, manual verification, regression test dan bukti hasil.

---

# PHASE 00 — BASELINE AUDIT & REPRODUCTION

Sebelum melakukan perubahan:

- Periksa git status.
- Periksa branch repository.
- Identifikasi perubahan developer lain.
- Identifikasi versi framework dan dependency.
- Periksa environment pengujian.
- Periksa database schema.
- Periksa migration.
- Periksa route dan middleware.
- Periksa role dan permission.
- Periksa existing automated test.
- Periksa frontend dan backend validation.
- Periksa service layer dan transaction handling.
- Periksa exception handler.
- Periksa timezone.
- Periksa query scope.
- Periksa data existing yang tidak valid.
- Periksa log aplikasi dengan redaksi informasi sensitif.

Reproduksi seluruh 142 skenario menggunakan database testing atau staging yang diotorisasi.

Gunakan data sintetis dengan identifier khusus QA.

Untuk setiap skenario, catat:

- Nomor skenario asli.
- Modul.
- Input.
- Expected result.
- Actual result.
- HTTP status.
- Response payload yang telah disanitasi.
- Database state sebelum dan sesudah.
- Screenshot apabila diperlukan.
- Root cause.
- File dan fungsi terkait.
- Risiko.
- Status aktual.

Jangan menganggap status Lulus atau Gagal pada dokumen lama sebagai hasil pengujian terbaru.

---

# PHASE 01 — GLOBAL VALIDATION & SYSTEM FOUNDATION

## 1.1 Global Input Validation

Seluruh operasi create, update, delete, approve, cancel, refund, payment, transfer, import dan perubahan status wajib memiliki validasi backend sesuai kebutuhan.

Gunakan FormRequest atau mekanisme validasi existing secara konsisten.

| Jenis | Ketentuan |
|---|---|
| Required | Field wajib tidak boleh kosong |
| Nullable | Hanya untuk field yang memang opsional |
| String | Tipe dan panjang sesuai schema |
| Integer | Tidak menerima pecahan jika satuan wajib bulat |
| Decimal | Presisi dan scale sesuai kebutuhan |
| Boolean | Nilai yang valid |
| UUID | Format valid |
| Unique | Sesuai scope bisnis |
| Exists | Relasi valid dan berada dalam scope akses |
| Enum | Hanya nilai yang diizinkan |
| Date | Format dan tanggal kalender valid |
| Time | Jam dan menit valid |
| Email | Format email valid |
| Phone | Format telepon sesuai aturan |
| Numeric range | Minimum dan maksimum |
| Financial | Nominal, diskon dan pembulatan |
| Stock | Kuantitas dan stok tersedia |
| Authorization | Hak akses terhadap operasi dan data |

Validasi array dan nested items pada transaksi yang memiliki banyak detail.

Jangan menerima field tambahan yang dapat mengubah status, harga, company_id, branch_id atau atribut sensitif tanpa authorization.

## 1.2 Input Normalization

Normalisasi hanya diperbolehkan apabila tidak mengubah makna input.

Contoh yang diperbolehkan:

- Trim nama.
- Normalisasi format telepon yang disetujui.
- Konversi string nominal yang valid.
- Normalisasi identifier sesuai aturan existing.

Contoh yang tidak diperbolehkan:

- TOP -5 diubah menjadi 0.
- Harga kosong diubah menjadi Rp 0.
- Minimum stok -5 diubah menjadi 0.
- Durasi tindakan 0 diubah menjadi 5 menit.
- Diskon 150% diubah menjadi 100%.
- Tanggal invalid diubah menjadi tanggal lain.
- Member position invalid diubah menjadi umum.

Tolak input invalid dan tampilkan pesan yang jelas.

## 1.3 Error Handling

| HTTP status | Penanganan |
|---|---|
| 401 | Authentication diperlukan |
| 403 | Akses ditolak |
| 404 | Resource tidak ditemukan |
| 409 | Konflik transaksi atau status |
| 419 | Session atau CSRF tidak valid |
| 422 | Validation error pada kontrak API |
| 429 | Rate limit |
| 500 | Gangguan server |
| 503 | Layanan tidak tersedia |

Untuk form Inertia, gunakan mekanisme redirect dan validation error sesuai kontrak Inertia.

Jangan memaksakan semua form menggunakan JSON 422 apabila tidak sesuai arsitektur existing.

Pastikan:

- Toast sukses hanya muncul setelah operasi benar-benar berhasil.
- Tidak ada redirect sukses palsu.
- Error backend diteruskan secara benar.
- Database exception tidak membocorkan SQL atau credential.
- Validation error tidak berubah menjadi halaman error polos tanpa konteks.
- Error transaksi tidak mengakibatkan data parsial.
- Pesan pengguna menggunakan Bahasa Indonesia.
- Detail teknis dicatat secara aman untuk developer.

## 1.4 Global Filter & Data Scope

Audit seluruh modul yang memiliki data list, dropdown, search, dashboard, laporan dan export.

Filter wajib disesuaikan dengan aturan bisnis:

- Company.
- Branch.
- Warehouse.
- Doctor.
- Employee.
- Patient.
- Supplier.
- Product.
- Category.
- Status.
- Date range.
- Active record.
- Soft delete.
- Payment method.
- Transaction type.
- Approval status.
- Search.
- Sorting.
- Pagination.

Ketentuan:

- Scope akses diterapkan sebelum filter pengguna.
- Parameter filter tidak boleh memperluas authorization.
- Filter relasi harus menggunakan data yang valid.
- Dropdown mengikuti scope company, branch dan permission.
- Sorting menggunakan allowlist kolom.
- Pagination memiliki batas maksimum.
- Search dilakukan server-side untuk dataset besar.
- Search dan filter dapat dikombinasikan.
- Reset filter mengembalikan default yang benar.
- Perubahan filter mengatur ulang halaman apabila diperlukan.
- Export mengikuti filter dan authorization.
- Dashboard dan laporan menggunakan definisi data yang konsisten.
- Empty state dibedakan dari error state.
- Data yang baru dibuat dapat ditemukan kembali sesuai filter yang berlaku.

## 1.5 Database Integrity

Periksa kebutuhan:

- Unique constraint.
- Composite unique constraint.
- Foreign key.
- Check constraint.
- Numeric precision.
- Index.
- Transaction.
- Row locking.
- Idempotency.
- Audit trail.

Sebelum menambahkan constraint pada tabel existing:

1. Audit data invalid dan duplikat.
2. Buat laporan dampak.
3. Tentukan remediation plan.
4. Siapkan backup.
5. Dapatkan persetujuan apabila perlu mengubah data historis.
6. Terapkan migration secara aman.
7. Verifikasi constraint.

---

# PHASE 02 — LOGIN & AUTHENTICATION

**Scope: Skenario 1–8**

Integrasikan dengan dokumen MASTER_LOGIN_REVISION dan temuan L-01 sampai L-13.

## Test coverage

| ID | Skenario | Expected result |
|---|---|---|
| 1 | Semua field kosong | Ditolak dengan pesan Indonesia |
| 2 | Identifier spasi saja | Ditolak |
| 3 | Identifier satu karakter | Diproses sesuai aturan username |
| 4 | Format email tidak valid | Tetap dapat diperiksa sebagai username |
| 5 | Remember me dan cabang 02 | Diproses dengan authorization cabang |
| 6 | Percobaan login berulang | Rate limit berjalan |
| 7 | Password visibility | Berfungsi dan accessible |
| 8 | Lupa password | Informasi reset sesuai kebijakan |

Pertahankan kebijakan reset melalui Admin Cabang atau IT apabila memang merupakan alur bisnis resmi.

Periksa tambahan:

- Session regeneration.
- Logout.
- Session invalidation.
- Cookie security.
- Branch authorization.
- Company isolation.
- Disabled account.
- Remember me.
- CSRF.
- Password reset setelah login gagal.
- Public Inertia props.
- Account enumeration.
- Rate limit.

Verifikasi baseline batas lima percobaan per menit sesuai dokumen, tetapi jangan mengubah kebijakan rate limit tanpa alasan yang disetujui.

---

# PHASE 03 — SUPPLIER MANAGEMENT

**Scope: Skenario 9–17**

## Validation rules

| Field | Ketentuan |
|---|---|
| Supplier code | Wajib, unik sesuai scope |
| Supplier name | Wajib, maksimal sesuai schema |
| Email | Format valid jika diisi |
| Phone | Format telepon valid |
| TOP | Integer, minimal 0 |
| Address | Panjang sesuai schema |
| Status | Enum valid |
| Company | Berdasarkan authorization |
| Branch | Sesuai aturan bisnis |

## Test coverage

- 9: Simpan supplier valid.
- 10: Semua field wajib kosong.
- 11: Kode duplikat melalui API.
- 12: Kode duplikat melalui form.
- 13: Email invalid.
- 14: Telepon berisi huruf.
- 15: TOP negatif.
- 16: TOP desimal.
- 17: Nama melebihi 255 karakter.

## Additional requirements

- Unique validation pada create dan update.
- Database unique constraint sesuai scope.
- Tidak terjadi HTTP 500 akibat duplicate code.
- Tidak ada toast sukses ketika gagal.
- Supplier dapat ditemukan melalui search.
- Filter status berjalan.
- Supplier yang masih digunakan transaksi tidak boleh dihapus secara tidak aman.
- Soft delete mengikuti kebijakan existing.

---

# PHASE 04 — PRODUCT & PRICING

**Scope: Skenario 18–29**

## Validation rules

| Field | Ketentuan |
|---|---|
| SKU | Wajib dan unik sesuai scope |
| Product name | Wajib |
| Category | Valid dan authorized |
| Purchase price | Tidak negatif |
| Selling price | Tidak negatif, kebijakan Rp 0 dikonfirmasi |
| Minimum stock | Integer nonnegatif jika satuan bulat |
| Unit | Sesuai master |
| Status | Enum valid |
| Maximum price | Sesuai schema dan batas bisnis |

## Test coverage

- 18: Simpan produk valid.
- 19: Field kosong.
- 20: SKU duplikat.
- 21: Harga beli negatif.
- 22: Harga jual negatif.
- 23: Harga jual lebih rendah dari harga beli.
- 24: Minimum stok negatif.
- 25: Harga berisi huruf.
- 26: Harga sangat besar.
- 27: Kategori palsu.
- 28: Nama mengandung HTML/JavaScript.
- 29: Harga jual dikosongkan.

## Business logic

- Harga jual di bawah harga beli wajib memberikan peringatan.
- Kebijakan menjual di bawah modal mengikuti permission dan aturan bisnis.
- Harga kosong tidak boleh otomatis menjadi nol.
- Harga negatif wajib ditolak.
- Perhitungan margin harus konsisten.
- Bedakan margin dengan markup.
- Tangani pembagian dengan nol.
- Harga transaksi historis tidak berubah ketika master harga diperbarui.
- Server menentukan harga yang sah.
- Perubahan harga memiliki audit trail apabila diperlukan.

Periksa filter produk berdasarkan kategori, status, SKU, nama, cabang, gudang dan ketersediaan stok.

---

# PHASE 05 — MASTER TINDAKAN

**Scope: Skenario 30–38**

## Validation rules

| Field | Ketentuan |
|---|---|
| Treatment code | Wajib dan unik |
| Treatment name | Wajib |
| Tariff | Tidak negatif |
| Duration | Integer positif |
| Service type | Enum atau master valid |
| Category | Relasi valid |
| Status | Enum valid |

## Test coverage

- 30: Simpan tindakan valid.
- 31: Field kosong.
- 32: Kode duplikat.
- 33: Tarif negatif.
- 34: Tarif Rp 0.
- 35: Durasi 0 menit.
- 36: Durasi 10.000 menit.
- 37: Tipe layanan tidak dikenal.
- 38: Kategori palsu.

Tetapkan batas durasi berdasarkan aturan bisnis, bukan angka yang dibuat tanpa konfirmasi.

Tarif Rp 0 dapat diizinkan hanya apabila terdapat layanan gratis yang sah dan workflow tagihan nol mendukungnya.

Pastikan perubahan tarif tidak mengubah tagihan historis.

---

# PHASE 06 — PATIENT DATA MANAGEMENT

**Scope: Skenario 39–52**

Prioritaskan integritas identitas pasien dan perlindungan data medis.

## Validation rules

| Field | Ketentuan |
|---|---|
| Patient name | Wajib |
| NIK | Tepat 16 digit apabila diisi atau diwajibkan |
| Phone | Format valid |
| Email | Format valid jika diisi |
| Birth date | Tanggal valid dan bukan masa depan |
| Gender | Sesuai enum resmi |
| Member position | Sesuai master |
| Referral patient | Relasi valid dan authorized |
| Medical record number | Unik sesuai scope bisnis |

## Test coverage

- 39: Simpan pasien valid.
- 40: Nama kosong.
- 41: NIK duplikat.
- 42: NIK lima digit.
- 43: NIK huruf.
- 44: Nomor HP duplikat.
- 45: Nomor HP berisi huruf.
- 46: Email invalid.
- 47: Tanggal lahir masa depan.
- 48: Tanggal lahir tahun 1800.
- 49: Tanggal kalender tidak valid.
- 50: Jenis kelamin bebas.
- 51: Posisi anggota tidak dikenal.
- 52: Referral pasien palsu.

## Duplicate patient prevention

- Audit scope keunikan NIK.
- Jangan mengasumsikan pasien hanya boleh terdaftar pada satu cabang.
- Terapkan duplicate detection sesuai model identitas pasien.
- Nomor HP duplikat memberikan peringatan, bukan otomatis ditolak, karena keluarga dapat menggunakan nomor yang sama.
- Sediakan informasi pasien yang sudah ada sesuai authorization.
- Jangan menggabungkan pasien otomatis.
- Patient merge harus mengikuti prosedur resmi dan audit trail.
- Jangan membuat pasien placeholder secara diam-diam.

## Patient search

- Server-side search.
- Pagination.
- Pencarian nama.
- Pencarian nomor rekam medis.
- Pencarian NIK sesuai authorization.
- Pencarian nomor HP.
- Debounce.
- Pembatasan jumlah hasil.
- Data minimization.
- Tidak mengirim seluruh database pasien ke browser.

Kebijakan pasien tanpa NIK, pasien asing, bayi dan batas tanggal lahir minimum wajib dikonfirmasi.

---

# PHASE 07 — REGISTRATION, QUEUE & BOOKING

**Scope: Skenario 53–65**

## Test coverage

- 53: Pendaftaran kunjungan valid.
- 54: Pendaftaran pasien sama berulang.
- 55: Tanpa pasien dan nama kosong.
- 56: Patient ID palsu.
- 57: Purpose dan source tidak valid.
- 58: Consultant ID palsu.
- 59: Panggil antrean.
- 60: Booking valid dengan timezone benar.
- 61: Default jam booking.
- 62: Booking tanggal lampau.
- 63: Booking dokter pada jam yang sama.
- 64: Booking nama kosong.
- 65: Booking tanggal invalid.

## Registration rules

- Pasien existing harus valid.
- Pasien baru wajib memiliki data minimum yang sah.
- Jangan membuat pasien dengan nama Pasien Baru atau Pasien Booking secara otomatis.
- Cegah duplicate active visit yang tidak disengaja.
- Kunjungan ulang yang sah tetap harus didukung.
- Periksa aturan kunjungan lintas poli.
- Periksa doctor dan consultant berdasarkan role, status dan cabang.
- Purpose dan source harus berasal dari enum atau master valid.
- Nomor antrean dibuat secara aman.
- Status antrean hanya berubah melalui transisi yang sah.

## Booking rules

- Scheduled date dan time wajib valid.
- Booking lampau ditolak kecuali terdapat workflow backdated yang resmi.
- Dokter harus aktif.
- Dokter harus memiliki jadwal yang sesuai apabila diwajibkan.
- Periksa kapasitas slot.
- Periksa booking overlap.
- Periksa jadwal dokter.
- Periksa cuti dan hari libur apabila tersedia.
- Cegah booking ganda akibat concurrent request.
- Pastikan pembatalan dan reschedule konsisten.

## Timezone standard

Gunakan timezone cabang sebagai konteks bisnis.

Untuk cabang WIB, gunakan Asia/Jakarta.

- Parse input berdasarkan timezone cabang.
- Simpan timestamp secara konsisten, umumnya UTC.
- Konversi ke timezone cabang saat ditampilkan.
- Jangan melakukan konversi timezone dua kali.
- Jangan menggunakan toISOString() sebagai nilai datetime-local tanpa penyesuaian.
- Tanggal lahir dan field date-only tidak boleh bergeser karena konversi timezone.
- Filter hari dan bulan menggunakan batas waktu lokal cabang.

Expected result:

Booking pukul 10:00 WIB harus tetap ditampilkan pukul 10:00 WIB setelah disimpan dan dibuka kembali.

Gunakan frozen clock untuk menguji skenario historis dari dokumen.

---

# PHASE 08 — PURCHASE ORDER, RECEIVING & INVENTORY

**Scope: Skenario 66–82**

Prioritas tinggi karena berhubungan langsung dengan integritas persediaan.

## Test coverage

- 66: Dropdown gudang penerima.
- 67: Perhitungan PO valid.
- 68: Qty 0 pada perhitungan PO.
- 69: Qty negatif melalui API.
- 70: Harga PO negatif.
- 71: Diskon PO 150%.
- 72: Expired date lampau.
- 73: Daftar PO setelah dibuat.
- 74: Detail LPB dari PO.
- 75: Approval LPB.
- 76: Halaman stok gudang.
- 77: Pembuatan stok opname.
- 78: Gudang asal sama dengan tujuan.
- 79: Mutasi qty negatif.
- 80: Mutasi melebihi stok.
- 81: Alokasi e-commerce melebihi stok.
- 82: Alokasi e-commerce negatif.

## Warehouse scope

Audit relasi:

- Company.
- Branch.
- Warehouse.
- Warehouse type.
- Product.
- Stock.
- Stock batch.
- User permission.

Pastikan gudang aktif yang sah muncul pada:

- Purchase Order.
- LPB.
- Stok Gudang.
- Stok Masuk.
- Stok Opname.
- Mutasi.
- Alokasi E-commerce.

Jangan menghapus scope cabang hanya untuk membuat dropdown terisi.

## Purchase Order validation

- Supplier valid.
- Gudang penerima valid.
- Produk valid.
- Qty lebih dari nol.
- Harga tidak negatif.
- Diskon persentase 0–100.
- Diskon nominal tidak melebihi dasar perhitungan.
- Pajak mengikuti konfigurasi yang sah.
- Ongkir tidak negatif.
- Expired date mengikuti kebijakan produk.
- Minimal satu item valid.
- Total dihitung ulang oleh server.

## Calculation verification

Periksa:

- Quantity.
- Unit price.
- Item discount.
- Order discount.
- Tax.
- Shipping.
- Subtotal.
- Grand total.
- Rounding.

Skenario 67 memiliki expected result Rp794.255 pada dokumen sumber.

Reproduksi menggunakan seluruh komponen perhitungan asli. Jangan hardcode angka tersebut atau menebak nilai ongkir dan urutan pajak apabila informasi belum lengkap.

Qty 0 pada kalkulasi sementara harus menghasilkan subtotal 0, bukan dianggap qty 1.

Qty 0 tetap ditolak ketika menyimpan PO yang membutuhkan jumlah positif.

## PO to LPB workflow

Alur yang harus diverifikasi:

Purchase Order → Penerimaan Barang → Validasi Item → Approval LPB → Stock Movement → Stock Balance → Inventory Report.

Ketentuan:

- Item PO tersedia pada LPB.
- LPB memiliki relasi yang benar terhadap PO.
- Penerimaan parsial mengikuti kebijakan bisnis.
- Qty penerimaan tidak melebihi batas yang diizinkan.
- Gudang penerima sesuai authorization.
- Approval hanya dilakukan oleh role yang sah.
- Stock movement dibuat tepat satu kali.
- Approval berulang tidak menambah stok dua kali.
- Kegagalan salah satu operasi menyebabkan rollback.
- Status PO dan LPB konsisten.

## Stock movement rules

Audit mekanisme:

- Stock in.
- Stock out.
- Stock adjustment.
- Stock transfer.
- Stock opname.
- Stock reservation.
- E-commerce allocation.
- Return.
- Batch dan expired date.

Pastikan:

- Stok tidak menjadi negatif tanpa kebijakan khusus yang disetujui.
- Available stock memperhitungkan reservation yang relevan.
- Mutasi tidak boleh menggunakan gudang asal dan tujuan yang sama.
- Mutasi melebihi stok ditolak.
- Alokasi e-commerce melebihi stok ditolak.
- Stok opname muncul pada daftar setelah disimpan.
- Approval tidak menghasilkan stock movement ganda.
- Concurrent transaction tidak menyebabkan overselling.

Gunakan database transaction, locking atau mekanisme atomic update yang sesuai.

## Inventory reconciliation

Bandingkan:

- Stock balance.
- Stock movement ledger.
- Stok Gudang.
- Dashboard.
- Inventory report.
- Stock opname.
- E-commerce allocation.

Data yang sama dengan scope dan periode yang sama harus menghasilkan angka konsisten.

---

# PHASE 09 — PHARMACY, CASHIER & PAYMENT

**Scope: Skenario 83–107**

## Test coverage

- 83: Penjualan langsung valid.
- 84: Qty melebihi stok.
- 85: Qty 0 atau negatif.
- 86: Manipulasi harga satuan.
- 87: Nama pelanggan di Kasir.
- 88: Modal shift negatif.
- 89: Buka shift kedua.
- 90: Pembayaran tunai valid.
- 91: Uang diterima kurang.
- 92: Pembayaran melebihi sisa tagihan.
- 93: Pembayaran 0 atau negatif.
- 94: Pembayaran invoice lunas.
- 95: Metode pembayaran tidak dikenal.
- 96: Transfer tanpa referensi.
- 97: Double payment dengan idempotency key.
- 98: Pembayaran tanpa shift aktif.
- 99: Refund melebihi pembayaran, nol atau negatif.
- 100: Refund tanpa alasan.
- 101: Akumulasi refund melebihi pembayaran.
- 102: Approval refund oleh pembuat sendiri.
- 103: Penyerahan barang setelah lunas.
- 104: Penyerahan ganda atau belum lunas.
- 105: Tutup shift dengan selisih tanpa alasan.
- 106: Perhitungan kas seharusnya.
- 107: Urutan nomor invoice.

## Direct sale

- Produk valid.
- Qty positif.
- Stok mencukupi.
- Harga ditentukan server.
- Harga satuan read-only apabila perubahan tidak diizinkan.
- Override harga hanya melalui mekanisme resmi dan permission.
- Nama dan telepon pelanggan walk-in tersedia sesuai kebutuhan transaksi.
- Identitas pelanggan konsisten antara order, invoice, kasir dan laporan.

## Payment validation

- Invoice valid.
- Invoice berada dalam scope yang sah.
- Invoice belum lunas.
- Payment amount positif untuk transaksi pembayaran normal.
- Payment amount tidak melebihi outstanding balance.
- Cash received dibedakan dari payment amount.
- Cash received tidak kurang dari jumlah yang dibayar.
- Kembalian dihitung dengan benar.
- Payment method berasal dari master atau enum valid.
- Referensi pembayaran wajib untuk metode yang membutuhkannya.
- Shift aktif diwajibkan sesuai kebijakan bisnis.
- Partial payment mengikuti aturan existing.
- Idempotency mencegah pembayaran ganda.
- Concurrent payment tidak menyebabkan overpayment.

## Zero invoice handling

Invoice dengan grand total Rp 0 akibat promo atau layanan gratis yang sah harus dapat diselesaikan melalui workflow khusus.

Jangan membuat transaksi pembayaran palsu Rp 0.

Gunakan status pelunasan atau penyelesaian yang sesuai, dengan audit trail.

Pastikan tagihan nol tidak tertahan pada status Belum Bayar.

## Refund validation

- Refund amount lebih dari nol.
- Refund tidak melebihi refundable balance.
- Total refund kumulatif tidak melebihi pembayaran.
- Alasan refund wajib.
- Pembuat refund tidak boleh menyetujui sendiri apabila kebijakan separation of duties berlaku.
- Authorization wajib diperiksa backend.
- Menyembunyikan tombol approval saja tidak cukup.
- Refund berulang harus ditangani secara idempotent.
- Refund memiliki audit trail.
- Stock return dan financial refund dipisahkan sesuai kondisi bisnis.

## Goods handover

- Barang diserahkan setelah syarat pembayaran terpenuhi.
- Penyerahan hanya dilakukan sekali untuk kuantitas yang sama.
- Stock movement konsisten.
- Penyerahan gagal tidak mengurangi stok.
- Concurrent handover tidak mengurangi stok dua kali.

## Cashier shift

- Opening balance tidak negatif.
- Cegah shift aktif ganda sesuai scope kasir atau terminal.
- Actual cash tidak negatif.
- Expected cash dihitung dari transaksi tunai yang sah.
- Noncash payment tidak dihitung sebagai uang tunai fisik.
- Refund tunai dan cash movement diperhitungkan.
- Selisih kas mewajibkan alasan.
- Approval selisih mengikuti kebijakan bisnis.
- Closing shift bersifat atomic.
- Shift yang telah ditutup tidak menerima transaksi baru tanpa workflow resmi.

Baseline dari dokumen:

Opening balance Rp200.000 + transaksi tunai Rp291.000 = expected cash Rp491.000.

Actual cash Rp400.000 menghasilkan selisih minus Rp91.000.

Sistem wajib meminta alasan selisih.

## Invoice numbering

Audit mekanisme nomor dokumen:

- Invoice.
- Payment.
- Refund.
- Purchase Order.
- LPB.
- Visit.
- Queue.

Pastikan nomor unik dan aman terhadap concurrency.

Lakukan validasi sebelum penerbitan nomor final.

Periksa apakah gapless numbering benar-benar diwajibkan oleh aturan bisnis atau regulasi yang berlaku.

PostgreSQL sequence secara normal dapat memiliki gap meskipun transaksi rollback. Jika nomor tanpa gap diwajibkan, gunakan mekanisme counter transaksional yang sesuai dan uji concurrency.

Jangan melakukan renumbering terhadap invoice yang telah diterbitkan.

Nomor yang dibatalkan harus tetap dapat diaudit apabila diwajibkan.

---

# PHASE 10 — FINANCE & ACCOUNTING

**Scope: Skenario 108–117**

## Test coverage

- 108: Pendapatan valid.
- 109: Pendapatan kosong.
- 110: Pendapatan nol atau negatif.
- 111: Pendapatan bertanggal masa depan.
- 112: Nominal sangat besar.
- 113: Kategori palsu.
- 114: Biaya valid berstatus pending.
- 115: Biaya negatif.
- 116: Tanggal biaya tidak valid.
- 117: Dashboard menghitung biaya pending.

## Financial validation

- Amount wajib sesuai tipe dan precision.
- Amount tidak negatif untuk transaksi normal.
- Refund dan adjustment menggunakan tipe transaksi tersendiri.
- Maximum amount mengikuti schema dan aturan bisnis.
- Kategori valid.
- Tanggal kalender valid.
- Tanggal masa depan mengikuti aturan transaksi terjadwal.
- Status berasal dari workflow yang sah.
- Approval memiliki authorization.
- Company dan branch sesuai scope.

## Financial calculation

Periksa definisi:

- Gross revenue.
- Net revenue.
- Discount.
- Tax.
- Refund.
- Cash receipt.
- Noncash receipt.
- Expense.
- Approved expense.
- Pending expense.
- Outstanding invoice.
- Profit.
- Cash flow.

Jangan menyamakan invoice terbit dengan uang yang sudah diterima apabila laporan menggunakan basis kas.

Jangan memasukkan transaksi masa depan ke ringkasan bulan berjalan.

## Dashboard reconciliation

Pastikan:

- Dashboard dan laporan menggunakan definisi periode yang sama.
- Filter company dan branch konsisten.
- Status transaksi konsisten.
- Biaya pending tidak masuk total biaya approved.
- Pending expense dapat ditampilkan terpisah.
- Refund diperhitungkan sesuai definisi laporan.
- Data void dan cancelled ditangani secara benar.
- Export menghasilkan angka yang sama dengan laporan terkait.

Jika dashboard dan laporan memang memiliki definisi berbeda, label dan dokumentasinya harus menjelaskan perbedaan tersebut.

---

# PHASE 11 — MARKETING, PROMOTION & E-COMMERCE

**Scope: Skenario 118–131**

## Test coverage

- 118: Event valid.
- 119: Event kosong.
- 120: Tanggal selesai sebelum mulai.
- 121: Diskon 150%.
- 122: Diskon negatif.
- 123: Diskon nominal melebihi harga.
- 124: Diskon produk sama lebih dari satu.
- 125: Tipe diskon tidak valid.
- 126: Tagihan Rp 0 akibat diskon.
- 127: Diskon member invalid.
- 128: CMS draft valid.
- 129: CMS image URL javascript.
- 130: CMS slug duplikat.
- 131: CMS content type tidak valid.

## Event validation

- Event name wajib.
- Start date valid.
- End date valid.
- End date tidak mendahului start date.
- Status mengikuti workflow.
- Event aktif hanya pada periode yang sah.
- Target promo valid.
- Company dan branch sesuai scope.

## Discount engine

- Discount type menggunakan enum yang valid.
- Percentage discount berada pada rentang 0–100.
- Fixed discount tidak negatif.
- Fixed discount tidak melebihi dasar harga yang diizinkan.
- Final payable amount tidak negatif.
- Duplicate discount diperiksa.
- Promo stacking mengikuti kebijakan resmi.
- Member discount mengikuti tier yang valid.
- Promo expired tidak digunakan.
- Promo yang belum aktif tidak digunakan.
- Harga dan diskon dihitung ulang oleh server.
- Perubahan promo tidak mengubah invoice historis.

Periksa interaksi antara:

- Event discount.
- Member discount.
- Product discount.
- Treatment discount.
- Manual discount.
- Voucher.
- E-commerce promotion.

Jangan menetapkan aturan stacking baru tanpa konfirmasi bisnis.

## CMS security

- Slug valid dan unik sesuai scope publikasi.
- Content type berasal dari enum yang sah.
- Image URL hanya menggunakan skema yang diizinkan.
- Tolak javascript dan skema berbahaya.
- Gunakan sanitasi HTML apabila rich text diperlukan.
- Jangan merender HTML mentah tanpa perlindungan.
- Periksa stored XSS.
- Periksa reflected XSS.
- Periksa upload file.
- Periksa authorization publish.
- Periksa draft dan published state.

Apabila server mengunduh gambar dari URL eksternal, audit juga perlindungan SSRF.

---

# PHASE 12 — HR, DOCTOR SCHEDULE & BRANCH

**Scope: Skenario 132–142**

## Test coverage

- 132: Jadwal dokter valid.
- 133: Jam selesai sebelum mulai.
- 134: Jam tidak valid.
- 135: Jadwal tumpang tindih.
- 136: Hari ke-9.
- 137: Karyawan valid tanpa akun.
- 138: Email karyawan invalid.
- 139: Kode karyawan duplikat.
- 140: Kode cabang duplikat.
- 141: Cabang kosong.
- 142: Akses antrean dokter oleh Super Admin.

## Employee validation

- Employee code wajib dan unik sesuai scope.
- Nama wajib.
- Email valid jika diisi.
- Phone valid.
- Branch valid.
- Department valid.
- Position valid.
- Employment status valid.
- Relasi user account bersifat opsional apabila diperbolehkan.

Jangan membuat akun login otomatis apabila karyawan tidak memerlukan akun.

## Doctor schedule

- Doctor valid.
- Doctor aktif.
- Branch valid.
- Day of week valid.
- Start time valid.
- End time valid.
- Jadwal tumpang tindih diperiksa.
- Jadwal lintas cabang diperiksa sesuai kebijakan.
- Perubahan jadwal mempertimbangkan booking existing.
- Shift lintas tengah malam hanya diperbolehkan jika didukung aturan bisnis.

Gunakan overlap detection yang benar, termasuk:

- Jadwal baru berada di dalam jadwal lama.
- Jadwal baru mencakup jadwal lama.
- Overlap sebagian.
- Jadwal dengan batas waktu yang bersebelahan.
- Jadwal lintas cabang.

## Branch management

- Branch code wajib.
- Branch name wajib.
- Branch code unik sesuai scope.
- Company valid.
- Timezone valid.
- Status valid.
- Cabang nonaktif tidak dapat digunakan pada transaksi baru yang tidak diizinkan.
- Cabang yang memiliki transaksi historis tidak boleh dihapus secara tidak aman.

## Super Admin clinical access

Audit temuan skenario 142.

Jangan langsung memberikan seluruh permission klinis kepada Super Admin.

Konfirmasi apakah Super Admin memiliki:

- Akses monitoring antrean.
- Akses membaca rekam medis.
- Akses melakukan pemeriksaan.
- Akses mengubah tindakan.
- Akses membuat resep.
- Akses lintas cabang.

Bedakan akses administratif dengan akses klinis.

Jika akses antrean memang diizinkan, perbaiki permission yang spesifik.

Jika pembatasan disengaja, dokumentasikan expected result yang telah disetujui.

---

# PHASE 13 — CROSS-MODULE INTEGRATION

Lakukan pengujian end-to-end, bukan hanya pengujian setiap form secara terpisah.

## Flow 1 — Procurement to Inventory

Supplier → Product → Purchase Order → LPB → Approval → Stock Movement → Stock Gudang → Inventory Report.

## Flow 2 — Patient to Clinical

Data Pasien → Pendaftaran → Antrean → Pemeriksaan Dokter → Tindakan → Resep → Tagihan.

## Flow 3 — Booking to Visit

Booking → Jadwal Dokter → Kedatangan Pasien → Pendaftaran → Antrean → Pemeriksaan.

## Flow 4 — Pharmacy to Payment

Penjualan Langsung → Invoice → Pembayaran → Penyerahan Barang → Stock Movement → Laporan.

## Flow 5 — Cashier Shift

Buka Shift → Pembayaran → Refund → Cash Movement → Rekonsiliasi → Tutup Shift → Laporan.

## Flow 6 — Promotion to Invoice

Event → Discount Rule → Product atau Treatment → Invoice → Payment atau Zero Invoice Settlement → Financial Report.

## Flow 7 — Inventory Transfer

Stock Available → Mutasi → Approval → Stock Out Gudang Asal → Stock In Gudang Tujuan → Rekonsiliasi.

## Flow 8 — E-commerce Allocation

Stock Available → Allocation → Reservation → E-commerce Order → Fulfillment atau Cancellation → Stock Reconciliation.

## Flow 9 — Finance

Pendapatan dan Biaya → Approval → Financial Ledger atau Record → Dashboard → Laporan → Export.

## Flow 10 — Authorization

Login → Company Context → Branch Context → Role → Permission → Module Access → Data Scope → Logout.

Untuk flow yang belum tersedia atau belum dapat diuji, dokumentasikan blocker dan jangan membuat hasil pengujian fiktif.

---

# PHASE 14 — SECURITY, PERFORMANCE & UI/UX

## Security audit

Periksa:

- Authentication.
- Authorization.
- IDOR.
- Cross-company access.
- Cross-branch access.
- Cross-warehouse access.
- CSRF.
- XSS.
- SQL injection prevention.
- Mass assignment.
- Request manipulation.
- File upload security.
- Sensitive data exposure.
- Rate limiting.
- Session security.
- Audit log.
- Public asset exposure.

Lakukan pengujian hanya pada environment yang diotorisasi.

## Performance audit

Periksa:

- N+1 query.
- Query tanpa index yang diperlukan.
- Excessive eager loading.
- Unbounded query.
- Seluruh pasien dimuat ke browser.
- Excessive Inertia props.
- Duplicate request.
- Search debounce.
- Pagination.
- Large table rendering.
- Dashboard aggregation.
- Report generation.
- Export memory usage.
- Redis cache apabila digunakan.

Gunakan EXPLAIN atau EXPLAIN ANALYZE secara aman pada environment yang sesuai.

Jangan menambahkan index tanpa memeriksa query pattern dan dampak write performance.

## UI/UX requirements

Pertahankan branding dan design system Rahmie Clinic.

- Label input jelas.
- Field wajib memiliki indikator.
- Error muncul dekat field.
- Loading state konsisten.
- Empty state informatif.
- Error state informatif.
- Tombol submit mencegah double click.
- Confirmation dialog untuk tindakan berisiko.
- Filter mudah dipahami.
- Status badge konsisten.
- Format rupiah konsisten.
- Format tanggal Indonesia konsisten.
- Responsive layout.
- Accessible keyboard navigation.
- Accessible focus state.
- Label terhubung dengan input.
- Tabel tidak memotong aksi penting.
- Tidak ada horizontal overflow yang tidak diperlukan.
- Nominal keuangan tetap terbaca tanpa zoom out.

Apabila tersedia, gunakan agent skills yang relevan:

- Impeccable.
- Baseline UI.
- Gemini Frontend Design.
- UI/UX Pro Max.
- Laravel security.
- PostgreSQL performance.
- Accessibility.
- Testing.

Baca instruksi skill aktual sebelum menggunakannya.

Jangan menginstal atau mengganti skill tanpa kebutuhan dan persetujuan yang sesuai.

---

# PHASE 15 — FULL REGRESSION TESTING

## Mandatory testing categories

| Category | Requirement |
|---|---|
| Positive test | Input dan proses valid |
| Negative test | Input dan proses invalid |
| Boundary test | Batas minimum dan maksimum |
| API test | Manipulasi request langsung |
| Authorization test | Role, company dan branch |
| Database test | Constraint dan relasi |
| Transaction test | Commit dan rollback |
| Concurrency test | Request bersamaan |
| Idempotency test | Duplicate submission |
| Integration test | Dependensi antarmodul |
| Regression test | Fitur existing |
| Performance test | Query, response dan rendering |
| Security test | Perlindungan aplikasi |
| Responsive test | Desktop, tablet dan mobile |
| Accessibility test | Keyboard dan label |

## Test matrix rules

Seluruh skenario 1 sampai 142 harus memiliki hasil aktual terbaru.

Gunakan identifier:

- QA-001 sampai QA-142 untuk skenario asli.
- QA-NEW-001 dan seterusnya untuk skenario tambahan.

Jangan mengubah nomor skenario asli.

Untuk skenario yang mencakup beberapa input, buat subtest apabila diperlukan.

Contoh:

- QA-085-A: Qty 0.
- QA-085-B: Qty negatif.
- QA-099-A: Refund melebihi pembayaran.
- QA-099-B: Refund nol.
- QA-099-C: Refund negatif.

## Status

- PASS.
- FAIL.
- BLOCKED.
- NOT TESTED.
- NEEDS BUSINESS CONFIRMATION.

Status PASS hanya diberikan apabila seluruh expected result yang disetujui terpenuhi.

Jika server menolak input tetapi pesan tidak sesuai expected result, jangan menganggap seluruh skenario lulus.

Pisahkan functional pass, security pass dan UX pass apabila diperlukan.

## Mandatory evidence

- Test command.
- Test output.
- HTTP response.
- Database assertion.
- Screenshot apabila relevan.
- Browser console.
- Network evidence.
- Commit atau perubahan file terkait.
- Waktu pengujian.
- Environment.

Jangan menyimpan data sensitif dalam evidence.

---

# 16. AUTOMATED TEST IMPLEMENTATION

Gunakan testing framework existing.

Periksa:

- PHPUnit.
- Pest.
- Laravel Feature Test.
- Laravel Unit Test.
- Vitest.
- React Testing Library.
- Playwright.
- Browser testing.

Contoh pengelompokan test:

- LoginValidationTest.
- SupplierValidationTest.
- ProductValidationTest.
- TreatmentValidationTest.
- PatientValidationTest.
- PatientDuplicateTest.
- RegistrationValidationTest.
- BookingTimezoneTest.
- BookingConflictTest.
- PurchaseOrderValidationTest.
- PurchaseOrderCalculationTest.
- GoodsReceiptApprovalTest.
- InventoryScopeTest.
- StockTransferTest.
- StockConcurrencyTest.
- EcommerceAllocationTest.
- PharmacySaleTest.
- CashierPaymentTest.
- PaymentIdempotencyTest.
- RefundAuthorizationTest.
- CashierShiftTest.
- InvoiceNumberingTest.
- FinanceValidationTest.
- FinancialReconciliationTest.
- PromotionValidationTest.
- ZeroInvoiceSettlementTest.
- CmsSecurityTest.
- DoctorScheduleTest.
- EmployeeValidationTest.
- BranchAuthorizationTest.
- GlobalFilterTest.

Sesuaikan nama dan lokasi dengan struktur repository.

Gunakan isolated testing database, factory dan fixture yang aman.

Jangan menjalankan destructive database testing terhadap production.

---

# 17. GLOBAL FILTER TEST MATRIX

Setiap halaman list yang relevan wajib diuji menggunakan:

| Test | Expected result |
|---|---|
| Default filter | Menampilkan data sesuai scope |
| Search valid | Data yang sesuai ditemukan |
| Search tidak ditemukan | Empty state |
| Search karakter khusus | Aman dan tidak error |
| Search panjang | Dibatasi dengan benar |
| Filter status | Data sesuai status |
| Filter company | Hanya company authorized |
| Filter branch | Hanya branch authorized |
| Filter warehouse | Gudang sesuai scope |
| Filter tanggal | Periode benar |
| Filter kombinasi | Seluruh kondisi diterapkan |
| Filter invalid | Ditolak atau ditangani jelas |
| Sorting ascending | Urutan benar |
| Sorting descending | Urutan benar |
| Sorting kolom invalid | Tidak menyebabkan error |
| Pagination | Tidak ada duplikasi data yang tidak semestinya |
| Reset filter | Kembali ke default |
| Refresh halaman | State sesuai kebijakan |
| Export | Data sesuai filter dan permission |
| Unauthorized ID | Ditolak |
| Empty dataset | Empty state, bukan error |
| Server failure | Error state, bukan empty state palsu |

Uji juga konsistensi jumlah total, summary card dan pagination metadata.

---

# 18. MANDATORY BUSINESS DECISION REGISTER

Dokumentasikan keputusan yang belum dikonfirmasi:

| ID | Keputusan |
|---|---|
| BD-01 | Scope unique NIK |
| BD-02 | Pasien tanpa NIK |
| BD-03 | Nomor HP pasien duplikat |
| BD-04 | Kunjungan berulang pada hari sama |
| BD-05 | Booking overlap dan kapasitas dokter |
| BD-06 | Jadwal dokter lintas tengah malam |
| BD-07 | Harga jual Rp 0 |
| BD-08 | Tarif tindakan Rp 0 |
| BD-09 | Penjualan di bawah harga beli |
| BD-10 | Promo stacking |
| BD-11 | Zero invoice settlement |
| BD-12 | Penerimaan PO parsial |
| BD-13 | Over-receiving PO |
| BD-14 | Negative stock policy |
| BD-15 | Expired product policy |
| BD-16 | Invoice numbering tanpa gap |
| BD-17 | Scope shift aktif |
| BD-18 | Approval selisih kas |
| BD-19 | Referensi pembayaran noncash |
| BD-20 | Refund dan stock return |
| BD-21 | Financial recognition basis |
| BD-22 | Transaksi bertanggal masa depan |
| BD-23 | Super Admin clinical access |
| BD-24 | Cross-branch patient access |
| BD-25 | Batas nominal dan durasi tindakan |
| BD-26 | Formula diskon, pajak dan pembulatan PO |

Jangan menghentikan seluruh pekerjaan hanya karena satu keputusan belum tersedia.

Lanjutkan pekerjaan independen yang aman dan tandai bagian terkait sebagai BLOCKED atau NEEDS BUSINESS CONFIRMATION.

---

# 19. MANDATORY DOCUMENTATION OUTPUT

Buat atau perbarui:

docs/revisions/validation/MASTER_VALIDATION_REVISION.md

docs/revisions/validation/INPUT_LOGIC_SCENARIOS_001_142.md

docs/revisions/validation/REVISION_TRACKER.md

docs/revisions/validation/BUSINESS_DECISION_REGISTER.md

docs/audit/validation/BASELINE_AUDIT.md

docs/audit/validation/ROOT_CAUSE_ANALYSIS.md

docs/audit/validation/DATABASE_INTEGRITY_AUDIT.md

docs/audit/validation/GLOBAL_FILTER_AUDIT.md

docs/audit/validation/SECURITY_AUDIT.md

docs/audit/validation/PERFORMANCE_AUDIT.md

docs/testing/validation/TEST_CASE_MATRIX.md

docs/testing/validation/AUTOMATED_TEST_REPORT.md

docs/testing/validation/MANUAL_TEST_REPORT.md

docs/testing/validation/INTEGRATION_TEST_REPORT.md

docs/testing/validation/REGRESSION_TEST_REPORT.md

docs/testing/validation/UAT_CHECKLIST.md

docs/deployment/validation/DEPLOYMENT_PLAN.md

docs/deployment/validation/ROLLBACK_PLAN.md

docs/revisions/validation/FINAL_REVISION_REPORT.md

Hindari duplikasi dokumentasi apabila repository telah memiliki dokumen dengan fungsi yang sama.

---

# 20. REVISION TRACKER FORMAT

| Field | Description |
|---|---|
| Scenario ID | QA-001 sampai QA-142 |
| Related Finding | A-xx atau L-xx |
| Module | Modul terkait |
| Severity | Tingkat risiko |
| Original Status | Status dokumen sumber |
| Root Cause | Akar masalah |
| Changed Files | File terdampak |
| Implementation | Solusi |
| Expected Result | Hasil yang diharapkan |
| Actual Result | Hasil pengujian aktual |
| Automated Test | Hasil automated test |
| Manual Test | Hasil manual test |
| Regression Test | Hasil regression |
| Evidence | Referensi bukti |
| PIC | Pelaksana |
| Status | Status terbaru |
| Completed At | Waktu selesai |
| Blocker | Kendala |
| Notes | Catatan |

Gunakan status pengerjaan:

- Open.
- In Progress.
- Blocked.
- Ready for QA.
- QA Failed.
- QA Passed.
- Ready for UAT.
- Selesai.
- Ditolak.

---

# 21. DEPLOYMENT & DATA MIGRATION

Sebelum deployment:

- Periksa seluruh git diff.
- Periksa dependency changes.
- Periksa database migration.
- Audit data invalid existing.
- Siapkan remediation plan.
- Siapkan backup.
- Verifikasi restore procedure.
- Jalankan automated test.
- Jalankan lint.
- Jalankan type checking.
- Jalankan production build.
- Jalankan integration test.
- Jalankan regression test.
- Periksa konfigurasi server.
- Periksa security headers.
- Periksa queue dan worker.
- Periksa cache.
- Periksa Redis apabila digunakan.
- Siapkan rollback plan.
- Dapatkan persetujuan release.

Apabila menggunakan PostgreSQL dan pgBackRest, gunakan prosedur backup yang telah disetujui dan verifikasi kemampuan restore.

Jangan menganggap keberadaan file backup sebagai bukti backup dapat dipulihkan.

Migration yang mengubah data historis harus memiliki audit dan persetujuan khusus.

Setelah deployment yang diotorisasi:

- Smoke test login.
- Smoke test data pasien.
- Smoke test booking.
- Smoke test pembelian.
- Smoke test LPB.
- Smoke test stok.
- Smoke test kasir.
- Smoke test pembayaran.
- Smoke test dashboard.
- Smoke test laporan.
- Smoke test role dan permission.
- Periksa error log.
- Periksa queue.
- Periksa database integrity.

---

# 22. DEFINITION OF DONE

Pekerjaan hanya dinyatakan selesai apabila:

- [ ] Seluruh 142 skenario tercatat dalam test matrix.
- [ ] Seluruh 142 skenario telah diperiksa.
- [ ] Seluruh skenario wajib memiliki hasil aktual.
- [ ] Temuan L-01 sampai L-13 telah direkonsiliasi.
- [ ] Temuan A-01 sampai A-26 telah direkonsiliasi.
- [ ] Tidak ada critical bug yang belum diselesaikan.
- [ ] Tidak ada high-risk bug tanpa keputusan release yang sah.
- [ ] Tidak ada sukses palsu.
- [ ] Tidak ada input invalid yang dikoreksi diam-diam.
- [ ] Tidak ada unauthorized cross-company access.
- [ ] Tidak ada unauthorized cross-branch access.
- [ ] Tidak ada unauthorized clinical access.
- [ ] Tidak ada duplicate payment.
- [ ] Tidak ada duplicate stock movement.
- [ ] Tidak ada overpayment yang tidak sah.
- [ ] Tidak ada over-refund.
- [ ] Tidak ada negative stock yang tidak sah.
- [ ] Tidak ada diskon invalid.
- [ ] Tidak ada invoice Rp 0 yang macet.
- [ ] Tidak ada booking timezone shift.
- [ ] Tidak ada jadwal invalid.
- [ ] Tidak ada data pasien placeholder yang tidak sah.
- [ ] Tidak ada perubahan data historis tanpa audit.
- [ ] Filter seluruh modul relevan telah diuji.
- [ ] Search dan pagination telah diuji.
- [ ] Dashboard dan laporan telah direkonsiliasi.
- [ ] Export mengikuti filter dan authorization.
- [ ] Database constraint telah diverifikasi.
- [ ] Automated test wajib lulus.
- [ ] Integration test wajib lulus.
- [ ] Regression test wajib lulus.
- [ ] Security test wajib lulus.
- [ ] Responsive test telah dilakukan.
- [ ] Bukti pengujian tersedia.
- [ ] Risiko tersisa terdokumentasi.
- [ ] UAT telah disetujui sebelum production release.
- [ ] Backup dan rollback plan tersedia.

---

# 23. FINAL REPORT

Setelah eksekusi, buat laporan dengan struktur:

## Executive Summary

- Total skenario sumber: 142.
- Total skenario tambahan.
- Total skenario diuji.
- Total PASS.
- Total FAIL.
- Total BLOCKED.
- Total NOT TESTED.
- Total NEEDS BUSINESS CONFIRMATION.
- Total temuan diperbaiki.
- Total temuan baru.
- Total automated test.
- Total regression test.
- Risiko tersisa.

## Module Summary

Tampilkan hasil setiap modul:

| Module | Total | Pass | Fail | Blocked | Not Tested |
|---|---:|---:|---:|---:|---:|
| Login | 8 | | | | |
| Supplier | 9 | | | | |
| Produk dan Harga | 12 | | | | |
| Master Tindakan | 9 | | | | |
| Data Pasien | 14 | | | | |
| Pendaftaran dan Booking | 13 | | | | |
| Pembelian dan Stok | 17 | | | | |
| Apotek dan Kasir | 25 | | | | |
| Keuangan | 10 | | | | |
| Marketing dan E-commerce | 14 | | | | |
| SDM dan Cabang | 11 | | | | |

Isi berdasarkan hasil aktual, bukan asumsi.

## Root Cause Summary

Jelaskan akar masalah sistemik yang ditemukan.

## Changed Files

Daftar file yang diubah beserta alasan dan dampaknya.

## Database Changes

Jelaskan migration, constraint, index dan data remediation.

## Before and After

Bandingkan perilaku sebelum dan sesudah revisi.

## Security Verification

Jelaskan hasil authorization, data scope dan security testing.

## Business Decisions

Jelaskan keputusan yang telah disetujui dan yang masih tertunda.

## Release Recommendation

Gunakan salah satu:

- READY FOR UAT.
- READY FOR DEPLOYMENT APPROVAL.
- NOT READY.
- BLOCKED.

Berikan alasan berdasarkan bukti.

---

# 24. FINAL EXECUTION COMMAND

Mulai dari Phase 00.

Baca seluruh dokumen, repository dan agent skills yang relevan.

Identifikasi seluruh 142 skenario pengujian, 13 temuan login dan 26 temuan aplikasi.

Bangun traceability matrix antara skenario, temuan, root cause, implementasi dan test.

Lakukan audit secara bertahap.

Prioritaskan fondasi global validation, error handling, company scope, branch scope, warehouse scope dan transaction integrity.

Setelah fondasi stabil, lanjutkan revisi setiap modul berdasarkan execution roadmap dan dependensi aktual.

Untuk setiap perbaikan:

1. Reproduksi masalah.
2. Identifikasi root cause.
3. Periksa business flow.
4. Periksa database dan relasi.
5. Periksa authorization.
6. Periksa frontend dan backend validation.
7. Periksa filter dan data scope.
8. Buat implementation plan.
9. Implementasikan solusi.
10. Buat atau perbarui automated test.
11. Jalankan pengujian.
12. Periksa database state.
13. Periksa actual result.
14. Periksa regresi.
15. Dokumentasikan evidence.
16. Perbarui revision tracker.

Apabila menemukan masalah baru, gunakan prefix QA-NEW dan pertahankan ID asli.

Apabila terdapat blocker, dokumentasikan penyebab dan dampaknya.

Jangan menandai pekerjaan selesai tanpa bukti.

Jangan mengubah aturan bisnis yang belum disetujui.

Jangan melakukan tindakan destruktif atau deployment production tanpa persetujuan.

Pastikan Rahmie Clinic memiliki validasi yang konsisten, data yang valid, transaksi yang akurat, authorization yang aman, performa yang baik dan business flow yang dapat diverifikasi.

EXECUTE SYSTEMATICALLY.

END OF MASTER EXECUTION PROMPT.