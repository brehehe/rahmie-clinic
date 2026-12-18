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
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface OpnameRow {
    id: string;
    documentNumber: string;
    warehouseName: string;
    picName: string;
    status: string;
    itemsCount: number;
    totalVariance: number;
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

export default function InventoryOpnames({
    opnames,
    warehouses,
    products,
}: {
    opnames: OpnameRow[];
    warehouses: WarehouseOption[];
    products: ProductOption[];
}) {
    const [openCreate, setOpenCreate] = useState(false);
    const [warehouseId, setWarehouseId] = useState(warehouses[0]?.id ?? '');
    const [picName, setPicName] = useState('');
    const [notes, setNotes] = useState('');
    const [lines, setLines] = useState<Array<{ product_id: string; physical_qty: number }>>([
        { product_id: products[0]?.id ?? '', physical_qty: 0 },
    ]);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!warehouseId || !picName.trim() || lines.some((l) => !l.product_id || l.physical_qty < 0)) {
            toast.error('Pilih gudang, isi nama PIC, dan pastikan qty fisik >= 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/inventory/opnames',
            {
                warehouse_id: warehouseId,
                pic_name: picName.trim(),
                notes: notes.trim() || null,
                items: lines,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Dokumen Stok Opname (STO) berhasil dibuat.');
                    setOpenCreate(false);
                    setPicName('');
                    setNotes('');
                },
                onError: () => toast.error('Gagal menyimpan stok opname.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<OpnameRow>[] = [
        {
            key: 'documentNumber',
            header: 'No. Bukti (STO)',
            render: (r) => (
                <Link
                    href={`/inventory/opnames/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.documentNumber}
                </Link>
            ),
        },
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'picName', header: 'PIC', render: (r) => r.picName },
        { key: 'itemsCount', header: 'Item', align: 'right', render: (r) => formatNumber(r.itemsCount) },
        {
            key: 'totalVariance',
            header: 'Total Selisih',
            align: 'right',
            render: (r) => (
                <strong
                    className={
                        r.totalVariance === 0
                            ? 'text-slate-600'
                            : r.totalVariance > 0
                              ? 'text-emerald-700'
                              : 'text-rose-600'
                    }
                >
                    {r.totalVariance > 0 ? `+${r.totalVariance}` : r.totalVariance}
                </strong>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => <StatusBadge label={r.status} tone={r.status === 'done' ? 'success' : 'warning'} />,
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-2">
                    <Link href={`/inventory/opnames/${r.id}`}>
                        <Button size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    {r.status !== 'done' && r.status !== 'cancelled' ? (
                        <PermissionGate permission="inventory.approve">
                            <Button size="sm" onClick={() => router.post(`/inventory/opnames/${r.id}/approve`, {})}>
                                Approve (Maker-Checker)
                            </Button>
                        </PermissionGate>
                    ) : (
                        <span className="self-center text-xs text-[var(--color-text-muted)]">Selesai</span>
                    )}
                </div>
            ),
        },
    ];

    const pendingCount = opnames.filter((o) => o.status !== 'done' && o.status !== 'cancelled').length;
    const doneCount = opnames.filter((o) => o.status === 'done').length;

    return (
        <AppShell>
            <Head title="Stok Opname — Rahmie Clinic" />
            <PageHeader
                title="Stok Opname (STO)"
                description="Penghitungan fisik persediaan dengan persetujuan Maker-Checker."
                actions={
                    <Link href="/inventory/opnames/create">
                        <Button type="button">
                            <Icon name="plus" size={15} />
                            Buat Stok Opname (STO)
                        </Button>
                    </Link>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard label="Total Dokumen STO" value={formatNumber(opnames.length)} icon="file-text" />
                <StatCard label="Menunggu Approval" value={formatNumber(pendingCount)} tone="warning" icon="calendar" />
                <StatCard
                    label="Selesai Disetujui"
                    value={formatNumber(doneCount)}
                    tone="primary"
                    icon="check-circle"
                />
            </div>

            <DataTable
                caption="Daftar stok opname"
                columns={columns}
                rows={opnames}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada dokumen opname"
                emptyDescription="Klik '+ Buat Stok Opname (STO)' untuk memulai penghitungan fisik."
            />

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Buat Stok Opname Baru (STO)" size="xl">
                <form onSubmit={handleSubmit} className="space-y-4">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <SelectSearch
                            label="Gudang"
                            value={warehouseId}
                            onChange={setWarehouseId}
                            options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                        />
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Nama PIC{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input
                                required
                                value={picName}
                                onChange={(e) => setPicName(e.target.value)}
                                placeholder="Petugas hitung..."
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Catatan</label>
                            <Input
                                value={notes}
                                onChange={(e) => setNotes(e.target.value)}
                                placeholder="Opname bulanan..."
                            />
                        </div>
                    </div>

                    <div className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3">
                        <div className="flex items-center justify-between">
                            <span className="text-xs font-semibold text-slate-700">Hasil Hitung Fisik Produk</span>
                            <Button
                                type="button"
                                size="sm"
                                variant="secondary"
                                onClick={() =>
                                    setLines((prev) => [
                                        ...prev,
                                        { product_id: products[0]?.id ?? '', physical_qty: 0 },
                                    ])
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
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Qty Fisik</label>
                                    <input
                                        type="number"
                                        min={0}
                                        value={line.physical_qty}
                                        onChange={(e) =>
                                            setLines((prev) =>
                                                prev.map((r, i) =>
                                                    i === idx
                                                        ? {
                                                              ...r,
                                                              physical_qty: Math.max(0, Number(e.target.value) || 0),
                                                          }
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
                            {submitting ? 'Menyimpan...' : 'Simpan Opname (STO)'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
