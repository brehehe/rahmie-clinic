import { Head, router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';

interface RefundSource {
    invoiceId: string;
    paymentId: string;
    paymentNumber: string;
    method: string;
    available: string;
}

interface RefundRow {
    id: string;
    invoiceNumber: string;
    paymentNumber: string;
    method: string;
    amount: string;
    reason: string;
    status: string;
    canApprove: boolean;
}

const methodLabels: Record<string, string> = {
    cash: 'Tunai',
    qris: 'QRIS',
    card: 'Kartu EDC',
    transfer: 'Transfer Bank',
    deposit: 'Deposit Pasien',
    reward: 'Saldo Anggota',
};

const rupiah = new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 2 });

export default function Refunds({
    invoiceNumber,
    canRequest,
    refundable,
    refunds,
}: {
    invoiceNumber: string;
    canRequest: boolean;
    refundable: RefundSource[];
    refunds: RefundRow[];
}) {
    const [search, setSearch] = useState(invoiceNumber);
    const [paymentId, setPaymentId] = useState('');
    const [amount, setAmount] = useState('');
    const [reason, setReason] = useState('');
    const [busy, setBusy] = useState(false);
    const source = refundable.find((payment) => payment.paymentId === paymentId);

    function findInvoice(event: FormEvent) {
        event.preventDefault();
        router.get('/pos/refunds', { invoice_number: search.trim() || undefined });
    }

    function requestRefund(event: FormEvent) {
        event.preventDefault();
        if (!source || busy) return;
        const value = amount.trim().replace(',', '.');
        if (!/^\d+(\.\d{1,2})?$/.test(value) || Number(value) <= 0 || Number(value) > Number(source.available)) {
            toast.error(
                'Nominal refund tidak valid',
                'Masukkan nominal sampai batas yang tersedia untuk pembayaran ini.',
            );
            return;
        }
        setBusy(true);
        router.post(
            '/pos/refunds',
            { invoice_id: source.invoiceId, payment_id: source.paymentId, amount: value, reason: reason.trim() },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setPaymentId('');
                    setAmount('');
                    setReason('');
                    toast.success('Refund diajukan', 'Pengajuan menunggu persetujuan petugas lain.');
                },
                onError: () =>
                    toast.error('Pengajuan gagal', 'Periksa kembali sumber pembayaran dan nominal yang tersedia.'),
                onFinish: () => setBusy(false),
            },
        );
    }

    function approveRefund(refund: RefundRow) {
        if (busy) return;
        setBusy(true);
        router.post(
            `/pos/refunds/${refund.id}/approve`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => toast.success('Refund disetujui'),
                onError: () =>
                    toast.error('Refund gagal disetujui', 'Muat ulang untuk memeriksa status pengajuan terbaru.'),
                onFinish: () => setBusy(false),
            },
        );
    }

    return (
        <AppShell>
            <Head title="Refund POS — Rahmie Clinic" />
            <PageHeader title="Refund POS" description="Cari invoice untuk mengajukan refund per sumber pembayaran." />
            <div className="space-y-5">
                <form onSubmit={findInvoice} className="flex flex-wrap items-end gap-3">
                    <div className="w-full sm:max-w-md">
                        <TextField name="invoice_number" label="Nomor Invoice" value={search} onChange={setSearch} />
                    </div>
                    <Button type="submit" variant="outline" disabled={busy}>
                        Cari invoice
                    </Button>
                </form>

                {canRequest && invoiceNumber && refundable.length === 0 && (
                    <p className="text-sm text-slate-600">
                        Tidak ada pembayaran yang tersedia untuk refund pada invoice ini.
                    </p>
                )}

                {canRequest && refundable.length > 0 && (
                    <form
                        onSubmit={requestRefund}
                        className="space-y-4 rounded-xl border border-slate-200 bg-white p-4"
                    >
                        <div className="grid gap-3 md:grid-cols-2">
                            <SelectSearch
                                label="Sumber Pembayaran"
                                value={paymentId}
                                onChange={(id) => {
                                    setPaymentId(id);
                                    setAmount(refundable.find((payment) => payment.paymentId === id)?.available ?? '');
                                }}
                                options={refundable.map((payment) => ({
                                    value: payment.paymentId,
                                    label: `${methodLabels[payment.method] ?? payment.method} · ${payment.paymentNumber} · ${rupiah.format(Number(payment.available))}`,
                                }))}
                                placeholder="Pilih pembayaran"
                            />
                            <TextField
                                name="amount"
                                label="Nominal Refund (Rp)"
                                value={amount}
                                onChange={setAmount}
                                required
                            />
                        </div>
                        <TextField name="reason" label="Alasan Refund" value={reason} onChange={setReason} required />
                        <Button type="submit" disabled={busy || !source || !reason.trim()}>
                            Ajukan Refund
                        </Button>
                    </form>
                )}

                <section className="rounded-xl border border-slate-200 bg-white">
                    <h2 className="border-b border-slate-200 px-4 py-3 font-semibold">
                        {invoiceNumber ? 'Riwayat Refund Invoice' : 'Menunggu Persetujuan'}
                    </h2>
                    {refunds.length === 0 ? (
                        <p className="p-4 text-sm text-slate-600">Belum ada pengajuan refund.</p>
                    ) : (
                        <ul className="divide-y divide-slate-200">
                            {refunds.map((refund) => (
                                <li key={refund.id} className="flex flex-wrap items-center justify-between gap-3 p-4">
                                    <div className="min-w-0 space-y-1">
                                        <p className="break-words text-sm font-semibold">
                                            {refund.invoiceNumber} · {rupiah.format(Number(refund.amount))}
                                        </p>
                                        <p className="break-words text-xs text-slate-600">
                                            {methodLabels[refund.method] ?? refund.method} · {refund.paymentNumber}
                                        </p>
                                        <p className="break-words text-sm text-slate-700">{refund.reason}</p>
                                        <p className="text-xs font-medium text-slate-600">
                                            {refund.status === 'requested'
                                                ? 'Menunggu persetujuan'
                                                : refund.status === 'approved'
                                                  ? 'Disetujui'
                                                  : refund.status}
                                        </p>
                                    </div>
                                    {refund.canApprove && (
                                        <Button
                                            type="button"
                                            variant="outline"
                                            disabled={busy}
                                            onClick={() => approveRefund(refund)}
                                        >
                                            Setujui Refund
                                        </Button>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </AppShell>
    );
}
