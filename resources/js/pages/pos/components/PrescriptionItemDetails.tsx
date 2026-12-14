import type { ReactNode } from 'react';
import { formatRupiah } from '@/lib/formatters';
import type { PosCatalogItem, PosPrescriptionItemSummary } from '../types';

function PrescriptionField({ label, value, className }: { label: string; value: ReactNode; className?: string }) {
    return (
        <div className={className}>
            <dt className="mb-1 text-xs font-medium text-slate-600">{label}</dt>
            <dd className="min-h-9 rounded-md border border-slate-200 bg-white px-2.5 py-2 text-sm text-slate-800 wrap-anywhere">
                {value || '—'}
            </dd>
        </div>
    );
}

export function scaledIngredientQty(qty: string | null, fulfillmentQty: number, prescribedQty: number) {
    const initial = qty?.trim() ? Number(qty) : 1;
    return Math.max(
        1,
        Math.ceil((Number.isFinite(initial) ? initial : 1) * (fulfillmentQty / Math.max(1, prescribedQty))),
    );
}

export function PrescriptionItemDetails({
    item,
    catalog,
    fulfillmentQty,
}: {
    item: PosPrescriptionItemSummary;
    catalog?: PosCatalogItem[];
    fulfillmentQty?: number;
}) {
    return (
        <div className="space-y-3">
            <p className="text-xs font-semibold text-slate-700">Rincian resep dokter</p>
            <dl className="grid min-w-0 grid-cols-1 gap-2.5 sm:grid-cols-2 xl:grid-cols-4">
                <PrescriptionField label={item.isCompounded ? 'Nama racikan' : 'Nama obat'} value={item.productName} />
                {item.isCompounded ? (
                    <PrescriptionField label="Bentuk akhir" value={item.dosageForm} />
                ) : (
                    <>
                        <PrescriptionField label="Dosis per kali" value={item.dosePerUnit} />
                        <PrescriptionField label="Frekuensi" value={item.frequency} />
                        <PrescriptionField label="Rute" value={item.route} />
                        <PrescriptionField
                            label="Durasi"
                            value={item.durationDays === null ? null : `${item.durationDays} hari`}
                        />
                    </>
                )}
                <PrescriptionField label="Jumlah diresepkan" value={item.qty} />
                <PrescriptionField
                    label="Aturan pakai (signa)"
                    value={item.dosageInstruction}
                    className={item.isCompounded ? undefined : 'sm:col-span-2'}
                />
            </dl>
            {item.isCompounded && item.ingredients.length > 0 && (
                <div className="rounded-lg border border-slate-200 bg-white p-3">
                    <p className="text-sm font-semibold text-slate-800">
                        Komposisi bahan obat ({item.ingredients.length})
                    </p>
                    <table className="mt-2 w-full table-fixed text-left text-sm">
                        <thead className="text-xs font-medium text-slate-600">
                            <tr>
                                <th scope="col" className="w-1/2 pb-1 pr-2 font-medium">
                                    Bahan
                                </th>
                                <th scope="col" className="pb-1 pr-2 font-medium">
                                    Dosis
                                </th>
                                <th scope="col" className="pb-1 font-medium">
                                    Jumlah pada resep
                                </th>
                                {catalog && (
                                    <th scope="col" className="pb-1 pl-2 font-medium">
                                        Harga per unit
                                    </th>
                                )}
                                {fulfillmentQty != null && (
                                    <th scope="col" className="pb-1 pl-2 font-medium">
                                        Perkiraan ambil
                                    </th>
                                )}
                                {catalog && fulfillmentQty != null && (
                                    <th scope="col" className="pb-1 pl-2 font-medium">
                                        Subtotal katalog
                                    </th>
                                )}
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-100">
                            {item.ingredients.map((ingredient, index) => {
                                const product = catalog?.find((entry) => entry.id === ingredient.productId);
                                const pickupQty =
                                    ingredient.productId && fulfillmentQty != null && fulfillmentQty > 0
                                        ? scaledIngredientQty(ingredient.qty, fulfillmentQty, item.qty)
                                        : null;
                                return (
                                    <tr key={`${ingredient.productId ?? ingredient.name}-${index}`}>
                                        <td className="py-2 pr-2 wrap-anywhere">
                                            {ingredient.name}
                                            {product && <p className="text-xs text-slate-600">Stok {product.stock}</p>}
                                        </td>
                                        <td className="py-2 pr-2 wrap-anywhere">{ingredient.strength || '—'}</td>
                                        <td className="py-2 wrap-anywhere tabular-nums">{ingredient.qty || '—'}</td>
                                        {catalog && (
                                            <td className="py-2 pl-2 tabular-nums">
                                                {product ? formatRupiah(product.price) : '—'}
                                            </td>
                                        )}
                                        {fulfillmentQty != null && (
                                            <td className="py-2 pl-2 tabular-nums">{pickupQty ?? '—'}</td>
                                        )}
                                        {catalog && fulfillmentQty != null && (
                                            <td className="py-2 pl-2 tabular-nums">
                                                {pickupQty != null && product
                                                    ? formatRupiah(pickupQty * product.price)
                                                    : '—'}
                                            </td>
                                        )}
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}
            {item.notes && (
                <dl>
                    <PrescriptionField
                        label={item.isCompounded ? 'Instruksi racikan' : 'Instruksi tambahan'}
                        value={item.notes}
                    />
                </dl>
            )}
        </div>
    );
}
