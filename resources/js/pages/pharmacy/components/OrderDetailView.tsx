import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { PermissionGate } from '@/components/shared/permission-gate';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatDateId } from '@/lib/formatters';
import type { PharmacyOrderDetailData } from './types';
import { VisitBillingPanel } from './VisitBillingPanel';

interface OrderDetailViewProps {
    order: PharmacyOrderDetailData;
    backHref: string;
    backLabel: string;
    editHref?: string;
    pageTitle: string;
}

const HANDOVER_STATUS_LABEL: Record<string, { label: string; tone: 'warning' | 'primary' | 'success' | 'neutral' }> = {
    waiting_payment: { label: 'Menunggu Bayar Kasir', tone: 'warning' },
    ready_for_pickup: { label: 'Lunas — Siap Diserahkan', tone: 'primary' },
    handed_over: { label: 'Sudah Diserahkan', tone: 'success' },
};

const INVOICE_STATUS_LABEL: Record<string, { label: string; tone: 'warning' | 'success' | 'neutral' }> = {
    issued: { label: 'Belum Lunas (Issued)', tone: 'warning' },
    partially_paid: { label: 'Sebagian Dibayar', tone: 'warning' },
    paid: { label: 'Lunas', tone: 'success' },
    voided: { label: 'Dibatalkan', tone: 'neutral' },
};

export function OrderDetailView({ order, backHref, backLabel, editHref, pageTitle }: OrderDetailViewProps) {
    const [showHandoverModal, setShowHandoverModal] = useState(false);
    const handoverForm = useForm({ received_by_name: order.customerName });

    const statusMeta = HANDOVER_STATUS_LABEL[order.handoverStatus] ?? {
        label: order.handoverStatus,
        tone: 'neutral' as const,
    };

    const invoiceMeta = order.invoice
        ? (INVOICE_STATUS_LABEL[order.invoice.status] ?? {
              label: order.invoice.status,
              tone: 'neutral' as const,
          })
        : null;

    const submitHandover = (e: FormEvent) => {
        e.preventDefault();
        handoverForm.post(`/pharmacy/orders/${order.id}/handover`, {
            onSuccess: () => {
                setShowHandoverModal(false);
                toast.success('Barang diserahkan', 'Penyerahan obat/produk telah dicatat.');
            },
            onError: () => {
                toast.error('Penyerahan ditolak', 'Periksa data penerima, status pembayaran, dan stok tersedia.');
            },
            onHttpException: () => {
                toast.error(
                    'Penyerahan belum tercatat',
                    'Periksa stok tersedia dan status pesanan sebelum mencoba lagi.',
                );
                return false;
            },
        });
    };

    const prescriptionItems = order.prescriptionItems ?? [];
    const nonRacikanItems = prescriptionItems.filter((item) => !item.isCompounded);
    const racikanItems = prescriptionItems.filter((item) => item.isCompounded);
    const visitTreatments = order.visitTreatments ?? [];

    return (
        <AppShell>
            <Head title={`${pageTitle} ${order.billNumber}`} />

            <PageHeader
                title={`${pageTitle} — ${order.billNumber}`}
                description={`Dibuat pada ${formatDateId(order.createdAt)}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2">
                        <Link href={backHref}>
                            <Button variant="secondary" size="sm">
                                ← {backLabel}
                            </Button>
                        </Link>
                        {order.canEdit && editHref && (
                            <Link href={editHref}>
                                <Button variant="secondary" size="sm">
                                    <Icon name="file-text" size={14} />
                                    Edit Order
                                </Button>
                            </Link>
                        )}
                        {order.canHandover && (
                            <PermissionGate permission="prescriptions.dispense">
                                <Button size="sm" onClick={() => setShowHandoverModal(true)}>
                                    <Icon name="check-circle" size={14} />
                                    Serahkan Barang
                                </Button>
                            </PermissionGate>
                        )}
                    </div>
                }
            />

            <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
                <div className="space-y-6 lg:col-span-2">
                    <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                        <div className="mb-4 flex items-center justify-between">
                            <h2 className="text-sm font-semibold text-[var(--color-text-primary)]">
                                Rincian Item Obat & Produk
                            </h2>
                            <StatusBadge label={statusMeta.label} tone={statusMeta.tone} />
                        </div>

                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead>
                                    <tr className="border-b border-[var(--color-border)] text-xs font-medium text-[var(--color-text-secondary)]">
                                        <th className="py-2.5 pr-4">Produk / Obat</th>
                                        <th className="px-3 py-2.5 text-right">Qty</th>
                                        <th className="px-3 py-2.5 text-right">Harga Satuan</th>
                                        <th className="py-2.5 pl-3 text-right">Subtotal</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[var(--color-border)]">
                                    {order.items.map((item) => (
                                        <tr key={item.id}>
                                            <td className="py-3 pr-4 font-medium text-[var(--color-text-primary)]">
                                                {item.productName}
                                                {item.availableStock != null && (
                                                    <p className="text-xs text-slate-600">
                                                        Stok tersedia {item.availableStock}
                                                    </p>
                                                )}
                                                {item.preparationDetails && (
                                                    <dl className="mt-2 grid gap-1 text-xs text-slate-700">
                                                        <div>
                                                            <dt className="inline font-semibold">Bentuk penyiapan </dt>
                                                            <dd className="inline">
                                                                {item.preparationDetails.dosageForm}
                                                            </dd>
                                                        </div>
                                                        <div>
                                                            <dt className="inline font-semibold">
                                                                Aturan pakai Apotek{' '}
                                                            </dt>
                                                            <dd className="inline">
                                                                {item.preparationDetails.dosageInstruction}
                                                            </dd>
                                                        </div>
                                                        {item.preparationDetails.notes && (
                                                            <div>
                                                                <dt className="inline font-semibold">
                                                                    Instruksi racikan{' '}
                                                                </dt>
                                                                <dd className="inline">
                                                                    {item.preparationDetails.notes}
                                                                </dd>
                                                            </div>
                                                        )}
                                                    </dl>
                                                )}
                                                {item.ingredientPlan && (
                                                    <div className="mt-2 space-y-1 text-xs text-slate-700">
                                                        <p className="font-semibold">
                                                            {item.ingredientPlan.approved
                                                                ? 'Bahan disetujui'
                                                                : 'Komposisi penyiapan menunggu konfirmasi'}
                                                        </p>
                                                        <ul className="list-disc pl-4">
                                                            {item.ingredientPlan.ingredients.map(
                                                                (ingredient, index) => (
                                                                    <li key={`${ingredient.productId}-${index}`}>
                                                                        {ingredient.name}
                                                                        {ingredient.strength &&
                                                                            ` · ${ingredient.strength}`}
                                                                        {' · '}
                                                                        {ingredient.qty} unit
                                                                    </li>
                                                                ),
                                                            )}
                                                        </ul>
                                                    </div>
                                                )}
                                            </td>
                                            <td className="px-3 py-3 text-right tabular-nums">{item.qty}</td>
                                            <td className="px-3 py-3 text-right tabular-nums">
                                                <Money amount={item.unitPrice} />
                                            </td>
                                            <td className="py-3 pl-3 text-right font-semibold tabular-nums">
                                                <Money amount={item.subtotal} />
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>

                        {order.prescriptionNumber && (
                            <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50 p-3">
                                <StatusBadge
                                    label={
                                        order.prescriptionConfirmed
                                            ? 'Tagihan dikonfirmasi Apotek'
                                            : 'Menunggu konfirmasi Apotek'
                                    }
                                    tone={order.prescriptionConfirmed ? 'success' : 'warning'}
                                />
                                {order.canEdit && !order.prescriptionConfirmed && (
                                    <PermissionGate permission="prescriptions.verify">
                                        <Button
                                            type="button"
                                            size="sm"
                                            onClick={() =>
                                                router.post(
                                                    `/pharmacy/orders/${order.id}/ingredient-approval`,
                                                    {},
                                                    {
                                                        preserveScroll: true,
                                                        onSuccess: () =>
                                                            toast.success('Tagihan resep siap dibayar di Kasir'),
                                                    },
                                                )
                                            }
                                        >
                                            Konfirmasi tagihan resep
                                        </Button>
                                    </PermissionGate>
                                )}
                            </div>
                        )}

                        <div className="mt-4 space-y-1.5 border-t border-[var(--color-border)] pt-4 text-sm">
                            <div className="flex justify-between text-[var(--color-text-secondary)]">
                                <span>Subtotal</span>
                                <span className="tabular-nums">
                                    <Money amount={order.subtotal} />
                                </span>
                            </div>
                            <div className="flex justify-between text-[var(--color-text-secondary)]">
                                <span>Diskon</span>
                                <span className="tabular-nums">
                                    <Money amount={order.discountTotal} />
                                </span>
                            </div>
                            <div className="flex justify-between text-base font-bold text-[var(--color-text-primary)]">
                                <span>Total Tagihan</span>
                                <span className="tabular-nums text-[var(--color-primary)]">
                                    <Money amount={order.grandTotal} />
                                </span>
                            </div>
                        </div>
                    </div>

                    {prescriptionItems.length > 0 && (
                        <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                            <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                                <div>
                                    <h2 className="text-sm font-semibold text-[var(--color-text-primary)]">
                                        Rincian Resep Dokter (E-Prescription)
                                    </h2>
                                    <p className="mt-0.5 text-xs text-[var(--color-text-secondary)]">
                                        No. Resep:{' '}
                                        <span className="font-mono font-semibold text-[var(--color-primary)]">
                                            {order.prescriptionNumber || '-'}
                                        </span>
                                        {order.doctorName ? ` · Dokter: ${order.doctorName}` : ''}
                                    </p>
                                </div>
                                <StatusBadge
                                    label={`${nonRacikanItems.length} Non-Racikan · ${racikanItems.length} Racikan`}
                                    tone="primary"
                                />
                            </div>

                            {nonRacikanItems.length > 0 && (
                                <div className="mb-4">
                                    <div className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
                                        Obat Non-Racikan ({nonRacikanItems.length})
                                    </div>
                                    <div className="overflow-x-auto rounded-lg border border-slate-200">
                                        <table className="w-full text-left text-xs">
                                            <thead className="bg-slate-50 text-[11px] font-semibold text-slate-600">
                                                <tr>
                                                    <th className="px-3 py-2">Nama Obat</th>
                                                    <th className="px-3 py-2">Bentuk / Dosis</th>
                                                    <th className="px-3 py-2">Frekuensi &amp; Rute</th>
                                                    <th className="px-3 py-2 text-right">Qty</th>
                                                    <th className="px-3 py-2">Aturan Pakai (Signa)</th>
                                                </tr>
                                            </thead>
                                            <tbody className="divide-y divide-slate-100">
                                                {nonRacikanItems.map((rx) => (
                                                    <tr key={rx.id}>
                                                        <td className="px-3 py-2 font-medium text-slate-900">
                                                            {rx.productName}
                                                        </td>
                                                        <td className="px-3 py-2 text-slate-600">
                                                            {[rx.dosageForm, rx.dosePerUnit]
                                                                .filter(Boolean)
                                                                .join(' · ') || '—'}
                                                        </td>
                                                        <td className="px-3 py-2 text-slate-600">
                                                            {[
                                                                rx.frequency,
                                                                rx.route,
                                                                rx.durationDays ? `${rx.durationDays} hari` : null,
                                                            ]
                                                                .filter(Boolean)
                                                                .join(' · ') || '—'}
                                                        </td>
                                                        <td className="px-3 py-2 text-right font-semibold tabular-nums">
                                                            {rx.qty}
                                                        </td>
                                                        <td className="px-3 py-2 font-medium text-teal-700">
                                                            {rx.dosageInstruction || '—'}
                                                        </td>
                                                    </tr>
                                                ))}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            )}

                            {racikanItems.length > 0 && (
                                <div className="space-y-3">
                                    <div className="text-xs font-semibold uppercase tracking-wide text-slate-500">
                                        Obat Racikan ({racikanItems.length})
                                    </div>
                                    {racikanItems.map((rac, idx) => (
                                        <div
                                            key={rac.id}
                                            className="rounded-lg border border-teal-200 bg-teal-50/30 p-3 text-xs"
                                        >
                                            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-teal-100 pb-2">
                                                <div className="flex items-center gap-2">
                                                    <span className="rounded bg-teal-600 px-2 py-0.5 font-mono text-[11px] font-bold text-white">
                                                        {rac.racikanGroup || `R${idx + 1}`}
                                                    </span>
                                                    <span className="font-semibold text-slate-900">
                                                        {rac.productName}
                                                    </span>
                                                    {rac.dosageForm && (
                                                        <span className="rounded bg-white px-2 py-0.5 text-[11px] text-slate-600 ring-1 ring-slate-200">
                                                            {rac.dosageForm}
                                                        </span>
                                                    )}
                                                </div>
                                                <span className="font-semibold text-teal-800">
                                                    {rac.qty} bungkus/pot · {rac.dosageInstruction || 'Sesuai petunjuk'}
                                                </span>
                                            </div>

                                            {rac.ingredients.length > 0 && (
                                                <div className="mt-2 overflow-x-auto rounded border border-slate-200 bg-white">
                                                    <table className="w-full text-left text-[11px]">
                                                        <thead className="bg-slate-50 text-slate-500">
                                                            <tr>
                                                                <th className="px-2.5 py-1.5">Bahan Obat</th>
                                                                <th className="px-2.5 py-1.5">Kekuatan / Dosis</th>
                                                                <th className="px-2.5 py-1.5 text-right">Jumlah</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody className="divide-y divide-slate-100">
                                                            {rac.ingredients.map((ing, iIdx) => (
                                                                <tr key={iIdx}>
                                                                    <td className="px-2.5 py-1.5 font-medium text-slate-800">
                                                                        {ing.name}
                                                                        {ing.availableStock != null && (
                                                                            <p className="text-xs text-slate-600">
                                                                                {ing.catalogPrice != null && (
                                                                                    <>
                                                                                        <Money
                                                                                            amount={ing.catalogPrice}
                                                                                        />{' '}
                                                                                        ·{' '}
                                                                                    </>
                                                                                )}
                                                                                Stok {ing.availableStock}
                                                                            </p>
                                                                        )}
                                                                    </td>
                                                                    <td className="px-2.5 py-1.5 text-slate-600">
                                                                        {ing.strength || '—'}
                                                                    </td>
                                                                    <td className="px-2.5 py-1.5 text-right font-semibold tabular-nums">
                                                                        {ing.qty || '1'}
                                                                    </td>
                                                                </tr>
                                                            ))}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            )}

                                            {rac.notes && (
                                                <p className="mt-2 text-[11px] text-slate-600">
                                                    <span className="font-semibold">Instruksi:</span> {rac.notes}
                                                </p>
                                            )}
                                        </div>
                                    ))}
                                </div>
                            )}

                            {order.prescriptionNotes && (
                                <div className="mt-3 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs text-slate-700">
                                    <span className="font-semibold">Catatan Tambahan Dokter:</span>{' '}
                                    {order.prescriptionNotes}
                                </div>
                            )}
                        </div>
                    )}

                    {order.visitBilling && (
                        <VisitBillingPanel billing={order.visitBilling} treatments={visitTreatments} />
                    )}
                </div>

                <div className="space-y-6">
                    <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                        <h3 className="mb-3 text-sm font-semibold text-[var(--color-text-primary)]">
                            Informasi Pelanggan
                        </h3>
                        <dl className="space-y-2.5 text-sm">
                            <div>
                                <dt className="text-xs text-[var(--color-text-secondary)]">Nama Pembeli / Pasien</dt>
                                <dd className="font-medium text-[var(--color-text-primary)]">{order.customerName}</dd>
                            </div>
                            <div>
                                <dt className="text-xs text-[var(--color-text-secondary)]">No. HP</dt>
                                <dd className="text-[var(--color-text-primary)]">{order.customerPhone || '-'}</dd>
                            </div>
                            <div>
                                <dt className="text-xs text-[var(--color-text-secondary)]">Tipe Transaksi</dt>
                                <dd className="text-[var(--color-text-primary)]">
                                    {order.saleType === 'direct_sale' || order.saleType === 'direct'
                                        ? 'Penjualan Langsung (OTC)'
                                        : 'Resep Dokter'}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs text-[var(--color-text-secondary)]">Karyawan Perekomendasi</dt>
                                <dd className="text-[var(--color-text-primary)]">{order.recommendedByName || '-'}</dd>
                            </div>
                        </dl>
                    </div>

                    <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                        <h3 className="mb-3 text-sm font-semibold text-[var(--color-text-primary)]">
                            Status Pembayaran (Kasir)
                        </h3>
                        {order.invoice && invoiceMeta ? (
                            <dl className="space-y-2.5 text-sm">
                                <div>
                                    <dt className="text-xs text-[var(--color-text-secondary)]">No. Invoice</dt>
                                    <dd className="font-mono font-semibold text-[var(--color-primary)]">
                                        {order.invoice.invoiceNumber}
                                    </dd>
                                </div>
                                <div>
                                    <dt className="text-xs text-[var(--color-text-secondary)]">Status</dt>
                                    <dd className="mt-1">
                                        <StatusBadge label={invoiceMeta.label} tone={invoiceMeta.tone} />
                                    </dd>
                                </div>
                                <div className="flex justify-between pt-1">
                                    <span className="text-xs text-[var(--color-text-secondary)]">Terbayar</span>
                                    <span className="font-semibold tabular-nums">
                                        <Money amount={order.invoice.paidAmount} />
                                    </span>
                                </div>
                            </dl>
                        ) : (
                            <p className="text-sm text-[var(--color-text-secondary)]">
                                Belum terhubung ke invoice kasir.
                            </p>
                        )}
                    </div>

                    {order.handover && (
                        <div className="rounded-xl border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-sm">
                            <h3 className="mb-3 text-sm font-semibold text-[var(--color-text-primary)]">
                                Catatan Penyerahan Obat
                            </h3>
                            <dl className="space-y-2 text-sm">
                                <div>
                                    <dt className="text-xs text-[var(--color-text-secondary)]">Diterima Oleh</dt>
                                    <dd className="font-medium text-[var(--color-text-primary)]">
                                        {order.handover.receivedByName}
                                    </dd>
                                </div>
                                <div>
                                    <dt className="text-xs text-[var(--color-text-secondary)]">Diserahkan Oleh</dt>
                                    <dd className="text-[var(--color-text-primary)]">
                                        {order.handover.handedOverByName}
                                    </dd>
                                </div>
                                <div>
                                    <dt className="text-xs text-[var(--color-text-secondary)]">Waktu Serah</dt>
                                    <dd className="text-[var(--color-text-primary)]">
                                        {formatDateId(order.handover.handedOverAt)}
                                    </dd>
                                </div>
                            </dl>
                        </div>
                    )}
                </div>
            </div>

            <Modal
                open={showHandoverModal}
                onClose={() => setShowHandoverModal(false)}
                title="Konfirmasi Penyerahan Barang"
            >
                <p className="mb-3 text-xs text-[var(--color-text-secondary)]">
                    No. Bill {order.billNumber} — {order.customerName}
                </p>
                <form onSubmit={submitHandover} className="space-y-4">
                    <TextField
                        name="received_by_name"
                        label="Nama Penerima Barang"
                        value={handoverForm.data.received_by_name}
                        onChange={(val) => handoverForm.setData('received_by_name', val)}
                        required
                    />
                    <FormActions
                        onCancel={() => setShowHandoverModal(false)}
                        submitLabel="Konfirmasi Serahkan"
                        submitting={handoverForm.processing}
                    />
                </form>
            </Modal>
        </AppShell>
    );
}
