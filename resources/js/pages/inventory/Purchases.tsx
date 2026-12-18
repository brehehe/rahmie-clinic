import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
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
import { purchaseStatus, purchaseStatusOptions } from '@/lib/purchase-status';
import type { SharedProps } from '@/types';

interface PurchaseRow {
    id: string;
    poNumber: string;
    warehouseName: string;
    supplierName: string;
    status: string;
    totalAmount: number;
    orderedByName: string;
    createdAt: string;
}

interface OptionItem {
    id: string;
    name: string;
}

interface PurchasesProps {
    purchases: PurchaseRow[];
    warehouses: OptionItem[];
    summary: {
        totalCount: number;
        draftCount: number;
        receivedCount: number;
        totalAmount: number;
    };
    filters: { warehouse_id: string | null; status: string | null; search: string | null };
}

export default function InventoryPurchases({ purchases, warehouses, summary, filters }: PurchasesProps) {
    const permissions = usePage<SharedProps>().props.auth?.permissions ?? [];
    const canManage = permissions.includes('inventory.manage');
    const canOrder = permissions.includes('inventory.transfer');
    const [search, setSearch] = useState(filters.search ?? '');
    const [warehouseId, setWarehouseId] = useState(filters.warehouse_id ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');

    const applyFilter = (nextWh: string, nextStatus: string, nextSearch: string) => {
        router.get(
            '/inventory/purchases',
            {
                warehouse_id: nextWh || undefined,
                status: nextStatus !== 'all' ? nextStatus : undefined,
                search: nextSearch.trim() || undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handleOrder = (id: string, poNumber: string) => {
        router.post(
            `/inventory/purchases/${id}/order`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => toast.success(`PO ${poNumber} disetujui. Buat LPB saat barang diterima.`),
                onError: () => toast.error('Gagal memesan PO.'),
            },
        );
    };

    const columns: ColumnDef<PurchaseRow>[] = [
        {
            key: 'poNumber',
            header: 'No. PO',
            render: (r) => (
                <Link
                    href={`/inventory/purchases/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.poNumber}
                </Link>
            ),
        },
        { key: 'warehouseName', header: 'Gudang Tujuan', render: (r) => r.warehouseName },
        { key: 'supplierName', header: 'Supplier', render: (r) => r.supplierName },
        {
            key: 'status',
            header: 'Status',
            render: (r) => <StatusBadge {...purchaseStatus(r.status)} />,
        },
        { key: 'totalAmount', header: 'Total (Rp)', align: 'right', render: (r) => <Money amount={r.totalAmount} /> },
        {
            key: 'createdAt',
            header: 'Petugas / Tanggal',
            render: (r) => (
                <div className="text-xs text-slate-600">
                    <div>{r.orderedByName}</div>
                    <div className="text-slate-400">{formatDateId(r.createdAt)}</div>
                </div>
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    <Link href={`/inventory/purchases/${r.id}`}>
                        <Button type="button" size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    {r.status === 'draft' && canManage && (
                        <Link href={`/inventory/purchases/${r.id}/edit`}>
                            <Button type="button" size="sm" variant="outline">
                                Edit
                            </Button>
                        </Link>
                    )}
                    {r.status === 'draft' && canOrder && (
                        <Button type="button" size="sm" onClick={() => handleOrder(r.id, r.poNumber)}>
                            Pesan PO
                        </Button>
                    )}
                    {r.status === 'pending' && (
                        <Link href="/inventory/receipts">
                            <Button type="button" size="sm" variant="outline">
                                Cek LPB
                            </Button>
                        </Link>
                    )}
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Pembelian & Penerimaan PO — Rahmie Clinic" />

            <PageHeader
                title="Pembelian & Penerimaan Barang (PO / LPB)"
                description="Kelola Purchase Order (PO) supplier, edit draft PO, dan penerimaan barang masuk ke stok gudang."
                actions={
                    canManage && (
                        <Link href="/inventory/purchases/create">
                            <Button type="button">
                                <Icon name="plus" size={16} />
                                Buat Pembelian (PO)
                            </Button>
                        </Link>
                    )
                }
            />

            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard label="Total Purchase Order" value={formatNumber(summary.totalCount)} icon="file-text" />
                <StatCard label="Draft PO" value={formatNumber(summary.draftCount)} tone="warning" icon="calendar" />
                <StatCard
                    label="Sudah Diterima"
                    value={formatNumber(summary.receivedCount)}
                    tone="primary"
                    icon="check-circle"
                />
                <StatCard
                    label="Total Nilai PO"
                    value={`Rp ${formatNumber(Math.round(summary.totalAmount))}`}
                    icon="wallet"
                />
            </div>

            <div className="mb-4 rounded-xl border border-slate-200 bg-white p-3.5">
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        applyFilter(warehouseId, status, search);
                    }}
                    className="flex flex-wrap items-center gap-2"
                >
                    <div className="min-w-[220px] flex-1">
                        <Input
                            placeholder="Cari No. PO, nama supplier, atau gudang..."
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                        />
                    </div>
                    <div className="w-52">
                        <SelectSearch
                            label=""
                            value={warehouseId}
                            onChange={(val) => {
                                setWarehouseId(val);
                                applyFilter(val, status, search);
                            }}
                            options={[
                                { value: '', label: 'Semua Gudang' },
                                ...warehouses.map((w) => ({ value: w.id, label: w.name })),
                            ]}
                        />
                    </div>
                    <div className="w-40">
                        <SelectSearch
                            label=""
                            value={status}
                            onChange={(val) => {
                                setStatus(val);
                                applyFilter(warehouseId, val, search);
                            }}
                            options={[{ value: 'all', label: 'Semua Status' }, ...purchaseStatusOptions]}
                        />
                    </div>
                    <Button type="submit" variant="secondary">
                        <Icon name="search" size={15} />
                        Cari
                    </Button>
                </form>
            </div>

            <DataTable
                caption="Daftar Purchase Order"
                columns={columns}
                rows={purchases}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada Purchase Order"
                emptyDescription={
                    canManage
                        ? "Klik '+ Buat Pembelian (PO)' untuk membuat dokumen pembelian baru."
                        : 'Belum ada pembelian yang sesuai.'
                }
            />
        </AppShell>
    );
}
