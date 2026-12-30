import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface CategoryOption {
    id: string;
    name: string;
}

export default function ProductCreate({ categories }: { categories: CategoryOption[] }) {
    const [sku, setSku] = useState('');
    const [name, setName] = useState('');
    const [categoryId, setCategoryId] = useState('');
    const [unit, setUnit] = useState('pcs');
    const [purchasePrice, setPurchasePrice] = useState(0);
    const [sellPrice, setSellPrice] = useState(0);
    const [minStock, setMinStock] = useState(5);
    const [requiresRx, setRequiresRx] = useState(false);
    const [trackExpiry, setTrackExpiry] = useState(true);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!sku.trim() || !name.trim()) {
            toast.error('Isi SKU dan Nama Produk.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/inventory/products',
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
                onSuccess: () => {
                    toast.success('Produk berhasil ditambahkan.');
                    router.visit('/inventory/products');
                },
                onError: () => toast.error('Gagal menyimpan produk. Pastikan SKU belum terdaftar.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Tambah Produk — Rahmie Clinic" />
            <PageHeader
                title="Tambah Produk Baru"
                description="Daftarkan produk skincare atau obat baru ke katalog klinik."
                actions={
                    <Link href="/inventory/products">
                        <Button type="button" variant="secondary">
                            ← Kembali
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
                        <label htmlFor="product-sku" className="mb-1 block text-xs font-medium text-slate-700">
                            SKU / Kode Produk{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            id="product-sku"
                            required
                            value={sku}
                            onChange={(e) => setSku(e.target.value)}
                            placeholder="SKN-001"
                        />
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
                    <label htmlFor="product-name" className="mb-1 block text-xs font-medium text-slate-700">
                        Nama Produk{' '}
                        <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                            *
                        </span>
                    </label>
                    <Input
                        id="product-name"
                        required
                        value={name}
                        onChange={(e) => setName(e.target.value)}
                        placeholder="Nama produk..."
                    />
                </div>
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-4">
                    <div>
                        <label htmlFor="product-unit" className="mb-1 block text-xs font-medium text-slate-700">
                            Satuan
                        </label>
                        <Input id="product-unit" value={unit} onChange={(e) => setUnit(e.target.value)} />
                    </div>
                    <div>
                        <label htmlFor="product-min-stock" className="mb-1 block text-xs font-medium text-slate-700">
                            Min. Stok
                        </label>
                        <Input
                            id="product-min-stock"
                            type="number"
                            min={0}
                            value={minStock}
                            onChange={(e) => setMinStock(Number(e.target.value) || 0)}
                        />
                    </div>
                    <div>
                        <label
                            htmlFor="product-purchase-price"
                            className="mb-1 block text-xs font-medium text-slate-700"
                        >
                            Harga Beli (Rp)
                        </label>
                        <Input
                            id="product-purchase-price"
                            inputMode="numeric"
                            value={formatThousandsId(purchasePrice)}
                            onChange={(e) => setPurchasePrice(parseDigitsId(e.target.value))}
                            className="text-right tabular-nums"
                        />
                    </div>
                    <div>
                        <label htmlFor="product-sell-price" className="mb-1 block text-xs font-medium text-slate-700">
                            Harga Jual (Rp)
                        </label>
                        <Input
                            id="product-sell-price"
                            inputMode="numeric"
                            value={formatThousandsId(sellPrice)}
                            onChange={(e) => setSellPrice(parseDigitsId(e.target.value))}
                            className="text-right tabular-nums"
                        />
                    </div>
                </div>
                {sellPrice > 0 && sellPrice < purchasePrice && (
                    <div
                        role="alert"
                        className="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs font-medium text-amber-800"
                    >
                        Peringatan: Harga jual lebih rendah dari harga beli (margin negatif).
                    </div>
                )}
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
                    <Link href="/inventory/products">
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Produk'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
