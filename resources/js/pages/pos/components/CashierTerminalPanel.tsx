import { router } from '@inertiajs/react';
import { type FormEvent, useEffect, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber, formatRupiah, formatThousandsId, parseDigitsId } from '@/lib/formatters';
import type { PosCatalogItem, PosInvoiceRow, PosPagination, PosPatientOption } from '../types';
import { PosInvoiceEditorModal } from './PosInvoiceEditorModal';

const STATUS_FILTERS = [
    { value: 'all', label: 'Semua' },
    { value: 'issued', label: 'Belum Bayar' },
    { value: 'partially_paid', label: 'Sebagian' },
    { value: 'paid', label: 'Lunas' },
];

const PAYMENT_METHODS = [
    { value: 'cash', label: 'Tunai' },
    { value: 'qris', label: 'QRIS' },
    { value: 'transfer', label: 'Transfer Bank' },
    { value: 'card', label: 'Kartu EDC' },
    { value: 'deposit', label: 'Deposit Pasien' },
];

const QUICK_CASH_VALUES = [50000, 100000, 200000, 500000];

const STATUS_BADGE_MAP: Record<string, { label: string; tone: 'warning' | 'primary' | 'success' | 'neutral' }> = {
    issued: { label: 'Belum Bayar', tone: 'warning' },
    partially_paid: { label: 'Sebagian Dibayar', tone: 'primary' },
    paid: { label: 'Lunas', tone: 'success' },
    voided: { label: 'Dibatalkan', tone: 'neutral' },
};

const ITEM_TYPE_LABEL: Record<string, string> = {
    treatment: 'Tindakan',
    pharmacy: 'Apotek',
    consultation: 'Konsultasi',
};

export function CashierTerminalPanel({
    invoices,
    pagination,
    catalogItems,
    patients,
    initialSearch,
    initialStatus,
    onOpenReceipt,
}: {
    invoices: PosInvoiceRow[];
    pagination: PosPagination;
    catalogItems: PosCatalogItem[];
    patients: PosPatientOption[];
    initialSearch: string | null;
    initialStatus: string | null;
    onOpenReceipt: (invoice: PosInvoiceRow) => void;
}) {
    const [search, setSearch] = useState(initialSearch ?? '');
    const [statusFilter, setStatusFilter] = useState(initialStatus ?? 'all');
    const [selectedId, setSelectedId] = useState<string>(invoices[0]?.id ?? '');
    const [editorState, setEditorState] = useState<{ open: boolean; mode: 'create' | 'edit' }>({
        open: false,
        mode: 'create',
    });
    const [showVoidConfirm, setShowVoidConfirm] = useState(false);
    const [isVoiding, setIsVoiding] = useState(false);
    const [openDepositModal, setOpenDepositModal] = useState(false);
    const [depPatientId, setDepPatientId] = useState('');
    const [depServiceType, setDepServiceType] = useState('treatment');
    const [depLabel, setDepLabel] = useState('Deposit Saldo Klinik');
    const [depAmount, setDepAmount] = useState(500000);
    const [depQty, setDepQty] = useState(0);
    const [isSubmittingDeposit, setIsSubmittingDeposit] = useState(false);

    const selected = useMemo(
        () => invoices.find((inv) => inv.id === selectedId) ?? invoices[0] ?? null,
        [invoices, selectedId],
    );

    const catalogMap = useMemo(() => new Map(catalogItems.map((c) => [c.id, c])), [catalogItems]);
    const catalogOptions: SelectSearchOption[] = useMemo(
        () =>
            catalogItems.map((c) => ({
                value: c.id,
                label: `${c.name} (${c.kind})${c.stock !== null ? ` · Stok ${c.stock}` : ''}`,
                keywords: `${c.code} ${c.name} ${c.kind}`,
            })),
        [catalogItems],
    );

    const [inlineLines, setInlineLines] = useState<
        Array<{
            source_id: string;
            item_type: string;
            description: string;
            unit_price: number;
            qty: number;
            discount_amount: number;
            discount_reason: string;
            detail_subtitle?: string | null;
        }>
    >([]);
    const [inlineDirty, setInlineDirty] = useState(false);
    const [isSavingInline, setIsSavingInline] = useState(false);

    useEffect(() => {
        if (!selected) {
            setInlineLines([]);
            setInlineDirty(false);
            return;
        }
        setInlineLines(
            selected.items.map((it) => {
                const matched = catalogItems.find((c) => c.name === it.description);
                return {
                    source_id: matched?.id ?? it.id,
                    item_type: it.itemType,
                    description: it.description,
                    unit_price: it.unitPrice,
                    qty: it.qty,
                    discount_amount: it.discountAmount ?? 0,
                    discount_reason: '',
                    detail_subtitle: it.detailSubtitle ?? null,
                };
            }),
        );
        setInlineDirty(false);
    }, [selected?.id, selected?.items]);

    const canInlineEdit = Boolean(
        selected && selected.status !== 'paid' && selected.status !== 'voided' && selected.paidAmount === 0,
    );

    const inlineSubtotal = useMemo(
        () =>
            inlineLines.reduce((sum, l) => {
                const gross = Math.max(0, l.unit_price) * Math.max(1, l.qty);
                const discount = Math.min(Math.max(0, l.discount_amount || 0), gross);
                return sum + gross - discount;
            }, 0),
        [inlineLines],
    );

    const saveInlineItems = () => {
        if (!selected || inlineLines.length === 0) return;

        const qtyByProduct = new Map<string, number>();
        for (const l of inlineLines) {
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

        setIsSavingInline(true);
        router.post(
            `/pos/invoices/${selected.id}/update`,
            {
                items: inlineLines.map((l) => ({
                    item_type: l.item_type,
                    source_id: l.source_id,
                    description: l.description,
                    qty: Math.max(1, Number(l.qty) || 1),
                    unit_price: String(Math.max(0, Number(l.unit_price) || 0)),
                    discount_amount: String(Math.max(0, Number(l.discount_amount) || 0)),
                    // Only sent when a manual discount exists; a reason next to a promotion would
                    // describe a discount the promotion already explains.
                    discount_reason:
                        Number(l.discount_amount) > 0 && l.discount_reason.trim()
                            ? l.discount_reason.trim()
                            : null,
                })),
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Perubahan disimpan', `Item pada ${selected.invoiceNumber} diperbarui.`);
                    setInlineDirty(false);
                },
                onError: () => {
                    toast.error('Gagal menyimpan', 'Periksa item atau status pembayaran invoice.');
                },
                onFinish: () => setIsSavingInline(false),
            },
        );
    };

    const [method, setMethod] = useState<string>('cash');
    const [payAmount, setPayAmount] = useState<string>(String(selected?.remainingAmount ?? 0));
    const [cashReceived, setCashReceived] = useState<string>(String(selected?.remainingAmount ?? 0));
    const [referenceNo, setReferenceNo] = useState<string>('');
    const [depositId, setDepositId] = useState<string>('');
    const [isPaying, setIsPaying] = useState(false);

    const [showPrescriptionModal, setShowPrescriptionModal] = useState(false);

    useEffect(() => {
        if (!selected) return;
        setPayAmount(String(selected.remainingAmount));
        setCashReceived(String(selected.remainingAmount));
        setReferenceNo('');
        setDepositId(selected.deposits[0]?.id ?? '');
        if (method === 'deposit' && selected.deposits.length === 0) {
            setMethod('cash');
        }
    }, [selected?.id, selected?.remainingAmount]);

    const depositOptions: SelectSearchOption[] = useMemo(
        () =>
            (selected?.deposits ?? []).map((d) => ({
                value: d.id,
                label: `${d.label} — Sisa ${formatRupiah(d.balance)}`,
                keywords: `${d.label} ${d.serviceType}`,
            })),
        [selected?.deposits],
    );

    const applyFilter = (nextSearch: string, nextStatus: string, nextPage = 1) => {
        router.get(
            '/pos',
            {
                search: nextSearch.trim() || undefined,
                status: nextStatus === 'all' ? undefined : nextStatus,
                page: nextPage > 1 ? nextPage : undefined,
            },
            { preserveState: true, preserveScroll: true },
        );
    };

    const payAmountNum = Math.max(0, Number(payAmount) || 0);
    const cashReceivedNum = Math.max(0, Number(cashReceived) || 0);
    const changeAmount = method === 'cash' ? Math.max(0, cashReceivedNum - payAmountNum) : 0;

    const handleConfirmPayment = (e: FormEvent) => {
        e.preventDefault();
        if (!selected) return;
        if (payAmountNum <= 0) {
            toast.error('Nominal tidak valid', 'Masukkan nominal pembayaran lebih dari Rp 0.');
            return;
        }
        if (payAmountNum > selected.remainingAmount) {
            toast.error('Melebihi sisa tagihan', 'Nominal bayar tidak boleh melebihi sisa tagihan.');
            return;
        }
        if (method === 'cash' && cashReceivedNum < payAmountNum) {
            toast.error('Uang diterima kurang', 'Nominal uang tunai diterima lebih kecil dari jumlah bayar.');
            return;
        }
        if (method === 'deposit' && !depositId) {
            toast.error('Deposit belum dipilih', 'Pilih saldo deposit pasien terlebih dahulu.');
            return;
        }

        setIsPaying(true);
        router.post(
            `/pos/invoices/${selected.id}/pay`,
            {
                payment_method: method,
                amount: String(payAmountNum),
                cash_received: method === 'cash' ? String(cashReceivedNum) : null,
                reference_no: method !== 'cash' && method !== 'deposit' ? referenceNo.trim() || null : null,
                deposit_id: method === 'deposit' ? depositId : null,
                idempotency_key: `pos-${selected.id}-${Date.now()}`,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Pembayaran berhasil dicatat', `Invoice ${selected.invoiceNumber} telah diperbarui.`);
                    setReferenceNo('');
                },
                onError: () => {
                    toast.error('Pembayaran gagal', 'Periksa saldo deposit, nominal, atau status invoice.');
                },
                onFinish: () => setIsPaying(false),
            },
        );
    };

    const selectedStatusMeta = selected
        ? (STATUS_BADGE_MAP[selected.status] ?? { label: selected.status, tone: 'neutral' as const })
        : null;

    return (
        <div className="flex flex-1 flex-col overflow-hidden bg-white lg:h-full lg:flex-row">
            {/* Left Queue */}
            <aside className="flex w-full shrink-0 flex-col border-b border-slate-200 bg-white lg:h-full lg:w-[310px] lg:border-r lg:border-b-0 xl:w-[340px]">
                <div className="space-y-2.5 border-b border-slate-200 bg-slate-50/70 p-3">
                    <div className="flex items-center justify-between gap-2">
                        <span className="whitespace-nowrap text-xs font-bold tracking-tight text-slate-800">
                            Antrean Billing
                        </span>
                        <div className="flex shrink-0 items-center gap-1.5">
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                className="h-7 whitespace-nowrap px-2.5 text-[11px]"
                                onClick={() => {
                                    setDepPatientId(selected?.patientId ?? '');
                                    setOpenDepositModal(true);
                                }}
                            >
                                <Icon name="wallet" size={13} />
                                Deposit
                            </Button>
                            <Button
                                type="button"
                                size="sm"
                                className="h-7 whitespace-nowrap px-2.5 text-[11px]"
                                onClick={() => setEditorState({ open: true, mode: 'create' })}
                            >
                                <Icon name="plus" size={13} />
                                Billing
                            </Button>
                        </div>
                    </div>
                    <form
                        onSubmit={(e) => {
                            e.preventDefault();
                            applyFilter(search, statusFilter);
                        }}
                        className="flex gap-1.5"
                    >
                        <input
                            type="search"
                            aria-label="Cari tagihan"
                            placeholder="Cari no. invoice, nama pasien, RM..."
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            className="h-8 flex-1 rounded-md border border-slate-300 bg-white px-2.5 text-xs focus:border-[var(--color-primary)] focus:outline-none"
                        />
                        <button
                            type="submit"
                            className="h-8 rounded-md border border-slate-300 bg-white px-2.5 text-xs font-semibold text-slate-700 hover:bg-slate-50"
                        >
                            Cari
                        </button>
                    </form>

                    <div className="flex flex-wrap gap-1">
                        {STATUS_FILTERS.map((f) => (
                            <button
                                key={f.value}
                                type="button"
                                onClick={() => {
                                    setStatusFilter(f.value);
                                    applyFilter(search, f.value);
                                }}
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
                </div>

                <div className="max-h-[380px] flex-1 divide-y divide-slate-100 overflow-y-auto lg:max-h-none">
                    {invoices.length === 0 ? (
                        <div className="py-10 text-center text-xs text-slate-400">Tidak ada tagihan sesuai filter.</div>
                    ) : (
                        invoices.map((inv) => {
                            const meta = STATUS_BADGE_MAP[inv.status] ?? {
                                label: inv.status,
                                tone: 'neutral' as const,
                            };
                            const isSelected = selected?.id === inv.id;
                            return (
                                <button
                                    key={inv.id}
                                    type="button"
                                    onClick={() => setSelectedId(inv.id)}
                                    className={`w-full border-l-[3px] px-3 py-2.5 text-left transition-colors ${
                                        isSelected
                                            ? 'border-l-[var(--color-primary)] bg-[var(--color-primary-soft)]/45'
                                            : 'border-l-transparent bg-white hover:bg-slate-50'
                                    }`}
                                >
                                    <div className="flex items-start justify-between gap-2">
                                        <div className="min-w-0">
                                            <p className="font-mono text-xs font-semibold text-[var(--color-primary)]">
                                                {inv.invoiceNumber}
                                            </p>
                                            <p className="mt-0.5 truncate text-xs font-medium text-slate-800">
                                                {inv.patientName}
                                            </p>
                                            <p className="text-[11px] text-slate-400">
                                                {inv.patientCode ? `${inv.patientCode} · ` : ''}
                                                {formatDateId(inv.issuedAt)}
                                            </p>
                                        </div>
                                        <div className="shrink-0 text-right">
                                            <p className="text-xs font-bold text-slate-900 tabular-nums">
                                                <Money amount={inv.grandTotal} />
                                            </p>
                                            <div className="mt-1">
                                                <StatusBadge label={meta.label} tone={meta.tone} />
                                            </div>
                                        </div>
                                    </div>
                                    {inv.remainingAmount > 0 && inv.status !== 'paid' && (
                                        <div className="mt-1.5 flex items-center justify-between text-[11px]">
                                            <span className="text-slate-400">Sisa Tagihan</span>
                                            <span className="font-semibold text-amber-700 tabular-nums">
                                                <Money amount={inv.remainingAmount} />
                                            </span>
                                        </div>
                                    )}
                                </button>
                            );
                        })
                    )}
                </div>

                {/* Pagination Bar */}
                <div className="flex items-center justify-between border-t border-slate-200 bg-[#f1f5f9] px-3 py-2 text-[11px] text-slate-600">
                    <span>
                        Hal <strong>{pagination.page}</strong> · Est. {formatNumber(pagination.estimatedTotal)} data
                    </span>
                    <div className="flex items-center gap-1">
                        <button
                            type="button"
                            disabled={pagination.page <= 1}
                            onClick={() => applyFilter(search, statusFilter, pagination.page - 1)}
                            className="rounded border border-slate-300 bg-white px-2 py-1 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                        >
                            ‹ Prev
                        </button>
                        <button
                            type="button"
                            disabled={!pagination.hasMore}
                            onClick={() => applyFilter(search, statusFilter, pagination.page + 1)}
                            className="rounded border border-slate-300 bg-white px-2 py-1 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                        >
                            Next ›
                        </button>
                    </div>
                </div>
            </aside>

            {/* Right Billing & Checkout */}
            <main className="flex flex-1 flex-col overflow-hidden bg-slate-50/60">
                {!selected ? (
                    <div className="m-4 flex h-full items-center justify-center rounded-lg border border-dashed border-slate-300 bg-white p-10 text-xs text-slate-400">
                        Pilih tagihan di panel kiri untuk memproses pembayaran.
                    </div>
                ) : (
                    <div className="flex h-full flex-col overflow-hidden">
                        {/* Sticky Invoice Header Bar */}
                        <div className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-white px-5 py-3.5">
                            <div>
                                <div className="flex items-center gap-2">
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
                                {canInlineEdit && (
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

                        <div className="flex-1 space-y-4 overflow-y-auto p-5">
                            <div className="rounded-lg border border-slate-200 bg-white p-4">
                                <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                                    <h4 className="text-xs font-bold uppercase tracking-wide text-slate-600">
                                        Rincian Item Tagihan
                                    </h4>
                                    {canInlineEdit && (
                                        <div className="flex flex-wrap items-center gap-1.5">
                                            <Button
                                                type="button"
                                                variant="secondary"
                                                size="sm"
                                                onClick={() => {
                                                    const first = catalogItems[0];
                                                    if (!first) return;
                                                    setInlineLines((prev) => [
                                                        ...prev,
                                                        {
                                                            source_id: first.id,
                                                            item_type:
                                                                first.kind === 'Tindakan' ? 'treatment' : 'pharmacy',
                                                            description: first.name,
                                                            unit_price: first.price,
                                                            qty: 1,
                                                            discount_amount: 0,
                                                            discount_reason: '',
                                                        },
                                                    ]);
                                                    setInlineDirty(true);
                                                }}
                                            >
                                                <Icon name="plus" size={13} />
                                                Tambah Item
                                            </Button>
                                            {inlineDirty && (
                                                <>
                                                    <Button
                                                        type="button"
                                                        variant="secondary"
                                                        size="sm"
                                                        onClick={() => {
                                                            setInlineLines(
                                                                selected.items.map((it) => {
                                                                    const matched = catalogItems.find(
                                                                        (c) => c.name === it.description,
                                                                    );
                                                                    return {
                                                                        source_id: matched?.id ?? it.id,
                                                                        item_type: it.itemType,
                                                                        description: it.description,
                                                                        unit_price: it.unitPrice,
                                                                        qty: it.qty,
                                                                        discount_amount: it.discountAmount ?? 0,
                                                                        discount_reason: '',
                                                                    };
                                                                }),
                                                            );
                                                            setInlineDirty(false);
                                                        }}
                                                    >
                                                        Batal
                                                    </Button>
                                                    <Button
                                                        type="button"
                                                        size="sm"
                                                        disabled={isSavingInline}
                                                        onClick={saveInlineItems}
                                                    >
                                                        <Icon name="check-circle" size={13} />
                                                        {isSavingInline ? 'Menyimpan...' : 'Simpan Item'}
                                                    </Button>
                                                </>
                                            )}
                                        </div>
                                    )}
                                </div>
                                <div className="overflow-x-auto">
                                    <table className="w-full text-left text-xs">
                                        <thead>
                                            <tr className="border-b border-slate-200 text-slate-500">
                                                <th className="py-2 pr-3">Deskripsi Layanan / Produk</th>
                                                <th className="px-2 py-2">Kategori</th>
                                                <th className="px-2 py-2 text-center">Qty</th>
                                                <th className="px-2 py-2 text-right">Harga</th>
                                                <th className="px-2 py-2 text-right">Diskon</th>
                                                <th className="py-2 pl-2 text-right">Subtotal</th>
                                                {canInlineEdit && <th className="w-8 py-2 pl-2" />}
                                            </tr>
                                        </thead>
                                        <tbody className="divide-y divide-slate-100">
                                            {canInlineEdit
                                                ? inlineLines.map((line, index) => {
                                                      const cat = catalogMap.get(line.source_id);
                                                      const rowOptions = cat
                                                          ? catalogOptions
                                                          : [
                                                                {
                                                                    value: line.source_id,
                                                                    label: line.description || 'Item Resep / Tindakan',
                                                                },
                                                                ...catalogOptions,
                                                            ];
                                                      const maxStock = cat?.stock ?? null;
                                                      const clampQty = (rawQty: number) => {
                                                          const minClamped = Math.max(1, rawQty);
                                                          if (maxStock !== null && minClamped > maxStock) {
                                                              toast.error(
                                                                  'Batas stok tercapai',
                                                                  `Stok ${cat?.name ?? 'produk'} tersisa ${maxStock}.`,
                                                              );
                                                              return Math.max(1, maxStock);
                                                          }
                                                          return minClamped;
                                                      };
                                                      return (
                                                          <tr key={`${index}-${line.source_id}`}>
                                                              <td className="min-w-[240px] py-2 pr-2">
                                                                  <SelectSearch
                                                                      label=""
                                                                      options={rowOptions}
                                                                      value={line.source_id}
                                                                      onChange={(val) => {
                                                                          const picked = catalogMap.get(val);
                                                                          if (!picked) return;
                                                                          setInlineLines((prev) =>
                                                                              prev.map((item, i) =>
                                                                                  i === index
                                                                                      ? {
                                                                                            ...item,
                                                                                            source_id: picked.id,
                                                                                            item_type:
                                                                                                picked.kind ===
                                                                                                'Tindakan'
                                                                                                    ? 'treatment'
                                                                                                    : 'pharmacy',
                                                                                            description: picked.name,
                                                                                            unit_price: picked.price,
                                                                                            detail_subtitle: null,
                                                                                            qty:
                                                                                                picked.stock !== null &&
                                                                                                item.qty > picked.stock
                                                                                                    ? Math.max(
                                                                                                          1,
                                                                                                          picked.stock,
                                                                                                      )
                                                                                                    : item.qty,
                                                                                        }
                                                                                      : item,
                                                                              ),
                                                                          );
                                                                          setInlineDirty(true);
                                                                      }}
                                                                      placeholder="Pilih produk / layanan..."
                                                                  />
                                                                  {line.detail_subtitle && (
                                                                      <p className="mt-1 px-0.5 text-[11px] leading-snug text-slate-500">
                                                                          {line.detail_subtitle}
                                                                      </p>
                                                                  )}
                                                              </td>
                                                              <td className="px-2 py-2">
                                                                  <span className="rounded bg-slate-100 px-2 py-0.5 text-[11px]">
                                                                      {ITEM_TYPE_LABEL[line.item_type] ??
                                                                          line.item_type}
                                                                  </span>
                                                              </td>
                                                              <td className="px-2 py-2">
                                                                  <div className="flex items-center justify-center gap-1">
                                                                      <button
                                                                          type="button"
                                                                          onClick={() => {
                                                                              setInlineLines((prev) =>
                                                                                  prev.map((item, i) =>
                                                                                      i === index
                                                                                          ? {
                                                                                                ...item,
                                                                                                qty: Math.max(
                                                                                                    1,
                                                                                                    item.qty - 1,
                                                                                                ),
                                                                                            }
                                                                                          : item,
                                                                                  ),
                                                                              );
                                                                              setInlineDirty(true);
                                                                          }}
                                                                          className="flex h-7 w-7 items-center justify-center rounded border border-slate-300 bg-slate-50 font-bold hover:bg-slate-100"
                                                                      >
                                                                          −
                                                                      </button>
                                                                      <input
                                                                          type="text"
                                                                          inputMode="numeric"
                                                                          value={String(line.qty)}
                                                                          onChange={(e) => {
                                                                              const nextQty = clampQty(
                                                                                  Number(
                                                                                      e.target.value.replace(
                                                                                          /[^\d]/g,
                                                                                          '',
                                                                                      ),
                                                                                  ) || 1,
                                                                              );
                                                                              setInlineLines((prev) =>
                                                                                  prev.map((item, i) =>
                                                                                      i === index
                                                                                          ? { ...item, qty: nextQty }
                                                                                          : item,
                                                                                  ),
                                                                              );
                                                                              setInlineDirty(true);
                                                                          }}
                                                                          className="h-7 w-11 rounded border border-slate-300 text-center font-semibold tabular-nums"
                                                                      />
                                                                      <button
                                                                          type="button"
                                                                          disabled={
                                                                              maxStock !== null && line.qty >= maxStock
                                                                          }
                                                                          onClick={() => {
                                                                              const nextQty = clampQty(line.qty + 1);
                                                                              setInlineLines((prev) =>
                                                                                  prev.map((item, i) =>
                                                                                      i === index
                                                                                          ? { ...item, qty: nextQty }
                                                                                          : item,
                                                                                  ),
                                                                              );
                                                                              setInlineDirty(true);
                                                                          }}
                                                                          className="flex h-7 w-7 items-center justify-center rounded border border-slate-300 bg-slate-50 font-bold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                                                                      >
                                                                          +
                                                                      </button>
                                                                  </div>
                                                              </td>
                                                              <td className="px-2 py-2 text-right">
                                                                  <input
                                                                      type="text"
                                                                      inputMode="numeric"
                                                                      value={formatThousandsId(line.unit_price)}
                                                                      onChange={(e) => {
                                                                          const nextPrice = parseDigitsId(
                                                                              e.target.value,
                                                                          );
                                                                          setInlineLines((prev) =>
                                                                              prev.map((item, i) =>
                                                                                  i === index
                                                                                      ? {
                                                                                            ...item,
                                                                                            unit_price: nextPrice,
                                                                                        }
                                                                                      : item,
                                                                              ),
                                                                          );
                                                                          setInlineDirty(true);
                                                                      }}
                                                                      className="h-7 w-24 rounded border border-slate-300 px-2 text-right tabular-nums"
                                                                  />
                                                              </td>
                                                              <td className="px-2 py-2 text-right">
                                                                  <input
                                                                      type="text"
                                                                      inputMode="numeric"
                                                                      value={formatThousandsId(line.discount_amount)}
                                                                      onChange={(e) => {
                                                                          const gross =
                                                                              Math.max(0, line.unit_price) *
                                                                              Math.max(1, line.qty);
                                                                          const nextDiscount = Math.min(
                                                                              parseDigitsId(e.target.value),
                                                                              gross,
                                                                          );
                                                                          setInlineLines((prev) =>
                                                                              prev.map((item, i) =>
                                                                                  i === index
                                                                                      ? {
                                                                                            ...item,
                                                                                            discount_amount:
                                                                                                nextDiscount,
                                                                                        }
                                                                                      : item,
                                                                              ),
                                                                          );
                                                                          setInlineDirty(true);
                                                                      }}
                                                                      className="h-7 w-20 rounded border border-slate-300 px-2 text-right tabular-nums"
                                                                      placeholder="0"
                                                                  />
                                                                  {Number(line.discount_amount) > 0 && (
                                                                      <input
                                                                          type="text"
                                                                          value={line.discount_reason}
                                                                          maxLength={255}
                                                                          placeholder="Alasan diskon (opsional)"
                                                                          onChange={(e) => {
                                                                              const nextReason = e.target.value;
                                                                              setInlineLines((prev) =>
                                                                                  prev.map((item, i) =>
                                                                                      i === index
                                                                                          ? {
                                                                                                ...item,
                                                                                                discount_reason:
                                                                                                    nextReason,
                                                                                            }
                                                                                          : item,
                                                                                  ),
                                                                              );
                                                                              setInlineDirty(true);
                                                                          }}
                                                                          className="mt-1 h-7 w-full rounded border border-amber-300 bg-amber-50 px-2 text-left text-xs"
                                                                      />
                                                                  )}
                                                              </td>
                                                              <td className="py-2 pl-2 text-right font-semibold tabular-nums">
                                                                  <Money
                                                                      amount={Math.max(
                                                                          0,
                                                                          Math.max(0, line.unit_price) *
                                                                              Math.max(1, line.qty) -
                                                                              Math.min(
                                                                                  Math.max(
                                                                                      0,
                                                                                      line.discount_amount || 0,
                                                                                  ),
                                                                                  Math.max(0, line.unit_price) *
                                                                                      Math.max(1, line.qty),
                                                                              ),
                                                                      )}
                                                                  />
                                                              </td>
                                                              <td className="py-2 pl-2 text-right">
                                                                  <button
                                                                      type="button"
                                                                      title="Hapus baris"
                                                                      onClick={() => {
                                                                          if (inlineLines.length <= 1) {
                                                                              toast.error(
                                                                                  'Minimal 1 item',
                                                                                  'Billing harus memiliki minimal satu item.',
                                                                              );
                                                                              return;
                                                                          }
                                                                          setInlineLines((prev) =>
                                                                              prev.filter((_, i) => i !== index),
                                                                          );
                                                                          setInlineDirty(true);
                                                                      }}
                                                                      className="flex h-7 w-7 items-center justify-center rounded text-slate-400 hover:bg-rose-50 hover:text-rose-600"
                                                                  >
                                                                      <Icon name="x" size={14} />
                                                                  </button>
                                                              </td>
                                                          </tr>
                                                      );
                                                  })
                                                : selected.items.map((item) => (
                                                      <tr key={item.id}>
                                                          <td className="py-2 pr-3">
                                                              <div className="font-medium">{item.description}</div>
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
                                                          <td className="px-2 py-2 text-center tabular-nums">
                                                              {item.qty}
                                                          </td>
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
                                            <dt>Total Tagihan</dt>
                                            <dd className="font-semibold text-slate-900 tabular-nums">
                                                <Money amount={inlineDirty ? inlineSubtotal : selected.grandTotal} />
                                            </dd>
                                        </div>
                                        <div className="flex items-center justify-between text-slate-600">
                                            <dt>Sudah Dibayar</dt>
                                            <dd className="font-semibold text-emerald-700 tabular-nums">
                                                <Money amount={selected.paidAmount} />
                                            </dd>
                                        </div>
                                        <div className="flex items-center justify-between border-t border-slate-200 pt-1.5 text-sm font-bold">
                                            <dt className="text-slate-800">Sisa Tagihan</dt>
                                            <dd className="text-[var(--color-primary)] tabular-nums">
                                                <Money
                                                    amount={
                                                        inlineDirty
                                                            ? Math.max(0, inlineSubtotal - selected.paidAmount)
                                                            : selected.remainingAmount
                                                    }
                                                />
                                            </dd>
                                        </div>
                                    </dl>
                                </div>
                            </div>

                            {(selected.prescription || (selected.visitTreatments?.length ?? 0) > 0) && (
                                <div className="rounded-lg border border-slate-200 bg-white p-4">
                                    <div className="mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-2.5">
                                        <div>
                                            <h4 className="text-xs font-bold uppercase tracking-wide text-slate-700">
                                                Rincian Resep Dokter (E-Prescription)
                                                {(selected.visitTreatments?.length ?? 0) > 0 ? ' & Tindakan' : ''}
                                            </h4>
                                            {selected.prescription && (
                                                <p className="mt-0.5 text-[11px] text-slate-500">
                                                    No. Resep:{' '}
                                                    <span className="font-mono font-semibold text-teal-700">
                                                        {selected.prescription.prescriptionNumber}
                                                    </span>{' '}
                                                    · Dokter: {selected.prescription.doctorName}
                                                </p>
                                            )}
                                        </div>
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
                                    </div>

                                    {(selected.visitTreatments?.length ?? 0) > 0 && (
                                        <div className="mb-3 space-y-1.5">
                                            {selected.visitTreatments!.map((trt) => (
                                                <div
                                                    key={trt.id}
                                                    className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50/70 px-3 py-2 text-xs"
                                                >
                                                    <div>
                                                        <span className="font-semibold text-slate-800">
                                                            {trt.treatmentName}
                                                        </span>
                                                        <span className="ml-2 font-mono text-[11px] text-slate-500">
                                                            ({trt.orderNumber} · Qty {trt.qty})
                                                        </span>
                                                        {trt.executorName && (
                                                            <span className="ml-2 text-[11px] text-slate-500">
                                                                · Pelaksana: {trt.executorName}
                                                            </span>
                                                        )}
                                                    </div>
                                                    <StatusBadge
                                                        label={trt.status}
                                                        tone={trt.status === 'completed' ? 'success' : 'warning'}
                                                    />
                                                </div>
                                            ))}
                                        </div>
                                    )}

                                    {selected.prescription && (
                                        <div className="space-y-3">
                                            {selected.prescription.items.filter((i) => !i.isCompounded).length > 0 && (
                                                <div className="space-y-2">
                                                    {selected.prescription.items
                                                        .filter((i) => !i.isCompounded)
                                                        .map((rx, idx) => (
                                                            <div
                                                                key={rx.id}
                                                                className="rounded-lg border border-slate-200 bg-slate-50/40 p-3 text-xs"
                                                            >
                                                                <div className="grid grid-cols-2 gap-2 sm:grid-cols-6">
                                                                    <div className="sm:col-span-2">
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            {idx + 1}. Nama Obat
                                                                        </div>
                                                                        <div className="font-semibold text-slate-900">
                                                                            {rx.productName}
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Dosis / Kali
                                                                        </div>
                                                                        <div className="text-slate-800">
                                                                            {rx.dosePerUnit || '—'}
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Frekuensi &amp; Rute
                                                                        </div>
                                                                        <div className="text-slate-800">
                                                                            {[rx.frequency, rx.route]
                                                                                .filter(Boolean)
                                                                                .join(' · ') || '—'}
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Durasi &amp; Qty
                                                                        </div>
                                                                        <div className="font-semibold text-slate-900 tabular-nums">
                                                                            {rx.durationDays
                                                                                ? `${rx.durationDays} hari · `
                                                                                : ''}
                                                                            {rx.qty}
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Aturan Pakai (Signa)
                                                                        </div>
                                                                        <div className="font-semibold text-teal-700">
                                                                            {rx.dosageInstruction || '—'}
                                                                        </div>
                                                                    </div>
                                                                </div>
                                                            </div>
                                                        ))}
                                                </div>
                                            )}

                                            {selected.prescription.items.filter((i) => i.isCompounded).length > 0 && (
                                                <div className="space-y-2.5">
                                                    {selected.prescription.items
                                                        .filter((i) => i.isCompounded)
                                                        .map((rac, rIdx) => (
                                                            <div
                                                                key={rac.id}
                                                                className="rounded-lg border border-teal-200 bg-teal-50/30 p-3 text-xs"
                                                            >
                                                                <div className="grid grid-cols-2 gap-2 border-b border-teal-100 pb-2 sm:grid-cols-4">
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Nama Racikan
                                                                        </div>
                                                                        <div className="flex items-center gap-1.5 font-semibold text-slate-900">
                                                                            <span className="rounded bg-teal-600 px-1.5 py-0.5 font-mono text-[10px] font-bold text-white">
                                                                                {rac.racikanGroup || `R${rIdx + 1}`}
                                                                            </span>
                                                                            <span>{rac.productName}</span>
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Bentuk Akhir
                                                                        </div>
                                                                        <div className="text-slate-800">
                                                                            {rac.dosageForm || '—'}
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Jml Bungkus/Pot
                                                                        </div>
                                                                        <div className="font-semibold text-slate-900 tabular-nums">
                                                                            {rac.qty}
                                                                        </div>
                                                                    </div>
                                                                    <div>
                                                                        <div className="text-[10px] font-medium text-slate-500">
                                                                            Aturan Pakai (Signa)
                                                                        </div>
                                                                        <div className="font-semibold text-teal-700">
                                                                            {rac.dosageInstruction || '—'}
                                                                        </div>
                                                                    </div>
                                                                </div>

                                                                {rac.ingredients.length > 0 && (
                                                                    <div className="mt-2 rounded border border-slate-200 bg-white p-2">
                                                                        <div className="mb-1 text-[11px] font-semibold text-slate-600">
                                                                            Komposisi Bahan Obat (
                                                                            {rac.ingredients.length} bahan)
                                                                        </div>
                                                                        <div className="divide-y divide-slate-100">
                                                                            {rac.ingredients.map((ing, iIdx) => (
                                                                                <div
                                                                                    key={iIdx}
                                                                                    className="flex items-center justify-between py-1 text-[11px]"
                                                                                >
                                                                                    <span className="font-medium text-slate-800">
                                                                                        {ing.name}
                                                                                        {ing.strength
                                                                                            ? ` (${ing.strength})`
                                                                                            : ''}
                                                                                    </span>
                                                                                    <span className="font-semibold text-slate-700 tabular-nums">
                                                                                        {ing.qty || '1'}
                                                                                    </span>
                                                                                </div>
                                                                            ))}
                                                                        </div>
                                                                    </div>
                                                                )}

                                                                {rac.notes && (
                                                                    <p className="mt-1.5 text-[11px] text-slate-600">
                                                                        <span className="font-semibold">
                                                                            Instruksi:
                                                                        </span>{' '}
                                                                        {rac.notes}
                                                                    </p>
                                                                )}
                                                            </div>
                                                        ))}
                                                </div>
                                            )}

                                            {selected.prescription.notes && (
                                                <div className="rounded border border-slate-200 bg-slate-50 px-3 py-2 text-[11px] text-slate-700">
                                                    <span className="font-semibold">Instruksi Tambahan Resep:</span>{' '}
                                                    {selected.prescription.notes}
                                                </div>
                                            )}
                                        </div>
                                    )}
                                </div>
                            )}

                            {selected.status !== 'paid' && selected.status !== 'voided' && (
                                <form
                                    onSubmit={handleConfirmPayment}
                                    className="space-y-3 rounded-lg border border-slate-200 bg-white p-4"
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <h4 className="text-xs font-bold uppercase tracking-wide text-slate-600">
                                            Terminal Pembayaran
                                        </h4>
                                        <div className="flex gap-1.5">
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
                                                    const half = String(Math.round(selected.remainingAmount / 2));
                                                    setPayAmount(half);
                                                    setCashReceived(half);
                                                }}
                                            >
                                                Bayar 50%
                                            </Button>
                                        </div>
                                    </div>

                                    <div className="grid grid-cols-2 gap-2 sm:grid-cols-5">
                                        {PAYMENT_METHODS.map((pm) => {
                                            const disabled = pm.value === 'deposit' && selected.deposits.length === 0;
                                            return (
                                                <button
                                                    key={pm.value}
                                                    type="button"
                                                    disabled={disabled}
                                                    onClick={() => setMethod(pm.value)}
                                                    className={`rounded border px-2.5 py-2 text-xs font-semibold transition-all ${
                                                        method === pm.value
                                                            ? 'border-[var(--color-primary)] bg-[var(--color-primary)] text-white'
                                                            : 'border-slate-300 bg-white text-slate-700 hover:bg-slate-50 disabled:opacity-40'
                                                    }`}
                                                >
                                                    {pm.label}
                                                </button>
                                            );
                                        })}
                                    </div>

                                    <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                                        <TextField
                                            name="amount"
                                            label="Nominal Bayar (Rp)"
                                            value={formatThousandsId(payAmountNum)}
                                            onChange={(val) => setPayAmount(String(parseDigitsId(val)))}
                                            required
                                        />

                                        {method === 'cash' && (
                                            <div className="space-y-1.5">
                                                <TextField
                                                    name="cash_received"
                                                    label="Uang Tunai Diterima (Rp)"
                                                    value={formatThousandsId(cashReceivedNum)}
                                                    onChange={(val) => setCashReceived(String(parseDigitsId(val)))}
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
                                                placeholder="Mis. REF-882910"
                                                value={referenceNo}
                                                onChange={setReferenceNo}
                                            />
                                        )}

                                        {method === 'deposit' && (
                                            <SelectSearch
                                                label="Pilih Saldo Deposit Pasien *"
                                                options={depositOptions}
                                                value={depositId}
                                                onChange={setDepositId}
                                                placeholder="Pilih deposit..."
                                            />
                                        )}
                                    </div>

                                    {method === 'cash' && (
                                        <div className="flex items-center justify-between rounded bg-slate-50 px-3 py-2 text-xs">
                                            <span className="font-medium text-slate-600">Kembalian Pelanggan</span>
                                            <span className="text-base font-bold text-emerald-600 tabular-nums">
                                                <Money amount={changeAmount} />
                                            </span>
                                        </div>
                                    )}

                                    <div className="flex justify-end">
                                        <Button type="submit" disabled={isPaying}>
                                            <Icon name="check-circle" size={16} />
                                            {isPaying ? 'Memproses...' : 'Konfirmasi Pembayaran'}
                                        </Button>
                                    </div>
                                </form>
                            )}

                            {selected.payments.length > 0 && (
                                <div className="rounded-lg border border-slate-200 bg-white p-4">
                                    <h4 className="mb-2 text-xs font-bold uppercase tracking-wide text-slate-600">
                                        Riwayat Pembayaran
                                    </h4>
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
                                                        <td className="px-3 py-2 uppercase">{p.paymentMethod}</td>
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
                )}
            </main>

            <PosInvoiceEditorModal
                open={editorState.open}
                mode={editorState.mode}
                invoice={selected}
                catalogItems={catalogItems}
                patients={patients}
                onClose={() => setEditorState((s) => ({ ...s, open: false }))}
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

            <Modal
                open={openDepositModal}
                onClose={() => setOpenDepositModal(false)}
                title="Top-Up Deposit Pasien (BKM)"
                size="md"
            >
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        if (!depPatientId || depAmount <= 0 || !depLabel.trim()) {
                            toast.error('Pilih pasien, isi keterangan deposit, dan masukkan nominal > 0.');
                            return;
                        }
                        setIsSubmittingDeposit(true);
                        router.post(
                            '/pos/deposits',
                            {
                                patient_id: depPatientId,
                                service_type: depServiceType,
                                label: depLabel.trim(),
                                amount: depAmount,
                                qty_delta: depQty,
                            },
                            {
                                preserveScroll: true,
                                onSuccess: () => {
                                    toast.success(
                                        'Top-up deposit berhasil',
                                        'Saldo deposit pasien siap digunakan di kasir.',
                                    );
                                    setOpenDepositModal(false);
                                },
                                onError: () =>
                                    toast.error('Gagal top-up deposit', 'Periksa kembali data pasien dan nominal.'),
                                onFinish: () => setIsSubmittingDeposit(false),
                            },
                        );
                    }}
                    className="space-y-3.5"
                >
                    <div>
                        <SelectSearch
                            label="Pasien *"
                            value={depPatientId}
                            onChange={setDepPatientId}
                            options={patients.map((p) => ({
                                value: p.id,
                                label: `${p.name} (${p.patientCode})`,
                            }))}
                            placeholder="Pilih pasien terdaftar..."
                            createHref="/patients"
                            createLabel="Tambah Pasien Baru"
                        />
                    </div>
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <SelectSearch
                                label="Jenis Layanan *"
                                value={depServiceType}
                                onChange={setDepServiceType}
                                options={[
                                    { value: 'treatment', label: 'Perawatan (Treatment)' },
                                    { value: 'product', label: 'Produk (Skincare / Obat)' },
                                ]}
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Sisa Qty / Sesi</label>
                            <input
                                type="number"
                                min={0}
                                value={depQty}
                                onChange={(e) => setDepQty(Math.max(0, Number(e.target.value) || 0))}
                                className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Keterangan / Nama Deposit *
                        </label>
                        <input
                            required
                            value={depLabel}
                            onChange={(e) => setDepLabel(e.target.value)}
                            placeholder="Mis. Deposit Saldo Klinik"
                            className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Nominal Top-Up (Rp) *</label>
                        <input
                            required
                            inputMode="numeric"
                            value={formatThousandsId(depAmount)}
                            onChange={(e) => setDepAmount(parseDigitsId(e.target.value))}
                            className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-right text-sm font-semibold tabular-nums"
                        />
                    </div>
                    <div className="flex justify-end gap-2 pt-2">
                        <Button type="button" variant="secondary" onClick={() => setOpenDepositModal(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={isSubmittingDeposit}>
                            {isSubmittingDeposit ? 'Menyimpan...' : 'Simpan Top-Up BKM'}
                        </Button>
                    </div>
                </form>
            </Modal>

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
                                            {rx.route ? ` (${rx.route})` : ''}
                                            {rx.durationDays ? ` — ${rx.durationDays} hari` : ''}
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
