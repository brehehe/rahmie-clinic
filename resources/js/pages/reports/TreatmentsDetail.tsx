import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    orderNumber: string;
    patientName: string;
    treatmentName: string;
    executorName: string;
    price: number;
    status: string;
    createdAt: string;
}

export default function TreatmentsDetailReport({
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
    const totalAmount = rows.reduce((s, r) => s + r.price, 0);

    const columns: ColumnDef<Row>[] = [
        {
            key: 'orderNumber',
            header: 'No. Order',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.orderNumber}</span>,
        },
        { key: 'patientName', header: 'Pasien', render: (r) => r.patientName },
        {
            key: 'treatmentName',
            header: 'Tindakan / Perawatan',
            render: (r) => <span className="font-medium">{r.treatmentName}</span>,
        },
        { key: 'executorName', header: 'Dokter / Pelaksana', render: (r) => r.executorName },
        { key: 'price', header: 'Tarif', align: 'right', render: (r) => <Money amount={r.price} /> },
        {
            key: 'status',
            header: 'Status',
            render: (r) => <StatusBadge label={r.status} tone={r.status === 'completed' ? 'success' : 'warning'} />,
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Perawatan (Detail) — Rahmie Clinic" />
            <PageHeader
                title="Perawatan (Detail)"
                description="Rincian per item tindakan perawatan pasien beserta pelaksana dan tarifnya."
            />
            <ReportToolbar
                reportKey="treatmentsdetail"
                basePath="/reports/treatments-detail"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                searchPlaceholder="Cari No. Order / Pasien / Tindakan / Pelaksana..."
                statusFilter={{
                    label: 'Status Tindakan',
                    options: [
                        { value: 'pending', label: 'Menunggu' },
                        { value: 'in_progress', label: 'Sedang Dikerjakan' },
                        { value: 'completed', label: 'Selesai' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-perawatan-detail.pdf',
                        title: 'Laporan Perawatan (Detail Tindakan)',
                        subtitle: `Item halaman ini: ${rows.length} | Tarif halaman ini: Rp ${totalAmount.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
                        columns: [
                            { header: 'No. Order', width: 80 },
                            { header: 'Pasien', width: 115 },
                            { header: 'Tindakan', width: 145 },
                            { header: 'Pelaksana', width: 105 },
                            { header: 'Tarif (Rp)', width: 75, align: 'right' },
                            { header: 'Status', width: 65 },
                        ],
                        rows: rows.map((r) => [
                            r.orderNumber,
                            r.patientName,
                            r.treatmentName,
                            r.executorName,
                            String(r.price),
                            r.status,
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-perawatan-detail.csv',
                        ['No. Order', 'Pasien', 'Tindakan', 'Pelaksana', 'Tarif', 'Status', 'Tanggal'],
                        rows.map((r) => [
                            r.orderNumber,
                            r.patientName,
                            r.treatmentName,
                            r.executorName,
                            String(r.price),
                            r.status,
                            formatDateTimeWib(r.createdAt),
                        ]),
                    )
                }
            />
            <DataTable
                caption="Detail Item Perawatan"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada detail perawatan"
                emptyDescription="Data item tindakan pasien akan tampil di sini."
            />
        </AppShell>
    );
}
