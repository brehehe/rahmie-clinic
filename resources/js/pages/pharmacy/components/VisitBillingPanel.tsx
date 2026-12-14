import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import type { PharmacyTreatmentDetail, PharmacyVisitBilling } from './types';

const treatmentStatuses: Record<string, string> = {
    ordered: 'Dipesan',
    pending: 'Menunggu',
    in_progress: 'Dikerjakan',
    completed: 'Selesai',
};

export function VisitBillingPanel({
    billing,
    treatments,
}: {
    billing: PharmacyVisitBilling;
    treatments: PharmacyTreatmentDetail[];
}) {
    const hasPending = billing.unbilledTreatmentCount > 0;

    return (
        <section className="space-y-4 rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:p-5">
            <h2 className="text-sm font-semibold text-slate-900">Tagihan kunjungan</h2>
            <dl className="grid gap-3 rounded-lg bg-slate-50 p-3 text-sm tabular-nums sm:grid-cols-2 xl:grid-cols-4">
                <div>
                    <dt className="text-xs text-slate-600">Resep dan obat</dt>
                    <dd className="font-semibold">
                        <Money amount={billing.billedPrescriptionTotal} />
                    </dd>
                </div>
                <div>
                    <dt className="text-xs text-slate-600">Tindakan konsultasi</dt>
                    <dd className="font-semibold">
                        <Money amount={billing.billedTreatmentTotal + billing.unbilledTreatmentTotal} />
                    </dd>
                </div>
                {billing.otherTotal !== 0 && (
                    <div>
                        <dt className="text-xs text-slate-600">Biaya lain dan penyesuaian</dt>
                        <dd className="font-semibold">
                            <Money amount={billing.otherTotal} />
                        </dd>
                    </div>
                )}
                <div className="sm:col-start-2 xl:col-start-4 xl:text-right">
                    <dt className="text-xs font-medium text-teal-900">
                        {hasPending ? 'Estimasi grand total kunjungan' : 'Grand total kunjungan'}
                    </dt>
                    <dd className="text-lg font-bold text-teal-900">
                        <Money amount={billing.invoiceTotal + billing.unbilledTreatmentTotal} />
                    </dd>
                </div>
            </dl>
            {hasPending && (
                <p className="text-xs text-slate-700">
                    Total invoice <Money amount={billing.invoiceTotal} />
                    {' · Tindakan belum masuk invoice '}
                    <Money amount={billing.unbilledTreatmentTotal} />
                </p>
            )}
            <div>
                <h3 className="mb-2 text-sm font-semibold text-slate-900">Rincian tindakan konsultasi</h3>
                {treatments.length === 0 ? (
                    <p className="text-sm text-slate-600">Belum ada tindakan pada kunjungan ini.</p>
                ) : (
                    <div className="overflow-x-auto rounded-lg border border-slate-200">
                        <table className="w-full min-w-[30rem] text-left text-sm">
                            <thead className="bg-slate-50 text-xs text-slate-600">
                                <tr>
                                    <th scope="col" className="px-3 py-2">
                                        Tindakan
                                    </th>
                                    <th scope="col" className="px-3 py-2">
                                        Status
                                    </th>
                                    <th scope="col" className="px-3 py-2 text-right">
                                        Jumlah
                                    </th>
                                    <th scope="col" className="px-3 py-2 text-right">
                                        Harga satuan
                                    </th>
                                    <th scope="col" className="px-3 py-2 text-right">
                                        Subtotal
                                    </th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-200">
                                {treatments.map((item) => (
                                    <tr key={item.id}>
                                        <th scope="row" className="px-3 py-2.5 font-medium">
                                            {item.treatmentName}
                                        </th>
                                        <td className="px-3 py-2.5">
                                            <StatusBadge
                                                label={treatmentStatuses[item.status] ?? item.status}
                                                tone={item.status === 'completed' ? 'success' : 'neutral'}
                                            />
                                            <p className="mt-1 text-xs text-slate-600">
                                                {item.billed ? 'Masuk invoice' : 'Belum masuk invoice'}
                                            </p>
                                        </td>
                                        <td className="px-3 py-2.5 text-right tabular-nums">{item.qty}</td>
                                        <td className="px-3 py-2.5 text-right whitespace-nowrap tabular-nums">
                                            <Money amount={item.unitPrice} />
                                        </td>
                                        <td className="px-3 py-2.5 text-right font-semibold whitespace-nowrap tabular-nums">
                                            <Money amount={item.subtotal} />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
        </section>
    );
}
