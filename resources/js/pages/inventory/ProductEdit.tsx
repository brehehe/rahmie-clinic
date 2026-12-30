import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface ProductDetail {
    id: string;
    categoryId: string | null;
    sku: string;
    name: string;
    unit: string;
    purchasePrice: number;
    sellPrice: number;
    minStock: number;
    requiresPrescription: boolean;
    trackExpiry: boolean;
}

export default function ProductEdit({
    product,
    categories,
}: {
    product: ProductDetail;
    categories: Array<{ id: string; name: string }>;
}) {
    const [sku, setSku] = useState(product.sku);
    const [name, setName] = useState(product.name);
    const [categoryId, setCategoryId] = useState(product.categoryId ?? '');
    const [unit, setUnit] = useState(product.unit);
    const [purchasePrice, setPurchasePrice] = useState(Math.round(product.purchasePrice));
    const [sellPrice, setSellPrice] = useState(Math.round(product.sellPrice));
    const [minStock, setMinStock] = useState(product.minStock);
    const [requiresRx, setRequiresRx] = useState(product.requiresPrescription);
    const [trackExpiry, setTrackExpiry] = useState(product.trackExpiry);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        setSubmitting(true);
        router.post(
            `/inventory/products/${product.id}/update`,
            {
                category_id: categoryId || null,
                sku: sku.trim(),
                name: name.trim(),
                unit: unit.trim() || 'pcs',
                purchase_price: purchasePrice,
                sell_price: sellPrice,
                min_stock: minStock,
                requires_prescription: requiresRx,
                track_expiry: trackExpiry,
            },
            {
                onSuccess: () => toast.success('Produk berhasil diperbarui.'),
                onError: () => toast.error('Gagal memperbarui produk.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`Edit ${product.name} — Rahmie Clinic`} />
            <PageHeader
                title={`Edit Produk — ${product.sku}`}
                description="Perbarui detail produk, kategori, harga beli/jual, dan aturan resep."
                actions={
                    <Link href={`/inventory/products/${product.id}`}>
                        <Button type="button" variant="secondary">
                            ← Batal
                        </Button>
                    </Link>
                }
            />
            <form
                onSubmit={handleSubmit}
                className="w-full max-w-full space-y-4 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            SKU{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input required value={sku} onChange={(e) => setSku(e.target.value)} />
                    </div>
                    <SelectSearch
                        label="Kategori"
                        value={categoryId}
                        onChange={setCategoryId}
                        options={[
                            { value: '', label: 'Umum' },
                            ...categories.map((c) => ({ value: c.id, label: c.name })),
                        ]}
                    />
                </div>
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">
                        Nama Produk{' '}
                        <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                            *
                        </span>
                    </label>
                    <Input required value={name} onChange={(e) => setName(e.target.value)} />
                </div>
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-4">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Satuan</label>
                        <Input value={unit} onChange={(e) => setUnit(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Min. Stok</label>
                        <Input
                            type="number"
                            min={0}
                            value={minStock}
                            onChange={(e) => setMinStock(Number(e.target.value) || 0)}
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Harga Beli (Rp)</label>
                        <Input
                            inputMode="numeric"
                            value={formatThousandsId(purchasePrice)}
                            onChange={(e) => setPurchasePrice(parseDigitsId(e.target.value))}
                            className="text-right tabular-nums"
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Harga Jual (Rp)</label>
                        <Input
                            inputMode="numeric"
                            value={formatThousandsId(sellPrice)}
                            onChange={(e) => setSellPrice(parseDigitsId(e.target.value))}
                            className="text-right tabular-nums"
                        />
                    </div>
                </div>
                <div className="flex flex-wrap gap-6 text-xs text-slate-700">
                    <label className="inline-flex items-center gap-2">
                        <input type="checkbox" checked={requiresRx} onChange={(e) => setRequiresRx(e.target.checked)} />
                        Wajib Resep Dokter
                    </label>
                    <label className="inline-flex items-center gap-2">
                        <input
                            type="checkbox"
                            checked={trackExpiry}
                            onChange={(e) => setTrackExpiry(e.target.checked)}
                        />
                        Lacak Batch &amp; Expired Date
                    </label>
                </div>
                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Perubahan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
