import { Head, Link, router } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { formatRupiah } from '@/lib/formatters';
import { formatValidationErrorSummary } from '@/lib/validation-id';
import { CompoundFulfillmentForm } from './CompoundFulfillmentForm';
import type { DirectSaleCatalogData, PharmacyOrderDetailData } from './types';
import { VisitBillingPanel } from './VisitBillingPanel';

interface EditableLine {
    product_id: string;
    unit_price: number;
    qty: number;
}

interface OrderEditViewProps {
    order: PharmacyOrderDetailData;
    catalog: DirectSaleCatalogData;
    detailHref: string;
    pageTitle: string;
}

export function OrderEditView({ order, catalog, detailHref, pageTitle }: OrderEditViewProps) {
    const [customerName, setCustomerName] = useState(order.customerName);
    const [customerPhone, setCustomerPhone] = useState(order.customerPhone ?? '');
    const [recommenderId, setRecommenderId] = useState(order.recommendedByEmployeeId ?? '');
    const fixedItems = order.items.filter((item) => !item.productId);
    const compounds = fixedItems.flatMap((item) => {
        const prescription = order.prescriptionItems?.find((entry) => entry.id === item.prescriptionItemId);
        return prescription?.isCompounded ? [{ item, prescription }] : [];
    });
    const [lines, setLines] = useState<EditableLine[]>(
        order.items
            .filter((item) => item.productId)
            .map((i) => ({ product_id: i.productId, unit_price: i.unitPrice, qty: i.qty })),
    );
    const [isSubmitting, setIsSubmitting] = useState(false);

    const productOptions: SelectSearchOption[] = useMemo(
        () =>
            catalog.products.map((p) => ({
                value: p.id,
                label: p.name,
                description: `${formatRupiah(p.sellPrice)} · Stok ${p.availableStock} ${p.unit}`,
                keywords: `${p.sku} ${p.name}`,
            })),
        [catalog.products],
    );

    const recommenderOptions: SelectSearchOption[] = useMemo(
        () => [
            { value: '', label: '— Tidak ada perekomendasi —' },
            ...catalog.recommenders.map((r) => ({
                value: r.id,
                label: `${r.name} (${r.roleLabel})`,
                keywords: `${r.name} ${r.roleLabel}`,
            })),
        ],
        [catalog.recommenders],
    );

    const productMap = useMemo(
        () => new Map(catalog.products.map((p) => [p.id, p])),
        [catalog.products],
    );

    const prescribedQtyByProduct = useMemo(() => {
        const map = new Map<string, number>();
        if (!order.prescriptionItems || order.prescriptionItems.length === 0) return map;
        const rxById = new Map(order.prescriptionItems.map((rx) => [rx.id, rx]));
        for (const item of order.items) {
            if (item.productId && item.prescriptionItemId) {
                const rx = rxById.get(item.prescriptionItemId);
                if (rx && !rx.isCompounded) {
                    map.set(item.productId, (map.get(item.productId) ?? 0) + rx.qty);
                }
            }
        }
        return map;
    }, [order.items, order.prescriptionItems]);

    const subtotal = useMemo(
        () =>
            lines.reduce((acc, line) => {
                return acc + Math.max(0, line.unit_price) * Math.max(1, line.qty);
            }, 0),
        [lines],
    );

    const addLine = () => {
        const first = catalog.products[0];
        if (!first) return;
        setLines((prev) => [...prev, { product_id: first.id, unit_price: first.sellPrice, qty: 1 }]);
    };

    const removeLine = (index: number) => {
        if (lines.length <= 1 && fixedItems.length === 0) {
            toast.error('Minimal 1 item', 'Order apotek harus memiliki minimal 1 item produk.');
            return;
        }
        setLines((prev) => prev.filter((_, idx) => idx !== index));
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (!order.canEdit) {
            toast.error(
                'Tidak dapat diubah',
                'Edit tersedia saat order menunggu pembayaran dan tagihan belum menerima pembayaran.',
            );
            return;
        }
        if (!customerName.trim()) {
            toast.error('Nama wajib diisi', 'Masukkan nama pelanggan / pasien.');
            return;
        }
        const qtyByProd = new Map<string, number>();
        for (const l of lines) {
            qtyByProd.set(l.product_id, (qtyByProd.get(l.product_id) ?? 0) + Math.max(1, Number(l.qty) || 1));
        }
        if (order.prescriptionItems && order.prescriptionItems.length > 0) {
            const rxById = new Map(order.prescriptionItems.map((rx) => [rx.id, rx]));
            const prescribedByProd = new Map<string, number>();
            for (const item of order.items) {
                if (item.productId && item.prescriptionItemId) {
                    const rx = rxById.get(item.prescriptionItemId);
                    if (rx && !rx.isCompounded) {
                        prescribedByProd.set(item.productId, (prescribedByProd.get(item.productId) ?? 0) + rx.qty);
                    }
                }
            }
            for (const [pid, reqQty] of qtyByProd.entries()) {
                const maxQty = prescribedByProd.get(pid);
                if (maxQty !== undefined && reqQty > maxQty) {
                    const prodName = catalog.products.find((p) => p.id === pid)?.name ?? 'Produk resep';
                    toast.error(
                        'Melebihi resep dokter',
                        `Jumlah ${prodName} (${reqQty} pcs) tidak boleh melebihi resep dokter (${maxQty} pcs) tanpa persetujuan dokter.`,
                    );
                    return;
                }
            }
        }
        for (const [pid, reqQty] of qtyByProd.entries()) {
            const prod = catalog.products.find((p) => p.id === pid);
            if (prod && reqQty > prod.availableStock) {
                toast.error(
                    'Stok tidak mencukupi',
                    `${prod.name}: diminta ${reqQty} pcs, tersedia ${prod.availableStock} pcs.`,
                );
                return;
            }
        }

        setIsSubmitting(true);
        router.post(
            `/pharmacy/orders/${order.id}/update`,
            {
                customer_name: customerName.trim(),
                customer_phone: customerPhone.trim() || null,
                recommended_by_employee_id: recommenderId || null,
                items: lines.map((l) => ({
                    product_id: l.product_id,
                    unit_price: Math.max(0, Number(l.unit_price) || 0),
                    qty: Math.max(1, Number(l.qty) || 1),
                })),
            },
            {
                onSuccess: () => {
                    toast.success('Order diperbarui', 'Item dan tagihan invoice kasir ikut diperbarui.');
                },
                onError: (errors) => {
                    toast.error('Gagal menyimpan perubahan order', formatValidationErrorSummary(errors));
                },
                onFinish: () => setIsSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`${pageTitle} ${order.billNumber}`} />

            <PageHeader
                title={`${pageTitle} — ${order.billNumber}`}
                description="Perubahan item otomatis memperbarui tagihan invoice yang belum dibayar di Kasir."
                actions={
                    <Link href={detailHref}>
                        <Button variant="secondary" size="sm">
                            ← Kembali ke Detail
                        </Button>
                    </Link>
                }
            />

            {order.visitBilling && (
                <div className="mb-6">
                    <VisitBillingPanel billing={order.visitBilling} treatments={order.visitTreatments ?? []} />
                </div>
            )}

            {!order.canEdit ? (
                <div className="rounded-xl border border-amber-200 bg-amber-50 p-5 text-sm text-amber-900">
                    Edit tersedia saat order menunggu pembayaran dan tagihan belum menerima pembayaran.
                </div>
            ) : (
                <form onSubmit={handleSubmit} className="space-y-6">
                    <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                        <h2 className="mb-4 text-sm font-semibold text-[var(--color-text-primary)]">
                            Data Pelanggan & Perekomendasi
                        </h2>
                        <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
                            <TextField
                                name="customer_name"
                                label="Nama Pembeli / Pasien"
                                value={customerName}
                                onChange={setCustomerName}
                                required
                            />
                            <TextField
                                name="customer_phone"
                                label="No. HP"
                                value={customerPhone}
                                onChange={setCustomerPhone}
                            />
                            <SelectSearch
                                label="Karyawan Perekomendasi"
                                options={recommenderOptions}
                                value={recommenderId}
                                onChange={(val) => setRecommenderId(val)}
                                placeholder="Pilih perawat / beautician / dokter..."
                            />
                        </div>
                    </div>

                    <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                        <div className="mb-4 flex items-center justify-between">
                            <h2 className="text-sm font-semibold text-[var(--color-text-primary)]">Item Apotek</h2>
                            <Button type="button" variant="secondary" size="sm" onClick={addLine}>
                                <Icon name="plus" size={14} />
                                Tambah Item
                            </Button>
                        </div>

                        <div className="space-y-3">
                            {fixedItems.map((item) => (
                                <div
                                    key={item.id}
                                    className="flex flex-wrap justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-sm"
                                >
                                    <div>
                                        <p className="font-medium">{item.productName}</p>
                                        <p className="text-xs text-slate-600">Jumlah ditagihkan {item.qty}</p>
                                    </div>
                                    <span className="tabular-nums">
                                        <Money amount={item.subtotal} />
                                    </span>
                                </div>
                            ))}
                            {lines.map((line, index) => {
                                const prod = productMap.get(line.product_id);
                                const prescribedMax = prescribedQtyByProduct.get(line.product_id);
                                const exceedsPrescription =
                                    prescribedMax !== undefined && line.qty > prescribedMax;
                                const exceedsStock = prod !== undefined && line.qty > prod.availableStock;
                                return (
                                    <div
                                        key={`${index}-${line.product_id}`}
                                        className="grid grid-cols-1 items-end gap-3 rounded-lg border border-[var(--color-border)] p-3 md:grid-cols-12"
                                    >
                                        <div className="md:col-span-5">
                                            <SelectSearch
                                                label="Produk / Obat"
                                                options={productOptions}
                                                value={line.product_id}
                                                onChange={(val) => {
                                                    const nextPrice = productMap.get(val)?.sellPrice;
                                                    setLines((prev) =>
                                                        prev.map((item, idx) =>
                                                            idx === index
                                                                ? {
                                                                      ...item,
                                                                      product_id: val,
                                                                      unit_price: nextPrice ?? item.unit_price,
                                                                  }
                                                                : item,
                                                        ),
                                                    );
                                                }}
                                                placeholder="Pilih produk..."
                                            />
                                            <div className="mt-1 flex flex-wrap gap-3 text-xs text-[var(--color-text-secondary)]">
                                                {prod && (
                                                    <span>
                                                        Stok tersedia:{' '}
                                                        <strong
                                                            className={
                                                                exceedsStock ? 'text-rose-600' : 'text-slate-700'
                                                            }
                                                        >
                                                            {prod.availableStock} {prod.unit}
                                                        </strong>
                                                    </span>
                                                )}
                                                {prescribedMax !== undefined && (
                                                    <span>
                                                        Batas resep dokter:{' '}
                                                        <strong
                                                            className={
                                                                exceedsPrescription
                                                                    ? 'text-rose-600'
                                                                    : 'text-teal-700'
                                                            }
                                                        >
                                                            {prescribedMax} pcs
                                                        </strong>
                                                    </span>
                                                )}
                                            </div>
                                            {exceedsPrescription && (
                                                <p className="mt-1 text-xs font-medium text-rose-600">
                                                    Tidak boleh melebihi resep dokter ({prescribedMax} pcs) tanpa
                                                    persetujuan dokter.
                                                </p>
                                            )}
                                            {!exceedsPrescription && exceedsStock && prod && (
                                                <p className="mt-1 text-xs font-medium text-rose-600">
                                                    Stok tidak mencukupi (tersedia {prod.availableStock} {prod.unit}).
                                                </p>
                                            )}
                                        </div>
                                        <div className="md:col-span-2">
                                            <p className="text-xs text-[var(--color-text-secondary)]">Harga Master</p>
                                            <p className="py-2 text-sm font-medium tabular-nums">
                                                <Money amount={line.unit_price} />
                                            </p>
                                        </div>
                                        <div className="md:col-span-2">
                                            <TextField
                                                name={`qty-${index}`}
                                                label="Qty"
                                                value={String(line.qty)}
                                                onChange={(val) =>
                                                    setLines((prev) =>
                                                        prev.map((item, idx) =>
                                                            idx === index ? { ...item, qty: Number(val) || 1 } : item,
                                                        ),
                                                    )
                                                }
                                            />
                                        </div>
                                        <div className="md:col-span-2">
                                            <p className="text-xs text-[var(--color-text-secondary)]">Subtotal</p>
                                            <p className="py-2 text-sm font-semibold tabular-nums">
                                                <Money amount={Math.max(0, line.unit_price) * Math.max(1, line.qty)} />
                                            </p>
                                        </div>
                                        <div className="flex justify-end md:col-span-1">
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="sm"
                                                onClick={() => removeLine(index)}
                                            >
                                                <Icon name="x" size={14} />
                                            </Button>
                                        </div>
                                    </div>
                                );
                            })}
                        </div>

                        <div className="mt-5 flex items-center justify-between border-t border-[var(--color-border)] pt-4">
                            <div>
                                <span className="text-sm font-medium text-[var(--color-text-secondary)]">
                                    Estimasi Subtotal Apotek
                                </span>
                                <p className="text-xs text-[var(--color-text-secondary)]">
                                    Promo produk aktif dihitung ulang saat disimpan.
                                </p>
                            </div>
                            <span className="text-lg font-bold tabular-nums text-[var(--color-primary)]">
                                <Money amount={subtotal + fixedItems.reduce((sum, item) => sum + item.subtotal, 0)} />
                            </span>
                        </div>
                    </div>

                    <FormActions
                        onCancel={() => router.visit(detailHref)}
                        submitLabel="Simpan Perubahan Order"
                        submitting={isSubmitting}
                    />
                </form>
            )}
            {order.canEdit && compounds.length > 0 && (
                <section className="mt-6 space-y-3" aria-labelledby="compound-preparation-heading">
                    <h2 id="compound-preparation-heading" className="text-sm font-semibold text-teal-800">
                        Obat racikan ({compounds.length})
                    </h2>
                    {compounds.map(({ item, prescription }) => (
                        <CompoundFulfillmentForm
                            key={JSON.stringify([item.id, item.qty, item.ingredientPlan, item.preparationDetails])}
                            orderId={order.id}
                            item={item}
                            prescription={prescription}
                            options={productOptions}
                        />
                    ))}
                </section>
            )}
        </AppShell>
    );
}
