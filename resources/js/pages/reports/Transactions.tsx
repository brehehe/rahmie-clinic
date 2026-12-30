import { Head } from '@inertiajs/react';
import { StatCard } from '@/components/cards/stat-card';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { TransactionTrendChart, type TransactionChartPoint } from './components/ReportChart';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    invoiceNumber: string;
    patientName: string;
    branchName: string;
    status: string;
    subtotal: number;
    discountAmount: number;
    discountReason: string | null;
    grandTotal: number;
    paidAmount: number;
    balanceDue: number;
    issuedAt: string;
}

interface Summary {
    totalInvoices: number;
    totalGrand: number;
    totalPaid: number;
    totalOutstanding: number;
    paidCount: number;
    unpaidCount: number;
}

export default function TransactionsReport({
    rows,
    summary,
    chart_series,
    branches,
    filters,
}: {
    rows: Row[];
    summary: Summary;
    chart_series: TransactionChartPoint[];
    branches: Array<{ id: string; name: string }>;
    filters: {
        branch_id?: string | null;
        start_date?: string | null;
        end_date?: string | null;
        search?: string | null;
        status?: string | null;
        method?: string | null;
    };
}) {
    const columns: ColumnDef<Row>[] = [
        {
            key: 'invoiceNumber',
            header: 'No. Invoice',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.invoiceNumber}</span>,
        },
        { key: 'patientName', header: 'Pasien / Pelanggan', render: (r) => r.patientName },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status}
                    tone={r.status === 'paid' ? 'success' : r.status === 'voided' ? 'danger' : 'warning'}
                />
            ),
        },
        { key: 'subtotal', header: 'Subtotal', align: 'right', render: (r) => <Money amount={r.subtotal} /> },
        {
            key: 'discountAmount',
            header: 'Diskon',
            align: 'right',
            render: (r) => (
                <span className="text-slate-500">
                    <Money amount={r.discountAmount} />
                    {r.discountReason && (
                        <span className="mt-0.5 block max-w-[16rem] text-left text-[11px] leading-tight text-amber-700">
                            {r.discountReason}
                        </span>
                    )}
                </span>
            ),
        },
        {
            key: 'grandTotal',
            header: 'Total Tagihan',
            align: 'right',
            render: (r) => (
                <strong>
                    <Money amount={r.grandTotal} />
                </strong>
            ),
        },
        {
            key: 'paidAmount',
            header: 'Terbayar',
            align: 'right',
            render: (r) => (
                <span className="text-emerald-700">
                    <Money amount={r.paidAmount} />
                </span>
            ),
        },
        {
            key: 'balanceDue',
            header: 'Sisa Tagihan',
            align: 'right',
            render: (r) => (
                <span className={r.balanceDue > 0 ? 'font-medium text-amber-700' : 'text-slate-400'}>
                    <Money amount={r.balanceDue} />
                </span>
            ),
        },
        {
            key: 'issuedAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.issuedAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Transaksi — Rahmie Clinic" />
            <PageHeader
                title="Laporan Transaksi"
                description="Daftar lengkap seluruh invoice transaksi layanan, apotek, dan kasir POS."
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard
                    label="Total Invoice"
                    value={formatNumber(summary.totalInvoices)}
                    periodLabel={`${formatNumber(summary.paidCount)} lunas · ${formatNumber(summary.unpaidCount)} belum lunas`}
                    icon="file-text"
                    tone="info"
                />
                <StatCard
                    label="Total Tagihan"
                    value={`Rp ${formatNumber(summary.totalGrand)}`}
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Total Terbayar"
                    value={`Rp ${formatNumber(summary.totalPaid)}`}
                    icon="credit-card"
                    tone="primary"
                />
                <StatCard
                    label="Sisa Piutang"
                    value={`Rp ${formatNumber(summary.totalOutstanding)}`}
                    icon="bell"
                    tone="warning"
                />
            </div>

            <TransactionTrendChart data={chart_series} />

            <ReportToolbar
                reportKey="transactions"
                basePath="/reports/transactions"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                initialMethod={filters.method}
                searchPlaceholder="Cari No. Invoice / Nama Pasien..."
                statusFilter={{
                    label: 'Status Tagihan',
                    options: [
                        { value: 'paid', label: 'Lunas' },
                        { value: 'partial', label: 'Bayar Sebagian' },
                        { value: 'unpaid', label: 'Belum Lunas' },
                        { value: 'voided', label: 'Dibatalkan' },
                    ],
                }}
                methodFilter={{
                    label: 'Metode Bayar',
                    options: [
                        { value: 'cash', label: 'Tunai (Cash)' },
                        { value: 'qris', label: 'QRIS' },
                        { value: 'transfer', label: 'Transfer Bank' },
                        { value: 'card', label: 'Kartu / EDC' },
                        { value: 'deposit', label: 'Deposit' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-transaksi.pdf',
                        title: 'Laporan Transaksi Invoice Klinik',
                        subtitle: `Total Invoice: ${formatNumber(summary.totalInvoices)} | Total Tagihan: Rp ${summary.totalGrand.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
                        columns: [
                            { header: 'No. Invoice', width: 85 },
                            { header: 'Pasien / Pelanggan', width: 115 },
                            { header: 'Cabang', width: 75 },
                            { header: 'Status', width: 55 },
                            { header: 'Subtotal (Rp)', width: 70, align: 'right' },
                            { header: 'Diskon (Rp)', width: 65, align: 'right' },
                            { header: 'Alasan Diskon', width: 90 },
                            { header: 'Tagihan (Rp)', width: 70, align: 'right' },
                            { header: 'Terbayar (Rp)', width: 70, align: 'right' },
                            { header: 'Sisa (Rp)', width: 65, align: 'right' },
                            { header: 'Tanggal', width: 65 },
                        ],
                        rows: rows.map((r) => [
                            r.invoiceNumber,
                            r.patientName,
                            r.branchName,
                            r.status,
                            String(r.subtotal),
                            String(r.discountAmount),
                            r.discountReason ?? '',
                            String(r.grandTotal),
                            String(r.paidAmount),
                            String(r.balanceDue),
                            formatDateWib(r.issuedAt),
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-transaksi.csv',
                        [
                            'No. Invoice',
                            'Pasien',
                            'Cabang',
                            'Status',
                            'Subtotal',
                            'Diskon',
                            'Alasan Diskon',
                            'Total Tagihan',
                            'Terbayar',
                            'Sisa Tagihan',
                            'Tanggal',
                        ],
                        rows.map((r) => [
                            r.invoiceNumber,
                            r.patientName,
                            r.branchName,
                            r.status,
                            String(r.subtotal),
                            String(r.discountAmount),
                            r.discountReason ?? '',
                            String(r.grandTotal),
                            String(r.paidAmount),
                            String(r.balanceDue),
                            formatDateTimeWib(r.issuedAt),
                        ]),
                    )
                }
            />
            <DataTable
                caption="Daftar Transaksi Invoice"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada transaksi"
                emptyDescription="Data transaksi invoice akan tampil di sini."
            />
        </AppShell>
    );
}
