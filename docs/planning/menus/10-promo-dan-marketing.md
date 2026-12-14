# 10 — Promo & Marketing

## 1. Tujuan Modul
Mengelola event dan promo produk atau tindakan yang dipakai saat billing. Aturan diskon memakai posisi Anggota, Keluarga, dan Reseller. Checkout mandiri POS, penjualan langsung apotek, dan tagihan BP-01 memakai aturan tersebut saat `FEATURE_MEMBER_DISCOUNTS` diaktifkan. Minimum dinilai dari subtotal bruto per invoice. BP-01 menilai ulang kelayakan saat resep atau tindakan mengubah invoice yang belum dibayar. Nominal berlaku per unit, dan satu potongan terbesar dipakai per baris. Pengaktifan mengikuti D06–D09 pada [audit Fase 02](../02-new/02-audit-fitur-dan-gap.md).

## 2. Daftar Submenu & Rute
| Submenu | Rute Utama | Halaman / Aksi Pendukung |
|---|---|---|
| Daftar Event | `/marketing/events` | `/marketing/events/create`, `/marketing/events/{id}`, `/marketing/events/{id}/edit`, `POST /marketing/events/{id}/toggle` |
| Diskon by Event Produk | `/marketing/event-discounts` | `POST /marketing/event-discounts`, `POST /marketing/event-discounts/{id}/delete` |
| Diskon by Posisi Anggota | `/marketing/member-discounts` | `POST /marketing/member-discounts`, `POST /marketing/member-discounts/{id}/toggle`, `POST /marketing/member-discounts/{id}/delete` |

## 3. Skema & Indeks Database (`2026_12_07_000033_add_marketing_discounts_tables`)
- `promotion_items.discount_type` (`nominal` / `percent`)
- Tabel `member_tier_discounts` (`membership_tier`, `target_type`, `discount_type`, `discount_value`, `min_spend`, `is_active`)
- Indeks: `idx_promotions_active_dates`, `idx_promotion_items_promo_target`, `idx_member_tier_discounts_tier`

## 4. Verifikasi
- `cargo run -- migrate`
- `CARGO_INCREMENTAL=0 cargo check --locked --all-targets`
- `npm run check:fix && npm run types:check && npm run check && npm run build`
