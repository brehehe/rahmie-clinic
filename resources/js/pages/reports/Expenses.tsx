import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateWib } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    documentNumber: string;
    branchName: string;
    category: string;
    description: string;
    amount: number;
    status: string;
    expenseDate: string;
}

export default function ExpensesReport({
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
        status?: string | null;
    };
}) {
    const totalExpense = rows.reduce((s, r) => s + r.amount, 0);

    const columns: ColumnDef<Row>[] = [
        {
            key: 'documentNumber',
            header: 'No. Bukti',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.documentNumber}</span>,
        },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        { key: 'category', header: 'Kategori', render: (r) => r.category },
        { key: 'description', header: 'Keterangan', render: (r) => r.description },
        {
            key: 'amount',
            header: 'Nominal',
            align: 'right',
            render: (r) => (
                <strong className="text-rose-600">
                    <Money amount={r.amount} />
                </strong>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status}
                    tone={r.status === 'approved' ? 'success' : r.status === 'rejected' ? 'danger' : 'warning'}
                />
            ),
        },
        {
            key: 'expenseDate',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.expenseDate)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Biaya Laporan — Rahmie Clinic" />
            <PageHeader
                title="Biaya Laporan"
                description="Rincian pengeluaran dan biaya operasional klinik lintas cabang beserta status approval."
            />
            <ReportToolbar
                reportKey="expenses"
                basePath="/reports/expenses"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                searchPlaceholder="Cari No. Dokumen / Kategori / Keterangan..."
                statusFilter={{
                    label: 'Status Persetujuan',
                    options: [
                        { value: 'pending', label: 'Menunggu' },
                        { value: 'approved', label: 'Disetujui' },
                        { value: 'rejected', label: 'Ditolak' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-biaya.pdf',
                        title: 'Laporan Biaya & Pengeluaran Operasional',
                        subtitle: `Biaya halaman ini: Rp ${totalExpense.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
                        columns: [
                            { header: 'No. Bukti', width: 90 },
                            { header: 'Cabang', width: 85 },
                            { header: 'Kategori', width: 90 },
                            { header: 'Keterangan', width: 155 },
                            { header: 'Nominal (Rp)', width: 80, align: 'right' },
                            { header: 'Status', width: 65 },
                            { header: 'Tanggal', width: 70 },
                        ],
                        rows: rows.map((r) => [
                            r.documentNumber,
                            r.branchName,
                            r.category,
                            r.description,
                            String(r.amount),
                            r.status,
                            formatDateWib(r.expenseDate),
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-biaya.csv',
                        ['No. Bukti', 'Cabang', 'Kategori', 'Keterangan', 'Nominal', 'Status', 'Tanggal'],
                        rows.map((r) => [
                            r.documentNumber,
                            r.branchName,
                            r.category,
                            r.description,
                            String(r.amount),
                            r.status,
                            r.expenseDate,
                        ]),
                    )
                }
            />
            <DataTable
                caption="Daftar Biaya Operasional"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data biaya"
                emptyDescription="Data pengeluaran operasional akan tampil di sini."
            />
        </AppShell>
    );
}
