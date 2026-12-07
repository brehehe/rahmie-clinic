# [Nama Menu] — Spesifikasi Detail Menu

> **Nomor Urut / Tahap**: Tahap X — Menu #Y  
> **Route Utama**: `/...`  
> **Sumber Bisnis**: [detailbisnis.md](../../flow/detailbisnis.md) Bagian ...  
> **Status Implementasi**: `Belum Dibuat` | `Baseline (Perlu Upgrade)` | `Selesai & Terverifikasi`

---

## 1. Tujuan & Posisi di Alur Bisnis
Jelaskan fungsi utama menu ini, dari mana data masuk (menu sebelumnya), dan ke mana handoff berikutnya.

---

## 2. Daftar Submenu & Navigasi
| Submenu | Route | Permission Key | Fungsi Singkat |
| :--- | :--- | :--- | :--- |
| ... | `/...` | `...` | ... |

---

## 3. Hak Akses Role & Scope Cabang
| Role | Akses (`E` / `V` / `A` / `—`) | Scope Cabang | Catatan Khusus / Batasan Privasi |
| :--- | :---: | :--- | :--- |
| Super Admin / Owner | | | |
| Admin Cabang | | | |
| Resepsionis | | | |
| Dokter | | | |
| Perawat / Beauty Therapist | | | |
| Apoteker | | | |
| Kasir | | | |
| Keuangan / Akunting | | | |
| Gudang / Admin Gudang | | | |
| ... | | | |

---

## 4. Informasi, Widget, & Field yang Ditampilkan
Daftar lengkap seluruh data/informasi yang harus tampil di menu & submenu ini (jika user merasa kurang informasi, bagian ini ditambah terlebih dahulu lalu diimplementasikan):

### 4.1 Filter & Aksi Utama (Header)
- Filter cabang / periode / status
- Tombol aksi utama (CTA)

### 4.2 Kartu KPI / Ringkasan / Tabel / Form
| Bagian | Nama Informasi / Field | Sumber Data / Rumus | Wajib / Opsional | Keterangan |
| :--- | :--- | :--- | :--- | :--- |
| ... | ... | ... | ... | ... |

---

## 5. Aturan Bisnis & Validasi
- Aturan status transition, hard gate, maker-checker, lock transaksi, atau validasi input.

---

## 6. Endpoint Backend & Komponen Frontend
- **Backend**: Handler, Route, Permission key, Request/Validation struct, Test file.
- **Frontend**: Page component (`resources/js/pages/...`), Reusable components (`resources/js/components/` — wajib pakai `Modal` untuk form tambah/ubah/konfirmasi, `SelectSearch` untuk dropdown pilihan data, dan `ToastViewport` / `toast` sebagai pengganti `window.alert` / `window.confirm`), dukungan Desktop & Mobile (`320px+`), state `loading / empty / error / forbidden`.

---

## 7. Riwayat Perubahan (Changelog)
| Tanggal | Perubahan yang Diminta User | Status |
| :--- | :--- | :--- |
| YYYY-MM-DD | Spesifikasi awal menu | Draft / Implemented |
