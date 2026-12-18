# MASTER APPLICATION REVISION — RAHMIE CLINIC

**Version:** 1.0 | **Scope:** A-01–A-26 | **Mode:** Audit → Implement → Test → Verify

## Instruksi eksekusi untuk coding agent

Bertindak sebagai Principal Software Architect, Senior Laravel/Inertia/React Engineer, PostgreSQL DBA, Security Engineer, Business Analyst dan QA Engineer. Jalankan revisi aplikasi setelah login secara bertahap berdasarkan spesifikasi lengkap di bawah ini.

### Single source of truth
- Baca AGENTS.md, instruksi agent dan skill yang tersedia, Master Blueprint dan Master Prompt V7 apabila ada.
- Baca `docs/revisions/application/APPLICATION_FINDINGS_A01_A26.md`, `docs/revisions/login/MASTER_LOGIN_REVISION.md`, dan `docs/revisions/validation/MASTER_VALIDATION_REVISION.md` apabila tersedia. Temukan lokasi aktual jika berbeda; laporkan dokumen yang tidak tersedia.
- Petakan A-01–A-26 terhadap L-01–L-13 dan QA-001–QA-142 tanpa menduplikasi perbaikan. Pertahankan ID asli.

### Protokol pelaksanaan wajib
1. Periksa git status, struktur repository, versi dependency, route, middleware, policy, model, migration, service, controller, FormRequest, Inertia props, React components dan test existing. Jangan menimpa perubahan developer lain.
2. Reproduksi seluruh 26 temuan pada environment pengujian yang diotorisasi dengan data sintetis. Catat expected/actual, HTTP status, database state, root cause dan bukti.
3. Ikuti urutan tahap dalam spesifikasi di bawah. Prioritaskan sukses palsu, integritas PO–LPB–stok, authorization dan scope data. Buat perubahan kecil yang dapat diuji.
4. Untuk setiap temuan, audit validasi create/update/API, relasi, permission, transaksi, filter, search, sorting, pagination, ringkasan dan export yang relevan. Backend menjadi otoritas; jangan melonggarkan scope untuk mengisi daftar kosong.
5. Implementasikan perbaikan dan automated test menggunakan framework existing. Uji positive, negative, boundary, concurrency, idempotency dan rollback sesuai risiko. Uji UI dan API secara terpisah bila relevan.
6. Jalankan regression test setelah setiap tahap. Jangan menandai PASS tanpa bukti; gunakan BLOCKED, FAIL, NOT TESTED atau NEEDS BUSINESS CONFIRMATION jika sesuai.
7. Perbarui tracker dan laporan setelah setiap tahap. Lanjutkan pekerjaan independen yang aman jika ada blocker. Jangan mengubah aturan bisnis tanpa konfirmasi.
8. Jangan menjalankan migrasi destruktif, menghapus histori, mengubah data produksi, atau deployment tanpa persetujuan. Audit data lama sebelum constraint baru; siapkan backup teruji dan rollback.

### Output wajib
Gunakan struktur dokumentasi existing atau buat:
- `docs/revisions/application/REVISION_TRACKER.md`
- `docs/audit/application/ROOT_CAUSE_ANALYSIS.md`
- `docs/audit/application/GLOBAL_FILTER_AUDIT.md`
- `docs/testing/application/QA_TEST_REPORT.md`
- `docs/testing/application/REGRESSION_TEST_REPORT.md`
- `docs/revisions/application/BUSINESS_DECISION_REGISTER.md`
- `docs/revisions/application/FINAL_REVISION_REPORT.md`

Setiap laporan wajib menyertakan ID temuan, skenario terkait, file terdampak, solusi, hasil aktual, bukti, status dan blocker. Jalankan lint, type check, production build dan test suite sesuai tooling existing. Berikan rekomendasi READY FOR UAT, READY FOR DEPLOYMENT APPROVAL, NOT READY atau BLOCKED berdasarkan bukti. Jangan berhenti pada analisis jika implementasi aman dapat dilanjutkan.

Mulai dari tahap 0. Spesifikasi berikut merupakan acceptance criteria wajib, dengan keputusan bisnis yang belum disetujui tetap ditandai sebagai usulan.

---

# DOKUMEN RESMI REVISI DAN VALIDASI APLIKASI KLINIK

**Versi:** 1.0 (usulan revisi)  
**Tanggal:** 15 Desember 2026  
**Status:** Draft untuk persetujuan dan pelaksanaan  
**Ruang lingkup:** Aplikasi setelah login — 26 temuan QA (A-01 sampai A-26).  
**Sumber:** Markdown temuan QA yang diberikan.

## 1. Tujuan dan ketentuan

Dokumen ini merupakan spesifikasi perbaikan, bukan bukti bahwa perbaikan telah dilakukan. Pertahankan ID temuan asli. Semua status awal Open; PIC dan tanggal aktual diisi developer. Jangan mengubah data produksi, menghapus histori, melonggarkan izin, atau melakukan migrasi destruktif tanpa persetujuan dan backup teruji. Stack Laravel/Inertia disebut pada sumber; versi, skema, route, serta implementasi aktual harus diverifikasi di repository.

## 2. Tahapan pelaksanaan dan gerbang kelulusan

| Tahap | Fokus | Gerbang kelulusan |
|---|---|---|
| 0 | Baseline, backup, reproduksi, pemetaan role/cabang dan data fixture | Bukti aktual, commit awal, rencana rollback |
| 1 | A-01, A-02, A-03, A-10, A-11, A-17 | Tidak ada sukses palsu; PO–LPB–stok dan daftar benar |
| 2 | A-04, A-06, A-09, A-12, A-13, A-18, A-26 | Validasi pasien, jadwal, otorisasi dan keamanan lulus |
| 3 | A-05, A-07, A-08, A-14, A-15, A-16, A-19–A-23 | Rekonsiliasi transaksi, diskon, kas dan laporan lulus |
| 4 | A-24, A-25 dan regresi seluruh modul | UI responsif, aksesibilitas dan regresi lulus |
| 5 | UAT, approval, deployment dan smoke test | Sign-off QA, bisnis dan developer; rollback siap |

Tahapan adalah rekomendasi urutan dependensi, bukan perubahan tingkat temuan sumber. A-18 dan A-17 perlu ditangani segera bila risiko keamanan atau stok terkonfirmasi.

## 3. Standar lintas modul

### 3.1 Validasi dan integritas
- UI membantu input, backend menjadi otoritas; validasi sebelum efek samping. Gunakan FormRequest/policy/service sesuai struktur aktual.
- Bedakan required, nullable, absent, zero dan false; tolak nilai tidak dikenal; normalisasi harus eksplisit.
- Terapkan foreign key, unique scoped, transaksi, locking dan idempotency pada operasi kritis. Jangan mengandalkan validasi frontend.
- Uang gunakan integer satuan rupiah atau decimal sesuai skema; bukan float. Validasi batas DB, pembulatan, kuantitas dan unit.
- Log error dengan correlation ID tanpa NIK, HP, token, isi medis atau rahasia; jangan tampilkan stack trace produksi.
- Audit create/update/approve/void dengan aktor, waktu, referensi dan perubahan yang diperlukan; batasi akses audit.

### 3.2 Matriks filter, pencarian dan scope
| Filter | Aturan wajib | Uji |
|---|---|---|
| Perusahaan/cabang | Scope dari sesi dan permission server; request tidak boleh memperluas akses | Cabang A/B, ID manipulasi, role multi-cabang |
| Gudang | Gudang aktif dan sah untuk cabang; daftar historis boleh menampilkan gudang nonaktif sesuai izin | Gudang kosong, nonaktif, lintas cabang |
| Periode | Zona cabang; start inklusif, end eksklusif; validasi awal <= akhir | Hari ini, akhir bulan, tengah malam, rentang salah |
| Status | Allowlist enum per modul; Semua berarti semua status berizin, bukan seluruh tenant | Status palsu, pending/approved/void |
| Pencarian | Server-side, trim, parameter binding, batas panjang; minimal PII | Kosong, karakter khusus, nama/nomor, hasil nol |
| Sort/pagination | Allowlist kolom, urutan stabil dengan ID tie-breaker, batas page size; reset halaman ketika filter berubah | Halaman terakhir, filter berubah, sort ilegal |
| Ringkasan/ekspor | Dataset dan definisi metrik sama dengan filter aktif; otorisasi ulang pada ekspor | Cocokkan jumlah dan total dengan fixture |

Tampilkan filter aktif, tombol reset, loading, empty state, error state dan total hasil. Filter tidak boleh menyembunyikan error backend. Audit kebutuhan indeks melalui query plan dan data representatif, bukan menambah indeks tanpa pengukuran.

## 4. Register temuan dan spesifikasi perbaikan

### A-01 — Error server ditampilkan sebagai "berhasil disimpan"

**Modul:** Semua form  
**Tingkat:** **Kritis**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Saat server gagal (HTTP 500), layar tetap menampilkan toast sukses dan berpindah ke daftar. Contoh: supplier kode duplikat -> "Supplier berhasil ditambahkan." padahal data tidak tersimpan. Pola kode onSuccess sama dipakai di PO dan form lain.

**Dampak:** Staf mengira data tersimpan; data hilang tanpa disadari.

**Rekomendasi awal QA:** Di frontend, cek page.component === "Error" atau status di onSuccess; lebih baik: ubah handler error Laravel agar 500 tidak dirender sebagai halaman Inertia sukses. Tambahkan validasi unique/exists supaya 500 tidak terjadi.

**Instruksi revisi:** Audit seluruh mutation Inertia, controller, exception handler dan flash message. Sukses hanya setelah commit; error validasi kembali ke form, error sistem tetap non-sukses. Pertahankan input dan cegah submit ganda.

**Acceptance criteria / skenario uji:** Data valid tersimpan tepat sekali; kode duplikat menghasilkan pesan field; simulasi 500 tidak memunculkan toast sukses atau redirect sukses; rollback tidak meninggalkan data parsial.

- [ ] Reproduksi dan identifikasi akar masalah A-01
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-02 — Alur pembelian -> penerimaan barang (PO -> LPB -> stok) terputus

**Modul:** Pembelian & Stok  
**Tingkat:** **Kritis**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Dropdown Gudang Penerima di form PO kosong, sehingga PO tidak bisa dibuat dari layar. PO yang dibuat lewat request langsung muncul di LPB tanpa item; klik "Approve & Masukkan ke Stok" menampilkan halaman "422 Unprocessable Content" dan stok tidak bertambah.

**Dampak:** Stok tidak bisa diisi lewat pembelian; modul persediaan tidak dapat dipakai.

**Rekomendasi awal QA:** Perbaiki query daftar gudang untuk cabang aktif (halaman Stok Gudang, PO, Stok Masuk, Alokasi E-commerce mengembalikan warehouses = []). Pastikan item PO disalin ke LPB saat PO dipesan.

**Instruksi revisi:** Telusuri tenant, cabang aktif, relasi gudang, status gudang, PO header/detail, LPB dan ledger stok. Salin item dan referensi PO; approval atomik, idempoten, dengan locking stok. Atur penerimaan parsial sesuai kebijakan.

**Acceptance criteria / skenario uji:** Gudang berizin muncul; gudang cabang lain ditolak; PO dengan dua item menghasilkan LPB sesuai qty; approval menambah stok tepat sekali; approval ulang dan gagal commit tidak menambah stok; rekonsiliasi ledger.

- [ ] Reproduksi dan identifikasi akar masalah A-02
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-03 — Daftar dokumen kosong padahal datanya ada

**Modul:** Persediaan, Apotek, E-commerce  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Daftar & ringkasan Pembelian (PO), Stok Gudang, Stok Opname, Penjualan Langsung, Mutasi, dan Alokasi E-commerce menampilkan 0. Padahal laporan menunjukkan stok 75 unit, 4 PO tercatat di LPB, dan 5 bill penjualan langsung.

**Dampak:** Pengguna tidak bisa menemukan/menindaklanjuti dokumen yang sudah dibuat; risiko input ganda.

**Rekomendasi awal QA:** Periksa filter cabang/gudang pada query daftar (kemungkinan sama dengan penyebab A-02).

**Instruksi revisi:** Audit query list, count, pagination, global scope, soft delete, status dan join. Gunakan scope otorisasi yang sama untuk list, ringkasan dan ekspor; bedakan kosong asli dari error.

**Acceptance criteria / skenario uji:** Data fixture 75 unit, 4 PO dan 5 bill dapat direkonsiliasi dengan definisi masing-masing; filter cabang/gudang/status/tanggal menghasilkan ID yang benar; cabang lain tidak bocor; reset dan pagination benar.

- [ ] Reproduksi dan identifikasi akar masalah A-03
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-04 — Data pasien hampir tanpa validasi

**Modul:** Data Pasien  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** NIK duplikat, NIK 5 digit atau huruf, HP huruf, email salah, tanggal lahir 2030 atau 1800, jenis kelamin "XYZ" semuanya tersimpan. Tanggal tidak ada (31 Feb) hilang diam-diam. Posisi anggota tidak dikenal diubah diam-diam ke "umum".

**Dampak:** Rekam medis ganda/kotor, pencarian pasien tidak akurat.

**Rekomendasi awal QA:** Validasi: nik digits:16 + unique per company, phone regex, email, birth_date before_or_equal:today\|after:1900-01-01, gender in:Laki-laki,Perempuan, member_position in:(daftar).

**Instruksi revisi:** Validasi server dan UI: NIK string 16 digit, unik sesuai tenant jika diisi; status wajib NIK dikonfirmasi. HP sebagai string dengan normalisasi eksplisit, email valid, tanggal kalender nyata dan batas usia sesuai kebijakan; enum gender/posisi dari master.

**Acceptance criteria / skenario uji:** NIK 15/17 digit, huruf, duplikat satu tenant, HP huruf, email salah, 31 Februari, tanggal masa depan dan enum palsu ditolak; data sah diterima; edit sendiri tidak dianggap duplikat.

- [ ] Reproduksi dan identifikasi akar masalah A-04
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-05 — Diskon event tanpa batas membuat produk gratis dan tagihan macet

**Modul:** Marketing / Kasir  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Diskon 150%, diskon negatif, diskon nominal di atas harga, tipe bebas, dan diskon ganda untuk produk yang sama semuanya diterima. Uji nyata: diskon 150% pada Sunscreen -> tagihan Rp 0; tagihan Rp 0 tidak bisa dibayar (bayar 0 ditolak) sehingga macet di "Belum Bayar".

**Dampak:** Potensi kerugian penjualan dan tagihan yang tidak bisa ditutup.

**Rekomendasi awal QA:** Validasi discount_amount: percent between:0,100; nominal min:0 & <= harga target; discount_type in:percent,nominal; unik per promo+target. Izinkan pelunasan otomatis untuk tagihan Rp 0.

**Instruksi revisi:** Hitung diskon di server dengan aritmetika uang presisi; validasi tipe, rentang, nominal terhadap harga dan aturan stacking; tegakkan unik di DB. Tagihan nol ditutup melalui transisi resmi tanpa pembayaran fiktif.

**Acceptance criteria / skenario uji:** Uji -1, 0, 100, 101, 150 persen; nominal melebihi harga, tipe palsu dan promo ganda ditolak; invoice nol berstatus lunas sesuai kebijakan dengan audit; invoice positif tetap memerlukan pembayaran.

- [ ] Reproduksi dan identifikasi akar masalah A-05
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-06 — Jam booking bergeser -7 jam (zona waktu)

**Modul:** Pendaftaran / Booking  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Booking untuk 16-12-2026 10:00 tersimpan dan tampil 03:00. Booking 03:00 tampil 20:00 hari sebelumnya. Default jam di form booking terisi jam UTC (05:39 saat itu pukul 12:39 WIB).

**Dampak:** Jadwal kedatangan pasien salah di layar; dokter/resepsionis bingung.

**Rekomendasi awal QA:** Set APP_TIMEZONE=Asia/Jakarta (atau parse input dengan zona cabang) dan format tanggal di frontend dengan zona Asia/Jakarta, bukan toISOString().

**Instruksi revisi:** Tentukan zona waktu cabang, parse input lokal secara eksplisit, simpan instant UTC dan tampilkan zona cabang; audit default form, filter hari, laporan dan serialisasi. Jangan menggeser data lama tanpa audit.

**Acceptance criteria / skenario uji:** 16 Des 2026 10:00 WIB tampil kembali 10:00; 03:00 WIB tidak berubah hari pada UI; uji batas tengah malam, browser zona berbeda, edit dan ekspor.

- [ ] Reproduksi dan identifikasi akar masalah A-06
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-07 — Harga dan tarif negatif atau Rp 0 diterima

**Modul:** Produk / Harga / Tindakan  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Harga beli/jual produk negatif tersimpan (margin tampil 101%), harga jual dikosongkan di halaman Harga Jual tersimpan Rp 0, tarif tindakan negatif dan Rp 0 tersimpan.

**Dampak:** Penjualan bisa terjadi di harga salah; laporan margin tidak valid.

**Rekomendasi awal QA:** Tambahkan min:0 (atau min:1 untuk harga jual) dan peringatan bila harga jual < harga beli.

**Instruksi revisi:** Validasi harga beli/jual/tarif, presisi dan batas maksimum sesuai skema; harga kosong bukan nol. Harga gratis hanya jika kebijakan eksplisit; peringatan margin negatif dan otorisasi override jika disetujui.

**Acceptance criteria / skenario uji:** Negatif, kosong, overflow dan format salah ditolak; nol mengikuti kebijakan; harga normal dan batas maksimum sah; total dan margin konsisten.

- [ ] Reproduksi dan identifikasi akar masalah A-07
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-08 — Tutup shift dengan selisih kas tanpa alasan

**Modul:** Kasir  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Kas seharusnya Rp 491.000, aktual Rp 400.000 (selisih -Rp 91.000), shift tetap tertutup tanpa alasan selisih.

**Dampak:** Kekurangan kas tidak terdokumentasi; celah kecurangan.

**Rekomendasi awal QA:** Wajibkan variance_reason bila actual_cash != expected_cash (required_unless).

**Instruksi revisi:** Hitung expected_cash di server dari ledger shift; actual_cash nonnegatif; alasan wajib bila selisih bukan nol; rekam aktor, waktu dan persetujuan bila disyaratkan.

**Acceptance criteria / skenario uji:** 491.000 vs 400.000 tanpa alasan ditolak; dengan alasan valid tercatat -91.000; kas sama dapat ditutup tanpa alasan; submit ulang tidak menutup dua kali.

- [ ] Reproduksi dan identifikasi akar masalah A-08
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-09 — Super Admin tidak bisa membuka antrean dokter

**Modul:** Klinis  
**Tingkat:** **Tinggi**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** /clinical/queue mengembalikan 403 untuk akun Super Admin, dan menu pemeriksaan tidak tersedia. Akibatnya alur pemeriksaan -> order tindakan -> resep tidak dapat diuji dengan akun ini.

**Dampak:** Admin tidak bisa memantau/membantu alur klinis; perlu konfirmasi apakah disengaja.

**Rekomendasi awal QA:** Pastikan Super Admin memiliki semua permission (Gate::before) atau dokumentasikan pembatasan ini.

**Instruksi revisi:** Audit permission route, menu, policy dan scope klinis. Konfirmasi hak Super Admin bersama pemilik proses; jangan memberi akses rekam medis global otomatis. Pisahkan pemantauan dan tindakan klinis.

**Acceptance criteria / skenario uji:** Matriks role dokter/admin diuji dengan akun terpisah; menu dan endpoint konsisten; akses sah berhasil, akses tidak sah 403; flow pemeriksaan, order tindakan dan resep diuji oleh role sah.

- [ ] Reproduksi dan identifikasi akar masalah A-09
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-10 — Kode duplikat, ID palsu, atau angka terlalu besar menyebabkan error 500

**Modul:** Banyak modul  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Supplier, SKU produk, kode tindakan, kode cabang, kode karyawan duplikat -> 500. Kategori/konsultan palsu -> 500. Nominal sangat besar -> 500. Email karyawan salah -> 500.

**Dampak:** Pengguna melihat error tanpa penjelasan (atau sukses palsu, lihat A-01).

**Rekomendasi awal QA:** Gunakan rule unique, exists, max (numerik) dan email di setiap FormRequest.

**Instruksi revisi:** Inventaris seluruh FormRequest/mutation; unique scoped, exists scoped dan aktif, enum, tipe, presisi, max panjang/nilai; constraint DB dan tangani race condition.

**Acceptance criteria / skenario uji:** Duplikat, foreign ID palsu atau lintas cabang, angka overflow dan email salah menghasilkan pesan terarah bukan 500; dua submit paralel tidak menciptakan duplikat.

- [ ] Reproduksi dan identifikasi akar masalah A-10
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-11 — Pesan validasi berbahasa Inggris dan banyak penolakan tampil sebagai halaman error polos

**Modul:** Semua modul  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Contoh "The name field is required.", "The sell price field is invalid.". Penolakan lain (qty melebihi stok, nominal 0, gudang sama, dsb.) muncul sebagai halaman "422 Unprocessable Content"/"409" tanpa pesan.

**Dampak:** Pengguna tidak tahu apa yang salah.

**Rekomendasi awal QA:** Pasang lang/id/validation.php dan atribut field. Ganti abort(422/409) dengan ValidationException atau flash error agar tampil sebagai pesan di form.

**Instruksi revisi:** Lokalisasi validation attributes dan enum; gunakan error bag/form error atau respons API 422 terstruktur sesuai kontrak; 409 untuk konflik bila tepat; 403/500 tetap sesuai makna.

**Acceptance criteria / skenario uji:** Pesan Indonesia muncul dekat field dan ringkasan; nilai input dipertahankan; stok kurang, nominal salah, gudang sama dan konflik dapat dipahami tanpa halaman polos.

- [ ] Reproduksi dan identifikasi akar masalah A-11
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-12 — Pendaftaran dan booking membuat data ganda atau data sampah

**Modul:** Pendaftaran / Booking  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Pasien yang sama bisa didaftarkan 5x di hari yang sama. Daftar tanpa pasien dan nama kosong otomatis membuat pasien "Pasien Baru"; booking nama kosong membuat "Pasien Booking". Setiap booking pasien baru membuat nomor PL baru. purpose/source bebas ("hack") tersimpan.

**Dampak:** Antrean dan master pasien penuh data ganda.

**Rekomendasi awal QA:** Cek kunjungan aktif pasien di hari yang sama; wajibkan nama bila tanpa patient_id; validasi in: untuk purpose/source.

**Instruksi revisi:** Validasi patient_id dalam scope; bila pasien baru nama wajib dan identitas sesuai kebijakan; cek kunjungan aktif dan duplikasi booking secara atomik; purpose/source enum; hindari pasien placeholder otomatis.

**Acceptance criteria / skenario uji:** Nama kosong dan ID asing ditolak; lima submit identik tidak membuat lima kunjungan aktif; kunjungan ulang sah sesuai kebijakan; nomor PL tidak dibuat untuk transaksi gagal.

- [ ] Reproduksi dan identifikasi akar masalah A-12
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-13 — Jadwal dan booking bentrok atau tidak masuk akal diterima

**Modul:** SDM / Booking  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Jadwal dokter jam selesai < mulai, jam "25:61", dan jadwal tumpang tindih tersimpan. Dua booking dokter yang sama di jam yang sama diterima. Booking tanggal 2020 diterima.

**Dampak:** Monitor jadwal dan dokter aktif tidak akurat.

**Rekomendasi awal QA:** Validasi date_format:H:i, after:start_time, cek bentrok jadwal/booking, scheduled_at after_or_equal:now.

**Instruksi revisi:** Validasi waktu kalender ketat, akhir setelah awal, zona cabang, ketersediaan dokter dan durasi slot; deteksi overlap di server dengan proteksi concurrency. Tentukan pengecualian backdate berizin.

**Acceptance criteria / skenario uji:** 25:61, akhir sebelum mulai, jadwal overlap, slot dokter sama dan booking lampau tanpa izin ditolak; slot bersebelahan dan dokter berbeda mengikuti kebijakan.

- [ ] Reproduksi dan identifikasi akar masalah A-13
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-14 — Nama pelanggan penjualan langsung hilang di Kasir

**Modul:** Apotek / Kasir / Laporan  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Bill dibuat atas nama "QA-TEST Pembeli Walkin" tetapi di Kasir dan Laporan Transaksi tampil "Pelanggan Langsung (Walk-in)" tanpa No. HP. Laporan Apotek menampilkan nama yang benar.

**Dampak:** Kasir tidak bisa memastikan tagihan milik siapa; laporan tidak konsisten.

**Rekomendasi awal QA:** Salin customer_name/phone ke invoice atau tampilkan dari order apotek.

**Instruksi revisi:** Tentukan sumber identitas walk-in; simpan snapshot nama/HP di invoice atau relasi order yang stabil; konsisten di kasir, detail dan laporan; batasi akses PII.

**Acceptance criteria / skenario uji:** Nama QA-TEST dan HP tampil sesuai hak di kasir serta laporan; perubahan master tidak merusak riwayat; pelanggan anonim ditampilkan sesuai kebijakan.

- [ ] Reproduksi dan identifikasi akar masalah A-14
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-15 — Nomor dokumen loncat

**Modul:** Kasir / Apotek  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Invoice terbit: 00001, 00005, 00006, 00007, 00009. Nomor 00002-00004 dan 00008 terpakai oleh transaksi yang gagal validasi.

**Dampak:** Masalah audit/pajak karena nomor faktur tidak berurutan.

**Rekomendasi awal QA:** Ambil nomor dokumen hanya setelah validasi lolos dan di dalam transaksi DB yang sama (rollback tidak memakan nomor).

**Instruksi revisi:** Validasi sebelum alokasi nomor; counter transaksional dengan locking jika bisnis membutuhkan nomor tanpa celah; nomor unik dan audit void. Jangan renumber invoice historis.

**Acceptance criteria / skenario uji:** Request invalid tidak mengalokasikan nomor bisnis; submit paralel unik; rollback diuji; nomor batal terdokumentasi sesuai kebijakan audit, bukan dihapus.

- [ ] Reproduksi dan identifikasi akar masalah A-15
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-16 — Angka ringkasan tidak konsisten antar halaman

**Modul:** Dashboard / Keuangan  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Pendapatan non-POS "bulan ini" Rp 200.000 karena entri bertanggal 2030 ikut dihitung (laporan keuangan: Rp 100.000). Dashboard "Total Biaya" Rp 100.000 menghitung biaya pending (laporan: approved Rp 0). Dashboard "Total Pasien" 2, laporan kunjungan 20.

**Dampak:** Keputusan manajemen dari angka yang salah.

**Rekomendasi awal QA:** Samakan definisi & filter periode/status di query ringkasan; tolak tanggal di masa depan.

**Instruksi revisi:** Definisikan metrik pasien unik vs kunjungan, pendapatan POS/non-POS, biaya approved/pending, tanggal transaksi dan zona; gunakan rentang awal inklusif akhir eksklusif; status dan scope konsisten.

**Acceptance criteria / skenario uji:** Fixture pendapatan masa depan tidak masuk bulan berjalan; pending tidak dihitung sebagai approved; 2 pasien unik dan 20 kunjungan dilabeli berbeda; angka dashboard cocok dengan laporan untuk definisi sama.

- [ ] Reproduksi dan identifikasi akar masalah A-16
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-17 — Mutasi dan alokasi melebihi stok diterima tanpa pesan

**Modul:** Persediaan / E-commerce  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Mutasi 999 pcs (stok 25) dan alokasi e-commerce 999 pcs diterima tanpa error; dokumen tidak muncul di daftar mana pun.

**Dampak:** Pengguna mengira mutasi tercatat.

**Rekomendasi awal QA:** Validasi qty <= stok tersedia dan tampilkan dokumen yang tersimpan.

**Instruksi revisi:** Validasi qty positif dan stok tersedia setelah reservasi; gudang asal/tujuan sah dan berbeda; transaksi atomik serta locking; status dokumen dan perubahan ledger sesuai workflow.

**Acceptance criteria / skenario uji:** Qty 999 saat tersedia 25 ditolak; 25 diterima jika tersedia; dua request paralel tidak oversell; dokumen tampil dengan status benar; gagal approval tidak mengubah stok.

- [ ] Reproduksi dan identifikasi akar masalah A-17
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-18 — CMS menerima URL "javascript:" dan slug ganda

**Modul:** E-commerce CMS  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** image_url "javascript:alert(1)" tersimpan; slug sama dipakai dua konten; content_type bebas tersimpan; body berisi \<script> tersimpan.

**Dampak:** Risiko XSS di toko online bila konten dirender sebagai HTML; tautan bentrok.

**Rekomendasi awal QA:** Validasi url:https, slug unique, content_type in:, sanitasi body (mis. HTMLPurifier) sebelum dirender.

**Instruksi revisi:** Allowlist skema HTTPS dan content_type; slug unik sesuai scope publikasi; sanitasi HTML dengan allowlist dan escaping output; audit URL, preview dan frontend toko.

**Acceptance criteria / skenario uji:** Skema javascript/data berbahaya ditolak; slug ganda ditolak; konten script/event handler tidak dieksekusi; konten sah tetap tampil; uji di staging.

- [ ] Reproduksi dan identifikasi akar masalah A-18
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-19 — Nilai tidak valid diubah diam-diam

**Modul:** Supplier / Keuangan / Tindakan  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** TOP negatif menjadi 0; min. stok negatif menjadi 0; durasi tindakan 0 menjadi 5 menit; tanggal biaya "2026-13-45" tersimpan sebagai 2026-12-04; email/telepon supplier tidak divalidasi.

**Dampak:** Data tersimpan berbeda dari yang diketik tanpa pemberitahuan.

**Rekomendasi awal QA:** Tolak dengan pesan, jangan koreksi otomatis; gunakan rule date dan min.

**Instruksi revisi:** Hilangkan coercion diam-diam; gunakan parsing ketat untuk tanggal dan angka, validasi TOP, minimum stok, durasi, email/HP; default hanya untuk input benar-benar kosong jika aturan mengizinkan.

**Acceptance criteria / skenario uji:** TOP -1, stok -1, durasi 0, 2026-13-45, email dan HP invalid ditolak; data yang tersimpan sama dengan nilai sah yang dikonfirmasi.

- [ ] Reproduksi dan identifikasi akar masalah A-19
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-20 — Event dengan tanggal selesai sebelum tanggal mulai diterima

**Modul:** Marketing  
**Tingkat:** **Sedang**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Event 31 Des s/d 1 Des tersimpan dan aktif.

**Dampak:** Promo tidak pernah berlaku atau perilaku tak terduga.

**Rekomendasi awal QA:** end_at after:start_at.

**Instruksi revisi:** Validasi start/end dengan zona cabang dan status aktif berdasarkan rentang; tetapkan apakah tanggal sama diperbolehkan untuk event sehari.

**Acceptance criteria / skenario uji:** 31 Des hingga 1 Des ditolak; event valid aktif hanya dalam periode; uji batas awal/akhir dan event sehari sesuai kebijakan.

- [ ] Reproduksi dan identifikasi akar masalah A-20
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-21 — Ringkasan PO menghitung qty 0 sebagai 1 dan menerima diskon > 100%

**Modul:** Pembelian  
**Tingkat:** **Rendah**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Qty 0 -> subtotal Rp 70.000; diskon PO bisa diketik 150% (dibatasi diam-diam 100%); PO dengan expired lampau diterima.

**Dampak:** Angka PO menyesatkan saat input.

**Rekomendasi awal QA:** Perbaiki fungsi hitung (qty \|\| 1) dan batasi input diskon 0-100 dengan pesan.

**Instruksi revisi:** Gunakan qty eksplisit, bukan fallback truthy; validasi integer/decimal sesuai unit, qty positif, diskon 0–100 dan expiry sesuai kebijakan lot; hitung ulang total di server.

**Acceptance criteria / skenario uji:** Qty 0 tidak dihitung sebagai 1; diskon 150 ditolak, bukan dipotong diam-diam; expiry lampau mengikuti aturan; subtotal dan total UI/server sama.

- [ ] Reproduksi dan identifikasi akar masalah A-21
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-22 — Kolom Harga Satuan di Penjualan Langsung bisa diubah padahal diabaikan server

**Modul:** Apotek  
**Tingkat:** **Rendah**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Server tetap memakai harga master (aman), tapi kasir bisa mengetik harga lain dan mengira berlaku.

**Dampak:** Membingungkan.

**Rekomendasi awal QA:** Jadikan read-only atau gunakan mekanisme diskon resmi.

**Instruksi revisi:** Jadikan harga satuan read-only bila harga master wajib; jika override diizinkan gunakan permission, alasan, audit dan validasi server.

**Acceptance criteria / skenario uji:** Harga master terlihat jelas; manipulasi request tidak mengubah harga tanpa izin; diskon resmi dihitung dan tercatat.

- [ ] Reproduksi dan identifikasi akar masalah A-22
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-23 — Pembayaran transfer tanpa nomor referensi diterima

**Modul:** Kasir  
**Tingkat:** **Rendah**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Metode transfer dengan reference_no kosong tersimpan.

**Dampak:** Sulit rekonsiliasi bank.

**Rekomendasi awal QA:** Wajibkan reference_no untuk transfer/QRIS/EDC.

**Instruksi revisi:** Tentukan metode yang membutuhkan referensi, panjang/format, dan kebijakan keunikan per kanal; cash tidak wajib referensi.

**Acceptance criteria / skenario uji:** Transfer tanpa referensi ditolak; QRIS/EDC sesuai aturan kanal; cash tanpa referensi sah; referensi duplikat ditangani sesuai kebijakan.

- [ ] Reproduksi dan identifikasi akar masalah A-23
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-24 — Label tidak terhubung ke input dan label campur bahasa Inggris

**Modul:** Banyak form  
**Tingkat:** **Rendah**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Form supplier/produk: input tanpa id sehingga pembaca layar tidak membaca label (PIC, Telepon, Email, Alamat). Status "scheduled", "waiting", tujuan "Doctor", sumber "Online", judul "Open Cashier (Shift)" tidak diterjemahkan.

**Dampak:** Aksesibilitas dan konsistensi bahasa.

**Rekomendasi awal QA:** Hubungkan label (htmlFor/id) dan terjemahkan enum di frontend.

**Instruksi revisi:** Hubungkan label/id unik, error aria-describedby, fokus keyboard; gunakan terjemahan status dari mapping tanpa mengubah enum DB.

**Acceptance criteria / skenario uji:** Label terbaca pembaca layar; tab order dan fokus error benar; status Indonesia konsisten; tidak ada ID ganda.

- [ ] Reproduksi dan identifikasi akar masalah A-24
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-25 — Tampilan terpotong di lebar layar sekitar 800 px

**Modul:** UI  
**Tingkat:** **Rendah**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Form PO: kolom Qty terpotong, kolom Expired keluar dari kartu. Tabel Kasir terpotong horizontal (tombol Detail). Format angka tidak konsisten (modal tindakan "150000" vs "150.000").

**Dampak:** Sulit dipakai di tablet/laptop kecil.

**Rekomendasi awal QA:** Perbaiki grid responsif dan gunakan komponen input rupiah yang sama.

**Instruksi revisi:** Audit grid dan tabel pada 360/768/800/1024/1440 px; gunakan overflow tabel yang disengaja, aksi tetap terjangkau; format rupiah konsisten tanpa mengubah nilai mentah.

**Acceptance criteria / skenario uji:** Qty, expiry dan Detail dapat digunakan pada 800 px tanpa zoom; uji keyboard, scroll, nominal besar dan format ribuan.

- [ ] Reproduksi dan identifikasi akar masalah A-25
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

### A-26 — Nomor kunjungan dan pembayaran terlalu panjang; Admin muncul sebagai dokter

**Modul:** Pendaftaran  
**Tingkat:** **Rendah**  
**PIC:** TBD | **Status:** Open | **Tanggal selesai:** —

**Hasil aktual (sumber):** Contoh VST-01-01A2782F6AF87E3F83BAC1114542481F dan PAY-01A27833...; dropdown Dokter/Pelaksana berisi "Admin Klinik (Local)". Halaman Pendaftaran juga memuat seluruh data pasien mentah ke browser.

**Dampak:** Sulit dibacakan/dicari; risiko halaman lambat saat pasien ribuan.

**Rekomendasi awal QA:** Gunakan nomor berurutan pendek; filter dokter berdasarkan role; muat pasien via pencarian (server-side).

**Instruksi revisi:** Pisahkan ID internal dan nomor tampilan unik pendek; filter dokter aktif sesuai role/cabang; pencarian pasien server-side dengan pagination, minimal field dan otorisasi.

**Acceptance criteria / skenario uji:** Nomor pendek unik pada request paralel; admin non-dokter tidak muncul; pencarian nama/NIK sesuai izin, hasil dibatasi dan tidak memuat seluruh master pasien ke browser.

- [ ] Reproduksi dan identifikasi akar masalah A-26
- [ ] Implementasi dan review kode
- [ ] Uji positif, negatif, batas nilai dan regresi terkait
- [ ] Lampirkan bukti sebelum/sesudah, commit dan hasil QA
- [ ] Persetujuan QA / pemilik proses

## 5. Checklist integrasi end-to-end

- [ ] Login dan akses setiap role; akses URL langsung, API dan ekspor sesuai permission.
- [ ] Master cabang → gudang → supplier → produk → PO → LPB → approval → ledger → laporan stok.
- [ ] Pasien → booking → pendaftaran → antrean → pemeriksaan → tindakan/resep → tagihan → pembayaran → laporan.
- [ ] Penjualan langsung → invoice → kasir → shift → rekonsiliasi.
- [ ] Promo → harga efektif → invoice nol/positif → laporan.
- [ ] Mutasi → penerimaan → alokasi e-commerce → rekonsiliasi stok.
- [ ] CMS → preview → publikasi aman.
- [ ] Uji concurrency, retry, rollback, kehilangan jaringan, sesi kedaluwarsa, 403/422/409/500.
- [ ] Uji filter list/detail/ringkasan/ekspor, lintas role dan cabang, data kosong serta data besar.

## 6. Format bukti pengujian

| Test ID | Temuan | Role/cabang | Fixture | Langkah | Expected | Actual | Hasil | Bukti/commit | QA |
|---|---|---|---|---|---|---|---|---|---|
| TC-A01-001 | A-01 | TBD | Duplikat supplier | Submit | Pesan validasi, tanpa sukses | TBD | Not Run | TBD | TBD |

Gunakan ID TC-Axx-nnn untuk setiap skenario. Catat HTTP status/redirect yang sesuai kontrak Inertia/API, perubahan DB sebelum/sesudah, ledger, screenshot yang disamarkan, log correlation ID dan versi commit. Hasil: Not Run, Pass, Fail, Blocked.

## 7. Register tindak lanjut

| ID | Tingkat | PIC | Status developer | Target | Tanggal selesai | QA | Bukti |
|---|---|---|---|---|---|---|---|

| A-01 | **Kritis** | TBD | Open | TBD | — | Not Run | — |

| A-02 | **Kritis** | TBD | Open | TBD | — | Not Run | — |

| A-03 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-04 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-05 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-06 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-07 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-08 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-09 | **Tinggi** | TBD | Open | TBD | — | Not Run | — |

| A-10 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-11 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-12 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-13 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-14 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-15 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-16 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-17 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-18 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-19 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-20 | **Sedang** | TBD | Open | TBD | — | Not Run | — |

| A-21 | **Rendah** | TBD | Open | TBD | — | Not Run | — |

| A-22 | **Rendah** | TBD | Open | TBD | — | Not Run | — |

| A-23 | **Rendah** | TBD | Open | TBD | — | Not Run | — |

| A-24 | **Rendah** | TBD | Open | TBD | — | Not Run | — |

| A-25 | **Rendah** | TBD | Open | TBD | — | Not Run | — |

| A-26 | **Rendah** | TBD | Open | TBD | — | Not Run | — |

## 8. Definition of Done dan persetujuan

Status developer mengikuti sumber: Open, In Progress, Selesai, Ditolak. Selesai hanya setelah acceptance criteria lulus dan bukti QA tersedia; Ditolak wajib alasan dan persetujuan pemilik proses. Temuan gagal regresi dibuka kembali. Pisahkan status QA dari status developer.

- [ ] Semua 26 temuan memiliki keputusan dan bukti.
- [ ] Tidak ada defect kritis/tinggi terbuka yang menghalangi release; pengecualian wajib disetujui tertulis.
- [ ] Migration diuji pada staging, backup dan rollback tersedia; data lama diaudit, tidak dikoreksi diam-diam.
- [ ] UAT role terkait, smoke test setelah deployment, pemantauan error dan rekonsiliasi transaksi.
- [ ] Persetujuan Developer Lead: ___ / QA Lead: ___ / Pemilik proses: ___ / Tanggal: ___

## 9. Keputusan bisnis yang wajib dikonfirmasi

NIK wajib atau opsional dan scope unik; aturan kunjungan berulang; role Super Admin terhadap data klinis; harga nol/override dan promo bertumpuk; pembayaran tagihan nol; aturan penerimaan parsial/expiry; izin backdate; metode pembayaran dan referensi; kebijakan nomor dokumen dan void; definisi metrik dan zona per cabang; aturan event sehari. Jangan menganggap keputusan ini telah disetujui.

## 10. Batas verifikasi

Dokumen disusun dari laporan QA, bukan pemeriksaan repository, database atau aplikasi langsung. Angka dan perilaku aktual adalah temuan yang dilaporkan, belum diuji ulang. Detail teknis tambahan adalah usulan acceptance criteria dan harus disesuaikan dengan skema, kebijakan serta kontrak aplikasi yang diverifikasi pada tahap 0.
