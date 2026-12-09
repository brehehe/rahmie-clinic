import { router } from '@inertiajs/react';
import { type FormEvent, useEffect, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatRupiah, formatThousandsId, parseDigitsId } from '@/lib/formatters';
import type { PosCatalogItem, PosInvoiceRow, PosPatientOption } from '../types';

interface DraftLine {
    source_id: string;
    item_type: string;
    description: string;
    unit_price: number;
    qty: number;
}

function catalogItemType(item: PosCatalogItem): string {
    return item.kind === 'Tindakan' ? 'treatment' : 'pharmacy';
}

export function PosInvoiceEditorModal({
    open,
    mode,
    invoice,
    catalogItems,
    patients,
    onClose,
}: {
    open: boolean;
    mode: 'create' | 'edit';
    invoice: PosInvoiceRow | null;
    catalogItems: PosCatalogItem[];
    patients: PosPatientOption[];
    onClose: () => void;
}) {
    const [patientId, setPatientId] = useState('');
    const [lines, setLines] = useState<DraftLine[]>([]);
    const [submitting, setSubmitting] = useState(false);

    const catalogMap = useMemo(() => new Map(catalogItems.map((c) => [c.id, c])), [catalogItems]);

    useEffect(() => {
        if (!open) return;
        if (mode === 'edit' && invoice) {
            setPatientId(invoice.patientId ?? '');
            setLines(
                invoice.items.map((it) => {
                    const matched = catalogItems.find((c) => c.name === it.description);
                    return {
                        source_id: matched?.id ?? it.id,
                        item_type: it.itemType,
                        description: it.description,
                        unit_price: it.unitPrice,
                        qty: it.qty,
                    };
                }),
            );
        } else {
            setPatientId('');
            const first = catalogItems[0];
            setLines(
                first
                    ? [
                          {
                              source_id: first.id,
                              item_type: catalogItemType(first),
                              description: first.name,
                              unit_price: first.price,
                              qty: 1,
                          },
                      ]
                    : [],
            );
        }
    }, [open, mode, invoice?.id]);

    const patientOptions: SelectSearchOption[] = useMemo(
        () => [
            { value: '', label: '— Pelanggan Umum (Walk-in) —' },
            ...patients.map((p) => ({
                value: p.id,
                label: `${p.patientCode} — ${p.name}`,
                keywords: `${p.patientCode} ${p.name} ${p.phone ?? ''}`,
            })),
        ],
        [patients],
    );

    const catalogOptions: SelectSearchOption[] = useMemo(
        () =>
            catalogItems.map((c) => ({
                value: c.id,
                label: `${c.name} (${c.kind}) — ${formatRupiah(c.price)}${
                    c.stock !== null ? ` · Stok ${c.stock}` : ''
                }`,
                keywords: `${c.code} ${c.name} ${c.kind}`,
            })),
        [catalogItems],
    );

    const addLine = () => {
        const first = catalogItems[0];
        if (!first) return;
        setLines((prev) => [
            ...prev,
            {
                source_id: first.id,
                item_type: catalogItemType(first),
                description: first.name,
                unit_price: first.price,
                qty: 1,
            },
        ]);
    };

    const removeLine = (index: number) => {
        if (lines.length <= 1) {
            toast.error('Minimal 1 item', 'Billing harus memiliki minimal satu item.');
            return;
        }
        setLines((prev) => prev.filter((_, i) => i !== index));
    };

    const grandTotal = useMemo(
        () => lines.reduce((sum, l) => sum + Math.max(0, l.unit_price) * Math.max(1, l.qty), 0),
        [lines],
    );

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (lines.length === 0) {
            toast.error('Belum ada item', 'Tambahkan minimal satu produk atau layanan.');
            return;
        }

        const qtyByProduct = new Map<string, number>();
        for (const l of lines) {
            if (l.item_type === 'pharmacy') {
                qtyByProduct.set(l.source_id, (qtyByProduct.get(l.source_id) ?? 0) + l.qty);
            }
        }
        for (const [pid, totalQty] of qtyByProduct.entries()) {
            const cat = catalogMap.get(pid);
            if (cat && cat.stock !== null && totalQty > cat.stock) {
                toast.error(
                    'Melebihi stok tersedia',
                    `Total qty ${cat.name} (${totalQty}) melebihi stok (${cat.stock}).`,
                );
                return;
            }
        }

        const payloadItems = lines.map((l) => ({
            item_type: l.item_type,
            source_id: l.source_id,
            description: l.description,
            qty: Math.max(1, Number(l.qty) || 1),
            unit_price: String(Math.max(0, Number(l.unit_price) || 0)),
        }));

        setSubmitting(true);
        if (mode === 'create') {
            router.post(
                '/pos/invoices',
                {
                    patient_id: patientId || null,
                    items: payloadItems,
                },
                {
                    preserveScroll: true,
                    onSuccess: () => {
                        toast.success('Billing dibuat', 'Tagihan baru siap dibayar di kasir.');
                        onClose();
                    },
                    onError: () => {
                        toast.error('Gagal membuat billing', 'Periksa item dan harga yang dimasukkan.');
                    },
                    onFinish: () => setSubmitting(false),
                },
            );
        } else if (invoice) {
            router.post(
                `/pos/invoices/${invoice.id}/update`,
                { items: payloadItems },
                {
                    preserveScroll: true,
                    onSuccess: () => {
                        toast.success('Billing diperbarui', `Item pada ${invoice.invoiceNumber} telah disimpan.`);
                        onClose();
                    },
                    onError: () => {
                        toast.error('Gagal mengubah billing', 'Pastikan tagihan belum dibayar atau dibatalkan.');
                    },
                    onFinish: () => setSubmitting(false),
                },
            );
        }
    };

    return (
        <Modal
            open={open}
            onClose={onClose}
            size="lg"
            title={mode === 'create' ? 'Buat Billing Baru (Kasir)' : `Edit Item Billing — ${invoice?.invoiceNumber}`}
        >
            <form onSubmit={handleSubmit} className="space-y-4">
                {mode === 'create' && (
                    <SelectSearch
                        label="Pilih Pasien (Opsional)"
                        options={patientOptions}
                        value={patientId}
                        onChange={setPatientId}
                        placeholder="Cari pasien atau pilih Walk-in..."
                        createHref="/patients"
                        createLabel="Tambah Pasien Baru"
                    />
                )}

                <div className="space-y-2.5">
                    <div className="flex items-center justify-between">
                        <span className="text-xs font-semibold text-slate-700">Daftar Item Produk &amp; Layanan</span>
                        <Button type="button" variant="secondary" size="sm" onClick={addLine}>
                            <Icon name="plus" size={14} />
                            Tambah Item
                        </Button>
                    </div>

                    <div className="max-h-[320px] space-y-2 overflow-y-auto pr-1">
                        {lines.map((line, index) => {
                            const cat = catalogMap.get(line.source_id);
                            return (
                                <div
                                    key={`${index}-${line.source_id}`}
                                    className="grid grid-cols-1 items-end gap-2 rounded-lg border border-slate-200 bg-slate-50 p-2.5 md:grid-cols-12"
                                >
                                    <div className="md:col-span-5">
                                        <SelectSearch
                                            label="Produk / Layanan"
                                            options={catalogOptions}
                                            value={line.source_id}
                                            onChange={(val) => {
                                                const picked = catalogMap.get(val);
                                                if (!picked) return;
                                                setLines((prev) =>
                                                    prev.map((item, i) =>
                                                        i === index
                                                            ? {
                                                                  ...item,
                                                                  source_id: picked.id,
                                                                  item_type: catalogItemType(picked),
                                                                  description: picked.name,
                                                                  unit_price: picked.price,
                                                              }
                                                            : item,
                                                    ),
                                                );
                                            }}
                                            placeholder="Pilih produk atau layanan..."
                                            createHref="/inventory/products/create"
                                            createLabel="Tambah Produk Baru"
                                        />
                                    </div>
                                    <div className="md:col-span-2">
                                        <TextField
                                            name={`price-${index}`}
                                            label="Harga"
                                            value={formatThousandsId(line.unit_price)}
                                            onChange={(val) =>
                                                setLines((prev) =>
                                                    prev.map((item, i) =>
                                                        i === index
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
                                            label={
                                                cat?.stock !== null && cat?.stock !== undefined
                                                    ? `Qty (Stok ${cat.stock})`
                                                    : 'Qty'
                                            }
                                            value={String(line.qty)}
                                            onChange={(val) => {
                                                const parsed = Math.max(1, Number(val) || 1);
                                                const maxStock = cat?.stock ?? null;
                                                const clamped =
                                                    maxStock !== null && parsed > maxStock
                                                        ? (toast.error(
                                                              'Batas stok tercapai',
                                                              `Stok ${cat?.name ?? 'produk'} tersisa ${maxStock}.`,
                                                          ),
                                                          Math.max(1, maxStock))
                                                        : parsed;
                                                setLines((prev) =>
                                                    prev.map((item, i) =>
                                                        i === index ? { ...item, qty: clamped } : item,
                                                    ),
                                                );
                                            }}
                                        />
                                    </div>
                                    <div className="md:col-span-2">
                                        <p className="text-[11px] text-slate-500">Subtotal</p>
                                        <p className="py-2 text-xs font-bold tabular-nums">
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
                </div>

                <div className="flex items-center justify-between rounded-lg border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-sm">
                    <div>
                        <span className="font-medium text-slate-600">Total Sebelum Diskon</span>
                        <p className="text-[11px] text-slate-500">Promo aktif diterapkan otomatis saat disimpan.</p>
                    </div>
                    <span className="text-base font-bold text-[#1778c2] tabular-nums">
                        <Money amount={grandTotal} />
                    </span>
                </div>

                <FormActions
                    onCancel={onClose}
                    submitLabel={mode === 'create' ? 'Simpan Billing Baru' : 'Simpan Perubahan'}
                    submitting={submitting}
                />
            </form>
        </Modal>
    );
}
