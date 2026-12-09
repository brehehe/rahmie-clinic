import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface ProductPriceRow {
    id: string;
    sku: string;
    name: string;
    categoryName: string;
    purchasePrice: number;
    sellPrice: number;
}

const marginPercent = new Intl.NumberFormat('id-ID', {
    style: 'percent',
    maximumFractionDigits: 2,
});

export default function InventoryPrices({
    products,
    filters,
}: {
    products: ProductPriceRow[];
    filters: { search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [drafts, setDrafts] = useState<Record<string, { buy: number; sell: number }>>(() => {
        const init: Record<string, { buy: number; sell: number }> = {};
        for (const p of products) {
            init[p.id] = { buy: Math.round(p.purchasePrice), sell: Math.round(p.sellPrice) };
        }
        return init;
    });

    const savePrice = (id: string, name: string) => {
        const d = drafts[id];
        if (!d) return;
        router.post(
            `/inventory/prices/${id}`,
            { purchase_price: d.buy, sell_price: d.sell },
            {
                preserveScroll: true,
                onSuccess: () => toast.success(`Harga ${name} berhasil diperbarui.`),
                onError: () => toast.error('Gagal menyimpan harga.'),
            },
        );
    };

    const columns: ColumnDef<ProductPriceRow>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'name', header: 'Produk', render: (r) => <span className="font-medium">{r.name}</span> },
        {
            key: 'purchasePrice',
            header: 'Harga Beli (Rp)',
            render: (r) => (
                <input
                    inputMode="numeric"
                    value={formatThousandsId(drafts[r.id]?.buy ?? Math.round(r.purchasePrice))}
                    onChange={(e) =>
                        setDrafts((prev) => ({
                            ...prev,
                            [r.id]: {
                                buy: parseDigitsId(e.target.value),
                                sell: prev[r.id]?.sell ?? Math.round(r.sellPrice),
                            },
                        }))
                    }
                    className="h-8 w-32 rounded border border-slate-300 px-2 text-right text-xs tabular-nums"
                />
            ),
        },
        {
            key: 'sellPrice',
            header: 'Harga Jual (Rp)',
            render: (r) => (
                <input
                    inputMode="numeric"
                    value={formatThousandsId(drafts[r.id]?.sell ?? Math.round(r.sellPrice))}
                    onChange={(e) =>
                        setDrafts((prev) => ({
                            ...prev,
                            [r.id]: {
                                buy: prev[r.id]?.buy ?? Math.round(r.purchasePrice),
                                sell: parseDigitsId(e.target.value),
                            },
                        }))
                    }
                    className="h-8 w-32 rounded border border-slate-300 px-2 text-right text-xs font-semibold tabular-nums"
                />
            ),
        },
        {
            key: 'margin',
            header: 'Margin',
            align: 'right',
            render: (r) => {
                const { buy, sell } = drafts[r.id] ?? {
                    buy: Math.round(r.purchasePrice),
                    sell: Math.round(r.sellPrice),
                };
                const margin = sell - buy;
                return (
                    <div className="whitespace-nowrap">
                        <Money amount={margin} />
                        <span className="block text-xs text-slate-600">
                            {sell > 0 ? (
                                marginPercent.format(margin / sell)
                            ) : (
                                <>
                                    <span aria-hidden="true">—</span>
                                    <span className="sr-only">Persentase margin tidak tersedia</span>
                                </>
                            )}
                        </span>
                    </div>
                );
            },
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Button type="button" size="sm" onClick={() => savePrice(r.id, r.name)}>
                    Simpan
                </Button>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Harga Jual Produk — Rahmie Clinic" />
            <PageHeader
                title="Pengaturan Harga Beli & Harga Jual"
                description="Kelola harga beli, harga jual (Rp), dan margin keuntungan tiap produk secara langsung."
            />

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    router.get(
                        '/inventory/prices',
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
                caption="Daftar harga beli & jual produk"
                columns={columns}
                rows={products}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada produk"
                emptyDescription="Tambahkan produk di menu Produk terlebih dahulu."
            />
        </AppShell>
    );
}
