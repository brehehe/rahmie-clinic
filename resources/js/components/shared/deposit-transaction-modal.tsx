import { router } from '@inertiajs/react';
import { type FormEvent, useEffect, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { DepositPatientPicker } from '@/components/forms/deposit-patient-picker';
import { SelectSearch } from '@/components/forms/select-search';
import { Button } from '@/components/ui/button';
import { Modal } from '@/components/ui/modal';
import { formatNumber, formatThousandsId, parseDigitsId } from '@/lib/formatters';

export const TOPUP_METHODS = [
    { value: 'cash', label: 'Tunai' },
    { value: 'qris', label: 'QRIS' },
    { value: 'transfer', label: 'Transfer Bank' },
    { value: 'card', label: 'Kartu EDC' },
];

export interface DepositPatientOption {
    id: string;
    name: string;
    patientCode: string;
}

export interface DepositCatalogOption {
    id: string;
    name: string;
    price: number;
}

interface DepositTransactionModalProps {
    open: boolean;
    onClose: () => void;
    postUrl: string;
    patients: DepositPatientOption[];
    treatments: DepositCatalogOption[];
    products: DepositCatalogOption[];
    initialPatientId?: string;
    canManage?: boolean;
    hasActiveShift?: boolean;
    onOpenShift?: () => void;
}

export function DepositTransactionModal({
    open,
    onClose,
    postUrl,
    patients,
    treatments,
    products,
    initialPatientId = '',
    canManage = false,
    hasActiveShift = true,
    onOpenShift,
}: DepositTransactionModalProps) {
    const [patientId, setPatientId] = useState(initialPatientId);
    const [serviceType, setServiceType] = useState<'treatment' | 'product'>('treatment');
    const [selectedCatalogId, setSelectedCatalogId] = useState('');
    const [txType, setTxType] = useState<'topup' | 'usage'>('topup');
    const [topupMethod, setTopupMethod] = useState<'cash' | 'qris' | 'transfer' | 'card'>('cash');
    const [totalQty, setTotalQty] = useState(1);
    const [usedQty, setUsedQty] = useState(0);
    const [amountDigits, setAmountDigits] = useState(0);
    const [notes, setNotes] = useState('');
    const [submitting, setSubmitting] = useState(false);

    useEffect(() => {
        if (!open) return;
        setPatientId(initialPatientId);
        setServiceType('treatment');
        setSelectedCatalogId('');
        setTxType('topup');
        setTopupMethod('cash');
        setTotalQty(1);
        setUsedQty(0);
        setAmountDigits(0);
        setNotes('');
    }, [open, initialPatientId]);

    const catalogList = serviceType === 'treatment' ? treatments : products;
    const selectedItem = catalogList.find((c) => c.id === selectedCatalogId);
    const saldoQty = Math.max(0, totalQty - usedQty);
    const shiftBlocked = txType === 'topup' && !hasActiveShift;

    const handleCatalogChange = (id: string) => {
        setSelectedCatalogId(id);
        const found = catalogList.find((c) => c.id === id);
        if (found && found.price > 0) {
            setAmountDigits(Math.round(found.price) * Math.max(1, totalQty));
        }
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (shiftBlocked || submitting) return;
        const labelText = selectedItem?.name || notes.trim() || 'Deposit Saldo Klinik';
        if (!patientId || amountDigits <= 0) {
            toast.error('Pilih Nama Pasien dan masukkan Jumlah (Rp) lebih dari 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            postUrl,
            {
                patient_id: patientId,
                service_type: serviceType,
                tx_type: txType,
                label: labelText,
                amount: amountDigits,
                qty_delta: txType === 'topup' ? saldoQty : usedQty,
                payment_method: txType === 'topup' ? topupMethod : undefined,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Transaksi Deposit (BKM) berhasil disimpan.');
                    onClose();
                },
                onError: () => toast.error('Gagal menyimpan transaksi deposit. Periksa saldo dan input.'),
                onHttpException: (response) => {
                    if (response.status !== 409 && response.status !== 422) return;
                    toast.error(
                        'Transaksi deposit belum tercatat',
                        txType === 'topup'
                            ? 'Periksa shift aktif, data pasien, dan nominal.'
                            : 'Periksa saldo dan jumlah yang dipakai.',
                    );
                    return false;
                },
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <Modal open={open} onClose={onClose} title="Tambah Transaksi Keuangan" size="xl">
            <form onSubmit={handleSubmit} className="space-y-4">
                <div className="grid grid-cols-1 gap-x-6 gap-y-4 md:grid-cols-2">
                    {/* Kolom Kiri */}
                    <div className="space-y-3.5">
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-700">
                                No.Bukti Transaksi
                            </label>
                            <input
                                readOnly
                                disabled
                                value="auto"
                                className="h-9 w-full rounded-lg border border-slate-200 bg-slate-100 px-3 text-sm text-slate-500"
                            />
                        </div>

                        <div>
                            <DepositPatientPicker patients={patients} value={patientId} onChange={setPatientId} />
                        </div>

                        <div>
                            <SelectSearch
                                label={serviceType === 'treatment' ? 'Tindakan Perawatan *' : 'Produk *'}
                                value={selectedCatalogId}
                                onChange={handleCatalogChange}
                                options={[
                                    { value: '', label: 'Pilih' },
                                    ...catalogList.map((item) => ({
                                        value: item.id,
                                        label: `${item.name} — Rp ${formatNumber(Math.round(item.price))}`,
                                    })),
                                ]}
                                placeholder="Pilih"
                            />
                        </div>

                        {txType === 'topup' && (
                            <div>
                                <SelectSearch
                                    label="Metode Pembayaran Top-up"
                                    value={topupMethod}
                                    onChange={(val) =>
                                        setTopupMethod(
                                            val === 'qris'
                                                ? 'qris'
                                                : val === 'transfer'
                                                  ? 'transfer'
                                                  : val === 'card'
                                                    ? 'card'
                                                    : 'cash',
                                        )
                                    }
                                    options={TOPUP_METHODS}
                                />
                            </div>
                        )}

                        <div>
                            <SelectSearch
                                label="Jenis Transaksi"
                                value={txType}
                                onChange={(val) => setTxType(val === 'usage' ? 'usage' : 'topup')}
                                options={[
                                    { value: 'topup', label: 'Deposit' },
                                    ...(canManage ? [{ value: 'usage', label: 'Pemakaian / Penyesuaian' }] : []),
                                ]}
                            />
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-700">Keterangan</label>
                            <textarea
                                rows={3}
                                value={notes}
                                onChange={(e) => setNotes(e.target.value)}
                                placeholder="Nama deposit jika layanan atau produk belum dipilih"
                                className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-teal-600 focus:outline-none"
                            />
                        </div>
                    </div>

                    {/* Kolom Kanan */}
                    <div className="space-y-3.5">
                        <div>
                            <SelectSearch
                                label="Jenis Layanan"
                                value={serviceType}
                                onChange={(val) => {
                                    setServiceType(val === 'product' ? 'product' : 'treatment');
                                    setSelectedCatalogId('');
                                }}
                                options={[
                                    { value: 'treatment', label: 'Perawatan' },
                                    { value: 'product', label: 'Produk' },
                                ]}
                            />
                        </div>

                        <div className="grid grid-cols-3 gap-2.5">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    Total (Qty) <span className="text-rose-500">*</span>
                                </label>
                                <input
                                    type="number"
                                    min={0}
                                    required
                                    value={totalQty}
                                    onChange={(e) => setTotalQty(Math.max(0, Number(e.target.value) || 0))}
                                    className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm tabular-nums"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    Digunakan <span className="text-rose-500">*</span>
                                </label>
                                <input
                                    type="number"
                                    min={0}
                                    required
                                    value={usedQty}
                                    onChange={(e) => setUsedQty(Math.max(0, Number(e.target.value) || 0))}
                                    className="h-9 w-full rounded-lg border border-slate-300 bg-slate-100 px-3 text-sm tabular-nums"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    Saldo <span className="text-rose-500">*</span>
                                </label>
                                <input
                                    readOnly
                                    value={saldoQty}
                                    className="h-9 w-full rounded-lg border border-slate-200 bg-slate-100 px-3 text-sm font-semibold tabular-nums text-slate-700"
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-700">
                                Jumlah (Rp) <span className="text-rose-500">*</span>
                            </label>
                            <input
                                required
                                inputMode="numeric"
                                value={formatThousandsId(amountDigits)}
                                onChange={(e) => setAmountDigits(parseDigitsId(e.target.value))}
                                className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-right text-sm font-semibold tabular-nums"
                            />
                        </div>
                    </div>
                </div>

                <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                    <Button type="button" variant="secondary" onClick={onClose}>
                        Batal
                    </Button>
                    {shiftBlocked && onOpenShift && (
                        <Button
                            type="button"
                            variant="outline"
                            onClick={() => {
                                onClose();
                                onOpenShift();
                            }}
                        >
                            Buka Shift
                        </Button>
                    )}
                    <Button type="submit" disabled={submitting || shiftBlocked}>
                        {submitting ? 'Menyimpan...' : 'Simpan'}
                    </Button>
                </div>
            </form>
        </Modal>
    );
}
