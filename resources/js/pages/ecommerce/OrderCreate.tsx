import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface ProductOption {
    id: string;
    name: string;
    extra?: string | null;
    price: number;
}

export default function OnlineOrderCreate({ products }: { products: ProductOption[] }) {
    const [customerName, setCustomerName] = useState('');
    const [customerPhone, setCustomerPhone] = useState('');
    const [lines, setLines] = useState([
        { product_id: products[0]?.id ?? '', qty: 1, unit_price: products[0]?.price ?? 0 },
    ]);
    const [submitting, setSubmitting] = useState(false);

    const grandTotal = lines.reduce((s, l) => s + Math.max(0, l.qty) * Math.max(0, l.unit_price), 0);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!customerName.trim() || !customerPhone.trim() || lines.some((l) => !l.product_id || l.qty <= 0)) {
            toast.error('Lengkapi nama pelanggan, no. HP, produk, dan qty > 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/ecommerce/orders',
            {
                customer_name: customerName.trim(),
                customer_phone: customerPhone.trim(),
                items: lines,
            },
            {
                onSuccess: () => toast.success('Order online berhasil dibuat.'),
                onError: () => toast.error('Gagal membuat order online.'),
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
                className="max-w-3xl space-y-5 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Nama Pelanggan *</label>
                        <Input required value={customerName} onChange={(e) => setCustomerName(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">No. HP / WhatsApp *</label>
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
                                    }))}
                                    createHref="/inventory/products/create"
                                    createLabel="Tambah Produk Baru"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">Qty</label>
                                <input
                                    type="number"
                                    min={1}
                                    value={line.qty}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx ? { ...row, qty: Number(e.target.value) || 1 } : row,
                                            ),
                                        )
                                    }
                                    className="h-10 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                />
                            </div>
                            <div className="sm:col-span-3">
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    Harga Satuan (Rp)
                                </label>
                                <input
                                    type="text"
                                    inputMode="numeric"
                                    value={formatThousandsId(line.unit_price)}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx ? { ...row, unit_price: parseDigitsId(e.target.value) } : row,
                                            ),
                                        )
                                    }
                                    className="h-10 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                />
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
