import { Head, Link } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { formatDateId } from '@/lib/formatters';

interface VisitRow {
    visitNumber: string;
    checkedInAt: string;
    branchName: string;
    destination: string;
    status: string;
}

interface VisitHistoryProps {
    patientName: string;
    patientCode: string;
    visits: VisitRow[];
    previousPage: string | null;
    nextPage: string | null;
}

const statusLabels: Record<string, string> = {
    registered: 'Terdaftar',
    waiting: 'Menunggu',
    in_examination: 'Dalam pemeriksaan',
    examined: 'Selesai diperiksa',
    in_treatment: 'Dalam perawatan',
    completed: 'Selesai',
    cancelled: 'Dibatalkan',
};

const columns: ColumnDef<VisitRow>[] = [
    {
        key: 'checkedInAt',
        header: 'Kunjungan',
        render: (row) => (
            <div className="grid gap-1">
                <span className="font-medium">{formatDateId(row.checkedInAt)}</span>
                <span className="font-mono text-xs wrap-anywhere text-slate-600">{row.visitNumber}</span>
            </div>
        ),
    },
    { key: 'branchName', header: 'Cabang', render: (row) => row.branchName },
    { key: 'destination', header: 'Poli atau tujuan', render: (row) => row.destination },
    {
        key: 'status',
        header: 'Status',
        render: (row) => (
            <StatusBadge
                label={statusLabels[row.status] ?? row.status}
                tone={row.status === 'completed' ? 'success' : row.status === 'cancelled' ? 'danger' : 'neutral'}
            />
        ),
    },
];

const navLink =
    'inline-flex min-h-10 items-center rounded-[var(--radius-control)] border border-slate-200 bg-white px-3 text-sm font-medium text-teal-700 hover:bg-teal-50';

export default function VisitHistory({ patientName, patientCode, visits, previousPage, nextPage }: VisitHistoryProps) {
    return (
        <AppShell>
            <Head title="Riwayat Kunjungan — Rahmie Clinic" />
            <PageHeader
                title="Riwayat kunjungan"
                description={`${patientName} · ${patientCode}`}
                actions={
                    <Link className={navLink} href="/patients">
                        Kembali ke daftar pasien
                    </Link>
                }
            />
            <DataTable
                caption="Riwayat kunjungan pasien"
                columns={columns}
                rows={visits}
                getRowId={(row) => row.visitNumber}
                emptyTitle="Belum ada kunjungan"
                emptyDescription="Riwayat kunjungan dari cabang yang dapat Anda akses akan muncul di sini."
            />
            {(previousPage || nextPage) && (
                <nav aria-label="Halaman riwayat kunjungan" className="mt-4 flex justify-end gap-2">
                    {previousPage && (
                        <Link className={navLink} href={previousPage}>
                            Sebelumnya
                        </Link>
                    )}
                    {nextPage && (
                        <Link className={navLink} href={nextPage}>
                            Berikutnya
                        </Link>
                    )}
                </nav>
            )}
        </AppShell>
    );
}
