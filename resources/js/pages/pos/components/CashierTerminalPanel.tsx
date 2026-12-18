import { Link, router, useHttp, usePage } from '@inertiajs/react';
import { type FormEvent, useEffect, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { DepositTransactionModal } from '@/components/shared/deposit-transaction-modal';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber, formatRupiah, formatThousandsId, parseDigitsId } from '@/lib/formatters';
import type { SharedProps } from '@/types';
import type {
    PosBillingFilters,
    PosCatalogItem,
    PosDepositOption,
    PosInvoiceRow,
    PosPagination,
    PosPatientOption,
} from '../types';
import { AddInvoiceProduct } from './AddInvoiceProduct';
import { PosInvoiceEditorModal } from './PosInvoiceEditorModal';
import { VisitChargeDetails } from './VisitChargeDetails';

const STATUS_FILTERS = [
    { value: 'all', label: 'Semua' },
    { value: 'issued', label: 'Belum Bayar' },
    { value: 'partially_paid', label: 'Sebagian' },
    { value: 'paid', label: 'Lunas' },
    { value: 'voided', label: 'Dibatalkan' },
    { value: 'refunded', label: 'Dikembalikan' },
];

const EMPTY_FILTERS: PosBillingFilters = {
    search: null,
    status: null,
    start_date: null,
    end_date: null,
    poli: null,
    source: null,
};

const FILTER_CONTROL =
    'h-8 w-full min-w-0 rounded-md border border-slate-300 bg-white px-2.5 text-xs text-slate-900 focus:border-[var(--color-primary)] focus:outline-none disabled:bg-slate-100';

const TOPUP_METHODS = [
    { value: 'cash', label: 'Tunai' },
    { value: 'qris', label: 'QRIS' },
    { value: 'transfer', label: 'Transfer Bank' },
    { value: 'card', label: 'Kartu EDC' },
];
const PAYMENT_METHODS = [
    ...TOPUP_METHODS,
    { value: 'deposit', label: 'Deposit Pasien' },
    { value: 'reward', label: 'Saldo Anggota' },
];

const QUICK_CASH_VALUES = [50000, 100000, 200000, 500000];

const STATUS_BADGE_MAP: Record<string, { label: string; tone: 'warning' | 'primary' | 'success' | 'neutral' }> = {
    issued: { label: 'Belum Bayar', tone: 'warning' },
    partially_paid: { label: 'Sebagian Dibayar', tone: 'primary' },
    paid: { label: 'Lunas', tone: 'success' },
    voided: { label: 'Dibatalkan', tone: 'neutral' },
    refunded: { label: 'Dikembalikan', tone: 'neutral' },
};

const ITEM_TYPE_LABEL: Record<string, string> = {
    treatment: 'Tindakan',
    pharmacy: 'Apotek',
    product: 'Produk',
    consultation: 'Konsultasi',
};

export function CashierTerminalPanel({
    invoices,
    pagination,
    catalogItems,
    patients,
    filters,
    billingPolis,
    hasActiveShift,
    onOpenShift,
    onOpenReceipt,
}: {
    invoices: PosInvoiceRow[];
    pagination: PosPagination;
    catalogItems: PosCatalogItem[];
    patients: PosPatientOption[];
    filters: PosBillingFilters;
    billingPolis: string[];
    hasActiveShift: boolean;
    onOpenShift: () => void;
    onOpenReceipt: (invoice: PosInvoiceRow) => void;
}) {
    const [draft, setDraft] = useState(filters);
    const statusFilter = filters.status ?? 'all';
    const hasFilters = Object.values(filters).some(Boolean);

    useEffect(() => setDraft(filters), [filters]);
    const [selectedId, setSelectedId] = useState('');
    const [showCreateInvoice, setShowCreateInvoice] = useState(false);
    const [showVoidConfirm, setShowVoidConfirm] = useState(false);
    const [addingProductTo, setAddingProductTo] = useState<string | null>(null);
    const [isVoiding, setIsVoiding] = useState(false);
    const [openDepositModal, setOpenDepositModal] = useState(false);
    const [depInitialPatientId, setDepInitialPatientId] = useState('');

    const depositTreatments = useMemo(
        () =>
            catalogItems.filter((item) => item.kind === 'Tindakan').map(({ id, name, price }) => ({ id, name, price })),
        [catalogItems],
    );
    const depositProducts = useMemo(
        () =>
            catalogItems.filter((item) => item.kind !== 'Tindakan').map(({ id, name, price }) => ({ id, name, price })),
        [catalogItems],
    );

    const selected = useMemo(() => invoices.find((inv) => inv.id === selectedId) ?? null, [invoices, selectedId]);

    const showVisitCharges =
        Boolean(selected?.visitBilling) &&
        ['draft', 'issued', 'partially_paid', 'paid'].includes(selected?.status ?? '');
    const canAddProduct = selected?.paidAmount === 0 && ['issued', 'draft'].includes(selected?.status ?? '');
    const hasUnsavedCharges = Boolean(selected && addingProductTo === selected.id);
    const permissions = usePage<SharedProps>().props.auth?.permissions ?? [];
    const awaitingPharmacy =
        selected?.paidAmount === 0 && (selected.pharmacyOrders?.some((order) => !order.prescriptionConfirmed) ?? false);
    const [includingTreatments, setIncludingTreatments] = useState(false);
    const treatmentRequest = useHttp<Record<string, never>, { invoiceId: string }>();
    const canIncludeTreatments =
        selected?.status === 'issued' &&
        selected.paidAmount === 0 &&
        Boolean(selected.visitBilling?.unbilledTreatmentCount);

    async function includeTreatments() {
        if (!selected || !canIncludeTreatments || hasUnsavedCharges || includingTreatments) return;
        setIncludingTreatments(true);
        try {
            const result = await treatmentRequest.post(`/pos/invoices/${selected.id}/visit-treatments`);
            if (result?.invoiceId !== selected.id) {
                throw new Error('Invoice tidak cocok');
            }
        } catch {
            setIncludingTreatments(false);
            toast.error('Tindakan belum bisa ditambahkan', 'Periksa status invoice dan coba lagi.');
            return;
        }
        router.reload({
            only: ['invoices', 'pagination', 'summary'],
            onFinish: () => setIncludingTreatments(false),
            onSuccess: () => toast.success('Tindakan masuk ke invoice'),
            onError: () => toast.error('Tindakan tersimpan', 'Tampilan tagihan belum diperbarui. Coba lagi.'),
            onHttpException: () => {
                toast.error('Tindakan tersimpan', 'Tampilan tagihan belum diperbarui. Coba lagi.');
                return false;
            },
            onNetworkError: () => {
                toast.error('Tindakan tersimpan', 'Tampilan tagihan belum diperbarui. Coba lagi.');
                return false;
            },
        });
    }
    const canRefund = permissions.includes('payments.refund') || permissions.includes('payments.approve');
    const [method, setMethod] = useState<string>('cash');
    const [payAmount, setPayAmount] = useState<string>(String(selected?.remainingAmount ?? 0));
    const [cashReceived, setCashReceived] = useState<string>(String(selected?.remainingAmount ?? 0));
    const [referenceNo, setReferenceNo] = useState<string>('');
    const [depositId, setDepositId] = useState<string>('');
    const [depositQtyUsed, setDepositQtyUsed] = useState<number>(0);
    const [useRewardCombo, setUseRewardCombo] = useState(false);
    const [rewardComboAmount, setRewardComboAmount] = useState<string>('0');
    const [isPaying, setIsPaying] = useState(false);
    const deposit = selected?.deposits.find((account) => account.id === depositId) ?? selected?.deposits[0];
    const depositLimit = Math.min(deposit?.balance ?? 0, selected?.remainingAmount ?? 0);

    const resolveDepositSuggestion = (account: PosDepositOption, invoice: PosInvoiceRow) => {
        const key = account.label.trim().toLowerCase();
        const allItems = [...invoice.items, ...(invoice.relatedInvoiceItems ?? [])];
        const matched = allItems.filter((item) => item.description.trim().toLowerCase() === key);
        if (matched.length > 0) {
            const matchedTotal = matched.reduce((sum, item) => sum + item.lineTotal, 0);
            const matchedQty = matched.reduce((sum, item) => sum + item.qty, 0);
            const suggestedQty = account.remainingQty > 0 ? Math.min(account.remainingQty, matchedQty) : 0;
            const unitBasedTotal =
                matchedQty > 0 && suggestedQty > 0 && suggestedQty < matchedQty
                    ? (matchedTotal / matchedQty) * suggestedQty
                    : matchedTotal;
            return {
                amount: Math.min(account.balance, invoice.remainingAmount, unitBasedTotal),
                qty: suggestedQty,
            };
        }
        return {
            amount: Math.min(account.balance, invoice.remainingAmount),
            qty:
                account.plannedForVisit && account.plannedQty && account.plannedQty > 0 && account.remainingQty > 0
                    ? Math.min(account.remainingQty, account.plannedQty)
                    : 0,
        };
    };

    const [showPrescriptionModal, setShowPrescriptionModal] = useState(false);

    useEffect(() => {
        if (!selected) return;
        const plannedFirst = selected.deposits.find((d) => d.plannedForVisit);
        if (plannedFirst && !selected.deposits.some((d) => d.id === depositId)) {
            setDepositId(plannedFirst.id);
        } else if (!selected.deposits.some((d) => d.id === depositId)) {
            setDepositId(selected.deposits[0]?.id ?? '');
        }
    }, [selected?.id, selected?.deposits]);

    useEffect(() => {
        if (!selected) return;
        const maxReward = selected.reward?.maxAmount ?? 0;
        if (method === 'deposit' && deposit) {
            const suggestion = resolveDepositSuggestion(deposit, selected);
            setPayAmount(String(suggestion.amount));
            setDepositQtyUsed(suggestion.qty);
        } else {
            setPayAmount(String(method === 'reward' && maxReward > 0 ? maxReward : selected.remainingAmount));
            setDepositQtyUsed(0);
        }
        setCashReceived(String(selected.remainingAmount));
        setReferenceNo('');
        setUseRewardCombo(false);
        setRewardComboAmount(String(maxReward));
        if ((method === 'deposit' && selected.deposits.length === 0) || (method === 'reward' && maxReward <= 0)) {
            setMethod('cash');
        }
    }, [selected?.id, selected?.remainingAmount, selected?.reward?.maxAmount, deposit?.id, deposit?.balance, method]);

    const depositOptions: SelectSearchOption[] = useMemo(
        () =>
            (selected?.deposits ?? []).map((d) => ({
                value: d.id,
                label: `${d.plannedForVisit ? '[Dipilih di Resepsionis] ' : ''}${d.label} — ${d.remainingQty > 0 ? `Sisa ${d.remainingQty} sesi · ` : 'Sisa '}${formatRupiah(d.balance)}`,
                keywords: `${d.label} ${d.serviceType}`,
            })),
        [selected?.deposits],
    );

    const submitDepositDeduction = (account: PosDepositOption, amountToUse: number, qtyToUse: number) => {
        if (!selected || !hasActiveShift || isPaying || includingTreatments || awaitingPharmacy) return;
        if (hasUnsavedCharges) {
            toast.error('Penambahan produk belum selesai', 'Tambahkan atau batalkan produk sebelum membayar.');
            return;
        }
        if (amountToUse <= 0 || amountToUse > Math.min(account.balance, selected.remainingAmount)) {
            toast.error('Nominal deposit tidak valid', 'Periksa saldo deposit dan sisa tagihan.');
            return;
        }
        setIsPaying(true);
        router.post(
            `/pos/invoices/${selected.id}/pay`,
            {
                payment_method: 'deposit',
                amount: String(amountToUse),
                cash_received: null,
                reference_no: null,
                deposit_id: account.id,
                deposit_qty_used: qtyToUse > 0 ? qtyToUse : null,
                idempotency_key: `pos-${selected.id}-${Date.now()}`,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success(
                        'Deposit berhasil dipotong',
                        `${account.label} diterapkan ke ${selected.invoiceNumber}.`,
                    );
                },
                onError: () => {
                    toast.error('Gagal memotong deposit', 'Periksa saldo deposit dan status tagihan.');
                },
                onFinish: () => setIsPaying(false),
            },
        );
    };

    const applyFilter = (next: PosBillingFilters, nextPage = 1) => {
        router.get(
            '/pos',
            {
                search: next.search?.trim() || undefined,
                status: next.status || undefined,
                start_date: next.start_date || undefined,
                end_date: next.end_date || undefined,
                poli: next.poli || undefined,
                source: next.source || undefined,
                page: nextPage > 1 ? nextPage : undefined,
            },
            { preserveState: true, preserveScroll: true },
        );
    };

    const decimalAmount =
        method === 'reward' ||
        (method === 'deposit' && !Number.isInteger(depositLimit)) ||
        !Number.isInteger(selected?.remainingAmount ?? 0);
    const payAmountNum = Math.max(0, Number(payAmount.replace(',', '.')) || 0);
    const cashReceivedNum = Math.max(0, Number(cashReceived.replace(',', '.')) || 0);
    const changeAmount = method === 'cash' ? Math.max(0, cashReceivedNum - payAmountNum) : 0;
    const rewardMaxAmount = selected?.reward?.maxAmount ?? 0;
    const rewardComboActive = useRewardCombo && method !== 'reward' && method !== 'deposit' && rewardMaxAmount > 0;
    const rewardComboNum = rewardComboActive
        ? Math.min(rewardMaxAmount, Math.max(0, Number(rewardComboAmount.replace(',', '.')) || 0))
        : 0;

    const handleConfirmPayment = (e: FormEvent) => {
        e.preventDefault();
        if (!selected || !hasActiveShift || isPaying || includingTreatments || awaitingPharmacy) return;
        if (hasUnsavedCharges) {
            toast.error('Penambahan produk belum selesai', 'Tambahkan atau batalkan produk sebelum membayar.');
            return;
        }
        if (payAmountNum <= 0 && rewardComboNum <= 0) {
            toast.error('Nominal tidak valid', 'Masukkan nominal pembayaran lebih dari Rp 0.');
            return;
        }
        if (payAmountNum + rewardComboNum > selected.remainingAmount) {
            toast.error('Melebihi sisa tagihan', 'Total pembayaran dan potongan saldo melebihi sisa tagihan.');
            return;
        }
        if (method === 'cash' && cashReceivedNum < payAmountNum) {
            toast.error('Uang diterima kurang', 'Nominal uang tunai diterima lebih kecil dari jumlah bayar.');
            return;
        }
        if (['qris', 'transfer', 'card'].includes(method) && !referenceNo.trim()) {
            toast.error(
                'Nomor referensi wajib diisi',
                'Masukkan nomor referensi QRIS, transfer bank, atau approval EDC.',
            );
            return;
        }
        if (method === 'reward' && payAmountNum > (selected.reward?.maxAmount ?? 0)) {
            toast.error('Melebihi batas saldo anggota', 'Kurangi nominal atau pilih metode pembayaran lain.');
            return;
        }
        if (method === 'deposit' && !deposit) {
            toast.error('Deposit belum dipilih', 'Pilih saldo deposit pasien terlebih dahulu.');
            return;
        }

        if (method === 'deposit' && payAmountNum > depositLimit) {
            toast.error('Melebihi batas deposit', `Maksimal ${formatRupiah(depositLimit)} untuk saldo ini.`);
            return;
        }
        if (method === 'deposit' && deposit && depositQtyUsed > deposit.remainingQty) {
            toast.error('Melebihi sisa sesi deposit', `Sisa sesi tersedia hanya ${deposit.remainingQty}.`);
            return;
        }

        const submitMainPayment = (baseKey: string) => {
            router.post(
                `/pos/invoices/${selected.id}/pay`,
                {
                    payment_method: method,
                    amount: String(payAmountNum),
                    cash_received: method === 'cash' ? String(cashReceivedNum) : null,
                    reference_no: ['qris', 'transfer', 'card'].includes(method) ? referenceNo.trim() || null : null,
                    deposit_id: method === 'deposit' ? deposit?.id : null,
                    deposit_qty_used: method === 'deposit' && depositQtyUsed > 0 ? depositQtyUsed : null,
                    idempotency_key: baseKey,
                },
                {
                    preserveScroll: true,
                    onSuccess: () => {
                        toast.success(
                            'Pembayaran berhasil dicatat',
                            `Invoice ${selected.invoiceNumber} telah diperbarui.`,
                        );
                        setReferenceNo('');
                        setUseRewardCombo(false);
                    },
                    onError: () => {
                        toast.error(
                            'Pembayaran gagal',
                            'Muat ulang invoice untuk memeriksa saldo, nominal, dan status pembayaran terbaru.',
                        );
                    },
                    onHttpException: (response) => {
                        if (response.status !== 409) return;
                        toast.error(
                            'Pembayaran tertahan',
                            method === 'deposit'
                                ? 'Periksa saldo deposit terbaru, shift, dan status tagihan.'
                                : 'Periksa shift aktif dan status tagihan sebelum mencoba lagi.',
                        );
                        router.reload({ only: ['activeSession', 'invoices'] });
                        return false;
                    },
                    onFinish: () => setIsPaying(false),
                },
            );
        };

        const batchTs = Date.now();
        setIsPaying(true);

        if (rewardComboActive && rewardComboNum > 0) {
            router.post(
                `/pos/invoices/${selected.id}/pay`,
                {
                    payment_method: 'reward',
                    amount: String(rewardComboNum),
                    cash_received: null,
                    reference_no: null,
                    deposit_id: null,
                    idempotency_key: `pos-${selected.id}-${batchTs}-reward`,
                },
                {
                    preserveScroll: true,
                    onSuccess: () => {
                        if (payAmountNum > 0) {
                            submitMainPayment(`pos-${selected.id}-${batchTs}-${method}`);
                        } else {
                            toast.success(
                                'Pembayaran saldo berhasil dicatat',
                                `Invoice ${selected.invoiceNumber} telah diperbarui.`,
                            );
                            setUseRewardCombo(false);
                            setIsPaying(false);
                        }
                    },
                    onError: () => {
                        toast.error('Potongan saldo anggota gagal', 'Periksa batas saldo anggota dan coba lagi.');
                        setIsPaying(false);
                    },
                    onHttpException: (response) => {
                        setIsPaying(false);
                        if (response.status !== 409) return;
                        toast.error('Pembayaran tertahan', 'Periksa saldo anggota dan status tagihan.');
                        router.reload({ only: ['activeSession', 'invoices'] });
                        return false;
                    },
                    onNetworkError: () => setIsPaying(false),
                },
            );
            return;
        }

        submitMainPayment(`pos-${selected.id}-${batchTs}`);
    };

    const selectedStatusMeta = selected
        ? (STATUS_BADGE_MAP[selected.status] ?? { label: selected.status, tone: 'neutral' as const })
        : null;

    return (
        <div className="flex min-h-0 flex-1 flex-col overflow-hidden bg-white">
            {!selected ? (
                <section aria-labelledby="billing-queue-title" className="flex min-h-0 flex-1 flex-col">
                    <div className="space-y-3 border-b border-slate-200 bg-slate-50/70 px-4 py-3 sm:px-5">
                        <div className="flex items-center justify-between gap-2">
                            <h3
                                id="billing-queue-title"
                                className="text-lg font-semibold tracking-tight text-slate-900"
                            >
                                Antrean Billing
                            </h3>
                            <div className="flex shrink-0 items-center gap-1.5">
                                <Button
                                    type="button"
                                    size="sm"
                                    variant="outline"
                                    className="h-7 whitespace-nowrap px-2.5 text-[11px]"
                                    onClick={() => {
                                        setDepInitialPatientId('');
                                        setOpenDepositModal(true);
                                    }}
                                >
                                    <Icon name="wallet" size={13} />
                                    Top-up deposit
                                </Button>
                                <Button
                                    type="button"
                                    size="sm"
                                    className="h-7 whitespace-nowrap px-2.5 text-[11px]"
                                    onClick={() => setShowCreateInvoice(true)}
                                >
                                    <Icon name="plus" size={13} />
                                    Buat billing
                                </Button>
                            </div>
                        </div>
                        <form
                            onSubmit={(event) => {
                                event.preventDefault();
                                const submitter = (event.nativeEvent as SubmitEvent).submitter;
                                const status =
                                    submitter instanceof HTMLButtonElement && submitter.name === 'status'
                                        ? submitter.value || null
                                        : filters.status;
                                applyFilter({ ...draft, status });
                            }}
                            className="@container"
                        >
                            <div className="grid grid-cols-2 items-end gap-2.5 @4xl:grid-cols-[minmax(12rem,2fr)_repeat(4,minmax(0,1fr))_auto]">
                                <label className="col-span-2 grid min-w-0 gap-1 text-xs font-medium text-slate-700 @4xl:col-span-1">
                                    Cari invoice atau pasien
                                    <input
                                        type="search"
                                        placeholder="No. invoice, nama pasien, no. RM"
                                        maxLength={255}
                                        value={draft.search ?? ''}
                                        onChange={(e) => setDraft({ ...draft, search: e.target.value })}
                                        className={FILTER_CONTROL}
                                    />
                                </label>
                                <label className="grid min-w-0 gap-1 text-xs font-medium text-slate-700">
                                    Tanggal invoice dari
                                    <input
                                        type="date"
                                        value={draft.start_date ?? ''}
                                        max={draft.end_date || undefined}
                                        onChange={(e) => setDraft({ ...draft, start_date: e.target.value })}
                                        className={FILTER_CONTROL}
                                    />
                                </label>
                                <label className="grid min-w-0 gap-1 text-xs font-medium text-slate-700">
                                    Sampai tanggal
                                    <input
                                        type="date"
                                        value={draft.end_date ?? ''}
                                        min={draft.start_date || undefined}
                                        onChange={(e) => setDraft({ ...draft, end_date: e.target.value })}
                                        className={FILTER_CONTROL}
                                    />
                                </label>
                                <label className="grid min-w-0 gap-1 text-xs font-medium text-slate-700">
                                    Poli
                                    <select
                                        value={draft.poli ?? ''}
                                        disabled={draft.source === 'no_visit'}
                                        onChange={(e) => setDraft({ ...draft, poli: e.target.value })}
                                        className={FILTER_CONTROL}
                                    >
                                        <option value="">Semua poli</option>
                                        {billingPolis.map((poli) => (
                                            <option key={poli} value={poli}>
                                                {poli}
                                            </option>
                                        ))}
                                    </select>
                                </label>
                                <label className="grid min-w-0 gap-1 text-xs font-medium text-slate-700">
                                    Sumber tagihan
                                    <select
                                        value={draft.source ?? ''}
                                        onChange={(e) =>
                                            setDraft({
                                                ...draft,
                                                source: e.target.value,
                                                poli: e.target.value === 'no_visit' ? null : draft.poli,
                                            })
                                        }
                                        className={FILTER_CONTROL}
                                    >
                                        <option value="">Semua tagihan</option>
                                        <option value="visit">Dari kunjungan</option>
                                        <option value="no_visit">Tanpa kunjungan</option>
                                    </select>
                                </label>
                                <div className="col-span-2 flex flex-wrap gap-1.5 @4xl:col-span-1">
                                    <Button type="submit" size="sm" className="h-8 whitespace-nowrap">
                                        Terapkan
                                    </Button>
                                    {(hasFilters || Object.values(draft).some(Boolean)) && (
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="outline"
                                            className="h-8"
                                            onClick={() => {
                                                setDraft(EMPTY_FILTERS);
                                                applyFilter(EMPTY_FILTERS);
                                            }}
                                        >
                                            Reset
                                        </Button>
                                    )}
                                </div>
                            </div>
                            <div className="mt-3 flex flex-wrap gap-1">
                                {STATUS_FILTERS.map((f) => (
                                    <button
                                        key={f.value}
                                        type="submit"
                                        name="status"
                                        value={f.value === 'all' ? '' : f.value}
                                        aria-pressed={statusFilter === f.value}
                                        className={`rounded-md px-2.5 py-1 text-[11px] font-semibold transition-colors ${
                                            statusFilter === f.value
                                                ? 'bg-[var(--color-primary)] text-white'
                                                : 'border border-slate-200 bg-white text-slate-600 hover:bg-slate-100'
                                        }`}
                                    >
                                        {f.label}
                                    </button>
                                ))}
                            </div>
                        </form>
                    </div>

                    <div className="min-h-0 flex-1 overflow-auto px-4 py-3 sm:px-5">
                        <table className="w-full min-w-[42rem] border-collapse text-left text-sm">
                            <thead className="sticky top-0 bg-slate-100 text-xs font-semibold text-slate-700">
                                <tr>
                                    <th scope="col" className="px-3 py-2.5">
                                        No. invoice
                                    </th>
                                    <th scope="col" className="px-3 py-2.5">
                                        Pasien
                                    </th>
                                    <th scope="col" className="px-3 py-2.5">
                                        Poli
                                    </th>
                                    <th scope="col" className="px-3 py-2.5">
                                        Tanggal
                                    </th>
                                    <th scope="col" className="px-3 py-2.5">
                                        Status
                                    </th>
                                    <th scope="col" className="px-3 py-2.5 text-right">
                                        Total
                                    </th>
                                    <th scope="col" className="px-3 py-2.5 text-right">
                                        Sisa tagihan
                                    </th>
                                    <th scope="col" className="px-3 py-2.5 text-right">
                                        Aksi
                                    </th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {invoices.length === 0 && (
                                    <tr>
                                        <td colSpan={8} className="px-3 py-10 text-center text-slate-600">
                                            Tidak ada tagihan sesuai filter.
                                        </td>
                                    </tr>
                                )}
                                {invoices.map((inv) => {
                                    const meta = STATUS_BADGE_MAP[inv.status] ?? {
                                        label: inv.status,
                                        tone: 'neutral' as const,
                                    };
                                    return (
                                        <tr key={inv.id} className="hover:bg-slate-50">
                                            <th
                                                scope="row"
                                                className="px-3 py-2.5 text-left font-mono text-xs font-semibold text-teal-800"
                                            >
                                                {inv.invoiceNumber}
                                            </th>
                                            <td className="px-3 py-2.5">
                                                <div className="font-medium text-slate-900">{inv.patientName}</div>
                                                {inv.patientCode && (
                                                    <div className="text-xs text-slate-600">{inv.patientCode}</div>
                                                )}
                                            </td>
                                            <td className="px-3 py-2.5 text-slate-700">{inv.poliName ?? '—'}</td>
                                            <td className="px-3 py-2.5 whitespace-nowrap text-slate-600">
                                                {formatDateId(inv.issuedAt)}
                                            </td>
                                            <td className="px-3 py-2.5 whitespace-nowrap">
                                                <StatusBadge label={meta.label} tone={meta.tone} />
                                            </td>
                                            <td className="px-3 py-2.5 text-right whitespace-nowrap tabular-nums">
                                                <Money amount={inv.grandTotal} />
                                            </td>
                                            <td className="px-3 py-2.5 text-right font-semibold whitespace-nowrap tabular-nums">
                                                <Money amount={inv.remainingAmount} />
                                            </td>
                                            <td className="px-3 py-2.5 text-right">
                                                <Button
                                                    type="button"
                                                    size="sm"
                                                    variant="outline"
                                                    aria-label={`Detail ${inv.invoiceNumber}`}
                                                    onClick={() => setSelectedId(inv.id)}
                                                >
                                                    Detail
                                                </Button>
                                            </td>
                                        </tr>
                                    );
                                })}
                            </tbody>
                        </table>
                    </div>

                    {/* Pagination Bar */}
                    <div className="flex items-center justify-between border-t border-slate-200 bg-[#f1f5f9] px-3 py-2 text-[11px] text-slate-600">
                        <span>
                            Hal <strong>{pagination.page}</strong> · {formatNumber(invoices.length)} tagihan
                        </span>
                        <div className="flex items-center gap-1">
                            <button
                                type="button"
                                disabled={pagination.page <= 1}
                                onClick={() => applyFilter(filters, pagination.page - 1)}
                                className="rounded border border-slate-300 bg-white px-2 py-1 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                ‹ Sebelumnya
                            </button>
                            <button
                                type="button"
                                disabled={!pagination.hasMore}
                                onClick={() => applyFilter(filters, pagination.page + 1)}
                                className="rounded border border-slate-300 bg-white px-2 py-1 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Berikutnya ›
                            </button>
                        </div>
                    </div>
                </section>
            ) : (
                <main className="flex flex-1 flex-col overflow-hidden bg-slate-50/60">
                    <div className="flex h-full flex-col overflow-hidden">
                        {/* Sticky Invoice Header Bar */}
                        <div className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-5 py-3.5">
                            <div>
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    className="mb-2"
                                    onClick={() => {
                                        if (hasUnsavedCharges) {
                                            toast.error(
                                                'Ada perubahan tagihan',
                                                'Simpan atau batalkan perubahan sebelum kembali.',
                                            );
                                            return;
                                        }
                                        setAddingProductTo(null);
                                        setSelectedId('');
                                    }}
                                >
                                    ← Antrean Billing
                                </Button>
                                <div className="flex flex-wrap items-center gap-2">
                                    <h3 className="font-mono text-base font-bold text-[var(--color-primary)]">
                                        {selected.invoiceNumber}
                                    </h3>
                                    {selectedStatusMeta && (
                                        <StatusBadge label={selectedStatusMeta.label} tone={selectedStatusMeta.tone} />
                                    )}
                                </div>
                                <p className="mt-0.5 text-sm font-semibold text-slate-900">
                                    {selected.patientName}
                                    {selected.patientCode && (
                                        <span className="ml-2 font-mono text-xs font-normal text-slate-500">
                                            ({selected.patientCode})
                                        </span>
                                    )}
                                </p>
                                <p className="text-xs text-slate-500">
                                    Diterbitkan {formatDateId(selected.issuedAt)}
                                    {selected.patientPhone ? ` · HP: ${selected.patientPhone}` : ''}
                                </p>
                            </div>

                            <div className="flex flex-wrap items-center gap-2">
                                {selected.deposits.length > 0 && (
                                    <div className="rounded-md border border-emerald-200 bg-emerald-50 px-3 py-1.5 text-xs text-emerald-900">
                                        <span className="text-[11px] font-medium">Deposit: </span>
                                        <span className="font-bold tabular-nums">
                                            <Money amount={selected.deposits.reduce((a, b) => a + b.balance, 0)} />
                                        </span>
                                    </div>
                                )}
                                {selected.patientId && (
                                    <Button
                                        type="button"
                                        variant="outline"
                                        size="sm"
                                        onClick={() => {
                                            setDepInitialPatientId(selected.patientId ?? '');
                                            setOpenDepositModal(true);
                                        }}
                                    >
                                        <Icon name="wallet" size={14} />
                                        Top-up deposit
                                    </Button>
                                )}
                                {selected.paidAmount === 0 &&
                                    (selected.status === 'draft' || selected.status === 'issued') && (
                                        <Button variant="danger" size="sm" onClick={() => setShowVoidConfirm(true)}>
                                            <Icon name="x" size={14} />
                                            Hapus / Void
                                        </Button>
                                    )}
                                {selected.payments.length > 0 && (
                                    <Button variant="secondary" size="sm" onClick={() => onOpenReceipt(selected)}>
                                        <Icon name="file-text" size={14} />
                                        Cetak Struk
                                    </Button>
                                )}
                            </div>
                        </div>

                        <div scroll-region="" className="flex-1 space-y-4 overflow-y-auto p-5">
                            <div className="rounded-lg border border-slate-200 bg-white p-4">
                                <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                                    <h4 className="text-xs font-bold uppercase tracking-wide text-slate-600">
                                        {showVisitCharges ? 'Rincian Tagihan Kunjungan' : 'Rincian Item Tagihan'}
                                    </h4>
                                    {selected.prescription && (
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="secondary"
                                            onClick={() => setShowPrescriptionModal(true)}
                                        >
                                            <Icon name="file-text" size={14} />
                                            Pratinjau Resep (R/)
                                        </Button>
                                    )}
                                    {canAddProduct && (
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="outline"
                                            onClick={() =>
                                                setAddingProductTo(addingProductTo === selected.id ? null : selected.id)
                                            }
                                        >
                                            <Icon name="plus" size={14} />
                                            Tambah produk
                                        </Button>
                                    )}
                                </div>
                                {selected.paidAmount > 0 && (
                                    <p className="mb-3 text-xs text-slate-600">
                                        Item invoice terkunci setelah pembayaran pertama.
                                    </p>
                                )}
                                {canAddProduct && hasUnsavedCharges && (
                                    <AddInvoiceProduct
                                        key={selected.id}
                                        invoiceId={selected.id}
                                        catalog={catalogItems}
                                        onClose={() => setAddingProductTo(null)}
                                    />
                                )}
                                {showVisitCharges && (
                                    <VisitChargeDetails
                                        key={selected.id}
                                        invoice={selected}
                                        catalog={catalogItems}
                                        onIncludeTreatments={canIncludeTreatments ? includeTreatments : undefined}
                                        includingTreatments={includingTreatments}
                                        hasUnsavedCharges={hasUnsavedCharges}
                                    />
                                )}
                                <div className="overflow-x-auto" hidden={showVisitCharges}>
                                    <table className="w-full text-left text-xs">
                                        <thead>
                                            <tr className="border-b border-slate-200 text-slate-500">
                                                <th className="py-2 pr-3">Deskripsi Layanan / Produk</th>
                                                <th className="px-2 py-2">Kategori</th>
                                                <th className="px-2 py-2 text-center">Qty</th>
                                                <th className="px-2 py-2 text-right">Harga</th>
                                                <th className="px-2 py-2 text-right">Diskon</th>
                                                <th className="py-2 pl-2 text-right">Subtotal</th>
                                            </tr>
                                        </thead>
                                        <tbody className="divide-y divide-slate-100">
                                            {selected.items.map((item) => (
                                                <tr key={item.id}>
                                                    <td className="py-2 pr-3">
                                                        <div className="font-medium">{item.description}</div>
                                                        {item.billingNote && (
                                                            <p className="mt-0.5 text-xs text-slate-700 whitespace-pre-wrap wrap-anywhere">
                                                                {item.billingNote}
                                                            </p>
                                                        )}
                                                        {item.discountLabel && (
                                                            <p className="mt-0.5 text-[11px] text-teal-700">
                                                                {item.discountLabel}
                                                            </p>
                                                        )}
                                                        {item.detailSubtitle && (
                                                            <p className="mt-0.5 text-[11px] text-slate-500">
                                                                {item.detailSubtitle}
                                                            </p>
                                                        )}
                                                    </td>
                                                    <td className="px-2 py-2">
                                                        <span className="rounded bg-slate-100 px-2 py-0.5 text-[11px]">
                                                            {ITEM_TYPE_LABEL[item.itemType] ?? item.itemType}
                                                        </span>
                                                    </td>
                                                    <td className="px-2 py-2 text-center tabular-nums">{item.qty}</td>
                                                    <td className="px-2 py-2 text-right tabular-nums">
                                                        <Money amount={item.unitPrice} />
                                                    </td>
                                                    <td className="px-2 py-2 text-right tabular-nums text-rose-600">
                                                        {item.discountAmount > 0 ? (
                                                            <Money amount={-item.discountAmount} />
                                                        ) : (
                                                            '—'
                                                        )}
                                                    </td>
                                                    <td className="py-2 pl-2 text-right font-semibold tabular-nums">
                                                        <Money amount={item.lineTotal} />
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>

                                <div className="mt-3 flex justify-end border-t border-slate-200 pt-3">
                                    <dl className="w-full max-w-xs space-y-1.5 text-xs">
                                        <div className="flex items-center justify-between text-slate-600">
                                            <dt>{showVisitCharges ? 'Total invoice ini' : 'Total Tagihan'}</dt>
                                            <dd className="font-semibold text-slate-900 tabular-nums">
                                                <Money amount={selected.grandTotal} />
                                            </dd>
                                        </div>
                                        <div className="flex items-center justify-between text-slate-600">
                                            <dt>Sudah Dibayar</dt>
                                            <dd className="font-semibold text-emerald-700 tabular-nums">
                                                <Money amount={selected.paidAmount} />
                                            </dd>
                                        </div>
                                        <div className="flex items-center justify-between border-t border-slate-200 pt-1.5 text-sm font-bold">
                                            <dt className="text-slate-800">
                                                {showVisitCharges ? 'Sisa invoice ini' : 'Sisa Tagihan'}
                                            </dt>
                                            <dd className="text-[var(--color-primary)] tabular-nums">
                                                <Money amount={selected.remainingAmount} />
                                            </dd>
                                        </div>
                                    </dl>
                                </div>
                            </div>

                            {(selected.status === 'issued' || selected.status === 'partially_paid') &&
                                selected.deposits.some((d) => d.plannedForVisit) && (
                                    <div className="rounded-lg border border-teal-200 bg-teal-50/70 p-3 text-xs text-teal-950">
                                        <div className="flex flex-wrap items-center justify-between gap-2">
                                            <span className="font-semibold">
                                                Deposit Rencana Kunjungan (Dipilih di Resepsionis)
                                            </span>
                                            <span className="text-[11px] text-teal-800">
                                                Potong deposit terlebih dahulu, lalu lunasi sisa tagihan di bawah.
                                            </span>
                                        </div>
                                        <div className="mt-2 space-y-1.5">
                                            {selected.deposits
                                                .filter((d) => d.plannedForVisit)
                                                .map((dep) => {
                                                    const suggestion = resolveDepositSuggestion(dep, selected);
                                                    return (
                                                        <div
                                                            key={dep.id}
                                                            className="flex flex-wrap items-center justify-between gap-2 rounded border border-teal-200 bg-white px-2.5 py-1.5"
                                                        >
                                                            <div>
                                                                <span className="font-semibold text-slate-900">
                                                                    {dep.label}
                                                                </span>
                                                                <span className="ml-2 text-slate-600">
                                                                    {dep.remainingQty > 0
                                                                        ? `Sisa ${dep.remainingQty} sesi · `
                                                                        : ''}
                                                                    Saldo <Money amount={dep.balance} />
                                                                </span>
                                                                {suggestion.amount > 0 && (
                                                                    <span className="ml-2 font-medium text-teal-700">
                                                                        → Potong{' '}
                                                                        {suggestion.qty > 0
                                                                            ? `${suggestion.qty} sesi · `
                                                                            : ''}
                                                                        <Money amount={suggestion.amount} />
                                                                    </span>
                                                                )}
                                                            </div>
                                                            <Button
                                                                type="button"
                                                                size="sm"
                                                                variant="outline"
                                                                className="h-7 px-2.5 text-[11px]"
                                                                disabled={
                                                                    !hasActiveShift ||
                                                                    isPaying ||
                                                                    awaitingPharmacy ||
                                                                    hasUnsavedCharges ||
                                                                    suggestion.amount <= 0
                                                                }
                                                                onClick={() =>
                                                                    submitDepositDeduction(
                                                                        dep,
                                                                        suggestion.amount,
                                                                        suggestion.qty,
                                                                    )
                                                                }
                                                            >
                                                                Pakai &amp; Potong Deposit
                                                            </Button>
                                                        </div>
                                                    );
                                                })}
                                        </div>
                                    </div>
                                )}

                            {(selected.status === 'issued' || selected.status === 'partially_paid') && (
                                <form
                                    onSubmit={handleConfirmPayment}
                                    className="space-y-3 rounded-lg border border-slate-200 bg-white p-4"
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <h4 className="text-xs font-bold uppercase tracking-wide text-slate-600">
                                            Terminal Pembayaran
                                        </h4>
                                        <div className="flex gap-1.5">
                                            {method === 'deposit' && deposit && (
                                                <Button
                                                    type="button"
                                                    variant="secondary"
                                                    size="sm"
                                                    onClick={() => setPayAmount(String(depositLimit))}
                                                >
                                                    Pakai Maksimum
                                                </Button>
                                            )}
                                            {method !== 'reward' && method !== 'deposit' && (
                                                <>
                                                    <Button
                                                        type="button"
                                                        variant="secondary"
                                                        size="sm"
                                                        onClick={() => {
                                                            const full = String(selected.remainingAmount);
                                                            setPayAmount(full);
                                                            setCashReceived(full);
                                                        }}
                                                    >
                                                        Lunas Penuh
                                                    </Button>
                                                    <Button
                                                        type="button"
                                                        variant="secondary"
                                                        size="sm"
                                                        onClick={() => {
                                                            const half = String(
                                                                Math.round(selected.remainingAmount * 50) / 100,
                                                            );
                                                            setPayAmount(half);
                                                            setCashReceived(half);
                                                        }}
                                                    >
                                                        Bayar 50%
                                                    </Button>
                                                </>
                                            )}
                                        </div>
                                    </div>

                                    <div className="grid grid-cols-2 gap-2 sm:grid-cols-3 md:grid-cols-5">
                                        {PAYMENT_METHODS.filter((pm) => pm.value !== 'reward' || selected.reward).map(
                                            (pm) => {
                                                const disabled =
                                                    (pm.value === 'deposit' && selected.deposits.length === 0) ||
                                                    (pm.value === 'reward' && (selected.reward?.maxAmount ?? 0) <= 0);
                                                return (
                                                    <button
                                                        key={pm.value}
                                                        type="button"
                                                        disabled={disabled}
                                                        onClick={() => {
                                                            setPayAmount(
                                                                String(
                                                                    pm.value === 'reward'
                                                                        ? selected.reward?.maxAmount
                                                                        : pm.value === 'deposit'
                                                                          ? depositLimit
                                                                          : selected.remainingAmount,
                                                                ),
                                                            );
                                                            setMethod(pm.value);
                                                        }}
                                                        className={`rounded border px-2.5 py-2 text-xs font-semibold transition-all ${
                                                            method === pm.value
                                                                ? 'border-[var(--color-primary)] bg-[var(--color-primary)] text-white'
                                                                : 'border-slate-300 bg-white text-slate-700 hover:bg-slate-50 disabled:opacity-40'
                                                        }`}
                                                    >
                                                        {pm.label}
                                                    </button>
                                                );
                                            },
                                        )}
                                    </div>

                                    {selected.deposits.length === 0 && (
                                        <p className="text-xs text-slate-600">
                                            {selected.patientId
                                                ? 'Pasien belum memiliki saldo deposit di cabang ini.'
                                                : 'Deposit tersedia untuk invoice yang terhubung ke pasien terdaftar.'}
                                        </p>
                                    )}

                                    {selected.reward &&
                                        selected.reward.maxAmount > 0 &&
                                        method !== 'reward' &&
                                        method !== 'deposit' && (
                                            <div className="rounded-lg border border-teal-200 bg-teal-50/70 px-3 py-2 text-xs text-teal-950">
                                                <div className="flex flex-wrap items-center justify-between gap-2">
                                                    <label className="inline-flex cursor-pointer items-center gap-2 font-semibold">
                                                        <input
                                                            type="checkbox"
                                                            checked={useRewardCombo}
                                                            onChange={(e) => {
                                                                const checked = e.target.checked;
                                                                setUseRewardCombo(checked);
                                                                if (checked) {
                                                                    const maxUse = selected.reward?.maxAmount ?? 0;
                                                                    setRewardComboAmount(String(maxUse));
                                                                    const rest = String(
                                                                        Math.max(0, selected.remainingAmount - maxUse),
                                                                    );
                                                                    setPayAmount(rest);
                                                                    setCashReceived(rest);
                                                                } else {
                                                                    const full = String(selected.remainingAmount);
                                                                    setPayAmount(full);
                                                                    setCashReceived(full);
                                                                }
                                                            }}
                                                            className="h-4 w-4 rounded border-teal-400 text-teal-700"
                                                        />
                                                        Gunakan Saldo Anggota sekaligus sebagai potongan
                                                    </label>
                                                    <span className="text-[11px] text-teal-800">
                                                        Saldo {formatRupiah(selected.reward.balance)} · Maks{' '}
                                                        {formatRupiah(selected.reward.maxAmount)}
                                                    </span>
                                                </div>
                                                {useRewardCombo && (
                                                    <div className="mt-2 grid grid-cols-1 gap-2 sm:grid-cols-2 sm:items-end">
                                                        <div>
                                                            <label className="mb-1 block text-[11px] font-medium text-teal-900">
                                                                Potongan Saldo Anggota (Rp)
                                                            </label>
                                                            <input
                                                                type="number"
                                                                min={0}
                                                                max={selected.reward.maxAmount}
                                                                value={rewardComboAmount}
                                                                onChange={(e) => {
                                                                    const val = Math.min(
                                                                        selected.reward?.maxAmount ?? 0,
                                                                        Math.max(0, Number(e.target.value) || 0),
                                                                    );
                                                                    setRewardComboAmount(String(val));
                                                                    const rest = String(
                                                                        Math.max(0, selected.remainingAmount - val),
                                                                    );
                                                                    setPayAmount(rest);
                                                                    setCashReceived(rest);
                                                                }}
                                                                className="h-8 w-full rounded border border-teal-300 bg-white px-2.5 text-sm font-semibold tabular-nums text-slate-900"
                                                            />
                                                        </div>
                                                        <div className="text-[11px] text-teal-900">
                                                            Potongan Saldo:{' '}
                                                            <strong>{formatRupiah(rewardComboNum)}</strong> + Bayar{' '}
                                                            {PAYMENT_METHODS.find((m) => m.value === method)?.label}:{' '}
                                                            <strong>{formatRupiah(payAmountNum)}</strong>
                                                        </div>
                                                    </div>
                                                )}
                                            </div>
                                        )}

                                    <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                                        <TextField
                                            name="amount"
                                            label="Nominal Bayar (Rp)"
                                            value={decimalAmount ? payAmount : formatThousandsId(payAmountNum)}
                                            onChange={(val) =>
                                                setPayAmount(decimalAmount ? val : String(parseDigitsId(val)))
                                            }
                                            required
                                        />

                                        {method === 'cash' && (
                                            <div className="space-y-1.5">
                                                <TextField
                                                    name="cash_received"
                                                    label="Uang Tunai Diterima (Rp)"
                                                    value={
                                                        decimalAmount
                                                            ? cashReceived
                                                            : formatThousandsId(cashReceivedNum)
                                                    }
                                                    onChange={(val) =>
                                                        setCashReceived(
                                                            decimalAmount ? val : String(parseDigitsId(val)),
                                                        )
                                                    }
                                                    required
                                                />
                                                <div className="flex flex-wrap gap-1">
                                                    <button
                                                        type="button"
                                                        onClick={() => setCashReceived(String(payAmountNum))}
                                                        className="rounded border border-slate-300 px-2 py-0.5 text-[11px] hover:bg-slate-100"
                                                    >
                                                        Uang Pas
                                                    </button>
                                                    {QUICK_CASH_VALUES.map((val) => (
                                                        <button
                                                            key={val}
                                                            type="button"
                                                            onClick={() => setCashReceived(String(val))}
                                                            className="rounded border border-slate-300 px-2 py-0.5 text-[11px] hover:bg-slate-100"
                                                        >
                                                            {formatRupiah(val)}
                                                        </button>
                                                    ))}
                                                </div>
                                            </div>
                                        )}

                                        {(method === 'qris' || method === 'transfer' || method === 'card') && (
                                            <TextField
                                                name="reference_no"
                                                label="No. Referensi / Approval EDC"
                                                required
                                                placeholder="Mis. REF-882910"
                                                value={referenceNo}
                                                onChange={setReferenceNo}
                                            />
                                        )}

                                        {method === 'reward' && selected.reward && (
                                            <div className="self-center text-xs text-slate-600">
                                                Saldo Rp {formatNumber(selected.reward.balance)} · Maksimum Rp{' '}
                                                {formatNumber(selected.reward.maxAmount)}
                                            </div>
                                        )}

                                        {method === 'deposit' && deposit && (
                                            <SelectSearch
                                                label="Pilih Saldo Deposit Pasien"
                                                options={depositOptions}
                                                value={deposit.id}
                                                onChange={(id) => {
                                                    const account = selected.deposits.find(
                                                        (option) => option.id === id,
                                                    );
                                                    if (!account) return;
                                                    setDepositId(id);
                                                    const suggestion = resolveDepositSuggestion(account, selected);
                                                    setPayAmount(String(suggestion.amount));
                                                    setDepositQtyUsed(suggestion.qty);
                                                }}
                                                placeholder="Pilih deposit..."
                                            />
                                        )}
                                    </div>

                                    {method === 'deposit' && deposit && (
                                        <div
                                            className="grid gap-2 rounded bg-teal-50 px-3 py-2 text-xs text-teal-900 sm:grid-cols-4"
                                            aria-live="polite"
                                        >
                                            <div>
                                                Saldo tersedia{' '}
                                                <strong className="block">
                                                    <Money amount={deposit.balance} />
                                                    {deposit.remainingQty > 0 ? ` (${deposit.remainingQty} sesi)` : ''}
                                                </strong>
                                            </div>
                                            <div>
                                                Sisa saldo setelah bayar{' '}
                                                <strong className="block">
                                                    <Money amount={Math.max(0, deposit.balance - payAmountNum)} />
                                                    {deposit.remainingQty > 0
                                                        ? ` (${Math.max(0, deposit.remainingQty - depositQtyUsed)} sesi)`
                                                        : ''}
                                                </strong>
                                            </div>
                                            <div>
                                                Sisa tagihan setelah bayar{' '}
                                                <strong className="block">
                                                    <Money
                                                        amount={Math.max(0, selected.remainingAmount - payAmountNum)}
                                                    />
                                                </strong>
                                            </div>
                                            {deposit.remainingQty > 0 && (
                                                <div>
                                                    <label className="mb-0.5 block text-[11px] font-medium text-teal-900">
                                                        Qty / Sesi Dipakai
                                                    </label>
                                                    <input
                                                        type="number"
                                                        min={0}
                                                        max={deposit.remainingQty}
                                                        value={depositQtyUsed}
                                                        onChange={(e) =>
                                                            setDepositQtyUsed(
                                                                Math.min(
                                                                    deposit.remainingQty,
                                                                    Math.max(0, Number(e.target.value) || 0),
                                                                ),
                                                            )
                                                        }
                                                        className="h-7 w-full rounded border border-teal-300 bg-white px-2 text-xs font-semibold tabular-nums text-slate-900"
                                                    />
                                                </div>
                                            )}
                                            {payAmountNum > depositLimit && (
                                                <p className="text-rose-700 sm:col-span-4">
                                                    Nominal maksimal <Money amount={depositLimit} />.
                                                </p>
                                            )}
                                            {payAmountNum > 0 &&
                                                payAmountNum <= depositLimit &&
                                                payAmountNum < selected.remainingAmount && (
                                                    <p className="sm:col-span-4">
                                                        Setelah dikonfirmasi, sisa tagihan bisa dibayar dengan metode
                                                        lain.
                                                    </p>
                                                )}
                                        </div>
                                    )}

                                    {method === 'cash' && (
                                        <div className="flex items-center justify-between rounded bg-slate-50 px-3 py-2 text-xs">
                                            <span className="font-medium text-slate-600">Kembalian Pelanggan</span>
                                            <span className="text-base font-bold text-emerald-600 tabular-nums">
                                                <Money amount={changeAmount} />
                                            </span>
                                        </div>
                                    )}

                                    <div className="flex flex-wrap items-center justify-end gap-2">
                                        {!hasActiveShift && (
                                            <>
                                                <p className="text-xs text-amber-800">
                                                    Buka shift untuk mencatat pembayaran.
                                                </p>
                                                <Button type="button" variant="outline" size="sm" onClick={onOpenShift}>
                                                    Buka Shift
                                                </Button>
                                            </>
                                        )}
                                        {awaitingPharmacy && (
                                            <p className="text-xs text-amber-800">
                                                Menunggu konfirmasi resep dari Apotek.
                                            </p>
                                        )}
                                        {hasUnsavedCharges && (
                                            <p className="text-xs text-amber-800">
                                                Selesaikan atau batalkan penambahan produk sebelum membayar.
                                            </p>
                                        )}
                                        <Button
                                            type="submit"
                                            disabled={
                                                !hasActiveShift ||
                                                isPaying ||
                                                hasUnsavedCharges ||
                                                includingTreatments ||
                                                awaitingPharmacy ||
                                                (method === 'deposit' &&
                                                    (!deposit || payAmountNum <= 0 || payAmountNum > depositLimit))
                                            }
                                        >
                                            <Icon name="check-circle" size={16} />
                                            {isPaying ? 'Memproses...' : 'Konfirmasi Pembayaran'}
                                        </Button>
                                    </div>
                                </form>
                            )}

                            {selected.payments.length > 0 && (
                                <div className="rounded-lg border border-slate-200 bg-white p-4">
                                    <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
                                        <h4 className="text-xs font-bold uppercase tracking-wide text-slate-600">
                                            Riwayat Pembayaran
                                        </h4>
                                        {canRefund && (
                                            <Link
                                                href={`/pos/refunds?invoice_number=${encodeURIComponent(selected.invoiceNumber)}`}
                                                className="text-xs font-semibold text-[var(--color-primary)] underline"
                                            >
                                                Buka Refund POS
                                            </Link>
                                        )}
                                    </div>
                                    <div className="overflow-x-auto">
                                        <table className="w-full text-left text-xs">
                                            <thead>
                                                <tr className="border-b border-slate-200 text-slate-500">
                                                    <th className="py-1.5 pr-3">No. Pembayaran</th>
                                                    <th className="px-3 py-1.5">Metode</th>
                                                    <th className="px-3 py-1.5 text-right">Nominal</th>
                                                    <th className="px-3 py-1.5 text-right">Kembalian</th>
                                                    <th className="px-3 py-1.5">Referensi</th>
                                                    <th className="py-1.5 pl-3">Waktu</th>
                                                </tr>
                                            </thead>
                                            <tbody className="divide-y divide-slate-100">
                                                {selected.payments.map((p) => (
                                                    <tr key={p.id}>
                                                        <td className="py-2 pr-3 font-mono font-semibold">
                                                            {p.paymentNumber}
                                                        </td>
                                                        <td className="px-3 py-2 uppercase">
                                                            {p.paymentMethod === 'reward'
                                                                ? 'Saldo Anggota'
                                                                : p.paymentMethod}
                                                        </td>
                                                        <td className="px-3 py-2 text-right font-semibold tabular-nums">
                                                            <Money amount={p.amount} />
                                                        </td>
                                                        <td className="px-3 py-2 text-right tabular-nums">
                                                            <Money amount={p.changeAmount} />
                                                        </td>
                                                        <td className="px-3 py-2 text-slate-500">
                                                            {p.referenceNo || '-'}
                                                        </td>
                                                        <td className="py-2 pl-3 text-slate-500">
                                                            {formatDateId(p.paidAt)}
                                                        </td>
                                                    </tr>
                                                ))}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            )}
                        </div>
                    </div>
                </main>
            )}

            <PosInvoiceEditorModal
                open={showCreateInvoice}
                catalogItems={catalogItems}
                patients={patients}
                onClose={() => setShowCreateInvoice(false)}
            />

            <Modal open={showVoidConfirm} onClose={() => setShowVoidConfirm(false)} title="Batalkan / Hapus Billing">
                <div className="space-y-4 text-sm">
                    <p className="text-slate-600">
                        Yakin ingin membatalkan billing{' '}
                        <strong className="font-mono text-slate-900">{selected?.invoiceNumber}</strong>? Billing akan
                        ditandai sebagai <strong>voided</strong> dan tercatat di Cancel Billing Report.
                    </p>
                    <div className="flex justify-end gap-2">
                        <Button variant="secondary" onClick={() => setShowVoidConfirm(false)}>
                            Batal
                        </Button>
                        <Button
                            variant="danger"
                            disabled={isVoiding || !selected}
                            onClick={() => {
                                if (!selected) return;
                                setIsVoiding(true);
                                router.post(
                                    `/pos/invoices/${selected.id}/void`,
                                    {},
                                    {
                                        preserveScroll: true,
                                        onSuccess: () => {
                                            toast.success(
                                                'Billing dibatalkan',
                                                `${selected.invoiceNumber} berstatus voided.`,
                                            );
                                            setShowVoidConfirm(false);
                                        },
                                        onError: () => {
                                            toast.error(
                                                'Gagal membatalkan',
                                                'Tagihan yang sudah dibayar tidak dapat dibatalkan.',
                                            );
                                        },
                                        onFinish: () => setIsVoiding(false),
                                    },
                                );
                            }}
                        >
                            {isVoiding ? 'Memproses...' : 'Ya, Batalkan Billing'}
                        </Button>
                    </div>
                </div>
            </Modal>

            <DepositTransactionModal
                open={openDepositModal}
                onClose={() => setOpenDepositModal(false)}
                postUrl="/pos/deposits"
                patients={
                    selected?.patientId && !patients.some((patient) => patient.id === selected.patientId)
                        ? [
                              {
                                  id: selected.patientId,
                                  name: selected.patientName,
                                  patientCode: selected.patientCode ?? '',
                              },
                              ...patients,
                          ]
                        : patients
                }
                treatments={depositTreatments}
                products={depositProducts}
                initialPatientId={depInitialPatientId}
                canManage={permissions.includes('deposits.manage')}
                hasActiveShift={hasActiveShift}
                onOpenShift={onOpenShift}
            />

            <Modal
                open={showPrescriptionModal && Boolean(selected?.prescription)}
                onClose={() => setShowPrescriptionModal(false)}
                title={`Pratinjau Resep (R/) — ${selected?.prescription?.prescriptionNumber ?? ''}`}
                size="lg"
            >
                {selected?.prescription && (
                    <div className="space-y-4 text-xs">
                        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50 px-3.5 py-2.5">
                            <div>
                                <div className="font-semibold text-slate-900">
                                    Pasien: {selected.patientName}
                                    {selected.patientCode ? ` (${selected.patientCode})` : ''}
                                </div>
                                <div className="text-[11px] text-slate-500">
                                    No. Invoice: {selected.invoiceNumber} · Tgl: {formatDateId(selected.issuedAt)}
                                </div>
                            </div>
                            <div className="text-right">
                                <div className="font-semibold text-slate-800">
                                    dr. {selected.prescription.doctorName}
                                </div>
                                <div className="font-mono text-[11px] text-teal-700">
                                    {selected.prescription.prescriptionNumber}
                                </div>
                            </div>
                        </div>

                        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-4 font-serif">
                            {selected.prescription.items
                                .filter((i) => !i.isCompounded)
                                .map((rx) => (
                                    <div key={rx.id} className="border-b border-dashed border-slate-200 pb-2.5">
                                        <div className="flex items-baseline justify-between gap-2">
                                            <span className="font-sans text-sm font-bold text-slate-900">
                                                R/ {rx.productName}{' '}
                                                {rx.dosePerUnit ? (
                                                    <span className="font-normal text-slate-600">{rx.dosePerUnit}</span>
                                                ) : null}
                                            </span>
                                            <span className="font-mono text-xs font-semibold text-slate-700">
                                                No. {rx.qty}
                                            </span>
                                        </div>
                                        <div className="mt-0.5 pl-5 font-sans text-xs italic text-teal-800">
                                            S {rx.dosageInstruction || '3 dd 1'}
                                            {[rx.dosageForm, rx.frequency, rx.route]
                                                .filter(Boolean)
                                                .map((part) => ` · ${part}`)}
                                            {rx.durationDays ? ` — ${rx.durationDays} hari` : ''}
                                            {rx.notes ? ` — ${rx.notes}` : ''}
                                        </div>
                                    </div>
                                ))}

                            {selected.prescription.items
                                .filter((i) => i.isCompounded)
                                .map((rac, idx) => (
                                    <div key={rac.id} className="border-b border-dashed border-slate-200 pb-2.5">
                                        <div className="flex items-baseline justify-between gap-2">
                                            <span className="font-sans text-sm font-bold text-slate-900">
                                                R/ {rac.racikanGroup || `R${idx + 1}`} — {rac.productName}
                                            </span>
                                            <span className="font-mono text-xs font-semibold text-slate-700">
                                                m.f. {rac.dosageForm || 'Pulv.'} dtd No. {rac.qty}
                                            </span>
                                        </div>
                                        {rac.ingredients.length > 0 && (
                                            <ul className="mt-1 space-y-0.5 pl-5 font-sans text-xs text-slate-700">
                                                {rac.ingredients.map((ing, iIdx) => (
                                                    <li key={iIdx} className="flex justify-between">
                                                        <span>
                                                            • {ing.name} {ing.strength ? `(${ing.strength})` : ''}
                                                        </span>
                                                        <span className="font-mono text-slate-600">
                                                            {ing.qty || '1'}
                                                        </span>
                                                    </li>
                                                ))}
                                            </ul>
                                        )}
                                        <div className="mt-1 pl-5 font-sans text-xs italic text-teal-800">
                                            S {rac.dosageInstruction || 'Sesuai petunjuk'}
                                            {rac.notes ? ` — ${rac.notes}` : ''}
                                        </div>
                                    </div>
                                ))}

                            {selected.prescription.notes && (
                                <div className="pt-1 font-sans text-xs text-slate-700">
                                    <strong>Catatan Dokter:</strong> {selected.prescription.notes}
                                </div>
                            )}
                        </div>

                        <div className="flex justify-end">
                            <Button type="button" variant="secondary" onClick={() => setShowPrescriptionModal(false)}>
                                Tutup
                            </Button>
                        </div>
                    </div>
                )}
            </Modal>
        </div>
    );
}
