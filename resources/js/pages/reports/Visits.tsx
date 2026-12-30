import { Head } from '@inertiajs/react';
import { StatCard } from '@/components/cards/stat-card';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatDateTimeWib, formatDateWib, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface VisitRow {
    id: string;
    queueNumber: string;
    patientName: string;
    patientCode: string;
    branchName: string;
    visitType: string;
    poliName: string | null;
    status: string;
    createdAt: string;
}

interface Summary {
    totalVisits: number;
    completedVisits: number;
    activeVisits: number;
    totalPatients: number;
}

export default function VisitsReport({
    rows,
    summary,
    branches,
    filters,
}: {
    rows: VisitRow[];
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
            filename: 'laporan-kunjungan-pasien.pdf',
            title: 'Laporan Kunjungan Pasien & Antrean',
            subtitle: `Total Kunjungan: ${summary.totalVisits} | Selesai: ${summary.completedVisits}`,
            columns: [
                { header: 'Antrean', width: 70 },
                { header: 'Kode Pasien', width: 80 },
                { header: 'Nama Pasien', width: 140 },
                { header: 'Cabang', width: 90 },
                { header: 'Tujuan / Poli', width: 100 },
                { header: 'Status', width: 70 },
                { header: 'Tanggal', width: 75 },
            ],
            rows: rows.map((r) => [
                r.queueNumber,
                r.patientCode,
                r.patientName,
                r.branchName,
                r.poliName ?? r.visitType,
                r.status,
                formatDateWib(r.createdAt),
            ]),
        });
    };

    const exportCsv = () => {
        downloadCsv(
            'laporan-kunjungan-pasien.csv',
            ['No. Antrean', 'Kode Pasien', 'Nama Pasien', 'Cabang', 'Tujuan', 'Poli', 'Status', 'Tanggal'],
            rows.map((r) => [
                r.queueNumber,
                r.patientCode,
                r.patientName,
                r.branchName,
                r.visitType,
                r.poliName ?? '',
                r.status,
                formatDateTimeWib(r.createdAt),
            ]),
        );
    };

    const columns: ColumnDef<VisitRow>[] = [
        {
            key: 'queueNumber',
            header: 'No. Antrean',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.queueNumber}</span>,
        },
        {
            key: 'patientName',
            header: 'Pasien',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.patientName}</div>
                    <div className="font-mono text-xs text-slate-500">{r.patientCode}</div>
                </div>
            ),
        },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        {
            key: 'visitType',
            header: 'Tujuan / Poli',
            render: (r) => (
                <div className="text-xs">
                    <div className="font-medium uppercase text-slate-800">{r.visitType}</div>
                    <div className="text-slate-500">{r.poliName ?? '—'}</div>
                </div>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status}
                    tone={r.status === 'completed' ? 'success' : r.status === 'cancelled' ? 'danger' : 'warning'}
                />
            ),
        },
        {
            key: 'createdAt',
            header: 'Waktu Daftar',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Kunjungan Pasien — Rahmie Clinic" />
            <PageHeader
                title="Laporan Kunjungan Pasien &amp; Antrean"
                description="Statistik kunjungan pasien, poli tujuan, dan antrean aktif lintas cabang."
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard label="Total Kunjungan" value={formatNumber(summary.totalVisits)} icon="users" />
                <StatCard
                    label="Kunjungan Selesai"
                    value={formatNumber(summary.completedVisits)}
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Antrean Aktif"
                    value={formatNumber(summary.activeVisits)}
                    icon="calendar"
                    tone="warning"
                />
                <StatCard
                    label="Total Pasien Terdaftar"
                    value={formatNumber(summary.totalPatients)}
                    icon="users"
                    tone="info"
                />
            </div>

            <ReportToolbar
                reportKey="visits"
                basePath="/reports/visits"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                initialCategory={filters.category}
                searchPlaceholder="Cari Nama / Kode Pasien / Poli..."
                categoryFilter={{
                    label: 'Tujuan Kunjungan',
                    options: [
                        { value: 'consultation', label: 'Konsultasi Dokter' },
                        { value: 'treatment', label: 'Treatment / Layanan' },
                        { value: 'both', label: 'Konsultasi + Treatment' },
                        { value: 'pharmacy', label: 'Apotek' },
                    ],
                }}
                statusFilter={{
                    label: 'Status Antrean',
                    options: [
                        { value: 'waiting', label: 'Menunggu' },
                        { value: 'in_examination', label: 'Sedang Diperiksa' },
                        { value: 'examined', label: 'Selesai Diperiksa' },
                        { value: 'in_treatment', label: 'Dalam Tindakan' },
                        { value: 'completed', label: 'Selesai' },
                        { value: 'cancelled', label: 'Dibatalkan' },
                    ],
                }}
                onExportPdf={exportPdf}
                onExportCsv={exportCsv}
            />

            <DataTable
                caption="Daftar Kunjungan Pasien"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data kunjungan"
                emptyDescription="Data kunjungan pasien sesuai periode akan tampil di sini."
            />
        </AppShell>
    );
}
