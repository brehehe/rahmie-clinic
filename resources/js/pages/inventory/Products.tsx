import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';

interface ProductRow {
    id: string;
    sku: string;
    name: string;
    categoryName: string;
    unit: string;
    purchasePrice: number;
    sellPrice: number;
    minStock: number;
    requiresPrescription: boolean;
}

export default function InventoryProducts({
    products,
    filters,
}: {
    products: ProductRow[];
    filters: { search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');

    const columns: ColumnDef<ProductRow>[] = [
        {
            key: 'sku',
            header: 'SKU',
            render: (r) => (
                <Link
                    href={`/inventory/products/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.sku}
                </Link>
            ),
        },
        { key: 'name', header: 'Nama Produk', render: (r) => <span className="font-medium">{r.name}</span> },
        { key: 'categoryName', header: 'Kategori', render: (r) => r.categoryName },
        { key: 'unit', header: 'Satuan', render: (r) => r.unit },
        {
            key: 'purchasePrice',
            header: 'Harga Beli',
            align: 'right',
            render: (r) => <Money amount={r.purchasePrice} />,
        },
        { key: 'sellPrice', header: 'Harga Jual', align: 'right', render: (r) => <Money amount={r.sellPrice} /> },
        {
            key: 'requiresPrescription',
            header: 'Tipe',
            render: (r) => (
                <StatusBadge
                    label={r.requiresPrescription ? 'Wajib Resep' : 'OTC / Skincare'}
                    tone={r.requiresPrescription ? 'warning' : 'info'}
                />
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    <Link href={`/inventory/products/${r.id}`}>
                        <Button type="button" size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    <Link href={`/inventory/products/${r.id}/edit`}>
                        <Button type="button" size="sm" variant="outline">
                            Edit
                        </Button>
                    </Link>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Master Produk — Rahmie Clinic" />
            <PageHeader
                title="Master Produk & Katalog"
                description="Kelola daftar produk skincare, obat, harga beli/jual, stok minimum, dan aturan resep."
                actions={
                    <Link href="/inventory/products/create">
                        <Button type="button">
                            <Icon name="plus" size={16} />
                            Tambah Produk
                        </Button>
                    </Link>
                }
            />

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    router.get(
                        '/inventory/products',
                        { search: search.trim() || undefined },
                        { preserveState: true, replace: true },
                    );
                }}
                className="mb-4 flex gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="flex-1">
                    <Input
                        placeholder="Cari SKU atau nama produk..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </div>
                <Button type="submit" variant="secondary">
                    <Icon name="search" size={15} />
                    Cari
                </Button>
            </form>

            <DataTable
                caption="Daftar master produk"
                columns={columns}
                rows={products}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada produk"
                emptyDescription="Klik '+ Tambah Produk' untuk menambahkan produk baru."
            />
        </AppShell>
    );
}
