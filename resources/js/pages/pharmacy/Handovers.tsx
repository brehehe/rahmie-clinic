import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { PermissionGate } from '@/components/shared/permission-gate';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface PharmacyOrderRow {
    id: string;
    billNumber: string;
    customerName: string;
    saleType: string;
    grandTotal: number;
    handoverStatus: string;
    createdAt: string;
}

interface HandoversProps {
    orders: PharmacyOrderRow[];
    summary: {
        waitingPayment: number;
        readyForPickup: number;
        handedOver: number;
    };
    branchName: string;
    filters: { search: string | null; status: string | null };
}

const HANDOVER_STATUS_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'ready_for_pickup', label: 'Siap Diserahkan (Lunas)' },
    { value: 'waiting_payment', label: 'Menunggu Bayar Kasir' },
    { value: 'handed_over', label: 'Sudah Diserahkan' },
];

export default function PharmacyHandovers({ orders, summary, branchName, filters }: HandoversProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');
    const [handoverTarget, setHandoverTarget] = useState<PharmacyOrderRow | null>(null);

    const form = useForm({
        received_by_name: '',
    });

    const applyFilter = (nextSearch: string, nextStatus: string) => {
        router.get(
            '/pharmacy/handovers',
            { search: nextSearch || undefined, status: nextStatus === 'all' ? undefined : nextStatus },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, status);
    };

    const confirmHandover = (e: FormEvent) => {
        e.preventDefault();
        if (!handoverTarget) return;
        form.post(`/pharmacy/orders/${handoverTarget.id}/handover`, {
            onSuccess: () => {
                setHandoverTarget(null);
                form.reset();
                toast.success('Barang diserahkan', 'Penyerahan obat/produk sudah tercatat dan stok terupdate.');
            },
            onError: () => {
                toast.error('Penyerahan ditolak', 'Pastikan tagihan sudah berstatus Lunas di Kasir.');
            },
        });
    };

    const columns: ColumnDef<PharmacyOrderRow>[] = [
        {
            key: 'billNumber',
            header: 'No. Bill',
            render: (r) => (
                <span className="font-mono text-xs font-semibold text-[var(--color-primary)]">{r.billNumber}</span>
            ),
        },
        { key: 'customerName', header: 'Pelanggan / Pasien', render: (r) => r.customerName },
        {
            key: 'saleType',
            header: 'Jenis',
            render: (r) => (r.saleType === 'direct' ? 'Penjualan Langsung' : 'Resep Dokter'),
        },
        {
            key: 'grandTotal',
            header: 'Total',
            align: 'right',
            render: (r) => <Money amount={r.grandTotal} />,
        },
        {
            key: 'handoverStatus',
            header: 'Status Pembayaran & Serah',
            render: (r) => (
                <StatusBadge
                    label={
                        r.handoverStatus === 'handed_over'
                            ? 'Sudah Diserahkan'
                            : r.handoverStatus === 'ready_for_pickup'
                              ? 'Lunas — Siap Serah'
                              : 'Belum Lunas (Diblokir)'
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
                    <PermissionGate permission="prescriptions.dispense">
                        <Link
                            href={`/pharmacy/handovers/${r.id}`}
                            className="inline-flex items-center gap-1 rounded-[var(--radius-control)] border border-[var(--color-border)] px-2.5 py-1 text-xs font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)]"
                        >
                            Detail
                        </Link>
                    </PermissionGate>
                    {r.handoverStatus === 'ready_for_pickup' ? (
                        <PermissionGate permission="prescriptions.dispense">
                            <Button
                                size="sm"
                                onClick={() => {
                                    form.setData('received_by_name', r.customerName);
                                    setHandoverTarget(r);
                                }}
                            >
                                Serahkan Barang
                            </Button>
                        </PermissionGate>
                    ) : (
                        <span className="text-xs text-[var(--color-text-muted)]">
                            {r.handoverStatus === 'waiting_payment' ? 'Wajib Lunas Kasir' : 'Selesai'}
                        </span>
                    )}
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Penyerahan Barang Apotek — Rahmie Clinic" />

            <PageHeader
                title="Penyerahan Barang Apotek"
                description={`Hard Gate: Apoteker hanya dapat menyerahkan obat/produk setelah pembayaran lunas di Kasir — ${branchName}`}
            />

            <section className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard
                    label="Siap Diserahkan (Lunas)"
                    value={formatNumber(summary.readyForPickup)}
                    periodLabel="Siap klik serah"
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Menunggu Bayar"
                    value={formatNumber(summary.waitingPayment)}
                    periodLabel="Diblokir sampai lunas"
                    icon="alert-triangle"
                    tone="warning"
                />
                <StatCard
                    label="Sudah Diserahkan"
                    value={formatNumber(summary.handedOver)}
                    periodLabel="Selesai"
                    icon="pill"
                    tone="info"
                />
            </section>

            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_260px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Penyerahan"
                    value={search}
                    onChange={setSearch}
                    placeholder="Cari No. Bill atau nama pelanggan..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_handover_only_status"
                    label="Status Penyerahan"
                    value={status}
                    onChange={(v) => {
                        setStatus(v);
                        applyFilter(search, v);
                    }}
                    options={HANDOVER_STATUS_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<PharmacyOrderRow>
                caption="Daftar penyerahan barang apotek"
                columns={columns}
                rows={orders}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data penyerahan"
                emptyDescription="Order apotek akan muncul di sini."
            />

            <Modal
                open={Boolean(handoverTarget)}
                onClose={() => setHandoverTarget(null)}
                title={`Konfirmasi Serah Barang — ${handoverTarget?.billNumber ?? ''}`}
                description="Pastikan fisik obat/skincare sesuai dengan tagihan lunas sebelum diserahkan."
                size="md"
            >
                {handoverTarget && (
                    <form onSubmit={confirmHandover} className="grid grid-cols-1 gap-4">
                        <TextField
                            name="received_by_name"
                            label="Nama Penerima Barang"
                            value={form.data.received_by_name}
                            onChange={(v) => form.setData('received_by_name', v)}
                            required
                        />
                        <FormActions
                            submitLabel="Konfirmasi Barang Diserahkan"
                            submitting={form.processing}
                            onCancel={() => setHandoverTarget(null)}
                        />
                    </form>
                )}
            </Modal>
        </AppShell>
    );
}
