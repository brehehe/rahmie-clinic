import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';

interface OptionItem {
    id: string;
    name: string;
}

interface ProductOption {
    id: string;
    sku: string;
    name: string;
}

export default function TransferCreate({
    warehouses,
    products,
}: {
    warehouses: OptionItem[];
    products: ProductOption[];
}) {
    const [sourceId, setSourceId] = useState(warehouses[0]?.id ?? '');
    const [destId, setDestId] = useState(warehouses[1]?.id ?? warehouses[0]?.id ?? '');
    const [lines, setLines] = useState<Array<{ product_id: string; qty_sent: number }>>([
        { product_id: products[0]?.id ?? '', qty_sent: 1 },
    ]);
    const [submitting, setSubmitting] = useState(false);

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
                onError: () => toast.error('Gagal membuat mutasi stok.'),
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
                className="max-w-4xl space-y-4 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <SelectSearch
                        label="Gudang Asal *"
                        value={sourceId}
                        onChange={setSourceId}
                        options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                    />
                    <SelectSearch
                        label="Gudang Tujuan *"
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
                                    createHref="/inventory/products/create"
                                    createLabel="Tambah Produk Baru"
                                />
                            </div>
                            <div className="sm:col-span-3">
                                <label className="mb-1 block text-xs font-medium text-slate-700">Qty Kirim</label>
                                <input
                                    type="number"
                                    min={1}
                                    value={line.qty_sent}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((r, i) =>
                                                i === idx
                                                    ? { ...r, qty_sent: Math.max(1, Number(e.target.value) || 1) }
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
