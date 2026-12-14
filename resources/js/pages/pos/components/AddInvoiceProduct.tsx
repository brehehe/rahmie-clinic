import { useForm } from '@inertiajs/react';
import { useId } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { formatRupiah } from '@/lib/formatters';
import type { PosCatalogItem } from '../types';

export function AddInvoiceProduct({
    invoiceId,
    catalog,
    onClose,
}: {
    invoiceId: string;
    catalog: PosCatalogItem[];
    onClose: () => void;
}) {
    const qtyId = useId();
    const form = useForm({ product_id: '', qty: 1 });
    const products = catalog.filter((item) => item.kind === 'Produk OTC');
    const selected = products.find((item) => item.id === form.data.product_id);
    const canAdd = selected && form.data.qty > 0 && form.data.qty <= (selected.stock ?? 0);

    return (
        <form
            className="mb-3 space-y-3 rounded-lg border border-teal-200 bg-teal-50/30 p-3"
            onSubmit={(event) => {
                event.preventDefault();
                if (!canAdd || form.processing) return;
                form.post(`/pos/invoices/${invoiceId}/items`, {
                    preserveScroll: true,
                    onSuccess: () => {
                        toast.success('Produk ditambahkan ke tagihan');
                        onClose();
                    },
                    onError: () => toast.error('Produk belum ditambahkan', 'Periksa produk dan jumlah.'),
                    onHttpException: () => {
                        toast.error('Produk belum ditambahkan', 'Periksa stok dan status pembayaran.');
                        return false;
                    },
                });
            }}
        >
            <div className="grid items-end gap-3 sm:grid-cols-[minmax(0,1fr)_7rem_auto]">
                <SelectSearch
                    label="Produk"
                    value={form.data.product_id}
                    disabled={form.processing}
                    onChange={(id) => form.setData({ product_id: id, qty: 1 })}
                    options={products.map((item) => ({
                        value: item.id,
                        label: item.name,
                        description: `${formatRupiah(item.price)} · Stok ${item.stock ?? 0}`,
                        keywords: item.code,
                    }))}
                />
                <div className="grid gap-1">
                    <label htmlFor={qtyId} className="text-xs font-medium text-slate-700">
                        Jumlah
                    </label>
                    <input
                        id={qtyId}
                        type="number"
                        min={1}
                        max={selected?.stock ?? undefined}
                        required
                        value={form.data.qty || ''}
                        disabled={form.processing}
                        className="min-h-9 w-full rounded-md border border-slate-300 bg-white px-2 text-sm"
                        onChange={(event) => form.setData('qty', Number(event.target.value))}
                    />
                </div>
                <div className="flex items-center gap-2">
                    <Button type="button" variant="outline" size="sm" disabled={form.processing} onClick={onClose}>
                        Batal
                    </Button>
                    <Button type="submit" size="sm" disabled={!canAdd} loading={form.processing}>
                        Tambahkan
                    </Button>
                </div>
            </div>
            {selected && (
                <p className="text-xs text-slate-700">
                    Stok {selected.stock ?? 0} · <Money amount={selected.price} /> per unit · Subtotal{' '}
                    <strong>
                        <Money amount={selected.price * form.data.qty} />
                    </strong>
                </p>
            )}
        </form>
    );
}
