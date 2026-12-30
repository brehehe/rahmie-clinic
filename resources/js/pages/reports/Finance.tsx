import { Head } from '@inertiajs/react';
import { StatCard } from '@/components/cards/stat-card';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import {
    CashflowTrendChart,
    PaymentMethodBreakdownCard,
    type FinanceChartPoint,
    type PaymentMethodBreakdown,
} from './components/ReportChart';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface LedgerRow {
    id: string;
    entryType: string;
    documentNumber: string;
    category: string;
    description: string;
    amount: number;
    status: string;
    txDate: string;
}

interface Summary {
    invoiceRevenue: number;
    depositTopupCollected: number;
    otherIncome: number;
    approvedExpense: number;
    netCashflow: number;
}

export default function FinanceReport({
    rows,
    summary,
    chart_series,
    method_breakdown,
    branches,
    filters,
}: {
    rows: LedgerRow[];
    summary: Summary;
    chart_series: FinanceChartPoint[];
    method_breakdown: PaymentMethodBreakdown[];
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
            filename: 'laporan-keuangan-laba-rugi.pdf',
            title: 'Laporan Keuangan & Arus Kas Klinik',
            subtitle: `Laba Bersih / Net Cashflow: Rp ${summary.netCashflow.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
            columns: [
                { header: 'Jenis', width: 70 },
                { header: 'No. Dokumen', width: 90 },
                { header: 'Kategori', width: 95 },
                { header: 'Keterangan', width: 165 },
                { header: 'Nominal (Rp)', width: 85, align: 'right' },
                { header: 'Status', width: 65 },
                { header: 'Tanggal', width: 70 },
            ],
            rows: rows.map((r) => [
                r.entryType,
                r.documentNumber,
                r.category,
                r.description,
                String(r.amount),
                r.status,
                formatDateWib(r.txDate),
            ]),
        });
    };

    const exportCsv = () => {
        downloadCsv(
            'laporan-keuangan.csv',
            ['Jenis', 'No. Dokumen', 'Kategori', 'Keterangan', 'Nominal', 'Status', 'Tanggal'],
            rows.map((r) => [
                r.entryType,
                r.documentNumber,
                r.category,
                r.description,
                String(r.amount),
                r.status,
                formatDateTimeWib(r.txDate),
            ]),
        );
    };

    const columns: ColumnDef<LedgerRow>[] = [
        {
            key: 'entryType',
            header: 'Jenis',
            render: (r) => (
                <StatusBadge
                    label={r.entryType}
                    tone={
                        r.entryType === 'Pemasukan' ? 'success' : r.entryType === 'Pengeluaran' ? 'danger' : 'neutral'
                    }
                />
            ),
        },
        {
            key: 'documentNumber',
            header: 'No. Dokumen',
            render: (r) => <span className="font-mono text-xs">{r.documentNumber}</span>,
        },
        { key: 'category', header: 'Kategori', render: (r) => r.category },
        { key: 'description', header: 'Keterangan', render: (r) => r.description },
        {
            key: 'amount',
            header: 'Nominal',
            align: 'right',
            render: (r) => (
                <strong
                    className={
                        r.entryType === 'Pemasukan'
                            ? 'text-emerald-700'
                            : r.entryType === 'Pengeluaran'
                              ? 'text-rose-600'
                              : ''
                    }
                >
                    {r.entryType === 'Pemasukan' ? '+' : r.entryType === 'Pengeluaran' ? '-' : ''}{' '}
                    <Money amount={r.amount} />
                </strong>
            ),
        },
        { key: 'status', header: 'Status', render: (r) => <StatusBadge label={r.status} tone="info" /> },
        {
            key: 'txDate',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.txDate)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Keuangan & Laba Rugi — Rahmie Clinic" />
            <PageHeader
                title="Laporan Keuangan &amp; Arus Kas"
                description="Ringkasan penerimaan kas invoice, top-up deposit (liabilitas), pemasukan non-invoice, biaya operasional, dan arus kas bersih."
            />

            {/* Cash receipts, deposit liability, and recognized revenue are different things. */}
            <div className="mb-5 rounded-xl border border-slate-200 bg-slate-50 px-4 py-3 text-sm text-slate-700">
                <strong className="font-semibold">Kas ≠ Pendapatan.</strong> Angka invoice di sini adalah uang yang
                diterima (cash/QRIS/transfer/kartu). Top-up deposit dicatat sebagai liabilitas, bukan omzet, dan
                pemakaian deposit tidak menambah kas.
            </div>

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-5">
                <StatCard
                    label="Omzet Invoice Lunas"
                    value={`Rp ${formatNumber(summary.invoiceRevenue)}`}
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Top-up Deposit (Liabilitas)"
                    value={`Rp ${formatNumber(summary.depositTopupCollected)}`}
                    icon="wallet"
                    tone="info"
                />
                <StatCard
                    label="Pendapatan Lain"
                    value={`Rp ${formatNumber(summary.otherIncome)}`}
                    icon="file-text"
                    tone="info"
                />
                <StatCard
                    label="Biaya Disetujui"
                    value={`Rp ${formatNumber(summary.approvedExpense)}`}
                    icon="credit-card"
                    tone="warning"
                />
                <StatCard
                    label="Net Cashflow"
                    value={`Rp ${formatNumber(summary.netCashflow)}`}
                    icon="bar-chart"
                    tone="primary"
                />
            </div>

            <div className="mb-5 grid grid-cols-1 gap-4 lg:grid-cols-3">
                <div className="lg:col-span-2">
                    <CashflowTrendChart data={chart_series} />
                </div>
                <PaymentMethodBreakdownCard items={method_breakdown} />
            </div>

            <ReportToolbar
                reportKey="finance"
                basePath="/reports/finance"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                initialCategory={filters.category}
                searchPlaceholder="Cari No. Dokumen / Kategori / Keterangan..."
                categoryFilter={{
                    label: 'Jenis Transaksi',
                    options: [
                        { value: 'Pemasukan', label: 'Pemasukan' },
                        { value: 'Deposit', label: 'Deposit' },
                        { value: 'Pengeluaran', label: 'Pengeluaran' },
                        { value: 'Saldo Anggota', label: 'Saldo Anggota' },
                    ],
                }}
                statusFilter={{
                    label: 'Status',
                    options: [
                        { value: 'succeeded', label: 'Sukses (Kasir)' },
                        { value: 'posted', label: 'Tercatat (Posted)' },
                        { value: 'paid', label: 'Lunas (Online)' },
                        { value: 'approved', label: 'Disetujui (Biaya)' },
                        { value: 'pending', label: 'Menunggu (Biaya)' },
                        { value: 'rejected', label: 'Ditolak (Biaya)' },
                    ],
                }}
                onExportPdf={exportPdf}
                onExportCsv={exportCsv}
            />

            <DataTable
                caption="Buku Besar Pemasukan & Pengeluaran Operasional"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada transaksi keuangan"
                emptyDescription="Data pemasukan dan pengeluaran operasional akan tampil di sini."
            />
        </AppShell>
    );
}
