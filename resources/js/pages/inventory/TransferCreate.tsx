import { Head, Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { formatNumber } from '@/lib/formatters';
import { formatValidationErrorSummary } from '@/lib/validation-id';

interface OptionItem {
    id: string;
    name: string;
}

interface ProductOption {
    id: string;
    sku: string;
    name: string;
}

interface WarehouseStockRow {
    warehouseId: string;
    productId: string;
    onHandQty: number;
    reservedQty: number;
    quarantinedQty: number;
    availableQty: number;
}

export default function TransferCreate({
    warehouses,
    products,
    stocks = [],
}: {
    warehouses: OptionItem[];
    products: ProductOption[];
    stocks?: WarehouseStockRow[];
}) {
    const [sourceId, setSourceId] = useState(warehouses[0]?.id ?? '');
    const [destId, setDestId] = useState(warehouses[1]?.id ?? warehouses[0]?.id ?? '');
    const [lines, setLines] = useState<Array<{ product_id: string; qty_sent: number }>>([
        { product_id: products[0]?.id ?? '', qty_sent: 1 },
    ]);
    const [submitting, setSubmitting] = useState(false);

    const stockMap = useMemo(() => {
        const map = new Map<string, WarehouseStockRow>();
        for (const row of stocks) {
            map.set(`${row.warehouseId}:${row.productId}`, row);
        }
        return map;
    }, [stocks]);

    const getStock = (warehouseId: string, productId: string): WarehouseStockRow =>
        stockMap.get(`${warehouseId}:${productId}`) ?? {
            warehouseId,
            productId,
            onHandQty: 0,
            reservedQty: 0,
            quarantinedQty: 0,
            availableQty: 0,
        };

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
                onSuccess: () => {
                    toast.success('Dokumen Mutasi (BKB) berhasil dibuat.');
                    router.visit('/inventory/mutations');
                },
                onError: (errors) => toast.error('Gagal membuat mutasi stok.', formatValidationErrorSummary(errors)),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Buat Mutasi (BKB) — Rahmie Clinic" />
            <PageHeader
                title="Buat Mutasi Produk Antar Gudang (BKB)"
                description="Buat dokumen pengiriman stok dari gudang asal ke gudang tujuan."
                actions={
                    <Link href="/inventory/mutations">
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
                    <SelectSearch
                        label="Gudang Asal"
                        value={sourceId}
                        onChange={setSourceId}
                        options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                    />
                    <SelectSearch
                        label="Gudang Tujuan"
                        value={destId}
                        onChange={setDestId}
                        options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                    />
                </div>
                <div className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3.5">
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
                    {lines.map((line, idx) => {
                        const src = getStock(sourceId, line.product_id);
                        const dst = getStock(destId, line.product_id);
                        const overStock = line.qty_sent > src.availableQty;
                        return (
                            <div key={idx} className="space-y-2.5 rounded-lg border border-slate-200 bg-white p-3">
                                <div className="grid grid-cols-1 gap-2 sm:grid-cols-12 sm:items-end">
                                    <div className="sm:col-span-8">
                                        <SelectSearch
                                            label="Produk"
                                            value={line.product_id}
                                            onChange={(pid) =>
                                                setLines((prev) =>
                                                    prev.map((r, i) => (i === idx ? { ...r, product_id: pid } : r)),
                                                )
                                            }
                                            options={products.map((p) => {
                                                const st = getStock(sourceId, p.id);
                                                return {
                                                    value: p.id,
                                                    label: `${p.sku} — ${p.name}`,
                                                    description: `Stok Asal Tersedia: ${formatNumber(st.availableQty)} pcs (Fisik: ${formatNumber(st.onHandQty)})`,
                                                };
                                            })}
                                            createHref="/inventory/products/create"
                                            createLabel="Tambah Produk Baru"
                                        />
                                    </div>
                                    <div className="sm:col-span-3">
                                        <label className="mb-1 block text-xs font-medium text-slate-700">
                                            Qty Kirim
                                        </label>
                                        <input
                                            type="number"
                                            min={1}
                                            value={line.qty_sent}
                                            onChange={(e) =>
                                                setLines((prev) =>
                                                    prev.map((r, i) =>
                                                        i === idx
                                                            ? {
                                                                  ...r,
                                                                  qty_sent: Math.max(1, Number(e.target.value) || 1),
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

                                <div className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-slate-200 bg-slate-50 px-3 py-2 text-xs">
                                    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-slate-700">
                                        <span>
                                            <strong>Stok Awal Asal:</strong>{' '}
                                            <span
                                                className={
                                                    src.availableQty > 0
                                                        ? 'font-semibold text-emerald-700'
                                                        : 'font-semibold text-[var(--color-danger)]'
                                                }
                                            >
                                                {formatNumber(src.availableQty)} tersedia
                                            </span>{' '}
                                            (Fisik: {formatNumber(src.onHandQty)}, Reservasi:{' '}
                                            {formatNumber(src.reservedQty)}, Karantina:{' '}
                                            {formatNumber(src.quarantinedQty)})
                                        </span>
                                        <span>
                                            <strong>Stok Awal Tujuan:</strong> {formatNumber(dst.availableQty)} tersedia
                                            (Fisik: {formatNumber(dst.onHandQty)})
                                        </span>
                                    </div>
                                    <div className="font-medium text-slate-800 tabular-nums">
                                        Estimasi setelah kirim: Asal{' '}
                                        <span
                                            className={
                                                overStock ? 'font-bold text-[var(--color-danger)]' : 'font-semibold'
                                            }
                                        >
                                            {formatNumber(src.availableQty - line.qty_sent)}
                                        </span>{' '}
                                        · Tujuan{' '}
                                        <span className="font-semibold text-teal-700">
                                            {formatNumber(dst.availableQty + line.qty_sent)}
                                        </span>
                                    </div>
                                </div>
                                {overStock && (
                                    <p className="text-xs font-medium text-[var(--color-danger)]">
                                        Qty kirim ({formatNumber(line.qty_sent)}) melebihi stok tersedia di gudang asal
                                        (maks. {formatNumber(src.availableQty)} pcs).
                                    </p>
                                )}
                            </div>
                        );
                    })}
                </div>
                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href="/inventory/mutations">
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Mutasi (BKB)'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
