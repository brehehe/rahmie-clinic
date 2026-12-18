import { useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { formatDateId } from '@/lib/formatters';
import type {
    PosCatalogItem,
    PosCommissionRow,
    PosInvoiceRow,
    PosMethodRecapRow,
    PosProductSalesRow,
    PosSessionHistoryRow,
    PosWindowKey,
} from '../types';

interface PrinterConfigRow {
    id: number;
    ipShareName: string;
    printerName: string;
    printerType: string;
    lengthChar: string;
    method: string;
}

const DEFAULT_PRINTERS: PrinterConfigRow[] = [
    {
        id: 1,
        ipShareName: 'clinic-kasir\\minipos',
        printerName: 'minipos',
        printerType: 'minipos',
        lengthChar: '32 CHAR',
        method: 'BROWSER',
    },
];

export function PrinterManagerPanel() {
    const [printers, setPrinters] = useState<PrinterConfigRow[]>(() => {
        try {
            const raw = localStorage.getItem('rahmie_pos_printers');
            return raw ? (JSON.parse(raw) as PrinterConfigRow[]) : DEFAULT_PRINTERS;
        } catch {
            return DEFAULT_PRINTERS;
        }
    });
    const [selectedIds, setSelectedIds] = useState<number[]>([]);
    const [keyword, setKeyword] = useState('');
    const [showAdd, setShowAdd] = useState(false);
    const [draft, setDraft] = useState({
        ipShareName: '',
        printerName: '',
        printerType: 'minipos',
        lengthChar: '32 CHAR',
        method: 'BROWSER',
    });

    const persist = (next: PrinterConfigRow[]) => {
        try {
            localStorage.setItem('rahmie_pos_printers', JSON.stringify(next));
        } catch {
            toast.error('Perubahan printer gagal disimpan.', 'Periksa izin dan ruang penyimpanan browser.');
            return false;
        }
        setPrinters(next);
        return true;
    };

    const filtered = useMemo(() => {
        const q = keyword.trim().toLowerCase();
        if (!q) return printers;
        return printers.filter(
            (p) =>
                p.printerName.toLowerCase().includes(q) ||
                p.ipShareName.toLowerCase().includes(q) ||
                p.printerType.toLowerCase().includes(q),
        );
    }, [printers, keyword]);

    const handleAdd = () => {
        if (!draft.printerName.trim() || !draft.ipShareName.trim()) {
            toast.error('Data printer belum lengkap', 'Isi Printer IP / Share Name dan Printer Name.');
            return;
        }
        const nextId = printers.reduce((max, p) => Math.max(max, p.id), 0) + 1;
        const saved = persist([
            ...printers,
            {
                id: nextId,
                ipShareName: draft.ipShareName.trim(),
                printerName: draft.printerName.trim(),
                printerType: draft.printerType,
                lengthChar: draft.lengthChar,
                method: draft.method,
            },
        ]);
        if (!saved) return;
        setDraft({
            ipShareName: '',
            printerName: '',
            printerType: 'minipos',
            lengthChar: '32 CHAR',
            method: 'BROWSER',
        });
        setShowAdd(false);
        toast.success('Printer ditambahkan', 'Konfigurasi printer POS telah disimpan.');
    };

    const handleDelete = () => {
        if (selectedIds.length === 0) return;
        if (!persist(printers.filter((p) => !selectedIds.includes(p.id)))) return;
        setSelectedIds([]);
        toast.success('Printer dihapus', 'Konfigurasi printer terpilih telah dihapus.');
    };

    return (
        <div className="flex flex-1 flex-col overflow-hidden bg-white text-xs text-slate-800">
            {/* Classic Toolbar */}
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-[#f1f5f9] px-3 py-2">
                <div className="flex items-center gap-1.5">
                    <input
                        type="text"
                        placeholder="Keywords: Printer Name / IP"
                        value={keyword}
                        onChange={(e) => setKeyword(e.target.value)}
                        className="h-7 w-56 rounded border border-slate-300 bg-white px-2.5 text-xs focus:border-[#1778c2] focus:outline-none"
                    />
                    <button
                        type="button"
                        onClick={() => setKeyword(keyword.trim())}
                        className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-2.5 font-semibold hover:bg-slate-200"
                    >
                        🔍 Search
                    </button>
                    <button
                        type="button"
                        onClick={() => setKeyword('')}
                        className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-2.5 font-semibold hover:bg-slate-200"
                    >
                        ↺ Reset
                    </button>
                </div>

                <div className="flex items-center gap-1.5">
                    <button
                        type="button"
                        onClick={() => setShowAdd((v) => !v)}
                        className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-3 font-semibold text-emerald-700 hover:bg-emerald-50"
                    >
                        + Add
                    </button>
                    <button
                        type="button"
                        disabled={selectedIds.length === 0}
                        onClick={handleDelete}
                        className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-3 font-semibold text-rose-700 disabled:opacity-40"
                    >
                        Delete
                    </button>
                </div>
            </div>

            {showAdd && (
                <div className="grid grid-cols-1 gap-2 border-b border-slate-200 bg-sky-50/70 p-3 md:grid-cols-6">
                    <input
                        placeholder="Printer IP / Share Name"
                        value={draft.ipShareName}
                        onChange={(e) => setDraft((d) => ({ ...d, ipShareName: e.target.value }))}
                        className="h-7 rounded border border-slate-300 bg-white px-2 text-xs md:col-span-2"
                    />
                    <input
                        placeholder="Printer Name"
                        value={draft.printerName}
                        onChange={(e) => setDraft((d) => ({ ...d, printerName: e.target.value }))}
                        className="h-7 rounded border border-slate-300 bg-white px-2 text-xs"
                    />
                    <select
                        value={draft.lengthChar}
                        onChange={(e) => setDraft((d) => ({ ...d, lengthChar: e.target.value }))}
                        className="h-7 rounded border border-slate-300 bg-white px-2 text-xs"
                    >
                        <option value="32 CHAR">32 CHAR (58mm)</option>
                        <option value="48 CHAR">48 CHAR (80mm)</option>
                    </select>
                    <select
                        value={draft.method}
                        onChange={(e) => setDraft((d) => ({ ...d, method: e.target.value }))}
                        className="h-7 rounded border border-slate-300 bg-white px-2 text-xs"
                    >
                        <option value="BROWSER">BROWSER</option>
                        <option value="RAW_USB">RAW_USB</option>
                        <option value="NETWORK">NETWORK</option>
                    </select>
                    <button
                        type="button"
                        onClick={handleAdd}
                        className="h-7 rounded bg-[#1778c2] px-3 font-semibold text-white hover:bg-[#1262a0]"
                    >
                        Simpan
                    </button>
                </div>
            )}

            <div className="flex-1 overflow-auto">
                <table className="w-full border-collapse text-left">
                    <thead>
                        <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                            <th className="w-8 border-r border-slate-200 px-2.5 py-2">
                                <input
                                    type="checkbox"
                                    checked={filtered.length > 0 && selectedIds.length === filtered.length}
                                    onChange={(e) => setSelectedIds(e.target.checked ? filtered.map((p) => p.id) : [])}
                                />
                            </th>
                            <th className="border-r border-slate-200 px-3 py-2">#ID</th>
                            <th className="border-r border-slate-200 px-3 py-2">Printer IP / Share Name</th>
                            <th className="border-r border-slate-200 px-3 py-2">Printer Name</th>
                            <th className="border-r border-slate-200 px-3 py-2">Tipe</th>
                            <th className="border-r border-slate-200 px-3 py-2">Length Char</th>
                            <th className="px-3 py-2">Method</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-200">
                        {filtered.map((row) => (
                            <tr key={row.id} className="hover:bg-sky-50/50">
                                <td className="border-r border-slate-100 px-2.5 py-2">
                                    <input
                                        type="checkbox"
                                        checked={selectedIds.includes(row.id)}
                                        onChange={(e) =>
                                            setSelectedIds((prev) =>
                                                e.target.checked
                                                    ? [...prev, row.id]
                                                    : prev.filter((id) => id !== row.id),
                                            )
                                        }
                                    />
                                </td>
                                <td className="border-r border-slate-100 px-3 py-2 font-mono">{row.id}</td>
                                <td className="border-r border-slate-100 px-3 py-2 font-mono">{row.ipShareName}</td>
                                <td className="border-r border-slate-100 px-3 py-2">{row.printerName}</td>
                                <td className="border-r border-slate-100 px-3 py-2">{row.printerType}</td>
                                <td className="border-r border-slate-100 px-3 py-2">{row.lengthChar}</td>
                                <td className="px-3 py-2 font-semibold text-[#0d5fa6]">{row.method}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <div className="flex items-center justify-between border-t border-slate-200 bg-[#f1f5f9] px-3 py-1.5 text-[11px] text-slate-600">
                <span>Page 1 of 1 · Limit 25</span>
                <span>
                    Printer Manager {filtered.length === 0 ? '0' : `1 - ${filtered.length}`} of {filtered.length}
                </span>
            </div>
        </div>
    );
}

export function ShiftListPanel({
    sessions,
    onOpenShift,
    onCloseShift,
    hasActiveShift,
}: {
    sessions: PosSessionHistoryRow[];
    onOpenShift: () => void;
    onCloseShift: () => void;
    hasActiveShift: boolean;
}) {
    const [keyword, setKeyword] = useState('');
    const filtered = useMemo(() => {
        const q = keyword.trim().toLowerCase();
        if (!q) return sessions;
        return sessions.filter((s) => s.cashierName.toLowerCase().includes(q) || s.status.toLowerCase().includes(q));
    }, [sessions, keyword]);

    return (
        <div className="flex flex-1 flex-col overflow-hidden bg-white text-xs text-slate-800">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 bg-[#f1f5f9] px-3 py-2">
                <div className="flex items-center gap-1.5">
                    <input
                        type="text"
                        placeholder="Keywords: Nama Kasir / Status"
                        value={keyword}
                        onChange={(e) => setKeyword(e.target.value)}
                        className="h-7 w-56 rounded border border-slate-300 bg-white px-2.5 text-xs focus:border-[#1778c2] focus:outline-none"
                    />
                    <button
                        type="button"
                        onClick={() => setKeyword('')}
                        className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-2.5 font-semibold"
                    >
                        ↺ Reset
                    </button>
                </div>
                <div className="flex items-center gap-2">
                    {!hasActiveShift ? (
                        <button
                            type="button"
                            onClick={onOpenShift}
                            className="h-7 rounded bg-emerald-600 px-3 font-semibold text-white hover:bg-emerald-700"
                        >
                            Buka Kasir (Shift)
                        </button>
                    ) : (
                        <button
                            type="button"
                            onClick={onCloseShift}
                            className="h-7 rounded bg-rose-600 px-3 font-semibold text-white hover:bg-rose-700"
                        >
                            Close Cashier (Shift)
                        </button>
                    )}
                </div>
            </div>

            <div className="flex-1 overflow-auto">
                <table className="w-full border-collapse text-left">
                    <thead>
                        <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                            <th className="border-r border-slate-200 px-3 py-2">Kasir</th>
                            <th className="border-r border-slate-200 px-3 py-2">Waktu Buka</th>
                            <th className="border-r border-slate-200 px-3 py-2">Waktu Tutup</th>
                            <th className="border-r border-slate-200 px-3 py-2 text-right">Modal Awal</th>
                            <th className="border-r border-slate-200 px-3 py-2 text-right">Kas Sistem</th>
                            <th className="border-r border-slate-200 px-3 py-2 text-right">Kas Aktual</th>
                            <th className="border-r border-slate-200 px-3 py-2 text-right">Selisih</th>
                            <th className="px-3 py-2">Status</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-200">
                        {filtered.map((s) => (
                            <tr key={s.id} className="hover:bg-sky-50/50">
                                <td className="border-r border-slate-100 px-3 py-2 font-semibold">{s.cashierName}</td>
                                <td className="border-r border-slate-100 px-3 py-2">{formatDateId(s.openedAt)}</td>
                                <td className="border-r border-slate-100 px-3 py-2">
                                    {s.closedAt ? formatDateId(s.closedAt) : '—'}
                                </td>
                                <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                    <Money amount={s.openingCash} />
                                </td>
                                <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                    {s.expectedCash !== null ? <Money amount={s.expectedCash} /> : '—'}
                                </td>
                                <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                    {s.actualCash !== null ? <Money amount={s.actualCash} /> : '—'}
                                </td>
                                <td className="border-r border-slate-100 px-3 py-2 text-right font-semibold tabular-nums">
                                    {s.varianceAmount !== null ? <Money amount={s.varianceAmount} /> : '—'}
                                </td>
                                <td className="px-3 py-2">
                                    <StatusBadge
                                        label={s.status === 'open' ? 'Open' : 'Closed'}
                                        tone={s.status === 'open' ? 'success' : 'neutral'}
                                    />
                                </td>
                            </tr>
                        ))}
                        {filtered.length === 0 && (
                            <tr>
                                <td colSpan={8} className="py-10 text-center text-slate-400">
                                    Belum ada riwayat shift kasir.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>

            <div className="flex items-center justify-between border-t border-slate-200 bg-[#f1f5f9] px-3 py-1.5 text-[11px] text-slate-600">
                <span>List Open Close Cashier</span>
                <span>Total {filtered.length} shift</span>
            </div>
        </div>
    );
}

export function MasterPosPanel({ items }: { items: PosCatalogItem[] }) {
    const [keyword, setKeyword] = useState('');
    const filtered = useMemo(() => {
        const q = keyword.trim().toLowerCase();
        if (!q) return items;
        return items.filter(
            (i) =>
                i.name.toLowerCase().includes(q) ||
                i.code.toLowerCase().includes(q) ||
                i.kind.toLowerCase().includes(q),
        );
    }, [items, keyword]);

    return (
        <div className="flex flex-1 flex-col overflow-hidden bg-white text-xs text-slate-800">
            <div className="flex items-center justify-between gap-2 border-b border-slate-200 bg-[#f1f5f9] px-3 py-2">
                <div className="flex items-center gap-1.5">
                    <input
                        type="text"
                        placeholder="Keywords: Kode / Nama Produk / Tindakan"
                        value={keyword}
                        onChange={(e) => setKeyword(e.target.value)}
                        className="h-7 w-64 rounded border border-slate-300 bg-white px-2.5 text-xs focus:border-[#1778c2] focus:outline-none"
                    />
                    <button
                        type="button"
                        onClick={() => setKeyword('')}
                        className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-2.5 font-semibold"
                    >
                        ↺ Reset
                    </button>
                </div>
                <span className="text-[11px] text-slate-500">{filtered.length} item aktif</span>
            </div>

            <div className="flex-1 overflow-auto">
                <table className="w-full border-collapse text-left">
                    <thead>
                        <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                            <th className="border-r border-slate-200 px-3 py-2">Kode / SKU</th>
                            <th className="border-r border-slate-200 px-3 py-2">Nama Produk / Layanan</th>
                            <th className="border-r border-slate-200 px-3 py-2">Kategori</th>
                            <th className="px-3 py-2 text-right">Harga Jual</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-200">
                        {filtered.map((item) => (
                            <tr key={item.id} className="hover:bg-sky-50/50">
                                <td className="border-r border-slate-100 px-3 py-2 font-mono">{item.code}</td>
                                <td className="border-r border-slate-100 px-3 py-2 font-medium">{item.name}</td>
                                <td className="border-r border-slate-100 px-3 py-2">{item.kind}</td>
                                <td className="px-3 py-2 text-right font-semibold tabular-nums">
                                    <Money amount={item.price} />
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </div>
    );
}

export function PosReportsPanel({
    reportKey,
    invoices,
    methodRecap,
    productSales,
    commissions,
}: {
    reportKey: PosWindowKey;
    invoices: PosInvoiceRow[];
    methodRecap: PosMethodRecapRow[];
    productSales: PosProductSalesRow[];
    commissions: PosCommissionRow[];
}) {
    const discountInvoices = useMemo(() => invoices.filter((i) => i.discountTotal > 0), [invoices]);
    const cancelledInvoices = useMemo(
        () => invoices.filter((i) => i.status === 'voided' || i.status === 'refunded'),
        [invoices],
    );

    const totalGrand = useMemo(() => invoices.reduce((a, b) => a + b.grandTotal, 0), [invoices]);
    const totalPaid = useMemo(() => invoices.reduce((a, b) => a + b.paidAmount, 0), [invoices]);

    return (
        <div className="flex flex-1 flex-col overflow-hidden bg-white text-xs text-slate-800">
            <div className="flex items-center justify-between border-b border-slate-200 bg-[#f1f5f9] px-3 py-2">
                <span className="font-semibold text-slate-700">Laporan POS Terintegrasi</span>
                <button
                    type="button"
                    onClick={() => window.print()}
                    className="h-7 rounded border border-slate-300 bg-gradient-to-b from-white to-slate-100 px-3 font-semibold hover:bg-slate-200"
                >
                    🖨 Cetak Laporan
                </button>
            </div>

            <div className="flex-1 overflow-auto p-3">
                {(reportKey === 'report-sales' || reportKey === 'report-discount' || reportKey === 'report-cancel') && (
                    <table className="w-full border-collapse text-left">
                        <thead>
                            <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                                <th className="border-r border-slate-200 px-3 py-2">No. Invoice</th>
                                <th className="border-r border-slate-200 px-3 py-2">Pasien / Pelanggan</th>
                                <th className="border-r border-slate-200 px-3 py-2">Tanggal</th>
                                <th className="border-r border-slate-200 px-3 py-2 text-right">Diskon</th>
                                {reportKey === 'report-discount' && (
                                    <th className="border-r border-slate-200 px-3 py-2">Alasan Diskon</th>
                                )}
                                <th className="border-r border-slate-200 px-3 py-2 text-right">Grand Total</th>
                                <th className="border-r border-slate-200 px-3 py-2 text-right">Terbayar</th>
                                <th className="px-3 py-2">Status</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-200">
                            {(reportKey === 'report-discount'
                                ? discountInvoices
                                : reportKey === 'report-cancel'
                                  ? cancelledInvoices
                                  : invoices
                            ).map((inv) => (
                                <tr key={inv.id} className="hover:bg-sky-50/50">
                                    <td className="border-r border-slate-100 px-3 py-2 font-mono font-semibold">
                                        {inv.invoiceNumber}
                                    </td>
                                    <td className="border-r border-slate-100 px-3 py-2">{inv.patientName}</td>
                                    <td className="border-r border-slate-100 px-3 py-2">
                                        {formatDateId(inv.issuedAt)}
                                    </td>
                                    <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                        <Money amount={inv.discountTotal} />
                                    </td>
                                    {reportKey === 'report-discount' && (
                                        <td className="border-r border-slate-100 px-3 py-2 text-[11px] leading-tight text-amber-700">
                                            {inv.discountReason ?? '-'}
                                        </td>
                                    )}
                                    <td className="border-r border-slate-100 px-3 py-2 text-right font-semibold tabular-nums">
                                        <Money amount={inv.grandTotal} />
                                    </td>
                                    <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                        <Money amount={inv.paidAmount} />
                                    </td>
                                    <td className="px-3 py-2 uppercase">{inv.status}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}

                {(reportKey === 'report-recap' || reportKey === 'report-ssr') && (
                    <div className="space-y-4">
                        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                            <div className="rounded border border-slate-200 bg-slate-50 p-3">
                                <p className="text-[11px] text-slate-500">Total Tagihan (Billing)</p>
                                <p className="text-base font-bold tabular-nums">
                                    <Money amount={totalGrand} />
                                </p>
                            </div>
                            <div className="rounded border border-slate-200 bg-slate-50 p-3">
                                <p className="text-[11px] text-slate-500">Total Penerimaan (Paid)</p>
                                <p className="text-base font-bold text-emerald-700 tabular-nums">
                                    <Money amount={totalPaid} />
                                </p>
                            </div>
                            <div className="rounded border border-slate-200 bg-slate-50 p-3">
                                <p className="text-[11px] text-slate-500">Jumlah Invoice</p>
                                <p className="text-base font-bold tabular-nums">{invoices.length}</p>
                            </div>
                        </div>

                        <table className="w-full border-collapse text-left">
                            <thead>
                                <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                                    <th className="border-r border-slate-200 px-3 py-2">Metode Pembayaran</th>
                                    <th className="border-r border-slate-200 px-3 py-2 text-right">Jumlah Transaksi</th>
                                    <th className="px-3 py-2 text-right">Total Nominal</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-200">
                                {methodRecap.map((m) => (
                                    <tr key={m.paymentMethod}>
                                        <td className="border-r border-slate-100 px-3 py-2 font-semibold uppercase">
                                            {m.paymentMethod}
                                        </td>
                                        <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                            {m.txCount}
                                        </td>
                                        <td className="px-3 py-2 text-right font-bold tabular-nums">
                                            <Money amount={m.totalAmount} />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}

                {reportKey === 'report-product' && (
                    <table className="w-full border-collapse text-left">
                        <thead>
                            <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                                <th className="border-r border-slate-200 px-3 py-2">Produk / Layanan</th>
                                <th className="border-r border-slate-200 px-3 py-2">Kategori</th>
                                <th className="border-r border-slate-200 px-3 py-2 text-right">Total Qty</th>
                                <th className="px-3 py-2 text-right">Total Penjualan</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-200">
                            {productSales.map((p) => (
                                <tr key={`${p.description}-${p.itemType}`}>
                                    <td className="border-r border-slate-100 px-3 py-2 font-medium">{p.description}</td>
                                    <td className="border-r border-slate-100 px-3 py-2 uppercase">{p.itemType}</td>
                                    <td className="border-r border-slate-100 px-3 py-2 text-right tabular-nums">
                                        {p.totalQty}
                                    </td>
                                    <td className="px-3 py-2 text-right font-semibold tabular-nums">
                                        <Money amount={p.totalAmount} />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}

                {reportKey === 'report-commission' && (
                    <table className="w-full border-collapse text-left">
                        <thead>
                            <tr className="border-b border-slate-300 bg-[#f8fafc] text-slate-600">
                                <th className="border-r border-slate-200 px-3 py-2">No. Bill</th>
                                <th className="border-r border-slate-200 px-3 py-2">Karyawan Perekomendasi</th>
                                <th className="border-r border-slate-200 px-3 py-2">Pelanggan</th>
                                <th className="border-r border-slate-200 px-3 py-2 text-right">Nilai Penjualan</th>
                                <th className="px-3 py-2">Status</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-200">
                            {commissions.map((c) => (
                                <tr key={c.billNumber}>
                                    <td className="border-r border-slate-100 px-3 py-2 font-mono">{c.billNumber}</td>
                                    <td className="border-r border-slate-100 px-3 py-2 font-semibold">
                                        {c.recommenderName}
                                    </td>
                                    <td className="border-r border-slate-100 px-3 py-2">{c.customerName}</td>
                                    <td className="border-r border-slate-100 px-3 py-2 text-right font-semibold tabular-nums">
                                        <Money amount={c.grandTotal} />
                                    </td>
                                    <td className="px-3 py-2">{c.handoverStatus}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </div>
        </div>
    );
}
