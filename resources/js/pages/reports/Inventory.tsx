import { Head } from '@inertiajs/react';
import { StatCard } from '@/components/cards/stat-card';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface InventoryRow {
    id: string;
    sku: string;
    productName: string;
    warehouseName: string;
    onHandQty: number;
    reservedQty: number;
    minStock: number;
    stockValue: number;
}

interface Summary {
    totalSkus: number;
    totalUnits: number;
    totalAssetValue: number;
    lowStockCount: number;
}

export default function InventoryReport({
    rows,
    summary,
    warehouses,
    filters,
}: {
    rows: InventoryRow[];
    summary: Summary;
    warehouses: Array<{ id: string; name: string }>;
    filters: { warehouse_id?: string | null; search?: string | null; status?: string | null };
}) {
    const exportPdf = () => {
        downloadTablePdf({
            filename: 'laporan-persediaan-aset.pdf',
            title: 'Laporan Persediaan & Nilai Aset Gudang',
            subtitle: `Total Unit: ${summary.totalUnits} | Total Nilai Aset: Rp ${summary.totalAssetValue.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
            columns: [
                { header: 'SKU', width: 70 },
                { header: 'Nama Produk', width: 170 },
                { header: 'Gudang', width: 100 },
                { header: 'Stok Fisik', width: 65, align: 'right' },
                { header: 'Min. Stok', width: 65, align: 'right' },
                { header: 'Nilai Aset (Rp)', width: 95, align: 'right' },
            ],
            rows: rows.map((r) => [
                r.sku,
                r.productName,
                r.warehouseName,
                String(r.onHandQty),
                String(r.minStock),
                String(r.stockValue),
            ]),
        });
    };

    const exportCsv = () => {
        downloadCsv(
            'laporan-persediaan-aset.csv',
            ['SKU', 'Produk', 'Gudang', 'Stok Fisik', 'Reserved', 'Min Stok', 'Nilai Aset'],
            rows.map((r) => [
                r.sku,
                r.productName,
                r.warehouseName,
                String(r.onHandQty),
                String(r.reservedQty),
                String(r.minStock),
                String(r.stockValue),
            ]),
        );
    };

    const columns: ColumnDef<InventoryRow>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'onHandQty', header: 'Stok Fisik', align: 'right', render: (r) => formatNumber(r.onHandQty) },
        { key: 'minStock', header: 'Min. Stok', align: 'right', render: (r) => formatNumber(r.minStock) },
        {
            key: 'status',
            header: 'Kondisi',
            render: (r) => (
                <StatusBadge
                    label={r.onHandQty <= r.minStock ? 'Stok Menipis' : 'Aman'}
                    tone={r.onHandQty <= r.minStock ? 'danger' : 'success'}
                />
            ),
        },
        {
            key: 'stockValue',
            header: 'Nilai Aset (HPP)',
            align: 'right',
            render: (r) => <Money amount={r.stockValue} />,
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Persediaan & Nilai Aset — Rahmie Clinic" />
            <PageHeader
                title="Laporan Persediaan &amp; Nilai Aset"
                description="Valuasi aset persediaan gudang berdasarkan harga beli (HPP) serta deteksi stok menipis."
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard label="Baris Stok Gudang" value={formatNumber(summary.totalSkus)} icon="package" />
                <StatCard
                    label="Total Unit Fisik"
                    value={formatNumber(summary.totalUnits)}
                    icon="check-circle"
                    tone="info"
                />
                <StatCard
                    label="Nilai Aset Persediaan"
                    value={`Rp ${formatNumber(summary.totalAssetValue)}`}
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Stok Di Bawah Minimum"
                    value={formatNumber(summary.lowStockCount)}
                    icon="bell"
                    tone="warning"
                />
            </div>

            <ReportToolbar
                reportKey="inventory"
                basePath="/reports/inventory"
                options={warehouses}
                optionParamName="warehouse_id"
                optionAllLabel="Semua Gudang"
                initialOptionId={filters.warehouse_id}
                initialSearch={filters.search}
                initialStatus={filters.status}
                searchPlaceholder="Cari SKU / Nama Produk..."
                statusFilter={{
                    label: 'Kondisi Stok',
                    options: [
                        { value: 'low', label: 'Stok Menipis (≤ Min)' },
                        { value: 'empty', label: 'Stok Habis (0)' },
                        { value: 'available', label: 'Stok Aman (> Min)' },
                    ],
                }}
                showDateRange={false}
                onExportPdf={exportPdf}
                onExportCsv={exportCsv}
            />

            <DataTable
                caption="Valuasi Stok Gudang"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada stok gudang"
                emptyDescription="Data persediaan gudang akan tampil di sini."
            />
        </AppShell>
    );
}
