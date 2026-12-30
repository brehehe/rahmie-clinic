import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatDateId, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    employeeCode: string;
    name: string;
    branchName: string;
    departmentName: string;
    shiftCount: number;
    dutyCount: number;
    lastActivity: string | null;
    isActive: boolean;
}

export default function AttendanceReport({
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
    const columns: ColumnDef<Row>[] = [
        {
            key: 'employeeCode',
            header: 'Kode',
            render: (r) => <span className="font-mono text-xs">{r.employeeCode}</span>,
        },
        { key: 'name', header: 'Nama Karyawan', render: (r) => <span className="font-medium">{r.name}</span> },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        { key: 'departmentName', header: 'Departemen', render: (r) => r.departmentName },
        { key: 'shiftCount', header: 'Shift Kasir', align: 'right', render: (r) => formatNumber(r.shiftCount) },
        { key: 'dutyCount', header: 'Sesi Jaga Dokter', align: 'right', render: (r) => formatNumber(r.dutyCount) },
        {
            key: 'lastActivity',
            header: 'Login Terakhir',
            render: (r) => (
                <span className="text-xs text-slate-500">{r.lastActivity ? formatDateId(r.lastActivity) : '—'}</span>
            ),
        },
        {
            key: 'isActive',
            header: 'Status',
            render: (r) => (
                <StatusBadge label={r.isActive ? 'Aktif' : 'Nonaktif'} tone={r.isActive ? 'success' : 'neutral'} />
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Absensi Karyawan — Rahmie Clinic" />
            <PageHeader
                title="Rekap Aktivitas Operasional Karyawan"
                description="Rekapitulasi kehadiran operasional berdasarkan shift kasir, sesi jaga dokter, dan aktivitas login."
            />

            <div className="mb-5 rounded-xl border border-slate-200 bg-slate-50 px-4 py-3 text-sm text-slate-700">
                <strong className="font-semibold">Bukan absensi HR penuh.</strong> Halaman ini menghitung shift kasir,
                sesi jaga dokter, dan login terakhir. Absensi kehadiran resmi (masuk/pulang, cuti, lembur) menunggu
                modul HR terpisah.
            </div>
            <ReportToolbar
                reportKey="attendance"
                basePath="/reports/attendance"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                initialSearch={filters.search}
                initialStatus={filters.status}
                searchPlaceholder="Cari Kode / Nama Karyawan / Departemen..."
                statusFilter={{
                    label: 'Status Karyawan',
                    options: [
                        { value: 'active', label: 'Aktif' },
                        { value: 'inactive', label: 'Nonaktif' },
                    ],
                }}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-absensi-karyawan.pdf',
                        title: 'Laporan Absensi & Shift Karyawan',
                        subtitle: `Total Karyawan: ${rows.length}`,
                        columns: [
                            { header: 'Kode', width: 65 },
                            { header: 'Nama Karyawan', width: 135 },
                            { header: 'Cabang', width: 95 },
                            { header: 'Departemen', width: 90 },
                            { header: 'Shift', width: 45, align: 'right' },
                            { header: 'Sesi Jaga', width: 55, align: 'right' },
                            { header: 'Status', width: 65 },
                        ],
                        rows: rows.map((r) => [
                            r.employeeCode,
                            r.name,
                            r.branchName,
                            r.departmentName,
                            String(r.shiftCount),
                            String(r.dutyCount),
                            r.isActive ? 'Aktif' : 'Nonaktif',
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-absensi-karyawan.csv',
                        [
                            'Kode',
                            'Nama',
                            'Cabang',
                            'Departemen',
                            'Shift Kasir',
                            'Sesi Dokter',
                            'Login Terakhir',
                            'Status',
                        ],
                        rows.map((r) => [
                            r.employeeCode,
                            r.name,
                            r.branchName,
                            r.departmentName,
                            String(r.shiftCount),
                            String(r.dutyCount),
                            r.lastActivity ?? '',
                            r.isActive ? 'Aktif' : 'Nonaktif',
                        ]),
                    )
                }
            />
            <DataTable
                caption="Laporan Kehadiran & Shift Karyawan"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data absensi"
                emptyDescription="Data kehadiran karyawan akan tampil di sini."
            />
        </AppShell>
    );
}
