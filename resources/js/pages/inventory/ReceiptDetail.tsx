import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { formatDateId, formatNumber } from '@/lib/formatters';

import type { SharedProps } from '@/types';

interface ReceiptDetail {
    id: string;
    documentNumber: string;
    poId: string | null;
    poNumber: string | null;
    warehouseName: string;
    supplierName: string;
    deliveryNoteNo: string | null;
    status: string;
    receivedByName: string;
    receivedAt: string;
    approvedByName?: string | null;
    approvedAt?: string | null;
}

interface MovementRow {
    id: string;
    sku: string;
    productName: string;
    qtyDelta: number;
    balanceAfter: number;
}

interface ReceiptItemRow {
    id: string;
    sku: string;
    productName: string;
    unit: string;
    qtyOrdered: number;
    qtyReceived: number;
    qtyDamaged: number;
    batchNumber: string | null;
    expiredDate: string | null;
}

const RECEIPT_STATUS: Record<string, { label: string; tone: 'warning' | 'success' | 'danger' }> = {
    pending: { label: 'Menunggu Approval', tone: 'warning' },
    approved: { label: 'Disetujui (Masuk Stok)', tone: 'success' },
    rejected: { label: 'Ditolak', tone: 'danger' },
};

export default function ReceiptDetailView({
    receipt,
    items = [],
    movements,
}: {
    receipt: ReceiptDetail;
    items?: ReceiptItemRow[];
    movements: MovementRow[];
}) {
    const permissions = usePage<SharedProps>().props.auth?.permissions ?? [];
    const [processing, setProcessing] = useState(false);
    const isPending = receipt.status === 'pending';
    const st = RECEIPT_STATUS[receipt.status] ?? { label: receipt.status, tone: 'warning' as const };

    const handleApprove = () => {
        setProcessing(true);
        router.post(
            `/inventory/receipts/${receipt.id}/approve`,
            {},
            {
                onSuccess: () => toast.success('Penerimaan disetujui! Barang otomatis masuk ke stok gudang.'),
                onError: () => toast.error('Gagal menyetujui penerimaan.'),
                onFinish: () => setProcessing(false),
            },
        );
    };

    const handleReject = () => {
        setProcessing(true);
        router.post(
            `/inventory/receipts/${receipt.id}/reject`,
            {},
            {
                onSuccess: () => toast.success('Dokumen penerimaan ditolak.'),
                onError: () => toast.error('Gagal menolak dokumen penerimaan.'),
                onFinish: () => setProcessing(false),
            },
        );
    };

    const itemColumns: ColumnDef<ReceiptItemRow>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        {
            key: 'qtyOrdered',
            header: 'Qty PO',
            align: 'right',
            render: (r) => formatNumber(r.qtyOrdered),
        },
        {
            key: 'qtyReceived',
            header: 'Diterima',
            align: 'right',
            render: (r) => <strong className="text-emerald-700">{formatNumber(r.qtyReceived)}</strong>,
        },
        {
            key: 'qtyDamaged',
            header: 'Rusak (Karantina)',
            align: 'right',
            render: (r) =>
                r.qtyDamaged > 0 ? <strong className="text-rose-600">{formatNumber(r.qtyDamaged)}</strong> : '—',
        },
        {
            key: 'batchNumber',
            header: 'Batch / Exp',
            render: (r) => (
                <span className="text-xs text-slate-600">
                    {r.batchNumber ?? '—'} {r.expiredDate ? `• Exp: ${r.expiredDate}` : ''}
                </span>
            ),
        },
    ];

    const columns: ColumnDef<MovementRow>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        {
            key: 'qtyDelta',
            header: isPending ? 'Qty Akan Diterima' : 'Qty Diterima',
            align: 'right',
            render: (r) => <strong className="text-emerald-700">+{formatNumber(r.qtyDelta)}</strong>,
        },
        {
            key: 'balanceAfter',
            header: isPending ? 'Estimasi Saldo Setelah Approve' : 'Saldo Akhir Gudang',
            align: 'right',
            render: (r) => formatNumber(r.balanceAfter),
        },
    ];

    return (
        <AppShell>
            <Head title={`Detail ${receipt.documentNumber} — Rahmie Clinic`} />
            <PageHeader
                title={`Penerimaan Barang ${receipt.documentNumber}`}
                description={`Supplier: ${receipt.supplierName} · Gudang: ${receipt.warehouseName}`}
                actions={
                    <div className="flex flex-wrap gap-2">
                        <Link href="/inventory/receipts">
                            <Button type="button" variant="secondary">
                                ← Daftar LPB
                            </Button>
                        </Link>
                        {receipt.poId && (
                            <Link href={`/inventory/purchases/${receipt.poId}`}>
                                <Button type="button" variant="outline">
                                    Lihat PO ({receipt.poNumber})
                                </Button>
                            </Link>
                        )}
                        {isPending && permissions.includes('inventory.receive') && (
                            <>
                                <Button type="button" variant="danger" disabled={processing} onClick={handleReject}>
                                    Tolak
                                </Button>
                                <Button type="button" disabled={processing} onClick={handleApprove}>
                                    <Icon name="check-circle" size={16} />
                                    {processing ? 'Memproses...' : 'Approve & Masukkan ke Stok'}
                                </Button>
                            </>
                        )}
                    </div>
                }
            />

            {isPending && (
                <div className="mb-4 rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-900">
                    <strong>Menunggu Approval:</strong> Stok gudang dan riwayat Stok Masuk diperbarui setelah petugas
                    penerimaan menyetujui dokumen.
                </div>
            )}

            <div className="mb-5 grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-4">
                <div>
                    <div className="text-xs text-slate-500">Status Dokumen</div>
                    <div className="mt-1">
                        <StatusBadge label={st.label} tone={st.tone} />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">No. Surat Jalan</div>
                    <div className="mt-1 font-semibold">{receipt.deliveryNoteNo ?? '—'}</div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Dibuat Oleh</div>
                    <div className="mt-1 font-semibold">{receipt.receivedByName}</div>
                    <div className="text-xs text-slate-500">{formatDateId(receipt.receivedAt)}</div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">
                        {receipt.status === 'rejected' ? 'Ditolak Oleh' : 'Disetujui Oleh'}
                    </div>
                    <div className="mt-1 font-semibold">{receipt.approvedByName ?? '—'}</div>
                    {receipt.approvedAt && (
                        <div className="text-xs text-slate-500">{formatDateId(receipt.approvedAt)}</div>
                    )}
                </div>
            </div>

            {items.length > 0 && (
                <div className="mb-5">
                    <DataTable
                        caption="Rincian item penerimaan"
                        columns={itemColumns}
                        rows={items}
                        getRowId={(r) => r.id}
                        emptyTitle="Belum ada item"
                        emptyDescription="Tidak ada item pada dokumen ini."
                    />
                </div>
            )}

            <DataTable
                caption={isPending ? 'Rincian item yang akan diterima' : 'Daftar item diterima'}
                columns={columns}
                rows={movements}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada item"
                emptyDescription="Tidak ada item terkait dokumen ini."
            />
        </AppShell>
    );
}
