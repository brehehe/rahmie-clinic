import { Head } from '@inertiajs/react';
import { StatCard } from '@/components/cards/stat-card';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface PharmacyRow {
    id: string;
    billNumber: string;
    saleType: string;
    customerName: string;
    branchName: string;
    handoverStatus: string;
    grandTotal: number;
    createdAt: string;
}

interface Summary {
    totalOrders: number;
    totalRevenue: number;
    directCount: number;
    prescriptionCount: number;
}

export default function PharmacySummary({
    rows,
    summary,
    branches,
    filters,
}: {
    rows: PharmacyRow[];
    summary: Summary;
    branches: Array<{ id: string; name: string }>;
    filters: {
        branch_id?: string | null;
        start_date?: string | null;
        end_date?: string | null;
        search?: string | null;
        status?: string | null;
        category?: string | null;
    };
}) {
    const exportPdf = () => {
        downloadTablePdf({
            filename: 'laporan-penjualan-apotek.pdf',
            title: 'Laporan Penjualan Apotek & Resep',
            subtitle: `Total Order: ${summary.totalOrders} | Omzet: Rp ${summary.totalRevenue.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
            columns: [
                { header: 'No. Bill', width: 90 },
                { header: 'Tipe', width: 65 },
                { header: 'Pelanggan / Pasien', width: 120 },
                { header: 'Cabang', width: 90 },
                { header: 'Serah Terima', width: 75 },
                { header: 'Total (Rp)', width: 80, align: 'right' },
                { header: 'Tanggal', width: 80 },
            ],
            rows: rows.map((r) => [
                r.billNumber,
                r.saleType,
                r.customerName,
                r.branchName,
                r.handoverStatus,
                String(r.grandTotal),
                formatDateWib(r.createdAt),
            ]),
        });
    };

    const exportCsv = () => {
        downloadCsv(
            'laporan-penjualan-apotek.csv',
            ['No. Bill', 'Tipe', 'Pelanggan', 'Cabang', 'Status', 'Total', 'Tanggal'],
            rows.map((r) => [
                r.billNumber,
                r.saleType,
                r.customerName,
                r.branchName,
                r.handoverStatus,
                String(r.grandTotal),
                formatDateTimeWib(r.createdAt),
            ]),
        );
    };

    const columns: ColumnDef<PharmacyRow>[] = [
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
                    label={r.saleType === 'direct' || r.saleType === 'direct_sale' ? 'Penjualan Langsung' : 'Resep'}
                    tone="info"
                />
            ),
        },
        { key: 'customerName', header: 'Pelanggan / Pasien', render: (r) => r.customerName },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        {
            key: 'handoverStatus',
            header: 'Serah Terima',
            render: (r) => <StatusBadge label={r.handoverStatus} tone="success" />,
        },
        { key: 'grandTotal', header: 'Total', align: 'right', render: (r) => <Money amount={r.grandTotal} /> },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Penjualan Apotek — Rahmie Clinic" />
            <PageHeader
                title="Laporan Penjualan Apotek &amp; Resep"
                description="Rekapitulasi transaksi penjualan obat langsung (OTC) dan resep dokter lintas cabang."
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard label="Total Transaksi" value={formatNumber(summary.totalOrders)} icon="pill" />
                <StatCard
                    label="Omzet Apotek"
                    value={`Rp ${formatNumber(summary.totalRevenue)}`}
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Penjualan Langsung"
                    value={formatNumber(summary.directCount)}
                    icon="shopping-bag"
                    tone="info"
                />
                <StatCard
                    label="Order Resep Dokter"
                    value={formatNumber(summary.prescriptionCount)}
                    icon="file-text"
                    tone="warning"
                />
            </div>

            <ReportToolbar
                reportKey="pharmacysummary"
                basePath="/reports/pharmacy-summary"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                initialCategory={filters.category}
                searchPlaceholder="Cari No. Bill / Nama Pelanggan..."
                categoryFilter={{
                    label: 'Jenis Penjualan',
                    options: [
                        { value: 'direct', label: 'Penjualan Langsung' },
                        { value: 'prescription', label: 'Resep Dokter' },
                    ],
                }}
                statusFilter={{
                    label: 'Status Serah Terima',
                    options: [
                        { value: 'pending', label: 'Menunggu' },
                        { value: 'ready_for_pickup', label: 'Siap Diambil' },
                        { value: 'handed_over', label: 'Sudah Diserahkan' },
                    ],
                }}
                onExportPdf={exportPdf}
                onExportCsv={exportCsv}
            />

            <DataTable
                caption="Rincian Penjualan Apotek"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data penjualan apotek"
                emptyDescription="Data transaksi apotek sesuai filter akan tampil di sini."
            />
        </AppShell>
    );
}
