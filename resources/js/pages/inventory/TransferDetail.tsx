import { Head, Link, router } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { PermissionGate } from '@/components/shared/permission-gate';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface TransferItem {
    id: string;
    sku: string;
    productName: string;
    unit: string;
    qtySent: number;
    qtyReceived: number;
}

interface TransferDetail {
    id: string;
    documentNumber: string;
    sourceWarehouseName: string;
    destinationWarehouseName: string;
    status: string;
    createdByName: string;
    createdAt: string;
    dispatchedAt: string | null;
    receivedAt: string | null;
    items: TransferItem[];
}

export default function TransferDetailView({ transfer }: { transfer: TransferDetail }) {
    const columns: ColumnDef<TransferItem>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        { key: 'qtySent', header: 'Qty Kirim', align: 'right', render: (r) => `${formatNumber(r.qtySent)} ${r.unit}` },
        {
            key: 'qtyReceived',
            header: 'Qty Diterima',
            align: 'right',
            render: (r) => `${formatNumber(r.qtyReceived)} ${r.unit}`,
        },
    ];

    return (
        <AppShell>
            <Head title={`Detail ${transfer.documentNumber} — Rahmie Clinic`} />
            <PageHeader
                title={`Mutasi Produk ${transfer.documentNumber}`}
                description={`${transfer.sourceWarehouseName} → ${transfer.destinationWarehouseName}`}
                actions={
                    <div className="flex gap-2">
                        <Link href="/inventory/mutations">
                            <Button type="button" variant="secondary">
                                ← Daftar Mutasi
                            </Button>
                        </Link>
                        {transfer.status === 'draft' && (
                            <PermissionGate permission="inventory.approve">
                                <Button onClick={() => router.post(`/inventory/transfers/${transfer.id}/approve`, {})}>
                                    Setujui
                                </Button>
                            </PermissionGate>
                        )}
                        {transfer.status === 'approved' && (
                            <PermissionGate permission="inventory.transfer">
                                <Button onClick={() => router.post(`/inventory/transfers/${transfer.id}/dispatch`, {})}>
                                    Kirim
                                </Button>
                            </PermissionGate>
                        )}
                        {transfer.status === 'dispatched' && (
                            <PermissionGate permission="inventory.receive">
                                <Button onClick={() => router.post(`/inventory/transfers/${transfer.id}/receive`, {})}>
                                    Terima Barang
                                </Button>
                            </PermissionGate>
                        )}
                    </div>
                }
            />
            <div className="mb-5 grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-3">
                <div>
                    <div className="text-xs text-slate-500">Status</div>
                    <div className="mt-1">
                        <StatusBadge
                            label={transfer.status}
                            tone={
                                transfer.status === 'received'
                                    ? 'success'
                                    : transfer.status === 'dispatched'
                                      ? 'info'
                                      : 'warning'
                            }
                        />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Dibuat Oleh</div>
                    <div className="mt-1 font-semibold">{transfer.createdByName}</div>
                    <div className="text-xs text-slate-400">{formatDateId(transfer.createdAt)}</div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Waktu Kirim / Terima</div>
                    <div className="mt-1 text-xs text-slate-600">
                        <div>Kirim: {transfer.dispatchedAt ? formatDateId(transfer.dispatchedAt) : '—'}</div>
                        <div>Terima: {transfer.receivedAt ? formatDateId(transfer.receivedAt) : '—'}</div>
                    </div>
                </div>
            </div>
            <DataTable
                caption="Rincian item mutasi"
                columns={columns}
                rows={transfer.items}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada item"
                emptyDescription="Dokumen mutasi ini belum memiliki item."
            />
        </AppShell>
    );
}
