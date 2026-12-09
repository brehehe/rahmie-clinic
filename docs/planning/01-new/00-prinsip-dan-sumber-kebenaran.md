# Prinsip & Sumber Kebenaran

> Bagian dari [Fase Perbaikan 01](README.md). Berlaku untuk semua fase.

## 1. Hierarki sumber aturan

Urutan otoritas saat terjadi konflik, mengikuti [detailbisnis.md](../../flow/detailbisnis.md) — tidak boleh diselesaikan diam-diam oleh kode:

1. Keputusan client yang terdokumentasi (dengan tanggal, approver, dan nomor keputusan).
2. PDF *Business Process Klinik* untuk proses yang dicakupnya.
3. Aturan existing yang sudah diverifikasi di kode dan test.
4. Naskah detail bisnis `[INPUT]`.
5. Rancangan usulan `[USUL]`.

Jika kode bertentangan dengan level 1–3, kode yang diperbaiki, bukan dokumennya. Jika bertentangan dengan level 4–5, boleh diusulkan perubahan, tetapi harus tercatat di [08-register-keputusan-dan-gap.md](08-register-keputusan-dan-gap.md) sebelum diaktifkan.

## 2. Aturan yang tidak boleh dinegosiasikan di kode

- Uang disimpan `numeric`/`Decimal`. Tidak ada pembulatan `f64` yang mengubah saldo tersimpan.
- Setiap aksi yang mengubah saldo, stok, status transaksi, atau rekam medis final wajib terjadi di dalam `db::transaction` dengan lock baris yang relevan.
- Harga yang ditagih dihitung server dari master/snapshot, bukan dari nilai kiriman browser.
- Status final (lunas, void, refunded, finalized, dispensed) hanya ditulis server. Frontend tidak mengirim status.
- Endpoint yang menerima `{id}` wajib memeriksa permission **dan** kepemilikan/cabang objek tersebut.
- Rekam medis final tidak bisa ditimpa; koreksi lewat addendum.
- `[TBD]` berarti fitur dinonaktifkan dengan pesan jelas, bukan diberi nilai default.

## 3. Permission: definisi dan siapa yang boleh

Permission berbentuk `resource.action`. Satu permission hanya dipakai untuk satu jenis aksi. Yang di-seed tetapi belum ditegakkan harus ditegakkan sebelum fase berikutnya.

| Permission | Aksi yang dilindungi | Role minimal |
| :--- | :--- | :--- |
| `dashboard.view` | Melihat dashboard | semuanya |
| `patients.*` | Master pasien | resepsionis, dokter (V), kasir (V) |
| `visits.*` | Pendaftaran, panggil, batal | resepsionis, admin cabang |
| `medical_records.*` | SOAP, finalisasi, addendum | dokter; super admin **tidak** otomatis |
| `treatments.execute` | Mulai/selesaikan tindakan | dokter, perawat, beautician |
| `invoices.create`, `payments.collect` | Membuat tagihan, menerima uang | kasir, apoteker (tagihan apotek) |
| `payments.refund`, `payments.approve` | Refund dan void | keuangan/admin cabang (maker ≠ checker) |
| `deposits.manage` | Top-up, pemakaian, koreksi deposit | kasir, keuangan |
| `inventory.view`, `inventory.adjust`, `inventory.approve` | Lihat, ajukan, setujui penyesuaian | gudang, admin gudang |
| `marketing.manage` (baru) | Event, promo, diskon anggota | marketing, admin cabang |
| `ecommerce.manage` (baru) | CMS, order online, alokasi | admin ecommerce |
| `reports.view`, `reports.export` | Lihat dan ekspor laporan | sesuai role, dengan scope cabang |
| `users.manage`, `roles.manage` | Akun dan hak akses | super admin, HR |

Permission baru (`marketing.manage`, `ecommerce.manage`, `audit_logs.view` bila perlu diperluas) ditambahkan ke seeder **dan** matriks role sebelum dipakai di handler.

## 4. Scope data

Tiga bentuk scope yang harus selalu diputuskan untuk endpoint baru:

1. **Per user** — data hanya milik pemanggil (mis. komisi pribadi, export milik sendiri).
2. **Per cabang** — data `branch_id` harus ada di `user_branches` pemanggil.
3. **Per gudang** — data gudang harus berada di cabang yang diizinkan, atau di `branches` yang ditugaskan.

Bila endpoint tidak bisa menentukan scope, default-nya **deny**, bukan "semua".

## 5. Kapan aturan `[TBD]` boleh diaktifkan

Hanya jika semua terpenuhi:

- Keputusan tercatat dengan ID (D01–D40) dan approver.
- Nilai/aturan disimpan sebagai konfigurasi, bukan logika hardcode.
- Ada test yang membuktikan batas (mis. tier ±1 rupiah, kuota promo terakhir).
- Ada cara menonaktifkan kembali tanpa migrasi destruktif.

## 6. Definisi "selesai" pada fase

Selesai berarti seluruh kriteria keluar lulus, bukan hanya halaman tampil:

1. Perubahan ada di server dan tidak bisa dilewati lewat request langsung.
2. Test otomatis untuk skenario utama dan skenario penyalahgunaan lulus.
3. `cargo test`, `npm run types:check`, `npm run check`, `npm run build` lulus.
4. Dokumentasi menu dan `ROADMAP.md` diperbarui.
5. Tidak ada data pasien asli di fixture atau screenshot.
