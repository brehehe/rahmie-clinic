import { Head, Link, router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface HistoryVisitRow {
    id: string;
    visitNumber: string;
    queueCode: string;
    purpose: string;
    poliName: string;
    source: string;
    status: string;
    checkedInAt: string;
    businessDate: string;
    doctorName: string | null;
    patientName: string | null;
    patientCode: string | null;
    plannedDeposits: string | null;
}

interface HistoryProps {
    visits: HistoryVisitRow[];
    summary: {
        total: number;
        active: number;
        completed: number;
        cancelled: number;
    };
    branchName: string;
    filters: {
        search?: string | null;
        status?: string | null;
        startDate?: string | null;
        endDate?: string | null;
    };
}

function statusLabel(status: string): string {
    const map: Record<string, string> = {
        registered: 'Terdaftar',
        waiting: 'Menunggu',
        in_examination: 'Sedang Diperiksa',
        in_treatment: 'Dalam Tindakan',
        examined: 'Selesai Periksa',
        completed: 'Selesai',
        cancelled: 'Dibatalkan',
    };
    return map[status] ?? status;
}

function statusTone(status: string): 'info' | 'warning' | 'success' | 'danger' | 'neutral' {
    if (status === 'in_examination' || status === 'in_treatment') return 'warning';
    if (status === 'completed' || status === 'examined') return 'success';
    if (status === 'cancelled') return 'danger';
    return 'info';
}

export default function RegistrationHistory({ visits, summary, branchName, filters }: HistoryProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');
    const [startDate, setStartDate] = useState(filters.startDate ?? '');
    const [endDate, setEndDate] = useState(filters.endDate ?? '');

    const applyFilters = (next: { search: string; status: string; startDate: string; endDate: string }) => {
        router.get(
            '/registrations/history',
            {
                search: next.search.trim() || undefined,
                status: next.status !== 'all' ? next.status : undefined,
                start_date: next.startDate || undefined,
                end_date: next.endDate || undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        applyFilters({ search, status, startDate, endDate });
    };

    const handleReset = () => {
        setSearch('');
        setStatus('all');
        setStartDate('');
        setEndDate('');
        applyFilters({ search: '', status: 'all', startDate: '', endDate: '' });
    };

    const columns: ColumnDef<HistoryVisitRow>[] = [
        {
            key: 'checkedInAt',
            header: 'Tanggal Daftar',
            render: (row) => (
                <div className="grid gap-0.5 text-xs">
                    <span className="font-medium text-slate-900">{formatDateId(row.checkedInAt)}</span>
                    <span className="font-mono text-[11px] text-slate-500">{row.businessDate}</span>
                </div>
            ),
        },
        {
            key: 'visitNumber',
            header: 'Antrean / Kunjungan',
            render: (row) => (
                <div className="grid gap-0.5">
                    <span className="font-mono font-bold text-[var(--color-primary)]">{row.queueCode}</span>
                    <span className="font-mono text-xs text-slate-600">{row.visitNumber}</span>
                </div>
            ),
        },
        {
            key: 'patient',
            header: 'Pasien',
            render: (row) => (
                <div className="grid gap-0.5">
                    <span className="font-semibold text-slate-900">{row.patientName ?? '—'}</span>
                    <span className="font-mono text-xs text-[var(--color-primary)]">{row.patientCode ?? '—'}</span>
                    {row.plannedDeposits && (
                        <span className="inline-flex w-fit items-center rounded bg-teal-50 px-1.5 py-0.5 text-[11px] font-medium text-teal-800">
                            Deposit: {row.plannedDeposits}
                        </span>
                    )}
                </div>
            ),
        },
        {
            key: 'poli',
            header: 'Poli & Dokter',
            render: (row) => (
                <div className="grid gap-0.5 text-xs">
                    <span className="font-medium text-slate-900">{row.poliName}</span>
                    <span className="text-slate-600">{row.doctorName ?? 'Belum ditentukan'}</span>
                </div>
            ),
        },
        {
            key: 'source',
            header: 'Sumber',
            render: (row) => <span className="text-xs capitalize text-slate-700">{row.source}</span>,
        },
        {
            key: 'status',
            header: 'Status',
            render: (row) => <StatusBadge label={statusLabel(row.status)} tone={statusTone(row.status)} />,
        },
    ];

    return (
        <AppShell>
            <Head title="History Pendaftaran Pasien — Rahmie Clinic" />

            <PageHeader
                title="History Pendaftaran Pasien"
                description={`Riwayat seluruh pendaftaran dan kunjungan pasien lintas tanggal di cabang ${branchName}.`}
                actions={
                    <Link
                        href="/registrations"
                        className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 text-xs font-medium text-slate-700 hover:bg-slate-50"
                    >
                        ← Kembali ke Antrean Hari Ini
                    </Link>
                }
            />

            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard label="Total Kunjungan" value={formatNumber(summary.total)} icon="calendar" tone="primary" />
                <StatCard label="Aktif / Proses" value={formatNumber(summary.active)} icon="users" tone="warning" />
                <StatCard label="Selesai" value={formatNumber(summary.completed)} icon="check-circle" tone="info" />
                <StatCard label="Dibatalkan" value={formatNumber(summary.cancelled)} icon="x" tone="treatment" />
            </div>

            <form
                onSubmit={handleSubmit}
                className="mb-4 grid grid-cols-1 gap-3 rounded-xl border border-slate-200 bg-white p-3.5 md:grid-cols-12 md:items-end"
            >
                <div className="md:col-span-4">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Cari Pasien / No. Kunjungan</label>
                    <Input
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                        placeholder="Nama, kode PL, atau no. kunjungan..."
                    />
                </div>
                <div className="md:col-span-2">
                    <SelectSearch
                        label="Status"
                        value={status}
                        onChange={setStatus}
                        options={[
                            { value: 'all', label: 'Semua Status' },
                            { value: 'waiting', label: 'Menunggu' },
                            { value: 'in_examination', label: 'Sedang Diperiksa' },
                            { value: 'completed', label: 'Selesai' },
                            { value: 'cancelled', label: 'Dibatalkan' },
                        ]}
                    />
                </div>
                <div className="md:col-span-2">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Dari Tanggal</label>
                    <input
                        type="date"
                        value={startDate}
                        onChange={(e) => setStartDate(e.target.value)}
                        className="h-9 w-full rounded-lg border border-slate-300 bg-white px-2.5 text-sm"
                    />
                </div>
                <div className="md:col-span-2">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Sampai Tanggal</label>
                    <input
                        type="date"
                        value={endDate}
                        onChange={(e) => setEndDate(e.target.value)}
                        className="h-9 w-full rounded-lg border border-slate-300 bg-white px-2.5 text-sm"
                    />
                </div>
                <div className="flex gap-2 md:col-span-2">
                    <Button type="submit" size="sm" className="h-9 flex-1">
                        <Icon name="search" size={14} />
                        Cari
                    </Button>
                    <Button type="button" variant="secondary" size="sm" className="h-9" onClick={handleReset}>
                        Reset
                    </Button>
                </div>
            </form>

            <DataTable
                caption="Riwayat pendaftaran pasien"
                columns={columns}
                rows={visits}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada riwayat pendaftaran"
                emptyDescription="Ubah filter tanggal atau kata kunci pencarian untuk melihat riwayat pendaftaran lainnya."
            />
        </AppShell>
    );
}
