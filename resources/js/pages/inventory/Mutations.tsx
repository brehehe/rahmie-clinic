import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { PermissionGate } from '@/components/shared/permission-gate';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface TransferRow {
    id: string;
    documentNumber: string;
    sourceWarehouseName: string;
    destinationWarehouseName: string;
    status: string;
    itemsCount: number;
    createdByName: string;
    createdAt: string;
}

interface WarehouseOption {
    id: string;
    name: string;
}

interface ProductOption {
    id: string;
    sku: string;
    name: string;
}

export default function InventoryMutations({
    transfers,
    warehouses,
    products,
}: {
    transfers: TransferRow[];
    warehouses: WarehouseOption[];
    products: ProductOption[];
}) {
    const [openCreate, setOpenCreate] = useState(false);
    const [sourceId, setSourceId] = useState(warehouses[0]?.id ?? '');
    const [destId, setDestId] = useState(warehouses[1]?.id ?? warehouses[0]?.id ?? '');
    const [lines, setLines] = useState<Array<{ product_id: string; qty_sent: number }>>([
        { product_id: products[0]?.id ?? '', qty_sent: 1 },
    ]);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!sourceId || !destId || sourceId === destId || lines.some((l) => !l.product_id || l.qty_sent <= 0)) {
            toast.error('Pilih gudang asal & tujuan yang berbeda serta item produk valid.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/inventory/transfers',
            {
                source_warehouse_id: sourceId,
                destination_warehouse_id: destId,
                items: lines,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Dokumen Mutasi (BKB) berhasil dibuat.');
                    setOpenCreate(false);
                },
                onError: () => toast.error('Gagal membuat mutasi stok.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<TransferRow>[] = [
        {
            key: 'documentNumber',
            header: 'No. Bukti (BKB)',
            render: (r) => (
                <Link
                    href={`/inventory/transfers/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.documentNumber}
                </Link>
            ),
        },
        { key: 'sourceWarehouseName', header: 'Gudang Asal', render: (r) => r.sourceWarehouseName },
        { key: 'destinationWarehouseName', header: 'Gudang Tujuan', render: (r) => r.destinationWarehouseName },
        { key: 'itemsCount', header: 'Item', align: 'right', render: (r) => formatNumber(r.itemsCount) },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status}
                    tone={r.status === 'received' ? 'success' : r.status === 'dispatched' ? 'info' : 'warning'}
                />
            ),
        },
        {
            key: 'createdAt',
            header: 'Dibuat',
            render: (r) => (
                <div className="text-xs text-slate-600">
                    <div>{r.createdByName}</div>
                    <div className="text-slate-400">{formatDateId(r.createdAt)}</div>
                </div>
            ),
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-2">
                    <Link href={`/inventory/transfers/${r.id}`}>
                        <Button size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    {(r.status === 'draft' || r.status === 'approved') && (
                        <PermissionGate permission="inventory.transfer">
                            <Button size="sm" onClick={() => router.post(`/inventory/transfers/${r.id}/dispatch`, {})}>
                                Kirim
                            </Button>
                        </PermissionGate>
                    )}
                    {r.status === 'dispatched' && (
                        <PermissionGate permission="inventory.receive">
                            <Button size="sm" onClick={() => router.post(`/inventory/transfers/${r.id}/receive`, {})}>
                                Terima Barang
                            </Button>
                        </PermissionGate>
                    )}
                </div>
            ),
        },
    ];

    const dispatchedCount = transfers.filter((t) => t.status === 'dispatched').length;
    const receivedCount = transfers.filter((t) => t.status === 'received').length;

    return (
        <AppShell>
            <Head title="Mutasi Produk — Rahmie Clinic" />
            <PageHeader
                title="Mutasi Produk (BKB)"
                description="Distribusi stok antar gudang dengan status in-transit terpisah."
                actions={
                    <Link href="/inventory/transfers/create">
                        <Button type="button">
                            <Icon name="plus" size={15} />
                            Buat Mutasi (BKB)
                        </Button>
                    </Link>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard label="Total Dokumen BKB" value={formatNumber(transfers.length)} icon="file-text" />
                <StatCard label="Sedang In-Transit" value={formatNumber(dispatchedCount)} tone="info" icon="package" />
                <StatCard
                    label="Sudah Diterima"
                    value={formatNumber(receivedCount)}
                    tone="primary"
                    icon="check-circle"
                />
            </div>

            <DataTable
                caption="Daftar mutasi produk"
                columns={columns}
                rows={transfers}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada mutasi produk"
                emptyDescription="Klik '+ Buat Mutasi (BKB)' untuk mengirim stok ke gudang cabang."
            />

            <Modal
                open={openCreate}
                onClose={() => setOpenCreate(false)}
                title="Buat Mutasi Produk Antar Gudang (BKB)"
                size="xl"
            >
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <SelectSearch
                            label="Gudang Asal *"
                            value={sourceId}
                            onChange={setSourceId}
                            options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                        />
                        <SelectSearch
                            label="Gudang Tujuan *"
                            value={destId}
                            onChange={setDestId}
                            options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                        />
                    </div>

                    <div className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3">
                        <div className="flex items-center justify-between">
                            <span className="text-xs font-semibold text-slate-700">Daftar Produk Dikirim</span>
                            <Button
                                type="button"
                                size="sm"
                                variant="secondary"
                                onClick={() =>
                                    setLines((prev) => [...prev, { product_id: products[0]?.id ?? '', qty_sent: 1 }])
                                }
                            >
                                + Tambah Item
                            </Button>
                        </div>
                        {lines.map((line, idx) => (
                            <div
                                key={idx}
                                className="grid grid-cols-1 gap-2 rounded-lg border border-slate-200 bg-white p-2.5 sm:grid-cols-12 sm:items-end"
                            >
                                <div className="sm:col-span-8">
                                    <SelectSearch
                                        label="Produk"
                                        value={line.product_id}
                                        onChange={(pid) =>
                                            setLines((prev) =>
                                                prev.map((r, i) => (i === idx ? { ...r, product_id: pid } : r)),
                                            )
                                        }
                                        options={products.map((p) => ({ value: p.id, label: `${p.sku} — ${p.name}` }))}
                                    />
                                </div>
                                <div className="sm:col-span-3">
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Qty Kirim</label>
                                    <input
                                        type="number"
                                        min={1}
                                        value={line.qty_sent}
                                        onChange={(e) =>
                                            setLines((prev) =>
                                                prev.map((r, i) =>
                                                    i === idx
                                                        ? { ...r, qty_sent: Math.max(1, Number(e.target.value) || 1) }
                                                        : r,
                                                ),
                                            )
                                        }
                                        className="h-9 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                    />
                                </div>
                                <div className="sm:col-span-1">
                                    {lines.length > 1 && (
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="danger"
                                            onClick={() => setLines((prev) => prev.filter((_, i) => i !== idx))}
                                        >
                                            ×
                                        </Button>
                                    )}
                                </div>
                            </div>
                        ))}
                    </div>

                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Mutasi (BKB)'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
