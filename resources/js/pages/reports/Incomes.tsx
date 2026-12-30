import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    sourceLabel: string;
    documentNumber: string;
    category: string;
    description: string;
    amount: number;
    txDate: string;
}

export default function IncomesReport({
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
    const totalIncome = rows.reduce((s, r) => s + r.amount, 0);

    const columns: ColumnDef<Row>[] = [
        { key: 'sourceLabel', header: 'Sumber', render: (r) => <StatusBadge label={r.sourceLabel} tone="success" /> },
        {
            key: 'documentNumber',
            header: 'No. Dokumen',
            render: (r) => <span className="font-mono text-xs">{r.documentNumber}</span>,
        },
        { key: 'category', header: 'Kategori / Metode', render: (r) => r.category },
        { key: 'description', header: 'Keterangan / Pasien', render: (r) => r.description },
        {
            key: 'amount',
            header: 'Nominal',
            align: 'right',
            render: (r) => (
                <strong className="text-emerald-700">
                    <Money amount={r.amount} />
                </strong>
            ),
        },
        {
            key: 'txDate',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.txDate)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Pendapatan Laporan — Rahmie Clinic" />
            <PageHeader
                title="Pendapatan Laporan"
                description="Rincian seluruh penerimaan kas klinik baik dari pembayaran kasir maupun pemasukan non-invoice."
            />
            <ReportToolbar
                reportKey="incomes"
                basePath="/reports/incomes"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialCategory={filters.category}
                searchPlaceholder="Cari No. Dokumen / Kategori / Keterangan..."
                categoryFilter={{
                    label: 'Sumber Pemasukan',
                    options: [
                        { value: 'cashier', label: 'Pembayaran Kasir' },
                        { value: 'ecommerce', label: 'E-Commerce' },
                        { value: 'other', label: 'Pemasukan Lain' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-pendapatan.pdf',
                        title: 'Laporan Pendapatan Klinik',
                        subtitle: `Pendapatan halaman ini: Rp ${totalIncome.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
                        columns: [
                            { header: 'Sumber', width: 90 },
                            { header: 'No. Dokumen', width: 95 },
                            { header: 'Kategori', width: 85 },
                            { header: 'Keterangan', width: 155 },
                            { header: 'Nominal (Rp)', width: 85, align: 'right' },
                            { header: 'Tanggal', width: 70 },
                        ],
                        rows: rows.map((r) => [
                            r.sourceLabel,
                            r.documentNumber,
                            r.category,
                            r.description,
                            String(r.amount),
                            formatDateWib(r.txDate),
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-pendapatan.csv',
                        ['Sumber', 'No. Dokumen', 'Kategori', 'Keterangan', 'Nominal', 'Tanggal'],
                        rows.map((r) => [
                            r.sourceLabel,
                            r.documentNumber,
                            r.category,
                            r.description,
                            String(r.amount),
                            formatDateTimeWib(r.txDate),
                        ]),
                    )
                }
            />
            <DataTable
                caption="Rincian Pendapatan Klinik"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada pendapatan"
                emptyDescription="Data pendapatan klinik akan tampil di sini."
            />
        </AppShell>
    );
}
