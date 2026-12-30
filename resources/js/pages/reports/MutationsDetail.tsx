import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    documentNumber: string;
    warehouseName: string;
    sku: string;
    productName: string;
    movementType: string;
    qtyDelta: number;
    balanceAfter: number;
    createdAt: string;
}

const LABELS: Record<string, string> = {
    purchase_in: 'Pembelian (LPB)',
    transfer_in: 'Mutasi Masuk (BKB)',
    adjustment_in: 'Penyesuaian Masuk',
    return_in: 'Retur Masuk',
    sale_out: 'Penjualan (POS/Apotek)',
    transfer_out: 'Mutasi Keluar (BKB)',
    adjustment_out: 'Penyesuaian Keluar',
    adjustment: 'Stock Opname (STO)',
    damaged: 'Barang Rusak',
    expired: 'Kedaluwarsa',
};

export default function MutationsDetailReport({
    rows,
    warehouses,
    filters,
}: {
    rows: Row[];
    warehouses: Array<{ id: string; name: string }>;
    filters: {
        warehouse_id?: string | null;
        start_date?: string | null;
        end_date?: string | null;
        search?: string | null;
        category?: string | null;
    };
}) {
    const columns: ColumnDef<Row>[] = [
        {
            key: 'documentNumber',
            header: 'No. Dokumen',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.documentNumber}</span>,
        },
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'productName', header: 'Produk', render: (r) => `${r.productName} (${r.sku})` },
        {
            key: 'movementType',
            header: 'Jenis Mutasi',
            render: (r) => (
                <StatusBadge
                    label={LABELS[r.movementType] ?? r.movementType}
                    tone={r.qtyDelta >= 0 ? 'success' : 'warning'}
                />
            ),
        },
        {
            key: 'qtyDelta',
            header: 'Qty (+/-)',
            align: 'right',
            render: (r) => (
                <strong className={r.qtyDelta >= 0 ? 'text-emerald-700' : 'text-rose-600'}>
                    {r.qtyDelta > 0 ? `+${r.qtyDelta}` : r.qtyDelta}
                </strong>
            ),
        },
        { key: 'balanceAfter', header: 'Saldo Akhir', align: 'right', render: (r) => formatNumber(r.balanceAfter) },
        {
            key: 'createdAt',
            header: 'Waktu',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Mutasi Produk (Detail) — Rahmie Clinic" />
            <PageHeader
                title="Mutasi Produk (Detail)"
                description="Kartu stok lengkap seluruh pergerakan masuk dan keluar barang per dokumen transaksi."
            />
            <ReportToolbar
                reportKey="mutationsdetail"
                basePath="/reports/mutations-detail"
                options={warehouses}
                optionParamName="warehouse_id"
                optionAllLabel="Semua Gudang"
                initialOptionId={filters.warehouse_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialCategory={filters.category}
                searchPlaceholder="Cari No. Dokumen / SKU / Produk..."
                categoryFilter={{
                    label: 'Jenis Mutasi',
                    options: [
                        { value: 'purchase_in', label: 'Penerimaan (LPB)' },
                        { value: 'sale_out', label: 'Penjualan / Apotek' },
                        { value: 'transfer_in', label: 'Mutasi Masuk' },
                        { value: 'transfer_out', label: 'Mutasi Keluar' },
                        { value: 'opname_adjustment', label: 'Penyesuaian Opname' },
                        { value: 'manual_in', label: 'Stok Masuk Manual' },
                        { value: 'manual_out', label: 'Stok Keluar Manual' },
                        { value: 'treatment_usage', label: 'Pemakaian Tindakan' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-mutasi-produk-detail.pdf',
                        title: 'Laporan Mutasi Produk (Detail Kartu Stok)',
                        subtitle: `Total Baris Mutasi: ${rows.length}`,
                        columns: [
                            { header: 'No. Dokumen', width: 85 },
                            { header: 'Gudang', width: 95 },
                            { header: 'Produk', width: 145 },
                            { header: 'Jenis', width: 95 },
                            { header: 'Qty', width: 45, align: 'right' },
                            { header: 'Saldo', width: 50, align: 'right' },
                            { header: 'Tanggal', width: 70 },
                        ],
                        rows: rows.map((r) => [
                            r.documentNumber,
                            r.warehouseName,
                            `${r.sku} ${r.productName}`,
                            LABELS[r.movementType] ?? r.movementType,
                            String(r.qtyDelta),
                            String(r.balanceAfter),
                            formatDateWib(r.createdAt),
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-mutasi-produk-detail.csv',
                        ['No. Dokumen', 'Gudang', 'SKU', 'Produk', 'Jenis', 'Qty', 'Saldo Akhir', 'Waktu'],
                        rows.map((r) => [
                            r.documentNumber,
                            r.warehouseName,
                            r.sku,
                            r.productName,
                            r.movementType,
                            String(r.qtyDelta),
                            String(r.balanceAfter),
                            formatDateTimeWib(r.createdAt),
                        ]),
                    )
                }
            />
            <DataTable
                caption="Detail Pergerakan Stok (Kartu Stok)"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada mutasi produk"
                emptyDescription="Pergerakan stok dari pembelian, penjualan, mutasi, dan opname akan tampil di sini."
            />
        </AppShell>
    );
}
