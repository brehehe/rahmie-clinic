# Belum Diuji, Data Uji QA & Pemeriksaan yang Lulus — Rahmie Clinic

Dokumen ini mencatat **7 kelompok yang belum diuji pada sesi QA manual**, **12 kelompok data uji QA yang perlu ditinjau/dibersihkan sebelum rilis**, serta **31 pemeriksaan yang tercatat lulus**, lengkap dengan pemetaan cakupan automated test di repository per **18/12/2026**.

---

## 1. Belum Diuji (7 Kelompok) & Status Cakupan Terkini

| No | Belum Diuji (QA Manual) | Alasan / Kebutuhan Awal | Status Cakupan Automated Test di Repo (18/12/2026) |
| :--- | :--- | :--- | :--- |
| 1 | **Verifikasi & racik resep oleh Apoteker, upload foto before/after, addendum** | Perlu akun Apoteker; upload file tidak diuji | **Teruji Otomatis:** `tests/uat_e2e.rs` (`compounded_prescription_split_payment_and_handover_deduct_each_ingredient_once`), `tests/security_authorization.rs` (`clinical_photo_upload_and_legacy_references_use_private_storage`, `clinical_photos_are_only_served_to_clinical_users`). Masih disarankan UAT manual multi-role di staging. |
| 2 | **Approve refund oleh atasan** | Diblokir mode otomatis; perlu akun penyetuju lain | **Teruji Otomatis:** `tests/business_rules.rs` (`refund_approval_requires_a_different_user`), `tests/refund_cash_flow.rs` (4/4 passed). |
| 3 | **Pembuatan akun login karyawan (`username`/`password`) dan perubahan role/hak akses** | Sengaja tidak dilakukan agar tidak mengubah akun | **Teruji Otomatis & Kebijakan:** `tests/security_authorization.rs` (`managing_employees_does_not_grant_role_administration`), `src/actions/hr.rs` (password min. 10 karakter). |
| 4 | **Perpindahan cabang dan isolasi data antar cabang** | Akun uji hanya punya akses Cabang 01 | **Teruji Otomatis:** `tests/branch_stock_isolation.rs` (2/2 passed), `tests/security_authorization.rs` (`inventory_warehouse_scope_rejects_other_branch`, `transfer_between_branches_requires_destination_access_and_separate_roles`). |
| 5 | **Deposit pasien dan pemakaian deposit di kasir** | Form tidak ditemukan di halaman; perlu panduan alur | **Teruji Otomatis:** `tests/business_rules.rs` (`cashier_uses_only_local_deposits_and_can_pay_the_remainder_in_cash`, `deposit_topup_records_a_payment_and_usage_does_not_add_cash`), `tests/transaction_integrity.rs` (`deposit_can_only_pay_the_same_patient`). |
| 6 | **Approve stok opname, mutasi, biaya (maker-checker)** | Dokumen tidak muncul di daftar (`A-03`) | **Teruji Otomatis:** `A-03` sudah diperbaiki; `tests/inventory_integrity.rs` (11/11 passed), `tests/uat_e2e.rs` (`uat_bp03_stock_transfer_in_transit_and_maker_checker_opname`), `tests/security_authorization.rs` (`stock_opname_approval_posts_the_count_once`, `finance_mutations_require_finance_permissions`). |
| 7 | **Login: identifier sangat panjang, XSS, SQL injection, emoji (`ID-06` s/d `ID-13`)** | Sesi Admin aktif di browser yang sama; perlu sesi terpisah | **Sebagian Teruji / Menunggu Uji Browser Terpisah:** Validasi & escaping React aman, `tests/login_security.rs` (2/2 passed). Pengujian edge-case input login di browser terpisah tetap direkomendasikan saat UAT. |

---

## 2. Data Uji QA yang Dibuat (Perlu Audit & Pembersihan Terkendali)

> [!WARNING]
> **Peringatan Pembersihan Data:** Jangan menghapus data historis atau transaksi produksi secara langsung (`TRUNCATE`/`DELETE`) tanpa backup penuh, dry-run terverifikasi, dan persetujuan eksplisit pemilik proses. Prioritas pertama adalah menonaktifkan/mengarsipkan event aktif `"QA-TEST Event"` agar tidak memengaruhi harga promo.

| Modul | Data Uji yang Tercatat pada Server Uji |
| :--- | :--- |
| **Supplier** | `QA-SUP-01`, `QA-SUP-E`, `QA-SUP-T`, `QA-SUP-N` |
| **Produk** | `QA-PRD-01`, `QA-PRD-N1`, `QA-PRD-N2`, `QA-PRD-N3`, `QA-PRD-RUGI`, `QA-PRD-XSS` |
| **Tindakan** | `QA-TRT-01`, `QA-TRT-N`, `QA-TRT-0`, `QA-TRT-D0`, `QA-TRT-DL`, `QA-TRT-ST` |
| **Pasien** | Sekitar 20 pasien: nama diawali `"QA-TEST"`, serta `"Q"`, `"Pasien Baru"`, `"Pasien Booking"` |
| **Kunjungan & booking** | 6 antrean `PDK001`–`PDK006`; 6 booking (`16–18 Des 2026` & `2020`) |
| **Pembelian** | `PO/LPB 00001–00004/01` (status `pending`) |
| **Penjualan & kasir** | Bill `APK 00001`, `00005–00007`, `00009`; 1 shift ditutup (selisih `-91.000`); 1 refund `Rp 200.000` status `"requested"` |
| **Keuangan** | Pendapatan `"QA-TEST Pendapatan"` & `"QA-TEST inc 2030"`; biaya `"QA-TEST Biaya"` & `"QA-TEST exp tgl"` |
| **Marketing** | Event `"QA-TEST Event"` (`16–31 Des`, **AKTIF**), `"QA-TEST Event Hari Ini"` (`15 Des`), `"QA-TEST Event terbalik"`, event XSS; 7 diskon event termasuk `150%`, negatif, nominal `999.999` |
| **CMS** | 6 konten draft `"QA-TEST ..."` (tidak dipublikasi) |
| **SDM** | Karyawan `"QA-TEST Karyawan"`, `"QA-TEST dup1"`; 4 jadwal Dokter Cerme hari Selasa (termasuk `25:61`) |
| **Lainnya** | Stok opname QA; mutasi & alokasi e-commerce uji |
| **Rekam medis (Dokter)** | Kunjungan `PDK001` (final kosong), `PDK002` (final, resep Sunscreen `qty 999`, tindakan Facial x2 selesai), `PDK003` (final, racikan R1 kosong) |

---

## 3. Daftar Pemeriksaan yang Lulus (31 Item Baseline QA)

| No | Pemeriksaan | Area |
| :---: | :--- | :--- |
| 1 | Stok dicek saat penjualan langsung (`qty > stok`, `0`, negatif ditolak) | Apotek |
| 2 | Server memakai harga master meski harga diubah di form | Apotek |
| 3 | Validasi pembayaran: kurang, lebih, `0`, negatif, metode tidak dikenal, invoice lunas ditolak | Kasir |
| 4 | Klik bayar dua kali dengan kunci sama hanya tercatat sekali (idempotency) | Kasir |
| 5 | Tidak bisa bayar tanpa shift; tidak bisa buka shift ganda atau modal negatif | Kasir |
| 6 | Hitung kas seharusnya saat tutup shift benar (`Rp 491.000`) | Kasir |
| 7 | Refund dibatasi sisa pembayaran, wajib alasan, pembuat tidak bisa approve sendiri | Kasir |
| 8 | Barang hanya bisa diserahkan setelah lunas dan hanya sekali; stok berkurang tepat (`25 -> 23`) | Apotek |
| 9 | Hitung PO (diskon item, diskon %, PPN 11%, ongkir) benar | Pembelian |
| 10 | Diskon anggota: nilai `> 100%`, negatif, tier tidak dikenal ditolak | Marketing |
| 11 | Teks berisi kode HTML/JS ditampilkan sebagai teks biasa (tidak dieksekusi) | Keamanan |
| 12 | Total di Laporan Transaksi konsisten (tagihan `725.000`, dibayar `292.000`, sisa `433.000`) | Laporan |
| 13 | Semua menu terbuka tanpa error (`HTTP 200`) *(terverifikasi ulang pada 56 rute menu sidebar di `tests/menu_smoke.rs`)* | Umum |
| 14 | Batas percobaan login 5 kali/menit aktif (`HTTP 429`) | Login |
| 15 | Rekam medis terkunci setelah finalisasi; perubahan lewat addendum | Dokter |
| 16 | Dokter ditolak (`403`) di Kasir, Keuangan, SDM, Hak Akses, Apotek, Tambah Produk, dan simpan tarif | Hak akses |
| 17 | Order tindakan dari pemeriksaan masuk antrean dengan nilai benar (`Rp 300.000`) | Dokter |
| 18 | Label terhubung ke field (`for`/`id`) dan atribut `autocomplete` benar (`username`, `current-password`) | Aksesibilitas |
| 19 | Pesan error diumumkan pembaca layar (`role=alert`, `aria-invalid`, `aria-describedby`) | Aksesibilitas |
| 20 | Urutan Tab keyboard logis dan cincin fokus terlihat di semua kontrol | Aksesibilitas |
| 21 | Tombol tampilkan/sembunyikan password berfungsi dan label `aria`-nya berganti | Fungsional |
| 22 | Checkbox `'Ingat saya'` dan pilihan cabang ikut terkirim saat submit (`remember:true`, `branch_id`) | Fungsional |
| 23 | Tombol Masuk menampilkan status loading saat memproses (mencegah klik ganda) | Fungsional |
| 24 | `'Lupa password?'` menampilkan panel info reset melalui Admin Cabang/IT | Fungsional |
| 25 | Akses `/dashboard` tanpa login dialihkan ke `/login` | Keamanan |
| 26 | Token CSRF (`XSRF-TOKEN`) aktif; cookie sesi tidak terbaca JavaScript (`HttpOnly`) | Keamanan |
| 27 | `/.env` dan `/storage/logs/laravel.log` ditolak (`403`) | Keamanan |
| 28 | Tool debug tidak terbuka: `/telescope`, `/horizon`, `/_debugbar` (`404`); `/register` tidak ada (`404`) | Keamanan |
| 29 | Tidak ada source map dan tidak ada kunci/rahasia di bundle JavaScript | Keamanan |
| 30 | Tampilan HP `375 px` rapi, tanpa scroll horizontal; ukuran font input `16 px` (tidak memicu zoom di iPhone) | Responsif |
| 31 | Waktu respons server (TTFB) sekitar `0,7 detik`; halaman siap sekitar `1,5 detik` | Performa |
