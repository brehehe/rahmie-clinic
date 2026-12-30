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

interface TreatmentRow {
    id: string;
    referenceNumber: string;
    employeeName: string;
    sourceType: string;
    baseAmount: number;
    commissionRate: number;
    commissionAmount: number;
    status: string;
    createdAt: string;
}

interface Summary {
    totalOrders: number;
    completedOrders: number;
    totalBaseAmount: number;
    totalCommissionAmount: number;
}

export default function TreatmentsReport({
    rows,
    summary,
    branches,
    filters,
}: {
    rows: TreatmentRow[];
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
            filename: 'laporan-perawatan-komisi.pdf',
            title: 'Laporan Perawatan & Komisi SDM',
            subtitle: `Total Komisi: Rp ${summary.totalCommissionAmount.toLocaleString('id-ID', { maximumFractionDigits: 20 })}`,
            columns: [
                { header: 'No. Referensi', width: 90 },
                { header: 'Pelaksana / SDM', width: 120 },
                { header: 'Sumber', width: 85 },
                { header: 'Dasar (Rp)', width: 80, align: 'right' },
                { header: 'Rate', width: 45, align: 'right' },
                { header: 'Komisi (Rp)', width: 80, align: 'right' },
                { header: 'Status', width: 65 },
            ],
            rows: rows.map((r) => [
                r.referenceNumber,
                r.employeeName,
                r.sourceType,
                String(r.baseAmount),
                `${r.commissionRate}%`,
                String(r.commissionAmount),
                r.status,
            ]),
        });
    };

    const exportCsv = () => {
        downloadCsv(
            'laporan-perawatan-komisi.csv',
            ['No. Referensi', 'SDM', 'Sumber', 'Dasar', 'Rate (%)', 'Komisi', 'Status', 'Tanggal'],
            rows.map((r) => [
                r.referenceNumber,
                r.employeeName,
                r.sourceType,
                String(r.baseAmount),
                String(r.commissionRate),
                String(r.commissionAmount),
                r.status,
                formatDateTimeWib(r.createdAt),
            ]),
        );
    };

    const columns: ColumnDef<TreatmentRow>[] = [
        {
            key: 'referenceNumber',
            header: 'No. Referensi',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.referenceNumber}</span>,
        },
        { key: 'employeeName', header: 'Dokter / Perawat / Terapis', render: (r) => r.employeeName },
        { key: 'sourceType', header: 'Sumber', render: (r) => <StatusBadge label={r.sourceType} tone="info" /> },
        { key: 'baseAmount', header: 'Nilai Dasar', align: 'right', render: (r) => <Money amount={r.baseAmount} /> },
        { key: 'commissionRate', header: 'Rate', align: 'right', render: (r) => `${r.commissionRate}%` },
        {
            key: 'commissionAmount',
            header: 'Komisi',
            align: 'right',
            render: (r) => (
                <strong className="text-teal-700">
                    <Money amount={r.commissionAmount} />
                </strong>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => <StatusBadge label={r.status} tone={r.status === 'paid' ? 'success' : 'warning'} />,
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Perawatan & Komisi — Rahmie Clinic" />
            <PageHeader
                title="Laporan Perawatan &amp; Komisi SDM"
                description="Rekapitulasi tindakan medis/estetika serta perhitungan komisi dokter, perawat, dan beautician."
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard label="Total Order Perawatan" value={formatNumber(summary.totalOrders)} icon="sparkles" />
                <StatCard
                    label="Tindakan Selesai"
                    value={formatNumber(summary.completedOrders)}
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Nilai Dasar Tindakan"
                    value={`Rp ${formatNumber(summary.totalBaseAmount)}`}
                    icon="wallet"
                    tone="info"
                />
                <StatCard
                    label="Total Komisi SDM"
                    value={`Rp ${formatNumber(summary.totalCommissionAmount)}`}
                    icon="users"
                    tone="warning"
                />
            </div>

            <ReportToolbar
                reportKey="treatments"
                basePath="/reports/treatments"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                initialCategory={filters.category}
                searchPlaceholder="Cari No. Referensi / Nama Pelaksana..."
                categoryFilter={{
                    label: 'Sumber Komisi',
                    options: [
                        { value: 'consultation', label: 'Konsultasi Dokter' },
                        { value: 'treatment', label: 'Tindakan / Perawatan' },
                        { value: 'referral', label: 'Rekomendasi' },
                        { value: 'product', label: 'Produk' },
                    ],
                }}
                statusFilter={{
                    label: 'Status Komisi',
                    options: [
                        { value: 'earned', label: 'Terhitung (Earned)' },
                        { value: 'paid', label: 'Sudah Dibayar' },
                        { value: 'voided', label: 'Dibatalkan' },
                    ],
                }}
                onExportPdf={exportPdf}
                onExportCsv={exportCsv}
            />

            <DataTable
                caption="Rincian Komisi Perawatan & Rekomendasi"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data komisi"
                emptyDescription="Komisi akan tercatat otomatis saat tindakan atau penjualan selesai."
            />
        </AppShell>
    );
}
