import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    billNumber: string;
    saleType: string;
    customerName: string;
    productName: string;
    qty: number;
    unitPrice: number;
    subtotal: number;
    createdAt: string;
}

export default function PharmacyDetailReport({
    rows,
    branches,
    filters,
}: {
    rows: Row[];
    branches: Array<{ id: string; name: string }>;
    filters: {
        branch_id?: string | null;
        start_date?: string | null;
        end_date?: string | null;
        search?: string | null;
        category?: string | null;
    };
}) {
    const totalAmount = rows.reduce((s, r) => s + r.subtotal, 0);

    const columns: ColumnDef<Row>[] = [
        {
            key: 'billNumber',
            header: 'No. Bill',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.billNumber}</span>,
        },
        {
            key: 'saleType',
            header: 'Tipe',
            render: (r) => (
                <StatusBadge
                    label={r.saleType === 'direct' || r.saleType === 'direct_sale' ? 'Langsung' : 'Resep'}
                    tone="info"
                />
            ),
        },
        { key: 'customerName', header: 'Pelanggan / Pasien', render: (r) => r.customerName },
        {
            key: 'productName',
            header: 'Produk / Obat',
            render: (r) => <span className="font-medium">{r.productName}</span>,
        },
        { key: 'qty', header: 'Qty', align: 'right', render: (r) => formatNumber(r.qty) },
        { key: 'unitPrice', header: 'Harga Satuan', align: 'right', render: (r) => <Money amount={r.unitPrice} /> },
        { key: 'subtotal', header: 'Subtotal', align: 'right', render: (r) => <Money amount={r.subtotal} /> },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Penjualan Apotek (Detail) — Rahmie Clinic" />
            <PageHeader
                title="Penjualan Apotek (Detail)"
                description="Rincian per item obat dan produk yang terjual di apotek maupun penjualan langsung."
            />
            <ReportToolbar
                reportKey="pharmacydetail"
                basePath="/reports/pharmacy-detail"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialCategory={filters.category}
                searchPlaceholder="Cari No. Bill / Pelanggan / Produk..."
                categoryFilter={{
                    label: 'Jenis Penjualan',
                    options: [
                        { value: 'direct', label: 'Penjualan Langsung' },
                        { value: 'prescription', label: 'Resep Dokter' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-penjualan-apotek-detail.pdf',
                        title: 'Laporan Penjualan Apotek (Detail Item)',
                        subtitle: `Item halaman ini: ${rows.length} | Nominal halaman ini: Rp ${totalAmount.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
                        columns: [
                            { header: 'No. Bill', width: 80 },
                            { header: 'Pelanggan', width: 110 },
                            { header: 'Produk / Obat', width: 150 },
                            { header: 'Qty', width: 40, align: 'right' },
                            { header: 'Harga', width: 70, align: 'right' },
                            { header: 'Subtotal', width: 75, align: 'right' },
                            { header: 'Tanggal', width: 70 },
                        ],
                        rows: rows.map((r) => [
                            r.billNumber,
                            r.customerName,
                            r.productName,
                            String(r.qty),
                            String(r.unitPrice),
                            String(r.subtotal),
                            formatDateWib(r.createdAt),
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-penjualan-apotek-detail.csv',
                        ['No. Bill', 'Tipe', 'Pelanggan', 'Produk', 'Qty', 'Harga', 'Subtotal', 'Tanggal'],
                        rows.map((r) => [
                            r.billNumber,
                            r.saleType,
                            r.customerName,
                            r.productName,
                            String(r.qty),
                            String(r.unitPrice),
                            String(r.subtotal),
                            formatDateTimeWib(r.createdAt),
                        ]),
                    )
                }
            />
            <DataTable
                caption="Detail Item Penjualan Apotek"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada detail item apotek"
                emptyDescription="Data item penjualan apotek akan tampil di sini."
            />
        </AppShell>
    );
}
