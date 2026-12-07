# Database Foundation — Phase 2

> **Status**: Implemented & Compiled (PostgreSQL target)  
> **Tanggal**: 3 Desember 2026

## 1. Strategi UUID v7
- Seluruh entitas bisnis baru menggunakan `id UUID PRIMARY KEY` (`table.uuid("id").primary()`).
- Pada model `laravel-rust 0.1.5`, field `pub id: Uuid` (`laravel::str::Uuid`) otomatis menghasilkan **UUID v7** yang terurut kronologis saat `create!` dipanggil.
- Tabel internal framework (`sessions`, `cache`, `jobs`) tetap menggunakan skema bawaan agar kompatibel.

## 2. Foreign Keys, Soft Deletes, & Indexing
- Seluruh relasi bisnis memakai `restrict_on_delete()` (`ON DELETE RESTRICT`) untuk mencegah penghapusan master yang masih memiliki histori cabang, gudang, atau transaksi.
- Kolom soft delete terstandar pada master organisasi (`companies`, `branches`, `warehouses`, `departments`, `positions`): `created_at`, `updated_at`, `deleted_at`, `created_by`, `updated_by`, `deleted_by`.

## 3. Master Organisasi & Generator Penomoran Atomik
- **Tabel**:
  - `companies`: Master perusahaan (`RAHMIE` — Rahmie Clinic).
  - `branches`: 3 cabang resmi terkonfirmasi (`01` Cerme Head Office, `02` Duduk Sampeyan, `03` Giri-Kebomas).
  - `warehouses`: `Gudang Utama - Cerme`, `Apotik - Cerme Gresik`, `Apotik - Duduk Sampeyan Gresik`, `Apotik - Giri`.
  - `departments` & `positions`: 13 departemen existing.
  - `document_sequences`: Generator nomor dokumen atomik (`INSERT ... ON CONFLICT DO UPDATE RETURNING last_number` dalam `db::transaction`) untuk `PL`, `APK`, `RES`, `BKM`, `BKB`, `BTB`, `ADJ`, `STO`, `INV`.
