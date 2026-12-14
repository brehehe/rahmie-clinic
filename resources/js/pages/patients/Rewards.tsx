import { Head, router } from '@inertiajs/react';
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

interface RewardLedgerRow {
    id: string;
    patientId: string;
    patientName: string;
    patientCode: string;
    entryType: string;
    amount: number;
    balanceAfter: number;
    notes: string | null;
    createdAt: string;
}

interface MemberSummaryRow {
    id: string;
    patientCode: string;
    name: string;
    memberPosition: string;
    rewardBalance: number;
}

interface RewardsPageProps {
    members: MemberSummaryRow[];
    rewardLedger: RewardLedgerRow[];
    redemptionPercent: string | null;
    rewardPolicy: { percent: string; maxPerInvoice: string } | null;
    summary: {
        memberCount: number;
        totalRewardBalance: number;
    };
    filters: { search: string | null; entryType: string | null };
}

const ENTRY_TYPE_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Jenis Mutasi' },
    { value: 'earn', label: 'Perolehan Saldo (Earn)' },
    { value: 'redeem', label: 'Pemakaian di Kasir (Redeem)' },
    { value: 'restore', label: 'Pengembalian Saldo dari Refund' },
    { value: 'adjustment', label: 'Penyesuaian (Adjustment)' },
    { value: 'reversal', label: 'Koreksi / Refund (Reversal)' },
    { value: 'clawback', label: 'Koreksi reward karena refund' },
];

export default function PatientsRewards({
    members,
    rewardLedger,
    rewardPolicy,
    redemptionPercent,
    summary,
    filters,
}: RewardsPageProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [entryType, setEntryType] = useState(filters.entryType ?? 'all');

    const applyFilter = (nextSearch: string, nextType: string) => {
        router.get(
            '/patients/rewards',
            { search: nextSearch || undefined, entry_type: nextType === 'all' ? undefined : nextType },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, entryType);
    };

    const columns: ColumnDef<RewardLedgerRow>[] = [
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="font-mono text-xs">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'patientName',
            header: 'Anggota',
            render: (r) => `${r.patientName} (${r.patientCode})`,
        },
        {
            key: 'entryType',
            header: 'Jenis Mutasi',
            render: (r) => (
                <StatusBadge
                    label={ENTRY_TYPE_OPTIONS.find((option) => option.value === r.entryType)?.label ?? r.entryType}
                    tone={r.entryType === 'earn' ? 'success' : r.entryType === 'redeem' ? 'info' : 'warning'}
                />
            ),
        },
        {
            key: 'amount',
            header: 'Nominal',
            align: 'right',
            render: (r) => <span className="font-semibold tabular-nums">{formatRupiah(r.amount)}</span>,
        },
        {
            key: 'balanceAfter',
            header: 'Saldo Akhir',
            align: 'right',
            render: (r) => <span className="tabular-nums">{formatRupiah(r.balanceAfter)}</span>,
        },
        { key: 'notes', header: 'Keterangan', render: (r) => r.notes ?? '—' },
    ];

    return (
        <AppShell>
            <Head title="Saldo Anggota & Reward — Rahmie Clinic" />

            <PageHeader
                title="Saldo Anggota / Reward Rekomendasi"
                description="Pantau perolehan, pemakaian, dan pengembalian saldo anggota."
            />

            <div className="mb-5 rounded-xl border border-slate-200 bg-slate-50 px-4 py-3 text-sm text-slate-700">
                {rewardPolicy
                    ? `Reward perekomendasi ${rewardPolicy.percent}% dari bagian transaksi lunas di luar pembayaran saldo anggota, maksimal ${formatRupiah(Number(rewardPolicy.maxPerInvoice))} per tagihan.`
                    : 'Perolehan reward otomatis sedang nonaktif.'}{' '}
                {redemptionPercent
                    ? `Pemakaian saldo di kasir dibatasi ${redemptionPercent}% dari nilai akhir tagihan.`
                    : 'Pemakaian saldo di kasir sedang nonaktif.'}
            </div>

            <section className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard
                    label="Anggota Aktif"
                    value={formatNumber(summary.memberCount)}
                    periodLabel="Anggota, Keluarga, Reseller"
                    icon="users"
                    tone="info"
                />
                <StatCard
                    label="Total Saldo Reward Beredar"
                    value={formatRupiah(summary.totalRewardBalance)}
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Total Mutasi Tercatat"
                    value={formatNumber(rewardLedger.length)}
                    periodLabel="Log ledger reward"
                    icon="activity"
                    tone="treatment"
                />
            </section>

            {/* Filter Bar Khusus Saldo & Mutasi Reward */}
            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_260px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Anggota"
                    value={search}
                    onChange={setSearch}
                    placeholder="Cari nama anggota atau ID PL..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_entry_type"
                    label="Jenis Mutasi Reward"
                    value={entryType}
                    onChange={(v) => {
                        setEntryType(v);
                        applyFilter(search, v);
                    }}
                    options={ENTRY_TYPE_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            {members.length > 0 && (
                <div className="mb-5">
                    <DataTable<MemberSummaryRow>
                        caption="Ringkasan saldo reward per anggota"
                        columns={[
                            {
                                key: 'patientCode',
                                header: 'ID Pasien',
                                render: (m) => (
                                    <span className="font-mono text-xs font-semibold text-[var(--color-primary)]">
                                        {m.patientCode}
                                    </span>
                                ),
                            },
                            {
                                key: 'name',
                                header: 'Nama Anggota',
                                render: (m) => <span className="font-medium">{m.name}</span>,
                            },
                            {
                                key: 'memberPosition',
                                header: 'Posisi',
                                render: (m) => <StatusBadge label={m.memberPosition} tone="primary" />,
                            },
                            {
                                key: 'rewardBalance',
                                header: 'Saldo Reward Aktif',
                                align: 'right',
                                render: (m) => (
                                    <span className="font-bold text-[var(--color-primary)] tabular-nums">
                                        {formatRupiah(m.rewardBalance)}
                                    </span>
                                ),
                            },
                        ]}
                        rows={members}
                        getRowId={(m) => m.id}
                    />
                </div>
            )}

            <DataTable<RewardLedgerRow>
                caption="Riwayat mutasi saldo reward anggota (member_reward_ledger)"
                columns={columns}
                rows={rewardLedger}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada mutasi saldo reward"
                emptyDescription="Saldo reward anggota akan tercatat otomatis saat transaksi rekomendasi lunas di Kasir."
            />
        </AppShell>
    );
}
