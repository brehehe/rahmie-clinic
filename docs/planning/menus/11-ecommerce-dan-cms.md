# 11 — Ecommerce & CMS

Order admin memakai produk aktif dan harga master perusahaan. Pembayaran dicatat manual sebelum order dikemas dan dikirim. Pengiriman memerlukan nomor resi. Alokasi stok dan settlement gateway mengikuti keputusan F02-06 yang tercatat pada [audit fitur](../02-new/02-audit-fitur-dan-gap.md).

## 1. Tujuan Modul
Admin mencatat alokasi, order online, status dan resi secara manual, serta mengelola konten CMS. Order manual belum mengubah ledger stok atau membuat settlement POS. Lihat F02-06 pada [audit Fase 02](../02-new/02-audit-fitur-dan-gap.md).

## 2. Daftar Submenu & Rute
| Submenu | Rute Utama | Halaman / Aksi Pendukung |
|---|---|---|
| Alokasi Stok Ecommerce | `/ecommerce/allocations` | `POST /ecommerce/allocations`, `POST /ecommerce/allocations/{id}/delete` |
| Katalog & Order Online | `/ecommerce/orders` | `/ecommerce/orders/create`, `/ecommerce/orders/{id}`, `POST /ecommerce/orders/{id}/status` |
| CMS Konten & Banner | `/ecommerce/cms` | `POST /ecommerce/cms`, `POST /ecommerce/cms/{id}/toggle`, `POST /ecommerce/cms/{id}/delete` |

## 3. Skema & Indeks Database (`2026_12_07_000034_add_ecommerce_cms_tables`)
- Tabel `online_order_items` (`online_order_id`, `product_id`, `product_name`, `qty`, `unit_price`, `subtotal`)
- Tabel `cms_contents` (`content_type`, `title`, `slug`, `summary`, `body`, `image_url`, `sort_order`, `is_published`)
- Indeks: `idx_online_orders_status_created`, `idx_cms_contents_type_pub_sort`

## 4. Verifikasi
- `cargo run -- migrate`
- `CARGO_INCREMENTAL=0 cargo check --locked --all-targets`
- `npm run check:fix && npm run types:check && npm run check && npm run build`
