import { Head, Link, router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { formatDateId, formatNumber, formatRupiah } from '@/lib/formatters';

interface PharmacyOrderRow {
    id: string;
    billNumber: string;
    customerName: string;
    customerPhone: string | null;
    saleType: string;
    grandTotal: number;
    handoverStatus: string;
    recommendedByName: string | null;
    createdAt: string;
}

interface PharmacyIndexProps {
    orders: PharmacyOrderRow[];
    summary: {
        waitingPayment: number;
        readyForPickup: number;
        handedOver: number;
        totalAmount: number;
    };
    branchName: string;
    filters: { search: string | null; status: string | null; saleType: string | null };
}

const STATUS_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'waiting_payment', label: 'Menunggu Bayar Kasir' },
    { value: 'ready_for_pickup', label: 'Lunas — Siap Diserahkan' },
    { value: 'handed_over', label: 'Sudah Diserahkan' },
];

const TYPE_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Jenis Order' },
    { value: 'prescription', label: 'Resep Dokter (BP-01)' },
    { value: 'direct', label: 'Penjualan Langsung (BP-02)' },
];

export default function PharmacyIndex({ orders, summary, branchName, filters }: PharmacyIndexProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');
    const [saleType, setSaleType] = useState(filters.saleType ?? 'all');

    const applyFilter = (nextSearch: string, nextStatus: string, nextType: string) => {
        router.get(
            '/pharmacy/orders',
            {
                search: nextSearch || undefined,
                status: nextStatus === 'all' ? undefined : nextStatus,
                sale_type: nextType === 'all' ? undefined : nextType,
            },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, status, saleType);
    };

    const columns: ColumnDef<PharmacyOrderRow>[] = [
        {
            key: 'billNumber',
            header: 'No. Bill (APK)',
            render: (r) => (
                <span className="font-mono text-xs font-semibold text-[var(--color-primary)]">{r.billNumber}</span>
            ),
        },
        {
            key: 'customerName',
            header: 'Pelanggan / Pasien',
            render: (r) => (
                <div className="text-xs">
                    <p className="font-medium text-[var(--color-text)]">{r.customerName}</p>
                    <p className="text-[var(--color-text-muted)]">{r.customerPhone ?? '—'}</p>
                </div>
            ),
        },
        {
            key: 'saleType',
            header: 'Jenis',
            render: (r) => (r.saleType === 'direct' ? 'Penjualan Langsung' : 'Resep Dokter'),
        },
        {
            key: 'recommendedByName',
            header: 'Rekomendasi',
            render: (r) => r.recommendedByName ?? '—',
        },
        {
            key: 'grandTotal',
            header: 'Total',
            align: 'right',
            render: (r) => <Money amount={r.grandTotal} />,
        },
        {
            key: 'handoverStatus',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={
                        r.handoverStatus === 'handed_over'
                            ? 'Sudah Diserahkan'
                            : r.handoverStatus === 'ready_for_pickup'
                              ? 'Siap Diserahkan'
                              : 'Menunggu Bayar'
                    }
                    tone={
                        r.handoverStatus === 'handed_over'
                            ? 'success'
                            : r.handoverStatus === 'ready_for_pickup'
                              ? 'primary'
                              : 'warning'
                    }
                />
            ),
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex items-center justify-end gap-2">
                    <Link
                        href={`/pharmacy/orders/${r.id}`}
                        className="inline-flex items-center gap-1 rounded-[var(--radius-control)] border border-[var(--color-border)] px-2.5 py-1 text-xs font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)]"
                    >
                        Detail
                    </Link>
                    {r.handoverStatus === 'waiting_payment' && (
                        <Link
                            href={`/pharmacy/orders/${r.id}/edit`}
                            className="inline-flex items-center gap-1 rounded-[var(--radius-control)] border border-[var(--color-border)] px-2.5 py-1 text-xs font-medium text-[var(--color-primary)] hover:bg-[var(--color-surface-muted)]"
                        >
                            Edit
                        </Link>
                    )}
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Antrean Resep & Order Apotek — Rahmie Clinic" />

            <PageHeader
                title="Antrean Resep & Order Apotek"
                description={`Verifikasi resep dokter dan pantau status pembayaran tagihan apotek — ${branchName}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2 xl:flex-nowrap">
                        <Link
                            href="/pharmacy/direct-sales"
                            className="inline-flex min-h-11 items-center gap-2 whitespace-nowrap rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] px-3.5 text-sm font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)] md:min-h-10"
                        >
                            <Icon name="shopping-bag" size={16} className="text-[var(--color-primary)]" />
                            <span>Penjualan Langsung</span>
                        </Link>
                        <Link
                            href="/pharmacy/handovers"
                            className="inline-flex min-h-11 items-center gap-2 whitespace-nowrap rounded-[var(--radius-control)] bg-[var(--color-primary)] px-3.5 text-sm font-semibold text-white hover:bg-[var(--color-primary-hover)] md:min-h-10"
                        >
                            <Icon name="check-circle" size={16} />
                            <span>Penyerahan Barang</span>
                        </Link>
                    </div>
                }
            />

            <section className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard
                    label="Menunggu Bayar"
                    value={formatNumber(summary.waitingPayment)}
                    periodLabel="Di Kasir"
                    icon="credit-card"
                    tone="warning"
                />
                <StatCard
                    label="Siap Diserahkan"
                    value={formatNumber(summary.readyForPickup)}
                    periodLabel="Sudah lunas"
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Sudah Diserahkan"
                    value={formatNumber(summary.handedOver)}
                    periodLabel="Tuntas"
                    icon="pill"
                    tone="info"
                />
                <StatCard
                    label="Total Nilai Order"
                    value={formatRupiah(summary.totalAmount)}
                    periodLabel="Cabang terpilih"
                    icon="wallet"
                    tone="treatment"
                />
            </section>

            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_200px_220px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Order Apotek"
                    value={search}
                    onChange={setSearch}
                    placeholder="Cari No. Bill (APK-...), nama, atau HP..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_sale_type"
                    label="Jenis Order"
                    value={saleType}
                    onChange={(v) => {
                        setSaleType(v);
                        applyFilter(search, status, v);
                    }}
                    options={TYPE_OPTIONS}
                />
                <SelectSearch
                    id="filter_handover_status"
                    label="Status"
                    value={status}
                    onChange={(v) => {
                        setStatus(v);
                        applyFilter(search, v, saleType);
                    }}
                    options={STATUS_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<PharmacyOrderRow>
                caption="Daftar order resep dan apotek"
                columns={columns}
                rows={orders}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada order apotek"
                emptyDescription="Order akan muncul dari resep dokter atau penjualan langsung apotek."
            />
        </AppShell>
    );
}
