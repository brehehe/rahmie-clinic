import { Head } from '@inertiajs/react';
import { StatCard } from '@/components/cards/stat-card';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface CashierSessionRow {
    id: string;
    cashierName: string;
    branchName: string;
    openedAt: string;
    closedAt: string | null;
    openingCash: number;
    expectedCash: number;
    actualCash: number;
    varianceAmount: number;
    status: string;
}

interface MethodRow {
    paymentMethod: string;
    txCount: number;
    totalAmount: number;
}

interface Summary {
    totalSessions: number;
    totalPayments: number;
    totalCollected: number;
    totalRefunded: number;
    totalVariance: number;
}

export default function CashierReport({
    sessions,
    methods,
    summary,
    branches,
    filters,
}: {
    sessions: CashierSessionRow[];
    methods: MethodRow[];
    summary: Summary;
    branches: Array<{ id: string; name: string }>;
    filters: {
        branch_id?: string | null;
        start_date?: string | null;
        end_date?: string | null;
        search?: string | null;
        status?: string | null;
    };
}) {
    const exportPdf = () => {
        downloadTablePdf({
            filename: 'laporan-kasir-shift.pdf',
            title: 'Laporan Kasir, Shift & Pembayaran',
            subtitle: `Total Shift: ${summary.totalSessions} | Total Terkumpul: Rp ${summary.totalCollected.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
            columns: [
                { header: 'Kasir', width: 100 },
                { header: 'Cabang', width: 85 },
                { header: 'Buka Shift', width: 85 },
                { header: 'Kas Awal', width: 70, align: 'right' },
                { header: 'Diharapkan', width: 75, align: 'right' },
                { header: 'Aktual', width: 75, align: 'right' },
                { header: 'Selisih', width: 70, align: 'right' },
                { header: 'Status', width: 55 },
            ],
            rows: sessions.map((s) => [
                s.cashierName,
                s.branchName,
                formatDateTimeWib(s.openedAt),
                String(s.openingCash),
                String(s.expectedCash),
                String(s.actualCash),
                String(s.varianceAmount),
                s.status,
            ]),
        });
    };

    const exportCsv = () => {
        downloadCsv(
            'laporan-kasir-shift.csv',
            ['Kasir', 'Cabang', 'Buka', 'Tutup', 'Kas Awal', 'Kas Diharapkan', 'Kas Aktual', 'Selisih', 'Status'],
            sessions.map((s) => [
                s.cashierName,
                s.branchName,
                formatDateTimeWib(s.openedAt),
                s.closedAt ? formatDateTimeWib(s.closedAt) : '',
                String(s.openingCash),
                String(s.expectedCash),
                String(s.actualCash),
                String(s.varianceAmount),
                s.status,
            ]),
        );
    };

    const methodColumns: ColumnDef<MethodRow>[] = [
        {
            key: 'paymentMethod',
            header: 'Metode Pembayaran',
            render: (r) => (
                <span className="font-semibold uppercase">{r.paymentMethod.replace(/reward/i, 'Saldo Anggota')}</span>
            ),
        },
        { key: 'txCount', header: 'Jumlah Transaksi', align: 'right', render: (r) => formatNumber(r.txCount) },
        {
            key: 'totalAmount',
            header: 'Total Nominal',
            align: 'right',
            render: (r) => <Money amount={r.totalAmount} />,
        },
    ];

    const sessionColumns: ColumnDef<CashierSessionRow>[] = [
        { key: 'cashierName', header: 'Kasir', render: (r) => <span className="font-medium">{r.cashierName}</span> },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        {
            key: 'openedAt',
            header: 'Waktu Buka',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.openedAt)}</span>,
        },
        { key: 'openingCash', header: 'Kas Awal', align: 'right', render: (r) => <Money amount={r.openingCash} /> },
        { key: 'expectedCash', header: 'Diharapkan', align: 'right', render: (r) => <Money amount={r.expectedCash} /> },
        { key: 'actualCash', header: 'Aktual', align: 'right', render: (r) => <Money amount={r.actualCash} /> },
        {
            key: 'varianceAmount',
            header: 'Selisih',
            align: 'right',
            render: (r) => (
                <span className={r.varianceAmount < 0 ? 'font-semibold text-rose-600' : 'text-slate-700'}>
                    <Money amount={r.varianceAmount} />
                </span>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status === 'closed' ? 'Tutup' : 'Buka'}
                    tone={r.status === 'closed' ? 'neutral' : 'success'}
                />
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Kasir & Shift — Rahmie Clinic" />
            <PageHeader
                title="Laporan Kasir, Shift &amp; Pembayaran"
                description="Audit pembukaan/penutupan shift kasir, selisih kas, serta rekapitulasi metode pembayaran."
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-5">
                <StatCard label="Total Shift Kasir" value={formatNumber(summary.totalSessions)} icon="file-text" />
                <StatCard
                    label="Transaksi Lunas"
                    value={formatNumber(summary.totalPayments)}
                    icon="credit-card"
                    tone="info"
                />
                <StatCard
                    label="Total Pembayaran Masuk"
                    value={`Rp ${formatNumber(summary.totalCollected)}`}
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Total Refund"
                    value={`Rp ${formatNumber(summary.totalRefunded)}`}
                    icon="wallet"
                    tone="warning"
                />
                <StatCard
                    label="Akumulasi Selisih Kas"
                    value={`Rp ${formatNumber(summary.totalVariance)}`}
                    icon="bar-chart"
                    tone="warning"
                />
            </div>

            <ReportToolbar
                reportKey="cashier"
                basePath="/reports/cashier"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                searchPlaceholder="Cari Nama Kasir..."
                statusFilter={{
                    label: 'Status Shift',
                    options: [
                        { value: 'open', label: 'Masih Buka' },
                        { value: 'closed', label: 'Sudah Tutup' },
                    ],
                }}
                exportScopeLabel="shift di halaman ini"
                onExportPdf={exportPdf}
                onExportCsv={exportCsv}
            />

            <div className="space-y-6">
                <DataTable
                    caption="Rekapitulasi Metode Pembayaran"
                    columns={methodColumns}
                    rows={methods}
                    getRowId={(r) => r.paymentMethod}
                    emptyTitle="Belum ada pembayaran"
                    emptyDescription="Belum ada transaksi pembayaran pada periode ini."
                />

                <DataTable
                    caption="Riwayat Shift Kasir"
                    columns={sessionColumns}
                    rows={sessions}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada shift kasir"
                    emptyDescription="Riwayat buka/tutup shift kasir akan tampil di sini."
                />
            </div>
        </AppShell>
    );
}
