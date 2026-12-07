# 12 — Laporan & Analitik

## 1. Tujuan Modul
Menyediakan pusat pelaporan lengkap (Rekap & Detail) per domain operasional klinik dengan filter cabang/gudang, rentang tanggal, ringkasan KPI, serta ekspor langsung ke **PDF** dan **CSV**.

## 2. Daftar Submenu & Rute
| Submenu | Rute | Sumber Data |
|---|---|---|
| Penjualan Apotek (Rekap) | `/reports/pharmacy-summary` | `pharmacy_orders` |
| Penjualan Apotek (Detail) | `/reports/pharmacy-detail` | `pharmacy_order_items`, `pharmacy_orders` |
| Perawatan (Rekap) | `/reports/treatments` | `treatment_orders`, `commissions` |
| Perawatan (Detail) | `/reports/treatments-detail` | `treatment_order_items`, `treatment_orders` |
| Mutasi Produk (Rekap) | `/reports/inventory` | `product_stocks`, `products`, `warehouses` |
| Mutasi Produk (Detail) | `/reports/mutations-detail` | `stock_movements`, `products`, `warehouses` |
| Laporan Penggajian | `/reports/payroll` | `employees`, `commissions` |
| Laporan Absensi Karyawan | `/reports/attendance` | `employees`, `cashier_sessions`, `doctor_duty_sessions` |
| Pendapatan Laporan | `/reports/incomes` | `payments`, `incomes` |
| Laporan Transaksi | `/reports/transactions` | `invoices`, `patients` |
| Biaya Laporan | `/reports/expenses` | `expenses` |
| Kasir & Shift | `/reports/cashier` | `cashier_sessions`, `payments` |
| Keuangan & Laba Rugi | `/reports/finance` | `payments`, `incomes`, `expenses` |
| Kunjungan Pasien & Antrean | `/reports/visits` | `visits`, `patients` |

## 3. Verifikasi
- `CARGO_INCREMENTAL=0 cargo check --locked --all-targets`
- `npm run check:fix && npm run types:check && npm run check && npm run build`
