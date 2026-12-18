import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface AllocationRow {
    id: string;
    warehouseId: string;
    warehouseName: string;
    productId: string;
    sku: string;
    productName: string;
    sellPrice: number;
    physicalStock: number;
    allocatedQty: number;
    updatedAt: string;
}

interface EcommerceOption {
    id: string;
    name: string;
    extra?: string | null;
}

interface Summary {
    totalSkus: number;
    totalAllocated: number;
    totalWarehouses: number;
}

export default function EcommerceAllocations({
    allocations,
    summary,
    warehouses,
    products,
    filters,
}: {
    allocations: AllocationRow[];
    summary: Summary;
    warehouses: EcommerceOption[];
    products: EcommerceOption[];
    filters: { warehouse_id?: string | null; search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [warehouseFilter, setWarehouseFilter] = useState(filters.warehouse_id ?? '');
    const [openModal, setOpenModal] = useState(false);

    const [warehouseId, setWarehouseId] = useState(warehouses[0]?.id ?? '');
    const [productId, setProductId] = useState(products[0]?.id ?? '');
    const [allocatedQty, setAllocatedQty] = useState(10);
    const [submitting, setSubmitting] = useState(false);

    const applyFilter = (nextWh: string, nextSearch: string) => {
        router.get(
            '/ecommerce/allocations',
            {
                warehouse_id: nextWh || undefined,
                search: nextSearch.trim() || undefined,
            },
            { preserveState: true, replace: true },
        );
    };

    const handleSave = (e: React.FormEvent) => {
        e.preventDefault();
        if (!warehouseId || !productId || allocatedQty < 0) {
            toast.error('Pilih gudang, produk, dan qty alokasi >= 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/ecommerce/allocations',
            { warehouse_id: warehouseId, product_id: productId, allocated_qty: allocatedQty },
            {
                onSuccess: () => {
                    toast.success('Alokasi stok online berhasil disimpan.');
                    setOpenModal(false);
                },
                onError: () => toast.error('Gagal menyimpan alokasi stok.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<AllocationRow>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        { key: 'warehouseName', header: 'Gudang Sumber', render: (r) => r.warehouseName },
        { key: 'sellPrice', header: 'Harga Jual', align: 'right', render: (r) => <Money amount={r.sellPrice} /> },
        {
            key: 'physicalStock',
            header: 'Stok Fisik',
            align: 'right',
            render: (r) => formatNumber(r.physicalStock),
        },
        {
            key: 'allocatedQty',
            header: 'Kuota Online',
            align: 'right',
            render: (r) => <strong className="text-teal-700">{formatNumber(r.allocatedQty)}</strong>,
        },
        {
            key: 'updatedAt',
            header: 'Diperbarui',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.updatedAt)}</span>,
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() => {
                            setWarehouseId(r.warehouseId);
                            setProductId(r.productId);
                            setAllocatedQty(r.allocatedQty);
                            setOpenModal(true);
                        }}
                    >
                        Ubah Kuota
                    </Button>
                    <Button
                        type="button"
                        size="sm"
                        variant="danger"
                        onClick={() =>
                            router.post(`/ecommerce/allocations/${r.id}/delete`, {}, { preserveScroll: true })
                        }
                    >
                        Hapus
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Alokasi Stok Ecommerce — Rahmie Clinic" />
            <PageHeader
                title="Alokasi Stok Ecommerce"
                description="Atur kuota stok produk yang dipublikasikan untuk penjualan online dari gudang cabang."
                actions={
                    <Button type="button" onClick={() => setOpenModal(true)}>
                        <Icon name="plus" size={16} />
                        Atur Alokasi Stok
                    </Button>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-3">
                <StatCard label="SKU Terpublikasi" value={formatNumber(summary.totalSkus)} icon="package" />
                <StatCard
                    label="Total Kuota Online"
                    value={formatNumber(summary.totalAllocated)}
                    icon="shopping-bag"
                    tone="primary"
                />
                <StatCard
                    label="Gudang Terhubung"
                    value={formatNumber(summary.totalWarehouses)}
                    icon="building"
                    tone="info"
                />
            </div>

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    applyFilter(warehouseFilter, search);
                }}
                className="mb-4 flex flex-wrap items-center gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="min-w-[200px] flex-1">
                    <Input
                        placeholder="Cari SKU, nama produk, atau gudang..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </div>
                <div className="w-52">
                    <SelectSearch
                        label=""
                        value={warehouseFilter}
                        onChange={(v) => {
                            setWarehouseFilter(v);
                            applyFilter(v, search);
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
                caption="Daftar Alokasi Stok Ecommerce"
                columns={columns}
                rows={allocations}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada alokasi stok online"
                emptyDescription="Klik '+ Atur Alokasi Stok' untuk menentukan kuota stok ecommerce."
            />

            <Modal open={openModal} onClose={() => setOpenModal(false)} title="Atur Alokasi Stok Ecommerce" size="md">
                <form onSubmit={handleSave} className="space-y-3.5">
                    <SelectSearch
                        label="Gudang Sumber"
                        value={warehouseId}
                        onChange={setWarehouseId}
                        options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                    />
                    <SelectSearch
                        label="Produk"
                        value={productId}
                        onChange={setProductId}
                        options={products.map((p) => ({
                            value: p.id,
                            label: p.extra ? `${p.extra} — ${p.name}` : p.name,
                        }))}
                        createHref="/inventory/products/create"
                        createLabel="Tambah Produk Baru"
                    />
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Kuota Stok Online{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <input
                            type="number"
                            min={0}
                            required
                            value={allocatedQty}
                            onChange={(e) => setAllocatedQty(Math.max(0, Number(e.target.value) || 0))}
                            className="h-10 w-full rounded-lg border border-slate-300 px-3 text-sm"
                        />
                    </div>
                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenModal(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Alokasi'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
