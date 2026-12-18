import { router } from '@inertiajs/react';
import { type FormEvent, useEffect, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { TextField } from '@/components/forms/text-field';
import { Money } from '@/components/shared/money';
import { Modal } from '@/components/ui/modal';
import { formatRupiah } from '@/lib/formatters';
import type { PosSessionInfo } from '../types';

const DRAWER_PRESETS = [0, 100000, 200000, 500000, 1000000];

function parseDigits(value: string): number {
    const cleaned = value.replace(/[^\d]/g, '');
    return cleaned ? Number(cleaned) : 0;
}

function formatThousands(num: number): string {
    return new Intl.NumberFormat('id-ID').format(Math.max(0, Math.round(num)));
}

export function OpenSessionModal({ open, onClose }: { open: boolean; onClose: () => void }) {
    const [openingCash, setOpeningCash] = useState(200000);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        setSubmitting(true);
        router.post(
            '/pos/sessions/open',
            { opening_cash: String(Math.max(0, openingCash)) },
            {
                onSuccess: () => {
                    toast.success('Shift kasir dibuka', 'Semua transaksi kasir akan tercatat pada shift ini.');
                    onClose();
                },
                onError: () => {
                    toast.error('Gagal membuka shift', 'Pastikan belum ada shift kasir yang sedang aktif.');
                },
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <Modal open={open} onClose={onClose} title="Buka Kasir (Shift)">
            <form onSubmit={handleSubmit} className="space-y-4">
                <div className="space-y-2">
                    <label className="block text-xs font-medium text-[var(--color-text-secondary)]">
                        Modal Awal Laci Kas (Rp){' '}
                        <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                            *
                        </span>
                    </label>
                    <div className="flex items-center rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-[var(--color-surface)] px-3">
                        <span className="mr-2 text-sm font-semibold text-[var(--color-text-secondary)]">Rp</span>
                        <input
                            type="text"
                            inputMode="numeric"
                            value={formatThousands(openingCash)}
                            onChange={(e) => setOpeningCash(parseDigits(e.target.value))}
                            className="min-h-10 w-full bg-transparent text-right text-base font-bold tabular-nums text-[var(--color-text)] focus:outline-none"
                            required
                        />
                    </div>
                    <div className="flex flex-wrap gap-1.5">
                        {DRAWER_PRESETS.map((preset) => (
                            <button
                                key={preset}
                                type="button"
                                onClick={() => setOpeningCash(preset)}
                                className={`rounded border px-2.5 py-1 text-xs font-medium ${
                                    openingCash === preset
                                        ? 'border-[var(--color-primary)] bg-[var(--color-primary-soft)] text-[var(--color-primary)]'
                                        : 'border-[var(--color-border)] bg-[var(--color-surface)] hover:bg-[var(--color-surface-muted)]'
                                }`}
                            >
                                {formatRupiah(preset)}
                            </button>
                        ))}
                    </div>
                </div>
                <FormActions onCancel={onClose} submitLabel="Buka Shift Sekarang" submitting={submitting} />
            </form>
        </Modal>
    );
}

export function CloseSessionModal({
    open,
    onClose,
    session,
}: {
    open: boolean;
    onClose: () => void;
    session: PosSessionInfo | null;
}) {
    const [actualCash, setActualCash] = useState(Math.max(0, session?.expectedCash ?? 0));
    const [varianceReason, setVarianceReason] = useState('');
    const [submitting, setSubmitting] = useState(false);

    useEffect(() => {
        if (open && session) {
            setActualCash(Math.max(0, session.expectedCash));
            setVarianceReason('');
        }
    }, [open, session?.expectedCash]);

    if (!session) return null;

    const variance = actualCash - session.expectedCash;

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (variance !== 0 && !varianceReason.trim()) {
            toast.error('Isi alasan selisih kas sebelum menutup shift.');
            return;
        }
        setSubmitting(true);
        router.post(
            `/pos/sessions/${session.id}/close`,
            {
                actual_cash: String(Math.max(0, actualCash)),
                variance_reason: varianceReason.trim() || null,
            },
            {
                onSuccess: () => {
                    toast.success('Shift kasir ditutup', 'Rekonsiliasi kas shift telah disimpan.');
                    onClose();
                },
                onError: () => {
                    toast.error('Gagal menutup shift', 'Periksa kembali nominal kas fisik.');
                },
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <Modal open={open} onClose={onClose} title="Close Cashier (Shift) & Rekonsiliasi">
            <form onSubmit={handleSubmit} className="space-y-4">
                <div className="space-y-2 rounded-lg border border-[var(--color-border)] bg-[var(--color-surface-muted)] p-3.5 text-sm">
                    <div className="flex justify-between">
                        <span className="text-[var(--color-text-secondary)]">Modal Awal Laci</span>
                        <Money amount={session.openingCash} className="font-medium tabular-nums" />
                    </div>
                    <div className="flex justify-between">
                        <span className="text-[var(--color-text-secondary)]">Pembayaran Tunai Masuk</span>
                        <Money amount={session.cashCollected} className="font-medium tabular-nums" />
                    </div>
                    <div className="flex justify-between">
                        <span className="text-[var(--color-text-secondary)]">Refund Tunai</span>
                        <Money amount={session.cashRefunded} className="font-medium tabular-nums" />
                    </div>
                    <div className="flex justify-between">
                        <span className="text-[var(--color-text-secondary)]">Non-Tunai (QRIS/Transfer/Kartu)</span>
                        <Money amount={session.nonCashCollected} className="font-medium tabular-nums" />
                    </div>
                    <div className="flex justify-between border-t border-[var(--color-border)] pt-2 font-semibold">
                        <span>Kas Tunai Seharusnya</span>
                        <Money amount={session.expectedCash} className="text-[var(--color-primary)] tabular-nums" />
                    </div>
                </div>

                <div className="space-y-2">
                    <div className="flex items-center justify-between">
                        <label className="text-xs font-medium text-[var(--color-text-secondary)]">
                            Kas Fisik Aktual di Laci (Rp){' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        {session.expectedCash >= 0 && (
                            <button
                                type="button"
                                onClick={() => setActualCash(session.expectedCash)}
                                className="text-xs font-semibold text-[var(--color-primary)] hover:underline"
                            >
                                Samakan dengan Kas Sistem
                            </button>
                        )}
                    </div>
                    <div className="flex items-center rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-[var(--color-surface)] px-3">
                        <span className="mr-2 text-sm font-semibold text-[var(--color-text-secondary)]">Rp</span>
                        <input
                            type="text"
                            inputMode="numeric"
                            value={formatThousands(actualCash)}
                            onChange={(e) => setActualCash(parseDigits(e.target.value))}
                            className="min-h-10 w-full bg-transparent text-right text-base font-bold tabular-nums text-[var(--color-text)] focus:outline-none"
                            required
                        />
                    </div>
                </div>

                <div className="flex items-center justify-between rounded-lg border border-[var(--color-border)] px-3.5 py-2.5 text-sm">
                    <span className="text-[var(--color-text-secondary)]">Selisih Kas</span>
                    <span
                        className={`font-bold tabular-nums ${
                            variance === 0 ? 'text-emerald-600' : variance > 0 ? 'text-sky-600' : 'text-rose-600'
                        }`}
                    >
                        <Money amount={variance} />
                    </span>
                </div>

                <TextField
                    name="variance_reason"
                    label={variance === 0 ? 'Catatan (Opsional)' : 'Alasan Selisih Kas'}
                    required={variance !== 0}
                    placeholder="Mis. Uang kembalian kurang Rp 500"
                    value={varianceReason}
                    onChange={setVarianceReason}
                />

                <FormActions onCancel={onClose} submitLabel="Tutup Shift Kasir" submitting={submitting} />
            </form>
        </Modal>
    );
}
