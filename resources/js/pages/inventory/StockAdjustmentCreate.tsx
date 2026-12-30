import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';

export default function StockAdjustmentCreate({
    direction,
    warehouses,
    products,
}: {
    direction: 'in' | 'out';
    warehouses: Array<{ id: string; name: string }>;
    products: Array<{ id: string; sku: string; name: string }>;
}) {
    const isIn = direction === 'in';
    const basePath = isIn ? '/inventory/stock-in' : '/inventory/stock-out';

    const [warehouseId, setWarehouseId] = useState(warehouses[0]?.id ?? '');
    const [productId, setProductId] = useState(products[0]?.id ?? '');
    const [qty, setQty] = useState(1);
    const [movementType, setMovementType] = useState(isIn ? 'adjustment_in' : 'adjustment_out');
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!warehouseId || !productId || qty <= 0) {
            toast.error('Pilih gudang, produk, dan qty > 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            basePath,
            {
                warehouse_id: warehouseId,
                product_id: productId,
                qty,
                movement_type: movementType,
            },
            {
                onSuccess: () => toast.success(isIn ? 'Stok masuk berhasil dicatat.' : 'Stok keluar berhasil dicatat.'),
                onError: () => toast.error(isIn ? 'Gagal mencatat stok masuk.' : 'Stok tersedia tidak mencukupi.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`${isIn ? 'Catat Stok Masuk' : 'Catat Stok Keluar'} — Rahmie Clinic`} />
            <PageHeader
                title={isIn ? 'Catat Stok Masuk Manual' : 'Catat Stok Keluar Manual'}
                description="Penyesuaian manual persediaan gudang dengan pencatatan kartu stok otomatis."
                actions={
                    <Link href={basePath}>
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
                <SelectSearch
                    label="Gudang"
                    value={warehouseId}
                    onChange={setWarehouseId}
                    options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                />
                <SelectSearch
                    label="Produk"
                    value={productId}
                    onChange={setProductId}
                    options={products.map((p) => ({ value: p.id, label: `${p.sku} — ${p.name}` }))}
                    createHref="/inventory/products/create"
                    createLabel="Tambah Produk Baru"
                />
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <SelectSearch
                        label="Alasan / Jenis"
                        value={movementType}
                        onChange={setMovementType}
                        options={
                            isIn
                                ? [
                                      { value: 'adjustment_in', label: 'Penyesuaian Masuk' },
                                      { value: 'return_in', label: 'Retur Masuk' },
                                  ]
                                : [
                                      { value: 'adjustment_out', label: 'Penyesuaian Keluar' },
                                      { value: 'damaged', label: 'Barang Rusak' },
                                      { value: 'expired', label: 'Kedaluwarsa (Expired)' },
                                  ]
                        }
                    />
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Jumlah Qty{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <input
                            type="number"
                            min={1}
                            required
                            value={qty}
                            onChange={(e) => setQty(Math.max(1, Number(e.target.value) || 1))}
                            className="h-10 w-full rounded-lg border border-slate-300 px-3 text-sm"
                        />
                    </div>
                </div>
                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href={basePath}>
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
