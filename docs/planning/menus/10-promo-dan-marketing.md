# 10 — Promo & Marketing

## 1. Tujuan Modul
Mengelola kampanye event promo klinik, diskon produk/tindakan berbasis event, serta benefit diskon otomatis berdasarkan posisi/tier keanggotaan pasien.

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
