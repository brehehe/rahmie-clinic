import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { formatDateId, formatNumber } from '@/lib/formatters';
import { downloadPurchaseOrderPdf } from '@/lib/pdf-export';

import type { SharedProps } from '@/types';

interface PurchaseItem {
    id: string;
    sku: string;
    productName: string;
    unit: string;
    qty: number;
    unitCost: number;
    discountAmount: number;
    subtotal: number;
    batchNumber: string | null;
    expiredDate: string | null;
}

interface PurchaseDetail {
    id: string;
    poNumber: string;
    warehouseName: string;
    supplierName: string;
    supplierPhone: string | null;
    supplierAddress: string | null;
    status: string;
    subtotal: number;
    discountType: string;
    discountValue: number;
    discountAmount: number;
    taxPercent: number;
    taxAmount: number;
    shippingCost: number;
    totalAmount: number;
    paymentTerms: string | null;
    expectedDate: string | null;
    notes: string | null;
    orderedByName: string;
    createdAt: string;
    canEdit: boolean;
    canOrder: boolean;
    canCancel: boolean;
    items: PurchaseItem[];
    receipt: {
        id: string;
        documentNumber: string;
        status: string;
        deliveryNoteNo: string | null;
        receivedByName: string;
        receivedAt: string;
    } | null;
}

export default function PurchaseDetailView({ purchase }: { purchase: PurchaseDetail }) {
    const permissions = usePage<SharedProps>().props.auth?.permissions ?? [];
    const [processing, setProcessing] = useState(false);

    const handleOrder = () => {
        setProcessing(true);
        router.post(
            `/inventory/purchases/${purchase.id}/order`,
            {},
            {
                onSuccess: () => toast.success('PO dipesan & dikirim ke Penerimaan Barang (LPB) untuk approval.'),
                onError: () => toast.error('Gagal memesan PO.'),
                onFinish: () => setProcessing(false),
            },
        );
    };

    const handleCancel = () => {
        setProcessing(true);
        router.post(
            `/inventory/purchases/${purchase.id}/cancel`,
            {},
            {
                onSuccess: () => toast.success('PO berhasil dibatalkan.'),
                onError: () => toast.error('Gagal membatalkan PO.'),
                onFinish: () => setProcessing(false),
            },
        );
    };

    const columns: ColumnDef<PurchaseItem>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        { key: 'qty', header: 'Qty', align: 'right', render: (r) => `${formatNumber(r.qty)} ${r.unit}` },
        { key: 'unitCost', header: 'Harga Beli', align: 'right', render: (r) => <Money amount={r.unitCost} /> },
        {
            key: 'discountAmount',
            header: 'Diskon Item',
            align: 'right',
            render: (r) => (r.discountAmount > 0 ? <Money amount={r.discountAmount} /> : '—'),
        },
        {
            key: 'batchNumber',
            header: 'Batch / Exp',
            render: (r) =>
                r.batchNumber ? `${r.batchNumber}${r.expiredDate ? ` (${formatDateId(r.expiredDate)})` : ''}` : '—',
        },
        { key: 'subtotal', header: 'Subtotal', align: 'right', render: (r) => <Money amount={r.subtotal} /> },
    ];

    return (
        <AppShell>
            <Head title={`Detail ${purchase.poNumber} — Rahmie Clinic`} />

            <PageHeader
                title={`Purchase Order ${purchase.poNumber}`}
                description={`Supplier: ${purchase.supplierName} · Gudang: ${purchase.warehouseName}`}
                actions={
                    <div className="flex flex-wrap gap-2">
                        <Link href="/inventory/purchases">
                            <Button type="button" variant="secondary">
                                ← Daftar PO
                            </Button>
                        </Link>
                        <Button type="button" variant="outline" onClick={() => downloadPurchaseOrderPdf(purchase)}>
                            <Icon name="file-text" size={15} />
                            Download PDF PO
                        </Button>
                        {purchase.canEdit && permissions.includes('inventory.manage') && (
                            <Link href={`/inventory/purchases/${purchase.id}/edit`}>
                                <Button type="button" variant="outline">
                                    Edit PO
                                </Button>
                            </Link>
                        )}
                        {purchase.canCancel && permissions.includes('inventory.manage') && (
                            <Button type="button" variant="danger" disabled={processing} onClick={handleCancel}>
                                Batalkan PO
                            </Button>
                        )}
                        {purchase.canOrder && permissions.includes('inventory.transfer') && (
                            <Button type="button" disabled={processing} onClick={handleOrder}>
                                <Icon name="check-circle" size={16} />
                                {processing ? 'Memproses...' : 'Pesan PO (Kirim ke Penerimaan)'}
                            </Button>
                        )}
                    </div>
                }
            />

            {purchase.status === 'pending' && purchase.receipt && (
                <div className="mb-4 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-900">
                    <span>
                        PO ini sudah dipesan dan menunggu approval penerimaan barang di{' '}
                        <strong className="font-mono">{purchase.receipt.documentNumber}</strong>.
                    </span>
                    <Link href={`/inventory/receipts/${purchase.receipt.id}`}>
                        <Button type="button" size="sm">
                            Lihat LPB →
                        </Button>
                    </Link>
                </div>
            )}

            <div className="mb-5 grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-4">
                <div>
                    <div className="text-xs text-slate-500">Status PO</div>
                    <div className="mt-1">
                        <StatusBadge
                            label={
                                purchase.status === 'received'
                                    ? 'Diterima'
                                    : purchase.status === 'pending'
                                      ? 'Dipesan (Pending LPB)'
                                      : purchase.status === 'cancelled'
                                        ? 'Dibatalkan'
                                        : 'Draft'
                            }
                            tone={
                                purchase.status === 'received'
                                    ? 'success'
                                    : purchase.status === 'cancelled'
                                      ? 'danger'
                                      : purchase.status === 'pending'
                                        ? 'warning'
                                        : 'neutral'
                            }
                        />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Dibuat Oleh &amp; Termin</div>
                    <div className="mt-1 text-sm font-semibold">{purchase.orderedByName}</div>
                    <div className="text-xs text-slate-500">
                        {formatDateId(purchase.createdAt)} · {purchase.paymentTerms ?? 'Cash / COD'}
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Dokumen Penerimaan (LPB)</div>
                    {purchase.receipt ? (
                        <div className="mt-1 text-sm">
                            <Link
                                href={`/inventory/receipts/${purchase.receipt.id}`}
                                className="font-mono font-semibold text-teal-700 hover:underline"
                            >
                                {purchase.receipt.documentNumber}
                            </Link>
                            <div className="text-xs text-slate-500">
                                {purchase.receipt.receivedByName} · {formatDateId(purchase.receipt.receivedAt)}
                            </div>
                        </div>
                    ) : (
                        <div className="mt-1 text-sm text-slate-400">Belum dipesan / diterima</div>
                    )}
                </div>
                <div className="sm:text-right">
                    <div className="text-xs text-slate-500">Grand Total PO</div>
                    <div className="mt-1 text-lg font-bold text-teal-700">
                        <Money amount={purchase.totalAmount} />
                    </div>
                    {purchase.expectedDate && (
                        <div className="text-xs text-slate-500">Est. Kirim: {purchase.expectedDate}</div>
                    )}
                </div>
            </div>

            <DataTable
                caption="Rincian item Purchase Order"
                columns={columns}
                rows={purchase.items}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada item"
                emptyDescription="PO ini belum memiliki rincian item."
            />

            <div className="mt-5 grid grid-cols-1 gap-4 md:grid-cols-2">
                <div className="rounded-xl border border-slate-200 bg-white p-4">
                    <div className="text-xs font-semibold text-slate-500">Catatan PO</div>
                    <p className="mt-1.5 text-sm text-slate-700">{purchase.notes ?? 'Tidak ada catatan.'}</p>
                </div>
                <div className="space-y-1.5 rounded-xl border border-slate-200 bg-white p-4 text-sm">
                    <div className="flex justify-between text-slate-600">
                        <span>Subtotal Item</span>
                        <Money amount={purchase.subtotal} />
                    </div>
                    <div className="flex justify-between text-slate-600">
                        <span>Diskon PO</span>
                        <span className="text-rose-600">
                            - <Money amount={purchase.discountAmount} />
                        </span>
                    </div>
                    <div className="flex justify-between text-slate-600">
                        <span>PPN ({purchase.taxPercent}%)</span>
                        <Money amount={purchase.taxAmount} />
                    </div>
                    <div className="flex justify-between text-slate-600">
                        <span>Ongkos Kirim</span>
                        <Money amount={purchase.shippingCost} />
                    </div>
                    <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-bold text-slate-900">
                        <span>Grand Total PO</span>
                        <span className="text-teal-700">
                            <Money amount={purchase.totalAmount} />
                        </span>
                    </div>
                </div>
            </div>
        </AppShell>
    );
}
