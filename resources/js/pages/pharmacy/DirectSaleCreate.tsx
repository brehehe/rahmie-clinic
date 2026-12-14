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
import type { DirectSaleCatalogData } from './components/types';

interface DirectSaleLineDraft {
    product_id: string;
    unit_price: number;
    qty: number;
}

export default function DirectSaleCreate({
    catalog,
    branchName,
}: {
    catalog: DirectSaleCatalogData;
    branchName: string;
}) {
    const [patientId, setPatientId] = useState('');
    const [customerName, setCustomerName] = useState('');
    const [customerPhone, setCustomerPhone] = useState('');
    const [recommenderId, setRecommenderId] = useState('');
    const [lines, setLines] = useState<DirectSaleLineDraft[]>(
        catalog.products[0]
            ? [{ product_id: catalog.products[0].id, unit_price: catalog.products[0].sellPrice, qty: 1 }]
            : [],
    );
    const [isSubmitting, setIsSubmitting] = useState(false);

    const patientOptions: SelectSearchOption[] = useMemo(
        () => [
            { value: '', label: '— Pembeli Umum (Walk-in) —' },
            ...catalog.patients.map((p) => ({
                value: p.id,
                label: `${p.patient_code} — ${p.name}`,
                keywords: `${p.patient_code} ${p.name} ${p.phone ?? ''}`,
            })),
        ],
        [catalog.patients],
    );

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
            { value: '', label: '— Tanpa perekomendasi —' },
            ...catalog.recommenders.map((r) => ({
                value: r.id,
                label: `${r.name} (${r.roleLabel})`,
                keywords: `${r.name} ${r.roleLabel}`,
            })),
        ],
        [catalog.recommenders],
    );

    const productMap = useMemo(() => new Map(catalog.products.map((p) => [p.id, p])), [catalog.products]);

    const handlePatientChange = (val: string) => {
        setPatientId(val);
        const found = catalog.patients.find((p) => p.id === val);
        if (found) {
            setCustomerName(found.name);
            setCustomerPhone(found.phone ?? '');
        }
    };

    const addLine = () => {
        const first = catalog.products[0];
        if (!first) return;
        setLines((prev) => [...prev, { product_id: first.id, unit_price: first.sellPrice, qty: 1 }]);
    };

    const removeLine = (index: number) => {
        if (lines.length <= 1) {
            toast.error('Minimal 1 produk', 'Tambahkan minimal satu produk bebas untuk transaksi OTC.');
            return;
        }
        setLines((prev) => prev.filter((_, idx) => idx !== index));
    };

    const total = useMemo(
        () =>
            lines.reduce((acc, line) => {
                return acc + Math.max(0, line.unit_price) * Math.max(1, line.qty);
            }, 0),
        [lines],
    );

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (!customerName.trim()) {
            toast.error('Nama pembeli wajib diisi', 'Isi nama pembeli atau pilih dari daftar pasien.');
            return;
        }
        if (lines.length === 0) {
            toast.error('Belum ada produk', 'Tambahkan minimal satu produk OTC.');
            return;
        }

        const payloadItems = lines.map((line) => {
            const product = productMap.get(line.product_id);
            return {
                product_id: line.product_id,
                product_name: product?.name ?? 'Produk Apotek',
                qty: Math.max(1, Number(line.qty) || 1),
                unit_price: Math.max(0, Number(line.unit_price) || 0),
            };
        });

        setIsSubmitting(true);
        router.post(
            '/pharmacy/direct-sales',
            {
                patient_id: patientId || null,
                recommended_by_employee_id: recommenderId || null,
                customer_name: customerName.trim(),
                customer_phone: customerPhone.trim() || null,
                items: payloadItems,
            },
            {
                onSuccess: () => {
                    toast.success('Penjualan OTC dibuat', 'Tagihan diteruskan ke Kasir untuk pembayaran.');
                },
                onError: () => {
                    toast.error('Gagal membuat transaksi', 'Pastikan seluruh produk adalah produk bebas (non-resep).');
                },
                onFinish: () => setIsSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Buat Penjualan Langsung (OTC)" />

            <PageHeader
                title="Buat Penjualan Langsung (OTC)"
                description={`Transaksi produk bebas / skincare tanpa resep dokter — ${branchName}`}
                actions={
                    <Link href="/pharmacy/direct-sales">
                        <Button variant="secondary" size="sm">
                            ← Daftar Penjualan
                        </Button>
                    </Link>
                }
            />

            <form onSubmit={handleSubmit} className="space-y-6">
                <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                    <h2 className="mb-4 text-sm font-semibold text-[var(--color-text-primary)]">
                        Identitas Pembeli & Perekomendasi
                    </h2>
                    <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                        <SelectSearch
                            label="Pilih Pasien Terdaftar (Opsional)"
                            options={patientOptions}
                            value={patientId}
                            onChange={handlePatientChange}
                            placeholder="Cari nama atau kode pasien..."
                            createHref="/patients"
                            createLabel="Tambah Pasien Baru"
                        />
                        <SelectSearch
                            label="Karyawan Perekomendasi (Komisi)"
                            options={recommenderOptions}
                            value={recommenderId}
                            onChange={setRecommenderId}
                            placeholder="Pilih perawat / beautician / dokter..."
                        />
                        <TextField
                            name="customer_name"
                            label="Nama Pembeli"
                            placeholder="Mis. Ibu Sari / Walk-in"
                            value={customerName}
                            onChange={setCustomerName}
                            required
                        />
                        <TextField
                            name="customer_phone"
                            label="No. HP Pembeli"
                            placeholder="0812..."
                            value={customerPhone}
                            onChange={setCustomerPhone}
                        />
                    </div>
                </div>

                <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                    <div className="mb-4 flex items-center justify-between">
                        <div>
                            <h2 className="text-sm font-semibold text-[var(--color-text-primary)]">
                                Daftar Produk Bebas (OTC)
                            </h2>
                            <p className="text-xs text-[var(--color-text-secondary)]">
                                Produk resep dokter otomatis diblokir pada form penjualan langsung.
                            </p>
                        </div>
                        <Button type="button" variant="secondary" size="sm" onClick={addLine}>
                            <Icon name="plus" size={14} />
                            Tambah Produk
                        </Button>
                    </div>

                    <div className="space-y-3">
                        {lines.map((line, index) => {
                            const lineTotal = Math.max(0, line.unit_price) * Math.max(1, line.qty);
                            return (
                                <div
                                    key={`${index}-${line.product_id}`}
                                    className="grid grid-cols-1 items-end gap-3 rounded-lg border border-[var(--color-border)] p-3 md:grid-cols-12"
                                >
                                    <div className="md:col-span-5">
                                        <SelectSearch
                                            label="Produk"
                                            options={productOptions}
                                            value={line.product_id}
                                            onChange={(val) => {
                                                const picked = productMap.get(val);
                                                setLines((prev) =>
                                                    prev.map((item, idx) =>
                                                        idx === index
                                                            ? {
                                                                  ...item,
                                                                  product_id: val,
                                                                  unit_price: picked?.sellPrice ?? item.unit_price,
                                                              }
                                                            : item,
                                                    ),
                                                );
                                            }}
                                            placeholder="Pilih produk OTC..."
                                            createHref="/inventory/products/create"
                                            createLabel="Tambah Produk Baru"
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
                                            <Money amount={lineTotal} />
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
                                Total Sebelum Diskon
                            </span>
                            <p className="text-xs text-[var(--color-text-secondary)]">
                                Promo produk aktif diterapkan otomatis saat transaksi dibuat.
                            </p>
                        </div>
                        <span className="text-lg font-bold tabular-nums text-[var(--color-primary)]">
                            <Money amount={total} />
                        </span>
                    </div>
                </div>

                <FormActions
                    onCancel={() => router.visit('/pharmacy/direct-sales')}
                    submitLabel="Buat Transaksi & Teruskan ke Kasir"
                    submitting={isSubmitting}
                />
            </form>
        </AppShell>
    );
}
