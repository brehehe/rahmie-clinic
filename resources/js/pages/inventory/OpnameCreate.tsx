import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface OptionItem {
    id: string;
    name: string;
}

interface ProductOption {
    id: string;
    sku: string;
    name: string;
}

export default function OpnameCreate({
    warehouses,
    products,
}: {
    warehouses: OptionItem[];
    products: ProductOption[];
}) {
    const [warehouseId, setWarehouseId] = useState(warehouses[0]?.id ?? '');
    const [picName, setPicName] = useState('');
    const [notes, setNotes] = useState('');
    const [lines, setLines] = useState<Array<{ product_id: string; physical_qty: number }>>([
        { product_id: products[0]?.id ?? '', physical_qty: 0 },
    ]);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!warehouseId || !picName.trim() || lines.some((l) => !l.product_id || l.physical_qty < 0)) {
            toast.error('Pilih gudang, isi nama PIC, dan pastikan qty fisik >= 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/inventory/opnames',
            {
                warehouse_id: warehouseId,
                pic_name: picName.trim(),
                notes: notes.trim() || null,
                items: lines,
            },
            {
                onSuccess: () => {
                    toast.success('Dokumen Stok Opname (STO) berhasil dibuat.');
                    router.visit('/inventory/opnames');
                },
                onError: () => toast.error('Gagal menyimpan stok opname.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Buat Stok Opname (STO) — Rahmie Clinic" />
            <PageHeader
                title="Buat Stok Opname Baru (STO)"
                description="Catat hasil penghitungan fisik stok gudang untuk persetujuan Maker-Checker."
                actions={
                    <Link href="/inventory/opnames">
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
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <SelectSearch
                        label="Gudang"
                        value={warehouseId}
                        onChange={setWarehouseId}
                        options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                    />
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nama PIC{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            required
                            value={picName}
                            onChange={(e) => setPicName(e.target.value)}
                            placeholder="Petugas hitung..."
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Catatan</label>
                        <Input
                            value={notes}
                            onChange={(e) => setNotes(e.target.value)}
                            placeholder="Opname bulanan..."
                        />
                    </div>
                </div>
                <div className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3.5">
                    <div className="flex items-center justify-between">
                        <span className="text-xs font-semibold text-slate-700">Hasil Hitung Fisik Produk</span>
                        <Button
                            type="button"
                            size="sm"
                            variant="secondary"
                            onClick={() =>
                                setLines((prev) => [...prev, { product_id: products[0]?.id ?? '', physical_qty: 0 }])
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
                                <label className="mb-1 block text-xs font-medium text-slate-700">Qty Fisik</label>
                                <input
                                    type="number"
                                    min={0}
                                    value={line.physical_qty}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((r, i) =>
                                                i === idx
                                                    ? { ...r, physical_qty: Math.max(0, Number(e.target.value) || 0) }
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
                    <Link href="/inventory/opnames">
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Opname (STO)'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
