import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface MovementRow {
    id: string;
    documentNumber: string;
    warehouseName: string;
    productName: string;
    sku: string;
    movementType: string;
    qtyDelta: number;
    balanceAfter: number;
    createdAt: string;
}

const MOVEMENT_TYPE_LABELS: Record<string, string> = {
    purchase_in: 'Pembelian (LPB)',
    transfer_in: 'Mutasi Masuk (BKB)',
    adjustment_in: 'Penyesuaian Masuk',
    return_in: 'Retur Masuk',
    sale_out: 'Penjualan (POS/Apotek)',
    transfer_out: 'Mutasi Keluar (BKB)',
    adjustment_out: 'Penyesuaian Keluar',
    adjustment: 'Stock Opname (STO)',
    damaged: 'Barang Rusak',
    expired: 'Kedaluwarsa',
};

export default function InventoryStockMovements({
    direction,
    movements,
    warehouses,
    filters,
}: {
    direction: 'in' | 'out';
    movements: MovementRow[];
    warehouses: Array<{ id: string; name: string }>;
    filters: { warehouse_id?: string | null; search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [warehouseId, setWarehouseId] = useState(filters.warehouse_id ?? '');
    const isIn = direction === 'in';
    const basePath = isIn ? '/inventory/stock-in' : '/inventory/stock-out';

    const applyFilter = (nextWh: string, nextSearch: string) => {
        router.get(
            basePath,
            { warehouse_id: nextWh || undefined, search: nextSearch.trim() || undefined },
            { preserveState: true, replace: true },
        );
    };

    const columns: ColumnDef<MovementRow>[] = [
        {
            key: 'documentNumber',
            header: 'No. Dokumen',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.documentNumber}</span>,
        },
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'productName', header: 'Produk', render: (r) => `${r.productName} (${r.sku})` },
        {
            key: 'movementType',
            header: 'Jenis Mutasi',
            render: (r) => (
                <StatusBadge
                    label={MOVEMENT_TYPE_LABELS[r.movementType] ?? r.movementType}
                    tone={isIn ? 'success' : 'warning'}
                />
            ),
        },
        {
            key: 'qtyDelta',
            header: isIn ? 'Qty Masuk' : 'Qty Keluar',
            align: 'right',
            render: (r) => (
                <strong className={isIn ? 'text-emerald-700' : 'text-rose-600'}>
                    {r.qtyDelta > 0 ? `+${r.qtyDelta}` : r.qtyDelta}
                </strong>
            ),
        },
        { key: 'balanceAfter', header: 'Saldo Akhir', align: 'right', render: (r) => formatNumber(r.balanceAfter) },
        {
            key: 'createdAt',
            header: 'Waktu',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title={`${isIn ? 'Stok Masuk' : 'Stok Keluar'} — Rahmie Clinic`} />
            <PageHeader
                title={isIn ? 'Stok Masuk (Stock In)' : 'Stok Keluar (Stock Out)'}
                description={
                    isIn
                        ? 'Riwayat seluruh penambahan stok (Penerimaan PO, Transfer Masuk, Opname +, Penyesuaian Masuk).'
                        : 'Riwayat seluruh pengurangan stok (Penjualan POS, Transfer Keluar, Rusak/Expired, Penyesuaian Keluar).'
                }
                actions={
                    <Link href={`${basePath}/create`}>
                        <Button type="button">
                            <Icon name="plus" size={16} />
                            {isIn ? 'Catat Stok Masuk' : 'Catat Stok Keluar'}
                        </Button>
                    </Link>
                }
            />

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    applyFilter(warehouseId, search);
                }}
                className="mb-4 flex flex-wrap items-center gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="min-w-[220px] flex-1">
                    <Input
                        placeholder="Cari no. dokumen, SKU, atau nama produk..."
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
                            applyFilter(val, search);
                        }}
                        options={[
                            { value: '', label: 'Semua Gudang' },
                            ...warehouses.map((w) => ({ value: w.id, label: w.name })),
                        ]}
                    />
                </div>
                <Button type="submit" variant="secondary">
                    <Icon name="search" size={15} />
                    Cari
                </Button>
            </form>

            <DataTable
                caption={isIn ? 'Daftar stok masuk' : 'Daftar stok keluar'}
                columns={columns}
                rows={movements}
                getRowId={(r) => r.id}
                emptyTitle={isIn ? 'Belum ada stok masuk' : 'Belum ada stok keluar'}
                emptyDescription="Catatan pergerakan stok akan tampil di sini."
            />
        </AppShell>
    );
}
