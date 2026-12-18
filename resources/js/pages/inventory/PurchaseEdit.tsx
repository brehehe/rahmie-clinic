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

interface OptionItem {
    id: string;
    name: string;
}

interface SupplierOption {
    id: string;
    code: string;
    name: string;
}

interface ProductOption {
    id: string;
    sku: string;
    name: string;
    purchasePrice: number;
}

interface PurchaseDetail {
    id: string;
    poNumber: string;
    warehouseId: string;
    supplierId: string;
    discountType: string;
    discountValue: number;
    taxPercent: number;
    shippingCost: number;
    paymentTerms: string | null;
    expectedDate: string | null;
    notes: string | null;
    items: Array<{
        productId: string;
        qty: number;
        unitCost: number;
        discountAmount: number;
        batchNumber: string | null;
        expiredDate: string | null;
    }>;
}

export default function PurchaseEdit({
    purchase,
    warehouses,
    suppliers,
    products,
}: {
    purchase: PurchaseDetail;
    warehouses: OptionItem[];
    suppliers: SupplierOption[];
    products: ProductOption[];
}) {
    const [warehouseId, setWarehouseId] = useState(purchase.warehouseId);
    const [supplierId, setSupplierId] = useState(purchase.supplierId);
    const [paymentTerms, setPaymentTerms] = useState(purchase.paymentTerms ?? 'Cash / COD');
    const [expectedDate, setExpectedDate] = useState(purchase.expectedDate ?? '');
    const [discountType, setDiscountType] = useState<'nominal' | 'percent'>(
        purchase.discountType === 'percent' ? 'percent' : 'nominal',
    );
    const [discountValue, setDiscountValue] = useState(purchase.discountValue ?? 0);
    const [taxPercent, setTaxPercent] = useState(purchase.taxPercent ?? 0);
    const [shippingCost, setShippingCost] = useState(purchase.shippingCost ?? 0);
    const [notes, setNotes] = useState(purchase.notes ?? '');
    const [lines, setLines] = useState(
        purchase.items.map((i) => ({
            product_id: i.productId,
            qty: i.qty,
            unit_cost: i.unitCost,
            discount_amount: i.discountAmount ?? 0,
            batch_number: i.batchNumber ?? '',
            expired_date: i.expiredDate ?? '',
        })),
    );
    const [submitting, setSubmitting] = useState(false);

    const subtotal = lines.reduce(
        (s, l) => s + Math.max(0, Math.max(0, l.qty) * Math.max(0, l.unit_cost) - Math.max(0, l.discount_amount)),
        0,
    );
    const poDiscountAmount =
        discountType === 'percent'
            ? Math.min(subtotal, (subtotal * Math.min(100, Math.max(0, discountValue))) / 100)
            : Math.min(subtotal, Math.max(0, discountValue));
    const afterDiscount = Math.max(0, subtotal - poDiscountAmount);
    const taxAmount = (afterDiscount * Math.min(100, Math.max(0, taxPercent))) / 100;
    const grandTotal = afterDiscount + taxAmount + Math.max(0, shippingCost);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!warehouseId || !supplierId || lines.some((l) => !l.product_id || l.qty <= 0)) {
            toast.error('Lengkapi gudang, supplier, produk, dan qty > 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            `/inventory/purchases/${purchase.id}/update`,
            {
                warehouse_id: warehouseId,
                supplier_id: supplierId,
                discount_type: discountType,
                discount_value: discountValue,
                tax_percent: taxPercent,
                shipping_cost: shippingCost,
                payment_terms: paymentTerms.trim() || null,
                expected_date: expectedDate || null,
                notes: notes.trim() || null,
                items: lines.map((l) => ({
                    product_id: l.product_id,
                    qty: l.qty,
                    unit_cost: l.unit_cost,
                    discount_amount: l.discount_amount,
                    batch_number: l.batch_number.trim() || null,
                    expired_date: l.expired_date || null,
                })),
            },
            {
                onSuccess: () => toast.success(`Draft ${purchase.poNumber} berhasil diperbarui.`),
                onError: (errors) => toast.error('Gagal memperbarui PO.', errors.supplier_id ?? errors.items),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`Edit ${purchase.poNumber} — Rahmie Clinic`} />

            <PageHeader
                title={`Edit Draft PO ${purchase.poNumber}`}
                description="Perbarui gudang tujuan, supplier, diskon, pajak, atau rincian item sebelum dipesan."
                actions={
                    <Link href={`/inventory/purchases/${purchase.id}`}>
                        <Button type="button" variant="secondary">
                            ← Batal
                        </Button>
                    </Link>
                }
            />

            <form onSubmit={handleSubmit} className="space-y-5 rounded-xl border border-slate-200 bg-white p-5">
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <SelectSearch
                        label="Gudang Penerima"
                        value={warehouseId}
                        onChange={setWarehouseId}
                        options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                    />
                    <SelectSearch
                        label="Supplier"
                        value={supplierId}
                        onChange={setSupplierId}
                        options={suppliers.map((s) => ({ value: s.id, label: `${s.code} — ${s.name}` }))}
                        createHref="/inventory/suppliers/create"
                        createLabel="Tambah Supplier Baru"
                    />
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Termin Pembayaran</label>
                        <select
                            value={paymentTerms}
                            onChange={(e) => setPaymentTerms(e.target.value)}
                            className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                        >
                            <option value="Cash / COD">Cash / COD</option>
                            <option value="NET 7">NET 7 Hari</option>
                            <option value="NET 14">NET 14 Hari</option>
                            <option value="NET 30">NET 30 Hari</option>
                            <option value="NET 60">NET 60 Hari</option>
                        </select>
                    </div>
                </div>

                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Estimasi Tanggal Kirim</label>
                        <Input type="date" value={expectedDate} onChange={(e) => setExpectedDate(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Catatan PO (Opsional)</label>
                        <Input
                            value={notes}
                            onChange={(e) => setNotes(e.target.value)}
                            placeholder="Instruksi pengiriman untuk supplier..."
                        />
                    </div>
                </div>

                <div className="space-y-2.5 rounded-xl border border-slate-200 bg-slate-50 p-4">
                    <div className="flex items-center justify-between">
                        <h2 className="text-sm font-semibold text-slate-800">Rincian Item PO</h2>
                        <Button
                            type="button"
                            size="sm"
                            variant="secondary"
                            onClick={() =>
                                setLines((prev) => [
                                    ...prev,
                                    {
                                        product_id: products[0]?.id ?? '',
                                        qty: 1,
                                        unit_cost: products[0]?.purchasePrice ?? 0,
                                        discount_amount: 0,
                                        batch_number: '',
                                        expired_date: '',
                                    },
                                ])
                            }
                        >
                            + Tambah Baris
                        </Button>
                    </div>

                    {lines.map((line, idx) => (
                        <div
                            key={idx}
                            className="grid grid-cols-1 gap-2.5 rounded-lg border border-slate-200 bg-white p-3 sm:grid-cols-12 sm:items-end"
                        >
                            <div className="sm:col-span-3">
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
                                                          unit_cost: p?.purchasePrice ?? row.unit_cost,
                                                      }
                                                    : row,
                                            ),
                                        );
                                    }}
                                    options={products.map((p) => ({ value: p.id, label: `${p.sku} — ${p.name}` }))}
                                    createHref="/inventory/products/create"
                                    createLabel="Tambah Produk Baru"
                                />
                            </div>
                            <div className="sm:col-span-1">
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
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">Harga Beli (Rp)</label>
                                <input
                                    type="text"
                                    inputMode="numeric"
                                    value={formatThousandsId(line.unit_cost)}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx ? { ...row, unit_cost: parseDigitsId(e.target.value) } : row,
                                            ),
                                        )
                                    }
                                    className="h-10 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    Diskon Item (Rp)
                                </label>
                                <input
                                    type="text"
                                    inputMode="numeric"
                                    value={formatThousandsId(line.discount_amount)}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx
                                                    ? { ...row, discount_amount: parseDigitsId(e.target.value) }
                                                    : row,
                                            ),
                                        )
                                    }
                                    className="h-10 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">No. Batch</label>
                                <Input
                                    value={line.batch_number}
                                    onChange={(e) =>
                                        setLines((prev) =>
                                            prev.map((row, i) =>
                                                i === idx ? { ...row, batch_number: e.target.value } : row,
                                            ),
                                        )
                                    }
                                    placeholder="Opsional"
                                />
                            </div>
                            <div className="sm:col-span-2 flex items-end gap-1.5">
                                <div className="flex-1">
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Expired</label>
                                    <Input
                                        type="date"
                                        value={line.expired_date}
                                        onChange={(e) =>
                                            setLines((prev) =>
                                                prev.map((row, i) =>
                                                    i === idx ? { ...row, expired_date: e.target.value } : row,
                                                ),
                                            )
                                        }
                                    />
                                </div>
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

                <div className="grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-slate-50 p-4 md:grid-cols-2">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Tipe Diskon PO</label>
                            <select
                                value={discountType}
                                onChange={(e) => setDiscountType(e.target.value === 'percent' ? 'percent' : 'nominal')}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-2.5 text-sm"
                            >
                                <option value="nominal">Nominal (Rp)</option>
                                <option value="percent">Persen (%)</option>
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Nilai Diskon {discountType === 'percent' ? '(%)' : '(Rp)'}
                            </label>
                            <input
                                type="text"
                                inputMode="numeric"
                                value={discountType === 'percent' ? discountValue : formatThousandsId(discountValue)}
                                onChange={(e) =>
                                    setDiscountValue(
                                        discountType === 'percent'
                                            ? Math.min(100, Math.max(0, Number(e.target.value) || 0))
                                            : parseDigitsId(e.target.value),
                                    )
                                }
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">PPN / Pajak (%)</label>
                            <input
                                type="number"
                                min={0}
                                max={100}
                                step="0.5"
                                value={taxPercent}
                                onChange={(e) => setTaxPercent(Math.min(100, Math.max(0, Number(e.target.value) || 0)))}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            />
                        </div>
                        <div className="sm:col-span-3">
                            <label className="mb-1 block text-xs font-medium text-slate-700">Ongkos Kirim (Rp)</label>
                            <input
                                type="text"
                                inputMode="numeric"
                                value={formatThousandsId(shippingCost)}
                                onChange={(e) => setShippingCost(parseDigitsId(e.target.value))}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            />
                        </div>
                    </div>

                    <div className="space-y-1.5 rounded-lg border border-slate-200 bg-white p-3.5 text-sm">
                        <div className="flex justify-between text-slate-600">
                            <span>Subtotal Item</span>
                            <Money amount={subtotal} />
                        </div>
                        <div className="flex justify-between text-slate-600">
                            <span>Diskon PO</span>
                            <span className="text-rose-600">
                                - <Money amount={poDiscountAmount} />
                            </span>
                        </div>
                        <div className="flex justify-between text-slate-600">
                            <span>PPN ({taxPercent}%)</span>
                            <Money amount={taxAmount} />
                        </div>
                        <div className="flex justify-between text-slate-600">
                            <span>Ongkos Kirim</span>
                            <Money amount={shippingCost} />
                        </div>
                        <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-bold text-slate-900">
                            <span>Grand Total PO</span>
                            <span className="text-teal-700">
                                <Money amount={grandTotal} />
                            </span>
                        </div>
                    </div>
                </div>

                <div className="flex flex-wrap items-center justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href={`/inventory/purchases/${purchase.id}`}>
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Perubahan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
