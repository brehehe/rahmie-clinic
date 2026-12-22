import { Head, Link, router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { formatDateId, formatNumber, formatRupiah } from '@/lib/formatters';

interface CommissionRow {
    id: string;
    employeeName: string;
    sourceType: string;
    referenceNumber: string;
    baseAmount: number;
    commissionRate: number;
    commissionAmount: number;
    status: string;
    notes: string | null;
    createdAt: string;
}

interface CommissionsProps {
    commissions: CommissionRow[];
    summary: {
        totalEarned: number;
        totalReversed: number;
        totalRecords: number;
    };
    filters: { search: string | null; status: string | null };
}

const COMMISSION_STATUS_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'earned', label: 'Earned (Valid)' },
    { value: 'paid', label: 'Paid (Sudah Dibayar)' },
    { value: 'reversed', label: 'Reversed (Clawback Refund)' },
];

export default function TreatmentsCommissions({ commissions, summary, filters }: CommissionsProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [statusFilter, setStatusFilter] = useState(filters.status ?? 'all');

    const applyFilter = (nextSearch: string, nextStatus: string) => {
        router.get(
            '/treatments/commissions',
            { search: nextSearch || undefined, status: nextStatus === 'all' ? undefined : nextStatus },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, statusFilter);
    };

    const columns: ColumnDef<CommissionRow>[] = [
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (c) => <span className="font-mono text-xs">{formatDateId(c.createdAt)}</span>,
        },
        {
            key: 'employeeName',
            header: 'Karyawan',
            render: (c) => <span className="font-medium">{c.employeeName}</span>,
        },
        {
            key: 'referenceNumber',
            header: 'Referensi & Sumber',
            render: (c) => (
                <div className="text-xs">
                    <p className="font-mono font-semibold">{c.referenceNumber}</p>
                    <p className="text-[var(--color-text-muted)]">{c.sourceType}</p>
                </div>
            ),
        },
        {
            key: 'baseAmount',
            header: 'Nilai Dasar',
            align: 'right',
            render: (c) => <span className="tabular-nums">{formatRupiah(c.baseAmount)}</span>,
        },
        {
            key: 'commissionAmount',
            header: 'Komisi',
            align: 'right',
            render: (c) => (
                <span className="font-bold text-[var(--color-primary)] tabular-nums">
                    {formatRupiah(c.commissionAmount)} ({c.commissionRate}%)
                </span>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (c) => (
                <StatusBadge
                    label={c.status}
                    tone={c.status === 'reversed' ? 'danger' : c.status === 'paid' ? 'info' : 'success'}
                />
            ),
        },
        { key: 'notes', header: 'Catatan', render: (c) => c.notes ?? '—' },
    ];

    return (
        <AppShell>
            <Head title="Komisi Tindakan & Rekomendasi — Rahmie Clinic" />

            <PageHeader
                title="Komisi Tindakan & Rekomendasi Produk"
                description="Rekap komisi pelaksanaan tindakan dan rekomendasi produk oleh Dokter, Perawat, dan Beauty Therapist."
                actions={
                    <Link href="/treatments/master">
                        <Button type="button" variant="outline" size="sm">
                            Atur Persentase Komisi di Master Tindakan
                        </Button>
                    </Link>
                }
            />

            <section className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard
                    label="Total Komisi Valid"
                    value={formatRupiah(summary.totalEarned)}
                    periodLabel="Earned & Paid"
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Total Clawback (Reversed)"
                    value={formatRupiah(summary.totalReversed)}
                    periodLabel="Akibat refund / void"
                    icon="alert-triangle"
                    tone="warning"
                />
                <StatCard
                    label="Total Catatan Komisi"
                    value={formatNumber(summary.totalRecords)}
                    periodLabel="Cabang terpilih"
                    icon="activity"
                    tone="info"
                />
            </section>

            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Karyawan / Referensi"
                    value={search}
                    onChange={setSearch}
                    placeholder="Ketik nama perawat/therapist atau No. Order..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_commission_status"
                    label="Status Komisi"
                    value={statusFilter}
                    onChange={(v) => {
                        setStatusFilter(v);
                        applyFilter(search, v);
                    }}
                    options={COMMISSION_STATUS_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<CommissionRow>
                caption="Daftar komisi tindakan dan rekomendasi produk"
                columns={columns}
                rows={commissions}
                getRowId={(c) => c.id}
                emptyTitle="Belum ada data komisi"
                emptyDescription="Komisi akan tercatat otomatis saat tindakan diselesaikan atau penjualan produk rekomendasi lunas di Kasir."
            />
        </AppShell>
    );
}
