import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface ProductOption {
    id: string;
    name: string;
    extra?: string | null;
    price: number;
    availableStock: number;
}

export default function OnlineOrderCreate({ products }: { products: ProductOption[] }) {
    const [customerName, setCustomerName] = useState('');
    const [customerPhone, setCustomerPhone] = useState('');
    const [lines, setLines] = useState([
        { product_id: products[0]?.id ?? '', qty: 1, unit_price: products[0]?.price ?? 0 },
    ]);
    const [submitting, setSubmitting] = useState(false);
    const [showErrors, setShowErrors] = useState(false);

    const grandTotal = lines.reduce((s, l) => s + Math.max(0, l.qty) * Math.max(0, l.unit_price), 0);

    const qtyByProduct = lines.reduce<Record<string, number>>((acc, l) => {
        if (l.product_id) acc[l.product_id] = (acc[l.product_id] ?? 0) + (Number(l.qty) || 0);
        return acc;
    }, {});

    const stockIssues = Object.entries(qtyByProduct)
        .map(([pid, reqQty]) => {
            const p = products.find((x) => x.id === pid);
            if (!p) return null;
            if (reqQty > p.availableStock) {
                return `${p.name}: diminta ${reqQty} pcs, stok global tersedia ${p.availableStock} pcs.`;
            }
            return null;
        })
        .filter((m): m is string => Boolean(m));

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        setShowErrors(true);
        if (!customerName.trim() || !customerPhone.trim() || lines.some((l) => !l.product_id || l.qty <= 0)) {
            toast.error('Data belum lengkap', 'Lengkapi nama pelanggan, no. HP, produk, dan qty > 0.');
            return;
        }
        if (stockIssues.length > 0) {
            toast.error('Stok global tidak mencukupi', stockIssues[0]);
            return;
        }
        setSubmitting(true);
        router.post(
            '/ecommerce/orders',
            {
                customer_name: customerName.trim(),
                customer_phone: customerPhone.trim(),
                items: lines.map(({ product_id, qty }) => ({ product_id, qty })),
            },
            {
                onSuccess: () => toast.success('Order online berhasil dibuat.'),
                onError: (errs) => {
                    const firstErr = Object.values(errs)[0];
                    toast.error('Gagal membuat order online', firstErr ?? 'Periksa kembali isian formulir.');
                },
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Buat Order Online — Rahmie Clinic" />
            <PageHeader
                title="Buat Order Online"
                description="Catat pesanan online pelanggan untuk diproses pembayaran dan pengirimannya."
                actions={
                    <Link href="/ecommerce/orders">
                        <Button type="button" variant="secondary">
                            ← Kembali
                        </Button>
                    </Link>
                }
            />

            <form
                onSubmit={handleSubmit}
                className="w-full max-w-full space-y-5 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nama Pelanggan{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input required value={customerName} onChange={(e) => setCustomerName(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            No. HP / WhatsApp{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input required value={customerPhone} onChange={(e) => setCustomerPhone(e.target.value)} />
                    </div>
                </div>

                <div className="space-y-2.5 rounded-xl border border-slate-200 bg-slate-50 p-4">
                    <div className="flex items-center justify-between">
                        <span className="text-xs font-semibold text-slate-700">Rincian Item Order</span>
                        <Button
                            type="button"
                            size="sm"
                            variant="secondary"
                            onClick={() =>
                                setLines((prev) => [
                                    ...prev,
                                    { product_id: products[0]?.id ?? '', qty: 1, unit_price: products[0]?.price ?? 0 },
                                ])
                            }
                        >
                            + Tambah Produk
                        </Button>
                    </div>
                    {lines.map((line, idx) => (
                        <div
                            key={idx}
                            className="grid grid-cols-1 gap-2.5 rounded-lg border border-slate-200 bg-white p-3 sm:grid-cols-12 sm:items-end"
                        >
                            <div className="sm:col-span-6">
                                <SelectSearch
                                    label="Produk"
                                    value={line.product_id}
                                    onChange={(pid) => {
                                        const p = products.find((x) => x.id === pid);
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx
                                                    ? {
                                                          ...row,
                                                          product_id: pid,
                                                          unit_price: p?.price ?? row.unit_price,
                                                      }
                                                    : row,
                                            ),
                                        );
                                    }}
                                    options={products.map((p) => ({
                                        value: p.id,
                                        label: p.extra ? `${p.extra} — ${p.name}` : p.name,
                                        description: `Stok Global: ${p.availableStock} pcs`,
                                    }))}
                                    createHref="/inventory/products/create"
                                    createLabel="Tambah Produk Baru"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    Qty{' '}
                                    <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                        *
                                    </span>
                                </label>
                                <input
                                    type="number"
                                    min={1}
                                    value={line.qty}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx ? { ...row, qty: Number(e.target.value) || 0 } : row,
                                            ),
                                        )
                                    }
                                    className="h-10 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                />
                                {(() => {
                                    const prod = products.find((p) => p.id === line.product_id);
                                    if (!prod) return null;
                                    const totalReq = qtyByProduct[prod.id] ?? 0;
                                    const over = totalReq > prod.availableStock;
                                    return (
                                        <p
                                            className={`mt-1 text-[11px] font-medium ${
                                                over ? 'text-[var(--color-danger)]' : 'text-slate-500'
                                            }`}
                                        >
                                            Stok: {prod.availableStock} pcs
                                        </p>
                                    );
                                })()}
                            </div>
                            <div className="sm:col-span-3">
                                <span className="mb-1 block text-xs font-medium text-slate-700">Harga Master</span>
                                <p className="flex h-10 items-center text-sm">
                                    <Money amount={line.unit_price} />
                                </p>
                            </div>
                            <div className="sm:col-span-1 flex justify-end">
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
                    {showErrors && stockIssues.length > 0 && (
                        <div
                            role="alert"
                            className="rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-[var(--color-danger)]"
                        >
                            {stockIssues.map((msg, i) => (
                                <div key={i}>{msg}</div>
                            ))}
                        </div>
                    )}
                </div>

                <div className="flex items-center justify-between border-t border-slate-200 pt-4">
                    <div>
                        <span className="text-xs text-slate-500">Grand Total: </span>
                        <strong className="text-lg text-teal-700">
                            <Money amount={grandTotal} />
                        </strong>
                    </div>
                    <div className="flex gap-2">
                        <Link href="/ecommerce/orders">
                            <Button type="button" variant="secondary">
                                Batal
                            </Button>
                        </Link>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Order Online'}
                        </Button>
                    </div>
                </div>
            </form>
        </AppShell>
    );
}
