# Fase Perbaikan 01 — Rahmie Clinic

> **Status**: Usulan rencana. Dokumen ini bukan bukti bahwa perubahan sudah diimplementasikan.
> **Disusun**: 8 Desember 2026
> **Baseline kode**: commit `9a73159` + perubahan working tree yang belum di-commit.
> **Acuan**: [detailbisnis.md](../../flow/detailbisnis.md), [ROADMAP.md](../ROADMAP.md), [DESIGN.md](../../DESIGN.md), [AGENTS_BACKEND.md](../../AGENTS_BACKEND.md).

> **Lanjutan audit 10 Desember 2026** tersedia di [Fase 02](../02-new/README.md).

## 1. Mengapa dokumen ini ada

`ROADMAP.md` mengukur kemajuan dari "menu selesai". Audit 8 Desember 2026 menunjukkan jarak antara tampilan/dokumen dan penegakan aturan di server:

- Beberapa modul tampil lengkap tetapi aturan bisnisnya belum ditegakkan (diskon, refund, paket, reward).
- Beberapa aturan yang sudah ditulis di `detailbisnis.md` dilanggar oleh kode (harga dari client, shift kasir opsional, antrean `MAX+1`).
- Beberapa hak akses di-seed tetapi tidak pernah diperiksa, dan beberapa endpoint memakai permission yang terlalu longgar.

Dokumen ini mengurutkan pekerjaan berdasarkan **risiko**, bukan berdasarkan menu. Setiap fase punya kriteria keluar yang bisa diuji, sehingga status "selesai" berarti "terbukti di server dan test", bukan "halaman sudah ada".

## 2. Prinsip pengurutan

1. **Keamanan dan integritas data lebih dulu.** Jangan menambah fitur baru di atas otorisasi yang bocor atau saldo yang bisa dipalsukan.
2. **Satu sumber kebenaran status.** Setiap dokumen transaksi punya state machine di server; frontend tidak boleh menentukan status final.
3. **Aturan `[TBD]` tidak diberi default produksi.** Fitur yang menunggu keputusan client dinonaktifkan, bukan ditebak.
4. **Setiap fase punya bukti uji.** Kriteria keluar berupa daftar test yang harus lulus, bukan daftar file yang berubah.
5. **Perubahan proses ikut didokumentasikan.** Bila aturan berubah, `detailbisnis.md` dan menu markdown terkait diperbarui pada fase yang sama.

## 3. Peta fase

| Fase | Nama | Risiko utama yang ditutup | Bergantung pada | Perkiraan ukuran |
| :---: | :--- | :--- | :--- | :---: |
| 1 | [Keamanan & Otorisasi](01-keamanan-dan-otorisasi.md) — **`Teruji`** | Permission longgar, IDOR lintas cabang, export/foto tanpa pemilik | — | M |
| 2 | [Integritas Transaksi Klinik & Kasir](02-integritas-transaksi-klinik.md) — **`Teruji`** | Antrean race, bayar tanpa shift, harga client, nomor dokumen | Fase 1 | L |
| 3 | [Penyelesaian Alur Bisnis](03-penyelesaian-alur-bisnis.md) — **`Teruji`** | Diskon, deposit, paket, reward, refund, siklus visit/komisi | Fase 2 | L |
| 4 | [Persediaan & Pengadaan](04-persediaan-dan-pengadaan.md) — **`Teruji`** | PO/LPB saling bertabrakan, partial receipt, batch/expiry, opname | Fase 1 & 2 | L |
| 5 | [Keuangan & Pelaporan](05-keuangan-dan-pelaporan.md) — **`Teruji`** | Omzet ganda, rekonsiliasi, definisi KPI, export | Fase 2 & 3 | M |
| 6 | [Kualitas & Observabilitas](06-kualitas-dan-observabilitas.md) — **`Aktif`** | Regression, scheduler, backup, sinkronisasi dokumen | Fase 1–5 | M |

Urutan ini boleh diparalelkan hanya untuk bagian yang tidak menyentuh file yang sama. Fase 1 wajib lebih dulu karena hampir semua fase berikutnya menambah endpoint baru.

## 4. Status baseline yang terverifikasi (8 Des 2026)

Bagian ini menjadi titik awal. Jangan mengklaim status di luar tabel ini tanpa bukti baru.

| Area | Kondisi aktual | Bukti |
| :--- | :--- | :--- |
| Login, session, throttle, audit log | Berjalan; audit meredaksi field sensitif | `src/http/handlers/auth.rs`, `src/actions/audit_logs.rs` |
| RBAC 19 role + scope cabang | Berjalan untuk klinis, POS, apotek, laporan | `database/seeders/rbac.rs` |
| Pendaftaran, booking, dokter jaga ad-hoc | Berjalan; nomor antrean belum atomik | `src/actions/clinical.rs:85` |
| SOAP, finalisasi, addendum, foto | Berjalan; foto tersimpan di folder publik | `src/actions/clinical.rs:261` |
| Order tindakan, resep, sinkron ke apotek & invoice | Berjalan | `src/actions/pharmacy_pos.rs:845` |
| Apotek, hard gate lunas, penjualan langsung | Berjalan | `src/actions/pharmacy_pos.rs:361` |
| POS shift, pembayaran, struk, laporan | Berjalan; shift opsional, harga dari client | `src/http/handlers/pos.rs:135`, `src/actions/pos.rs:1191` |
| Pembelian PO/LPB, mutasi BKB, opname STO | Sebagian; alur PO/LPB saling bertabrakan | `src/actions/inventory.rs:1867`, `2027`, `2259` |
| Deposit | Top-up/pemakaian ledger berjalan; tanpa payment/kas masuk | `src/actions/finance.rs:380` |
| Paket treatment | Tabel & model ada, belum ada penjualan/pemakaian | `src/models/deposit.rs` |
| Reward/referral | Tabel & tampilan ada, tidak ada penulisan ledger | tidak ada `INSERT INTO member_reward_ledger` |
| Promo & diskon anggota | CRUD ada, tidak dipakai saat checkout | `src/actions/marketing.rs` |
| Refund/retur | Tabel `refunds` ada, tidak ada route/service | tidak ada route `refund` |
| Payroll/absensi | Laporan turunan, bukan modul HR penuh | `src/actions/reports.rs:1719` |
| Test | 16 integration test + 9 unit test untuk 169 rute | `tests/` |

Tabel di atas adalah potret 8 Desember 2026 dan **bukan status sekarang**. Setiap baris yang
menyebut kekurangan sudah ditutup pada §8 dokumen fase terkait (Fase 1–5). Per 9 Desember 2026
suite berisi 120 test di 27 file, dan `dummy:transactions`, scheduler, serta sinkronisasi dokumen
ditutup pada [Fase 6](06-kualitas-dan-observabilitas.md).

## 5. Yang sengaja belum ditambahkan

Lihat [08-register-keputusan-dan-gap.md](08-register-keputusan-dan-gap.md). Ringkasnya: modul HR penuh, double-entry accounting, payment gateway, portal pelanggan, storefront ecommerce publik, dan notifikasi WhatsApp **tidak** masuk fase 1–6. Tabel dan antarmuka disiapkan hanya bila menjadi syarat fase yang sudah disetujui.

## 6. Cara memakai dokumen

1. Baca [00-prinsip-dan-sumber-kebenaran.md](00-prinsip-dan-sumber-kebenaran.md) sebelum mengubah aturan bisnis.
2. Kerjakan fase secara berurutan; setiap fase punya daftar tugas, kriteria keluar, dan rollback.
3. Setiap perubahan kode harus disertai test di [07-rencana-pengujian.md](07-rencana-pengujian.md).
4. Setelah fase selesai, perbarui status di `ROADMAP.md` dan menu markdown terkait.

## 7. Konvensi status

| Label | Arti |
| :--- | :--- |
| `Rencana` | Belum dikerjakan |
| `Dikerjakan` | Kode ada, belum lulus kriteria keluar |
| `Teruji` | Test fase lulus di PostgreSQL nyata |
| `Aktif` | Sudah dipakai operasional, dengan keputusan client yang terdokumentasi |

Status di `ROADMAP.md` lama (`Selesai`) tidak otomatis sama dengan `Aktif`. Menu yang tampil tetapi aturannya belum ditegakkan ditandai `Teruji` paling tinggi.
