import { Head } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import { ReportToolbar, downloadCsv } from './components/ReportToolbar';

interface Row {
    id: string;
    employeeCode: string;
    name: string;
    branchName: string;
    departmentName: string;
    commissionCount: number;
    earnedCommission: number;
    paidCommission: number;
}

export default function PayrollReport({
    rows,
    branches,
    filters,
}: {
    rows: Row[];
    branches: Array<{ id: string; name: string }>;
    filters: { branch_id?: string | null; start_date?: string | null; end_date?: string | null };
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
        {
            key: 'commissionCount',
            header: 'Jml Komisi',
            align: 'right',
            render: (r) => formatNumber(r.commissionCount),
        },
        {
            key: 'earnedCommission',
            header: 'Komisi Belum Dibayar',
            align: 'right',
            render: (r) => <Money amount={r.earnedCommission} />,
        },
        {
            key: 'paidCommission',
            header: 'Komisi Sudah Dibayar',
            align: 'right',
            render: (r) => <Money amount={r.paidCommission} />,
        },
        {
            key: 'total',
            header: 'Total Komisi',
            align: 'right',
            render: (r) => (
                <strong className="text-teal-700">
                    <Money amount={r.earnedCommission + r.paidCommission} />
                </strong>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Laporan Penggajian — Rahmie Clinic" />
            <PageHeader
                title="Laporan Penggajian &amp; Insentif SDM"
                description="Rekapitulasi komisi tindakan dan insentif penjualan produk per karyawan."
            />
            <ReportToolbar
                basePath="/reports/payroll"
                options={branches}
                initialOptionId={filters.branch_id}
                initialStartDate={filters.start_date}
                initialEndDate={filters.end_date}
                onExportPdf={() =>
                    downloadTablePdf({
                        filename: 'laporan-penggajian-sdm.pdf',
                        title: 'Laporan Penggajian & Komisi Karyawan',
                        subtitle: `Total Karyawan: ${rows.length}`,
                        columns: [
                            { header: 'Kode', width: 65 },
                            { header: 'Nama Karyawan', width: 135 },
                            { header: 'Cabang', width: 95 },
                            { header: 'Departemen', width: 90 },
                            { header: 'Jml', width: 40, align: 'right' },
                            { header: 'Belum Bayar', width: 80, align: 'right' },
                            { header: 'Sudah Bayar', width: 80, align: 'right' },
                        ],
                        rows: rows.map((r) => [
                            r.employeeCode,
                            r.name,
                            r.branchName,
                            r.departmentName,
                            String(r.commissionCount),
                            String(r.earnedCommission),
                            String(r.paidCommission),
                        ]),
                    })
                }
                onExportCsv={() =>
                    downloadCsv(
                        'laporan-penggajian-sdm.csv',
                        ['Kode', 'Nama', 'Cabang', 'Departemen', 'Jml Komisi', 'Belum Dibayar', 'Sudah Dibayar'],
                        rows.map((r) => [
                            r.employeeCode,
                            r.name,
                            r.branchName,
                            r.departmentName,
                            String(r.commissionCount),
                            String(r.earnedCommission),
                            String(r.paidCommission),
                        ]),
                    )
                }
            />
            <DataTable
                caption="Laporan Penggajian & Komisi Karyawan"
                columns={columns}
                rows={rows}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data karyawan"
                emptyDescription="Data penggajian dan komisi SDM akan tampil di sini."
            />
        </AppShell>
    );
}
