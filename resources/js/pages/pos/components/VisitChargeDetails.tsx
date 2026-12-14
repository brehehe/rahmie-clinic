import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import type { PosCatalogItem, PosInvoiceRow } from '../types';
import { PrescriptionItemDetails } from './PrescriptionItemDetails';

export function VisitChargeDetails({
    invoice,
    catalog,
    onIncludeTreatments,
    includingTreatments,
    hasUnsavedCharges,
}: {
    invoice: PosInvoiceRow;
    catalog: PosCatalogItem[];
    onIncludeTreatments?: () => void;
    includingTreatments: boolean;
    hasUnsavedCharges: boolean;
}) {
    const billing = invoice.visitBilling;
    const billedItems = [...invoice.items, ...(invoice.relatedInvoiceItems ?? [])];
    const pending = invoice.visitTreatments ?? [];
    const hasPending = Boolean(billing?.unbilledTreatmentCount);
    const groups = [
        {
            label: 'Tindakan',
            total: billing && billing.billedTreatmentTotal + billing.unbilledTreatmentTotal,
            items: billedItems.filter((item) => item.itemType === 'treatment'),
            pending,
        },
        {
            label: 'Resep Obat',
            total: billing?.billedPrescriptionTotal,
            items: billedItems.filter((item) => item.itemType === 'pharmacy'),
            pending: [],
        },
        {
            label: 'Biaya lain dan penyesuaian',
            total: billing?.otherTotal,
            items: billedItems.filter((item) => item.itemType !== 'treatment' && item.itemType !== 'pharmacy'),
            pending: [],
        },
    ];

    return (
        <div className="space-y-3">
            {groups.map((group) => {
                const total = group.total ?? group.items.reduce((sum, item) => sum + item.lineTotal, 0);
                if (!billing && group.items.length === 0 && group.pending.length === 0) return null;
                return (
                    <section key={group.label} className="overflow-hidden rounded-lg border border-slate-200">
                        <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 bg-slate-50 px-3 py-2.5">
                            <h5 className="text-xs font-semibold text-slate-800">{group.label}</h5>
                            <span className="text-sm font-semibold tabular-nums">
                                <Money amount={total} />
                            </span>
                        </div>
                        {group.items.length > 0 || group.pending.length > 0 ? (
                            <ul className="divide-y divide-slate-100 px-3">
                                {group.items.map((item) => {
                                    const stock = catalog.find(
                                        (product) => product.id === item.catalogProductId,
                                    )?.stock;
                                    return (
                                        <li
                                            key={item.id}
                                            className="flex flex-wrap justify-between gap-x-4 gap-y-1 py-2.5"
                                        >
                                            <div className="min-w-0 flex-1 wrap-anywhere">
                                                <p className="text-sm font-medium text-slate-900">{item.description}</p>
                                                {stock != null && (
                                                    <p className="text-xs text-slate-600">Stok tersedia {stock}</p>
                                                )}
                                                {item.prescriptionItem ? (
                                                    <details className="mt-1">
                                                        <summary className="cursor-pointer text-xs font-medium text-teal-700">
                                                            Lihat rincian resep
                                                        </summary>
                                                        <div className="my-2 rounded-lg border border-slate-200 bg-slate-50 p-3">
                                                            <PrescriptionItemDetails
                                                                item={item.prescriptionItem}
                                                                catalog={catalog}
                                                            />
                                                        </div>
                                                    </details>
                                                ) : (
                                                    item.detailSubtitle && (
                                                        <p className="mt-0.5 text-xs text-slate-600">
                                                            {item.detailSubtitle}
                                                        </p>
                                                    )
                                                )}
                                                {item.billingNote && (
                                                    <p className="mt-0.5 text-xs text-slate-700 whitespace-pre-wrap wrap-anywhere">
                                                        {item.billingNote}
                                                    </p>
                                                )}
                                                <p className="mt-0.5 text-xs text-slate-600 tabular-nums">
                                                    {item.qty} × <Money amount={item.unitPrice} />
                                                    {item.discountAmount > 0 && (
                                                        <>
                                                            {' '}
                                                            · Diskon <Money amount={item.discountAmount} />
                                                            {item.discountLabel ? ` (${item.discountLabel})` : ''}
                                                        </>
                                                    )}
                                                    {item.invoiceNumber &&
                                                        item.invoiceNumber !== invoice.invoiceNumber && (
                                                            <> · Invoice {item.invoiceNumber}</>
                                                        )}
                                                </p>
                                            </div>
                                            <span className="text-sm font-semibold tabular-nums">
                                                <Money amount={item.lineTotal} />
                                            </span>
                                        </li>
                                    );
                                })}
                                {group.pending.map((item) => (
                                    <li key={item.id} className="flex flex-wrap justify-between gap-x-4 gap-y-1 py-2.5">
                                        <div className="min-w-0 flex-1 wrap-anywhere">
                                            <p className="text-sm font-medium text-slate-900">{item.treatmentName}</p>
                                            <p className="mt-0.5 text-xs text-slate-600">
                                                Jumlah {item.qty} · {item.orderNumber}
                                                {item.executorName && ` · Pelaksana ${item.executorName}`}
                                            </p>
                                            {item.instructions && (
                                                <p className="mt-0.5 text-xs text-slate-600">{item.instructions}</p>
                                            )}
                                        </div>
                                        <div className="text-right">
                                            <p className="text-sm font-semibold tabular-nums">
                                                <Money amount={item.subtotal} />
                                            </p>
                                            <p className="text-xs font-medium text-amber-800">Belum ditagihkan</p>
                                        </div>
                                    </li>
                                ))}
                            </ul>
                        ) : total === 0 ? (
                            <p className="px-3 py-2.5 text-xs text-slate-600">Belum ada item.</p>
                        ) : null}
                    </section>
                );
            })}
            {billing && hasPending && (
                <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2.5">
                    <p className="text-sm text-amber-900">
                        Tindakan belum masuk invoice{' '}
                        <strong>
                            <Money amount={billing.unbilledTreatmentTotal} />
                        </strong>
                    </p>
                    {onIncludeTreatments && (
                        <Button
                            type="button"
                            size="sm"
                            onClick={onIncludeTreatments}
                            loading={includingTreatments}
                            disabled={hasUnsavedCharges || includingTreatments}
                        >
                            Masukkan tindakan ke invoice
                        </Button>
                    )}
                </div>
            )}
            {billing && (
                <dl className="grid gap-2 rounded-lg bg-[var(--color-primary-soft)] px-3 py-3 text-sm text-[var(--color-primary-active)] tabular-nums sm:grid-cols-2">
                    {hasPending && (
                        <div>
                            <dt className="text-xs">Total invoice yang sudah diterbitkan</dt>
                            <dd className="font-semibold">
                                <Money amount={billing.invoiceTotal} />
                            </dd>
                        </div>
                    )}
                    <div className="sm:col-start-2 sm:text-right">
                        <dt className="text-xs">
                            {hasPending ? 'Estimasi grand total kunjungan' : 'Grand total kunjungan'}
                        </dt>
                        <dd className="text-base font-bold">
                            <Money amount={billing.invoiceTotal + billing.unbilledTreatmentTotal} />
                        </dd>
                    </div>
                </dl>
            )}
        </div>
    );
}
