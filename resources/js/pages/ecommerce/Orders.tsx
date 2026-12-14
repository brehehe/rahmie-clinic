import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface OnlineOrderRow {
    id: string;
    orderNumber: string;
    customerName: string;
    customerPhone: string;
    grandTotal: number;
    paymentStatus: string;
    fulfillmentStatus: string;
    trackingNumber: string | null;
    createdAt: string;
}

interface Summary {
    totalCount: number;
    pendingPaymentCount: number;
    packingOrPendingCount: number;
    totalRevenue: number;
}

export default function EcommerceOrders({
    orders,
    summary,
    filters,
}: {
    orders: OnlineOrderRow[];
    summary: Summary;
    filters: { payment_status?: string | null; fulfillment_status?: string | null; search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [paymentStatus, setPaymentStatus] = useState(filters.payment_status ?? 'all');
    const [fulfillmentStatus, setFulfillmentStatus] = useState(filters.fulfillment_status ?? 'all');

    const applyFilter = (nextPay: string, nextFul: string, nextSearch: string) => {
        router.get(
            '/ecommerce/orders',
            {
                payment_status: nextPay !== 'all' ? nextPay : undefined,
                fulfillment_status: nextFul !== 'all' ? nextFul : undefined,
                search: nextSearch.trim() || undefined,
            },
            { preserveState: true, replace: true },
        );
    };

    const columns: ColumnDef<OnlineOrderRow>[] = [
        {
            key: 'orderNumber',
            header: 'No. Order',
            render: (r) => (
                <Link
                    href={`/ecommerce/orders/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.orderNumber}
                </Link>
            ),
        },
        {
            key: 'customerName',
            header: 'Pelanggan',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.customerName}</div>
                    <div className="text-xs text-slate-500">{r.customerPhone}</div>
                </div>
            ),
        },
        {
            key: 'paymentStatus',
            header: 'Pembayaran',
            render: (r) => (
                <StatusBadge
                    label={r.paymentStatus === 'paid' ? 'Lunas' : r.paymentStatus === 'cancelled' ? 'Batal' : 'Pending'}
                    tone={
                        r.paymentStatus === 'paid' ? 'success' : r.paymentStatus === 'cancelled' ? 'danger' : 'warning'
                    }
                />
            ),
        },
        {
            key: 'fulfillmentStatus',
            header: 'Pengiriman',
            render: (r) => (
                <div className="text-xs">
                    <StatusBadge
                        label={
                            r.fulfillmentStatus === 'delivered'
                                ? 'Selesai'
                                : r.fulfillmentStatus === 'shipped'
                                  ? 'Dikirim'
                                  : r.fulfillmentStatus === 'packing'
                                    ? 'Dikemas'
                                    : 'Menunggu'
                        }
                        tone={r.fulfillmentStatus === 'delivered' ? 'success' : 'info'}
                    />
                    {r.trackingNumber && (
                        <div className="mt-0.5 font-mono text-slate-500">Resi: {r.trackingNumber}</div>
                    )}
                </div>
            ),
        },
        { key: 'grandTotal', header: 'Total', align: 'right', render: (r) => <Money amount={r.grandTotal} /> },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Link href={`/ecommerce/orders/${r.id}`}>
                    <Button type="button" size="sm" variant="secondary">
                        Detail &amp; Proses
                    </Button>
                </Link>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Katalog & Order Online — Rahmie Clinic" />
            <PageHeader
                title="Katalog & Order Online"
                description="Kelola pesanan online pelanggan, konfirmasi pembayaran, pengemasan, dan nomor resi."
                actions={
                    <Link href="/ecommerce/orders/create">
                        <Button type="button">
                            <Icon name="plus" size={16} />
                            Buat Order Online
                        </Button>
                    </Link>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard label="Total Order" value={formatNumber(summary.totalCount)} icon="shopping-bag" />
                <StatCard
                    label="Menunggu Pembayaran"
                    value={formatNumber(summary.pendingPaymentCount)}
                    icon="calendar"
                    tone="warning"
                />
                <StatCard
                    label="Perlu Diproses / Dikemas"
                    value={formatNumber(summary.packingOrPendingCount)}
                    icon="package"
                    tone="info"
                />
                <StatCard
                    label="Pembayaran Tercatat Manual"
                    value={`Rp ${formatNumber(summary.totalRevenue)}`}
                    icon="wallet"
                    tone="primary"
                />
            </div>

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    applyFilter(paymentStatus, fulfillmentStatus, search);
                }}
                className="mb-4 flex flex-wrap items-center gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="min-w-[200px] flex-1">
                    <Input
                        placeholder="Cari no. order, nama, atau no. HP pelanggan..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </div>
                <div className="w-40">
                    <SelectSearch
                        label=""
                        value={paymentStatus}
                        onChange={(v) => {
                            setPaymentStatus(v);
                            applyFilter(v, fulfillmentStatus, search);
                        }}
                        options={[
                            { value: 'all', label: 'Semua Bayar' },
                            { value: 'pending', label: 'Pending' },
                            { value: 'paid', label: 'Lunas' },
                            { value: 'cancelled', label: 'Batal' },
                        ]}
                    />
                </div>
                <div className="w-40">
                    <SelectSearch
                        label=""
                        value={fulfillmentStatus}
                        onChange={(v) => {
                            setFulfillmentStatus(v);
                            applyFilter(paymentStatus, v, search);
                        }}
                        options={[
                            { value: 'all', label: 'Semua Kirim' },
                            { value: 'pending', label: 'Menunggu' },
                            { value: 'packing', label: 'Dikemas' },
                            { value: 'shipped', label: 'Dikirim' },
                            { value: 'delivered', label: 'Selesai' },
                        ]}
                    />
                </div>
                <Button type="submit" variant="secondary">
                    <Icon name="search" size={15} />
                    Cari
                </Button>
            </form>

            <DataTable
                caption="Daftar Order Online Ecommerce"
                columns={columns}
                rows={orders}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada order online"
                emptyDescription="Klik '+ Buat Order Online' untuk mencatat pesanan baru."
            />
        </AppShell>
    );
}
