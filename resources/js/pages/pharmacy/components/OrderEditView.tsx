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
import { formatRupiah, formatThousandsId, parseDigitsId } from '@/lib/formatters';
import type { DirectSaleCatalogData, PharmacyOrderDetailData } from './types';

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
    const [lines, setLines] = useState<EditableLine[]>(
        order.items.map((i) => ({ product_id: i.productId, unit_price: i.unitPrice, qty: i.qty })),
    );
    const [isSubmitting, setIsSubmitting] = useState(false);

    const productOptions: SelectSearchOption[] = useMemo(
        () =>
            catalog.products.map((p) => ({
                value: p.id,
                label: `${p.name} — ${formatRupiah(p.sellPrice)}`,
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

    const productPriceMap = useMemo(
        () => new Map(catalog.products.map((p) => [p.id, p.sellPrice])),
        [catalog.products],
    );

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
        if (lines.length <= 1) {
            toast.error('Minimal 1 item', 'Order apotek harus memiliki minimal 1 item produk.');
            return;
        }
        setLines((prev) => prev.filter((_, idx) => idx !== index));
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (!order.canEdit) {
            toast.error('Tidak dapat diubah', 'Order yang sudah dibayar atau diserahkan tidak dapat diedit.');
            return;
        }
        if (!customerName.trim()) {
            toast.error('Nama wajib diisi', 'Masukkan nama pelanggan / pasien.');
            return;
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
                onError: () => {
                    toast.error('Gagal menyimpan', 'Periksa kembali data order atau status pembayaran.');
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

            {!order.canEdit ? (
                <div className="rounded-xl border border-amber-200 bg-amber-50 p-5 text-sm text-amber-900">
                    Order ini sudah berstatus <strong>{order.handoverStatus}</strong> sehingga tidak dapat diedit lagi.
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
                            <h2 className="text-sm font-semibold text-[var(--color-text-primary)]">Daftar Item</h2>
                            <Button type="button" variant="secondary" size="sm" onClick={addLine}>
                                <Icon name="plus" size={14} />
                                Tambah Item
                            </Button>
                        </div>

                        <div className="space-y-3">
                            {lines.map((line, index) => {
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
                                                    const nextPrice = productPriceMap.get(val);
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
                                        </div>
                                        <div className="md:col-span-2">
                                            <TextField
                                                name={`unit-price-${index}`}
                                                label="Harga"
                                                value={formatThousandsId(line.unit_price)}
                                                onChange={(val) =>
                                                    setLines((prev) =>
                                                        prev.map((item, idx) =>
                                                            idx === index
                                                                ? { ...item, unit_price: parseDigitsId(val) }
                                                                : item,
                                                        ),
                                                    )
                                                }
                                            />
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
                                    Estimasi Subtotal Baru
                                </span>
                                <p className="text-xs text-[var(--color-text-secondary)]">
                                    Promo produk aktif dihitung ulang saat disimpan.
                                </p>
                            </div>
                            <span className="text-lg font-bold tabular-nums text-[var(--color-primary)]">
                                <Money amount={subtotal} />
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
        </AppShell>
    );
}
