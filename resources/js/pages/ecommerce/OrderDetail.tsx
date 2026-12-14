import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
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

interface OnlineOrderItemRow {
    id: string;
    productName: string;
    qty: number;
    unitPrice: number;
    subtotal: number;
}

export default function OnlineOrderDetailView({
    order,
    items,
}: {
    order: OnlineOrderRow;
    items: OnlineOrderItemRow[];
}) {
    const [paymentStatus, setPaymentStatus] = useState(order.paymentStatus);
    const [fulfillmentStatus, setFulfillmentStatus] = useState(order.fulfillmentStatus);
    const [trackingNumber, setTrackingNumber] = useState(order.trackingNumber ?? '');
    const [submitting, setSubmitting] = useState(false);

    const fulfillmentSteps = ['pending', 'packing', 'shipped', 'delivered'];
    const currentStep = fulfillmentSteps.indexOf(order.fulfillmentStatus);
    const canSave =
        (fulfillmentStatus === 'pending' || paymentStatus === 'paid') &&
        (!['shipped', 'delivered'].includes(fulfillmentStatus) || Boolean(trackingNumber.trim())) &&
        (paymentStatus !== 'cancelled' || !trackingNumber.trim());

    const handleUpdate = (e: React.FormEvent) => {
        e.preventDefault();
        if (!canSave) return;
        setSubmitting(true);
        router.post(
            `/ecommerce/orders/${order.id}/status`,
            {
                payment_status: paymentStatus,
                fulfillment_status: fulfillmentStatus,
                tracking_number: trackingNumber.trim() || null,
            },
            {
                onSuccess: () => toast.success('Status order online diperbarui.'),
                onError: () => toast.error('Gagal memperbarui status order.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<OnlineOrderItemRow>[] = [
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        { key: 'qty', header: 'Qty', align: 'right', render: (r) => formatNumber(r.qty) },
        { key: 'unitPrice', header: 'Harga', align: 'right', render: (r) => <Money amount={r.unitPrice} /> },
        { key: 'subtotal', header: 'Subtotal', align: 'right', render: (r) => <Money amount={r.subtotal} /> },
    ];

    return (
        <AppShell>
            <Head title={`Order ${order.orderNumber} — Rahmie Clinic`} />
            <PageHeader
                title={`Order Online ${order.orderNumber}`}
                description={`Pelanggan: ${order.customerName} (${order.customerPhone}) · ${formatDateId(order.createdAt)}`}
                actions={
                    <Link href="/ecommerce/orders">
                        <Button type="button" variant="secondary">
                            ← Daftar Order Online
                        </Button>
                    </Link>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-4">
                <div>
                    <div className="text-xs text-slate-500">Status Pembayaran</div>
                    <div className="mt-1">
                        <StatusBadge
                            label={
                                order.paymentStatus === 'paid'
                                    ? 'Lunas'
                                    : order.paymentStatus === 'cancelled'
                                      ? 'Batal'
                                      : 'Pending'
                            }
                            tone={
                                order.paymentStatus === 'paid'
                                    ? 'success'
                                    : order.paymentStatus === 'cancelled'
                                      ? 'danger'
                                      : 'warning'
                            }
                        />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Status Pengiriman</div>
                    <div className="mt-1">
                        <StatusBadge label={order.fulfillmentStatus} tone="info" />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">No. Resi</div>
                    <div className="mt-1 font-mono text-sm font-semibold">{order.trackingNumber ?? '—'}</div>
                </div>
                <div className="sm:text-right">
                    <div className="text-xs text-slate-500">Grand Total</div>
                    <div className="mt-1 text-lg font-bold text-teal-700">
                        <Money amount={order.grandTotal} />
                    </div>
                </div>
            </div>

            <form
                onSubmit={handleUpdate}
                className="mb-5 grid grid-cols-1 gap-3 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-12 sm:items-end"
            >
                <div className="sm:col-span-3">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Pembayaran Tercatat Manual</label>
                    <select
                        value={paymentStatus}
                        onChange={(e) => {
                            setPaymentStatus(e.target.value);
                            if (e.target.value !== 'paid') setFulfillmentStatus(order.fulfillmentStatus);
                        }}
                        disabled={order.paymentStatus !== 'pending'}
                        className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                    >
                        <option value="pending">Pending</option>
                        <option value="paid">Lunas (Paid)</option>
                        <option value="cancelled">Dibatalkan</option>
                    </select>
                </div>
                <div className="sm:col-span-3">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Status Pengiriman</label>
                    <select
                        value={fulfillmentStatus}
                        onChange={(e) => setFulfillmentStatus(e.target.value)}
                        disabled={paymentStatus !== 'paid'}
                        className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                    >
                        <option value="pending" disabled={currentStep !== 0}>
                            Menunggu
                        </option>
                        <option value="packing" disabled={currentStep === -1 || 1 < currentStep || 1 > currentStep + 1}>
                            Dikemas (Packing)
                        </option>
                        <option value="shipped" disabled={currentStep === -1 || 2 < currentStep || 2 > currentStep + 1}>
                            Dikirim (Shipped)
                        </option>
                        <option
                            value="delivered"
                            disabled={currentStep === -1 || 3 < currentStep || 3 > currentStep + 1}
                        >
                            Diterima (Delivered)
                        </option>
                    </select>
                </div>
                <div className="sm:col-span-4">
                    <label className="mb-1 block text-xs font-medium text-slate-700">No. Resi Pengiriman</label>
                    <Input
                        value={trackingNumber}
                        onChange={(e) => setTrackingNumber(e.target.value)}
                        placeholder="JNE / JNT / SiCepat..."
                    />
                </div>
                <div className="sm:col-span-2">
                    <Button type="submit" className="w-full" disabled={submitting || !canSave}>
                        {submitting ? 'Menyimpan...' : 'Update Status'}
                    </Button>
                </div>
            </form>

            <DataTable
                caption="Rincian Item Pesanan Online"
                columns={columns}
                rows={items}
                getRowId={(r) => r.id}
                emptyTitle="Tidak ada rincian item"
                emptyDescription="Order ini belum memiliki item."
            />
        </AppShell>
    );
}
