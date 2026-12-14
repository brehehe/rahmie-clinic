import { useEffect, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { Money } from '@/components/shared/money';
import { formatDateId, formatNumber } from '@/lib/formatters';
import { downloadTablePdf } from '@/lib/pdf-export';
import type { PosCommissionRow, PosInvoiceRow, PosMethodRecapRow, PosProductSalesRow, PosWindowKey } from '../types';

interface RemoteReportRow {
    id: string;
    invoiceNumber: string;
    patientName: string;
    issuedAt: string;
    grandTotal: number;
    discountTotal: number;
    discountReason: string | null;
    taxTotal: number;
    paidAmount: number;
    status: string;
}

interface RemoteReportResponse {
    rows: RemoteReportRow[];
    page: number;
    perPage: number;
    hasMore: boolean;
    estimatedTotal: number;
}

export function PosReportsPanel({
    reportKey,
    invoices,
    methodRecap,
    productSales,
    commissions,
    branchName,
    cashierName,
}: {
    reportKey: PosWindowKey;
    invoices: PosInvoiceRow[];
    methodRecap: PosMethodRecapRow[];
    productSales: PosProductSalesRow[];
    commissions: PosCommissionRow[];
    branchName?: string;
    cashierName?: string;
}) {
    const todayStr = new Date().toISOString().slice(0, 10);
    const [filterCollapsed, setFilterCollapsed] = useState(false);
    const [startDate, setStartDate] = useState(todayStr);
    const [endDate, setEndDate] = useState(todayStr);
    const [includeTreatment, setIncludeTreatment] = useState(true);
    const [includePharmacy, setIncludePharmacy] = useState(true);
    const [appliedRange, setAppliedRange] = useState<{ start: string; end: string } | null>(null);
    const [reportPage, setReportPage] = useState(1);
    const [perPage, setPerPage] = useState(25);
    const [orderDir, setOrderDir] = useState<'desc' | 'asc'>('desc');
    const [remoteData, setRemoteData] = useState<RemoteReportResponse | null>(null);
    const [isLoadingPage, setIsLoadingPage] = useState(false);
    const [isExporting, setIsExporting] = useState(false);
    const [pdfJobText, setPdfJobText] = useState<string | null>(null);
    const [showCols, setShowCols] = useState({
        payment: true,
        tax: true,
        compliment: true,
        service: true,
        dp: true,
        pembulatan: true,
        shiftKasir: true,
        noteKet: true,
    });

    const getXsrfToken = () => {
        const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
        return match ? decodeURIComponent(match[1]) : '';
    };

    const fetchReportPage = async (
        nextPage: number,
        nextPerPage: number,
        range: { start: string; end: string } | null,
        dir: 'desc' | 'asc' = 'desc',
    ) => {
        setIsLoadingPage(true);
        try {
            const params = new URLSearchParams({
                report: reportKey,
                page: String(nextPage),
                per_page: String(nextPerPage),
                dir,
            });
            if (range?.start) params.set('start', range.start);
            if (range?.end) params.set('end', range.end);
            const res = await fetch(`/pos/reports/data?${params.toString()}`, {
                headers: { Accept: 'application/json' },
            });
            if (!res.ok) throw new Error('HTTP error');
            const json = (await res.json()) as RemoteReportResponse;
            setRemoteData(json);
            setReportPage(json.page);
            setPerPage(json.perPage);
            setOrderDir(dir);
        } catch {
            toast.error('Gagal memuat laporan', 'Terjadi kesalahan saat mengambil data halaman.');
        } finally {
            setIsLoadingPage(false);
        }
    };

    useEffect(() => {
        setRemoteData(null);
        setReportPage(1);
        setOrderDir('desc');
        void fetchReportPage(1, perPage, appliedRange, 'desc');
    }, [reportKey]);

    const filteredInvoices: RemoteReportRow[] = useMemo(() => {
        if (remoteData) {
            return remoteData.rows;
        }
        return invoices
            .filter((inv) => {
                if (reportKey === 'report-discount' && inv.discountTotal <= 0) return false;
                if (reportKey === 'report-cancel' && inv.status !== 'voided' && inv.status !== 'refunded') return false;
                if (!includeTreatment && inv.items.every((it) => it.itemType === 'treatment')) return false;
                if (!includePharmacy && inv.items.every((it) => it.itemType === 'pharmacy')) return false;
                if (appliedRange) {
                    const invDate = inv.issuedAt.slice(0, 10);
                    if (appliedRange.start && invDate < appliedRange.start) return false;
                    if (appliedRange.end && invDate > appliedRange.end) return false;
                }
                return true;
            })
            .map((inv) => ({
                id: inv.id,
                invoiceNumber: inv.invoiceNumber,
                patientName: inv.patientName,
                issuedAt: inv.issuedAt,
                grandTotal: inv.grandTotal,
                discountTotal: inv.discountTotal,
                discountReason: inv.discountReason,
                taxTotal: inv.taxTotal,
                paidAmount: inv.paidAmount,
                status: inv.status,
            }));
    }, [remoteData, invoices, reportKey, includeTreatment, includePharmacy, appliedRange]);

    const commissionRecap = useMemo(() => {
        const grouped = new Map<string, { count: number; total: number }>();
        for (const c of commissions) {
            const cur = grouped.get(c.recommenderName) ?? { count: 0, total: 0 };
            grouped.set(c.recommenderName, { count: cur.count + 1, total: cur.total + c.grandTotal });
        }
        return Array.from(grouped.entries()).map(([recommenderName, stats]) => ({
            recommenderName,
            count: stats.count,
            total: stats.total,
        }));
    }, [commissions]);

    const totalGrand = useMemo(() => filteredInvoices.reduce((a, b) => a + b.grandTotal, 0), [filteredInvoices]);
    const totalPaid = useMemo(() => filteredInvoices.reduce((a, b) => a + b.paidAmount, 0), [filteredInvoices]);

    const reportHeading: Record<string, string> = {
        'report-sales': 'SALES REPORT',
        'report-recap': 'SALES REPORT (RECAP)',
        'report-discount': 'SALES BY DISCOUNT',
        'report-ssr': 'SALES SUMMARY REPORT (SSR)',
        'report-cancel': 'CANCEL BILLING REPORT',
        'report-product': 'PRODUCT SALES REPORT',
        'report-commission': 'COMMISSION REPORT (DETAIL)',
        'report-commission-recap': 'COMMISSION REPORT (RECAP)',
    };

    const fetchAllForExport = async (maxRows: number): Promise<RemoteReportRow[]> => {
        const params = new URLSearchParams({
            report: reportKey,
            page: '1',
            per_page: String(maxRows),
        });
        if (appliedRange?.start) params.set('start', appliedRange.start);
        if (appliedRange?.end) params.set('end', appliedRange.end);
        const res = await fetch(`/pos/reports/data?${params.toString()}`, {
            headers: { Accept: 'application/json' },
        });
        if (!res.ok) throw new Error('Export fetch failed');
        const json = (await res.json()) as RemoteReportResponse;
        return json.rows;
    };

    const handleExportCsv = async () => {
        setIsExporting(true);
        try {
            const exportRows = await fetchAllForExport(50000);
            const rows = [
                [
                    'NO',
                    'PAYMENT DATE',
                    'BILLING NO',
                    'CUSTOMER',
                    'TOTAL BILLING',
                    'DISCOUNT',
                    'DISCOUNT REASON',
                    'NET SALES',
                    'TAX',
                    'PAID',
                    'STATUS',
                ],
                ...exportRows.map((inv, idx) => [
                    String(idx + 1),
                    inv.issuedAt,
                    inv.invoiceNumber,
                    inv.patientName,
                    String(inv.grandTotal),
                    String(inv.discountTotal),
                    inv.discountReason ?? '',
                    String(inv.grandTotal - inv.discountTotal),
                    String(inv.taxTotal),
                    String(inv.paidAmount),
                    inv.status,
                ]),
            ];
            const csv = rows.map((r) => r.map((v) => `"${v.replace(/"/g, '""')}"`).join(',')).join('\n');
            const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' });
            const url = URL.createObjectURL(blob);
            const link = document.createElement('a');
            link.href = url;
            link.download = `${reportKey}-${todayStr}.csv`;
            link.click();
            URL.revokeObjectURL(url);
            toast.success(
                'Export CSV berhasil',
                `${formatNumber(exportRows.length)} baris data diunduh ke ${reportKey}-${todayStr}.csv.`,
            );
        } catch {
            toast.error('Gagal export CSV', 'Silakan coba lagi atau persempit rentang tanggal.');
        } finally {
            setIsExporting(false);
        }
    };

    const handleDownloadPdf = async () => {
        setIsExporting(true);
        try {
            const title = `${reportHeading[reportKey] ?? 'SALES REPORT'} (Lokasi: ${branchName || 'Semua Lokasi'})`;
            const subtitle = `Tanggal: ${appliedRange ? `${appliedRange.start} s/d ${appliedRange.end}` : 'Semua Tanggal'} | Kasir: ${cashierName || 'Semua Kasir'}`;

            if (reportKey === 'report-recap' || reportKey === 'report-ssr') {
                downloadTablePdf({
                    filename: `${reportKey}-${todayStr}.pdf`,
                    title,
                    subtitle,
                    columns: [
                        { header: 'METODE PEMBAYARAN', width: 240 },
                        { header: 'JUMLAH TRANSAKSI', width: 140, align: 'right' },
                        { header: 'TOTAL NOMINAL (RP)', width: 180, align: 'right' },
                    ],
                    rows: methodRecap.map((m) => [
                        m.paymentMethod === 'reward' ? 'Saldo Anggota' : m.paymentMethod.toUpperCase(),
                        String(m.txCount),
                        fmtNum(m.totalAmount),
                    ]),
                });
            } else if (reportKey === 'report-product') {
                downloadTablePdf({
                    filename: `${reportKey}-${todayStr}.pdf`,
                    title,
                    subtitle,
                    columns: [
                        { header: 'PRODUK / LAYANAN', width: 260 },
                        { header: 'KATEGORI', width: 110 },
                        { header: 'TOTAL QTY', width: 90, align: 'right' },
                        { header: 'TOTAL PENJUALAN (RP)', width: 160, align: 'right' },
                    ],
                    rows: productSales.map((p) => [
                        p.description,
                        p.itemType.toUpperCase(),
                        String(p.totalQty),
                        fmtNum(p.totalAmount),
                    ]),
                });
            } else if (reportKey === 'report-commission') {
                downloadTablePdf({
                    filename: `${reportKey}-${todayStr}.pdf`,
                    title,
                    subtitle,
                    columns: [
                        { header: 'NO. BILL', width: 130 },
                        { header: 'PEREKOMENDASI', width: 170 },
                        { header: 'PELANGGAN', width: 170 },
                        { header: 'NILAI PENJUALAN (RP)', width: 140, align: 'right' },
                        { header: 'STATUS', width: 110 },
                    ],
                    rows: commissions.map((c) => [
                        c.billNumber,
                        c.recommenderName,
                        c.customerName,
                        fmtNum(c.grandTotal),
                        c.handoverStatus,
                    ]),
                });
            } else if (reportKey === 'report-commission-recap') {
                downloadTablePdf({
                    filename: `${reportKey}-${todayStr}.pdf`,
                    title,
                    subtitle,
                    columns: [
                        { header: 'KARYAWAN PEREKOMENDASI', width: 280 },
                        { header: 'JUMLAH TRANSAKSI', width: 140, align: 'right' },
                        { header: 'TOTAL OMZET (RP)', width: 180, align: 'right' },
                    ],
                    rows: commissionRecap.map((r) => [r.recommenderName, String(r.count), fmtNum(r.total)]),
                });
            } else {
                setPdfJobText('Mengantrekan PDF...');
                const dispatchRes = await fetch('/pos/reports/pdf-export', {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json',
                        Accept: 'application/json',
                        'X-XSRF-TOKEN': getXsrfToken(),
                    },
                    body: JSON.stringify({
                        report: reportKey,
                        start: appliedRange?.start ?? null,
                        end: appliedRange?.end ?? null,
                        title,
                        subtitle,
                    }),
                });
                if (!dispatchRes.ok) throw new Error('Dispatch failed');
                const jobInfo = (await dispatchRes.json()) as { exportId: string };
                toast.info('PDF sedang diproses di queue', 'File akan otomatis terunduh setelah selesai.');

                for (let attempt = 0; attempt < 150; attempt++) {
                    await new Promise((r) => setTimeout(r, 1200));
                    const stRes = await fetch(`/pos/reports/pdf-export/${jobInfo.exportId}/status`, {
                        headers: { Accept: 'application/json' },
                    });
                    if (!stRes.ok) continue;
                    const st = (await stRes.json()) as {
                        status: string;
                        filename: string;
                        rows: number;
                        error: string | null;
                    };
                    if (st.status === 'ready') {
                        setPdfJobText(null);
                        const dlLink = document.createElement('a');
                        dlLink.href = `/pos/reports/pdf-export/${jobInfo.exportId}/download`;
                        dlLink.download = st.filename;
                        document.body.appendChild(dlLink);
                        dlLink.click();
                        document.body.removeChild(dlLink);
                        toast.success(
                            'PDF siap & diunduh',
                            `${formatNumber(st.rows)} baris berhasil digenerate ke ${st.filename}.`,
                        );
                        return;
                    }
                    if (st.status === 'failed') {
                        throw new Error(st.error || 'PDF generation failed');
                    }
                    setPdfJobText('Membuat PDF...');
                }
                throw new Error('Timeout menunggu worker queue');
            }
            toast.success('PDF berhasil diunduh', `${reportKey}-${todayStr}.pdf siap dibuka.`);
        } catch {
            toast.error('Gagal membuat PDF', 'Silakan coba lagi atau persempit rentang tanggal.');
        } finally {
            setIsExporting(false);
        }
    };

    const printReportSheet = (asPdf = false) => {
        const sheetEl = document.getElementById('pos-report-printable-sheet');
        if (!sheetEl) return;

        const iframe = document.createElement('iframe');
        iframe.style.position = 'fixed';
        iframe.style.right = '0';
        iframe.style.bottom = '0';
        iframe.style.width = '0';
        iframe.style.height = '0';
        iframe.style.border = '0';
        document.body.appendChild(iframe);

        const doc = iframe.contentDocument || iframe.contentWindow?.document;
        if (!doc) {
            document.body.removeChild(iframe);
            return;
        }

        const title = reportHeading[reportKey] ?? 'SALES REPORT';
        doc.open();
        doc.write(`<!doctype html>
<html>
<head>
<meta charset="utf-8" />
<title>${title} - ${branchName || 'Rahmie Clinic'}</title>
<style>
  @page { size: A4 landscape; margin: 12mm; }
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; color: #0f172a; margin: 0; font-size: 11px; }
  table { width: 100%; border-collapse: collapse; margin-top: 8px; }
  th, td { border: 1px solid #cbd5e1; padding: 5px 7px; }
  th { background: #e2e8f0; font-weight: 700; text-align: center; }
  .text-right { text-align: right; }
  .text-center { text-align: center; }
  .font-mono { font-family: ui-monospace, SFMono-Regular, monospace; }
  .font-semibold, .font-bold, .font-extrabold { font-weight: 700; }
  .flex { display: flex; align-items: flex-start; gap: 10px; margin-bottom: 10px; }
  .shrink-0 { width: 34px; height: 34px; border: 1px solid #cbd5e1; display: flex; align-items: center; justify-content: center; font-weight: 700; font-size: 16px; flex-shrink: 0; }
  .grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; margin-bottom: 10px; }
  .grid > div { border: 1px solid #cbd5e1; padding: 8px; border-radius: 4px; }
  p { margin: 2px 0; }
  h3 { margin: 0 0 2px 0; font-size: 14px; }
</style>
</head>
<body>${sheetEl.innerHTML}</body>
</html>`);
        doc.close();

        if (asPdf) {
            toast.info('Simpan PDF', 'Pilih tujuan "Simpan sebagai PDF" pada dialog cetak.');
        }

        setTimeout(() => {
            iframe.contentWindow?.focus();
            iframe.contentWindow?.print();
            setTimeout(() => {
                if (document.body.contains(iframe)) {
                    document.body.removeChild(iframe);
                }
            }, 1500);
        }, 150);
    };

    const fmtNum = (val: number) => new Intl.NumberFormat('id-ID').format(Math.round(val));

    return (
        <div className="flex flex-1 overflow-hidden bg-white text-xs text-slate-800">
            {/* Left Filter Sidebar matching Screenshot 1 */}
            {!filterCollapsed ? (
                <aside className="flex w-[240px] shrink-0 flex-col border-r border-slate-300 bg-[#f1f5f9]">
                    <div className="flex items-center justify-between bg-[#1e78c8] px-3 py-2 text-white">
                        <span className="font-bold">Filter Pencarian</span>
                        <button
                            type="button"
                            onClick={() => setFilterCollapsed(true)}
                            className="flex h-5 w-5 items-center justify-center rounded-full bg-white/20 text-xs hover:bg-white/35"
                            title="Sembunyikan Filter"
                        >
                            ‹
                        </button>
                    </div>

                    <div className="flex-1 space-y-3 overflow-y-auto p-3 text-[11px]">
                        <div className="space-y-1.5">
                            <p className="font-semibold text-slate-700">Tanggal Transaksi:</p>
                            <div className="flex items-center gap-1">
                                <input
                                    type="date"
                                    value={startDate}
                                    onChange={(e) => setStartDate(e.target.value)}
                                    className="h-7 w-[100px] rounded border border-slate-300 bg-white px-1 text-[11px]"
                                />
                                <span className="text-slate-500">s/d</span>
                                <input
                                    type="date"
                                    value={endDate}
                                    onChange={(e) => setEndDate(e.target.value)}
                                    className="h-7 w-[100px] rounded border border-slate-300 bg-white px-1 text-[11px]"
                                />
                            </div>
                        </div>

                        <div className="space-y-1">
                            <p className="font-semibold text-slate-700">Transaksi:</p>
                            <div className="flex items-center gap-4">
                                <label className="flex items-center gap-1.5">
                                    <input
                                        type="checkbox"
                                        checked={includeTreatment}
                                        onChange={(e) => setIncludeTreatment(e.target.checked)}
                                    />
                                    <span>Perawatan</span>
                                </label>
                                <label className="flex items-center gap-1.5">
                                    <input
                                        type="checkbox"
                                        checked={includePharmacy}
                                        onChange={(e) => setIncludePharmacy(e.target.checked)}
                                    />
                                    <span>Apotek</span>
                                </label>
                            </div>
                        </div>

                        <div className="space-y-1">
                            <p className="font-semibold text-slate-700">Tampilkan:</p>
                            <div className="grid grid-cols-2 gap-x-2 gap-y-1">
                                {[
                                    { key: 'payment' as const, label: 'Payment' },
                                    { key: 'tax' as const, label: 'Tax' },
                                    { key: 'compliment' as const, label: 'Compliment' },
                                    { key: 'service' as const, label: 'Service' },
                                    { key: 'dp' as const, label: 'DP' },
                                    { key: 'pembulatan' as const, label: 'Pembulatan' },
                                    { key: 'shiftKasir' as const, label: 'Shift/Kasir' },
                                    { key: 'noteKet' as const, label: 'Note/Ket' },
                                ].map((col) => (
                                    <label key={col.key} className="flex items-center justify-between gap-1">
                                        <span>{col.label}:</span>
                                        <input
                                            type="checkbox"
                                            checked={showCols[col.key]}
                                            onChange={(e) =>
                                                setShowCols((prev) => ({ ...prev, [col.key]: e.target.checked }))
                                            }
                                        />
                                    </label>
                                ))}
                            </div>
                        </div>

                        <div className="grid grid-cols-2 gap-2 pt-2">
                            <button
                                type="button"
                                onClick={() => {
                                    const nextRange = { start: startDate, end: endDate };
                                    setAppliedRange(nextRange);
                                    void fetchReportPage(1, perPage, nextRange);
                                }}
                                className="h-8 rounded bg-[#1e78c8] px-2 font-bold text-white shadow-xs hover:bg-[#1662a8]"
                            >
                                🔍 Cari
                            </button>
                            <button
                                type="button"
                                onClick={() => {
                                    setStartDate(todayStr);
                                    setEndDate(todayStr);
                                    setAppliedRange(null);
                                    setIncludeTreatment(true);
                                    setIncludePharmacy(true);
                                    void fetchReportPage(1, perPage, null);
                                }}
                                className="h-8 rounded bg-[#2d8be0] px-2 font-bold text-white shadow-xs hover:bg-[#1e78c8]"
                            >
                                ⊘ Reset
                            </button>
                            <button
                                type="button"
                                onClick={() => printReportSheet(false)}
                                className="h-8 rounded bg-[#1e78c8] px-2 font-bold text-white shadow-xs hover:bg-[#1662a8]"
                            >
                                🖨 Print
                            </button>
                            <button
                                type="button"
                                disabled={isExporting}
                                onClick={() => void handleDownloadPdf()}
                                className="h-8 rounded bg-[#0f766e] px-2 font-bold text-white shadow-xs hover:bg-[#0d5f59] disabled:opacity-50"
                            >
                                {pdfJobText ?? (isExporting ? 'Memproses...' : '📄 PDF')}
                            </button>
                            <button
                                type="button"
                                disabled={isExporting}
                                onClick={() => void handleExportCsv()}
                                className="col-span-2 h-8 rounded bg-[#1e78c8] px-2 font-bold text-white shadow-xs hover:bg-[#1662a8] disabled:opacity-50"
                            >
                                {isExporting ? 'Mengexport...' : '📊 Export CSV'}
                            </button>
                        </div>
                    </div>
                </aside>
            ) : (
                <div className="flex flex-col border-r border-slate-300 bg-[#1e78c8] p-1 text-white">
                    <button
                        type="button"
                        onClick={() => setFilterCollapsed(false)}
                        className="rounded bg-white/20 px-1.5 py-1 text-xs hover:bg-white/35"
                        title="Tampilkan Filter"
                    >
                        ›
                    </button>
                </div>
            )}

            {/* Right Printable Report Canvas + Fixed Bottom Pagination */}
            <div className="flex flex-1 flex-col overflow-hidden bg-white">
                <div id="pos-report-printable-sheet" className="flex-1 overflow-auto p-4">
                    <p className="mb-2 text-[11px] text-slate-600">
                        Transaksi :{' '}
                        {includeTreatment && includePharmacy
                            ? 'Semua Transaksi'
                            : includeTreatment
                              ? 'Perawatan'
                              : 'Apotek'}{' '}
                        — Billing Status : paid / issued
                    </p>

                    <div className="mb-3 flex items-start gap-3">
                        <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded border border-slate-300 bg-slate-50 font-serif text-lg font-bold text-slate-800">
                            R
                        </div>
                        <div>
                            <h3 className="text-sm font-extrabold uppercase tracking-tight text-slate-900">
                                {reportHeading[reportKey] ?? 'SALES REPORT'} ( Lokasi : {branchName || 'Semua Lokasi'} )
                            </h3>
                            <p className="text-[11px] font-semibold text-slate-700">
                                Tanggal :{' '}
                                {appliedRange ? `${appliedRange.start} s/d ${appliedRange.end}` : 'Semua Tanggal'} |
                                Shift: Semua Shift | Kasir: {cashierName || 'Semua Kasir'} | Tipe Sales: Semua Tipe
                                Sales
                            </p>
                        </div>
                    </div>

                    {(reportKey === 'report-sales' ||
                        reportKey === 'report-discount' ||
                        reportKey === 'report-cancel') && (
                        <table className="w-full border-collapse border border-slate-300 text-left text-[11px]">
                            <thead>
                                <tr className="bg-[#d9dee4] text-center font-bold text-slate-800">
                                    <th rowSpan={2} className="border border-slate-300 px-2 py-2">
                                        NO
                                    </th>
                                    <th rowSpan={2} className="border border-slate-300 px-2 py-2">
                                        PAYMENT DATE
                                    </th>
                                    <th rowSpan={2} className="border border-slate-300 px-2 py-2">
                                        BILLING NO.
                                    </th>
                                    <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                        TOTAL BILLING
                                    </th>
                                    <th colSpan={2} className="border border-slate-300 px-2 py-1">
                                        DISCOUNT AFTER TAX-SERVICE
                                    </th>
                                    {showCols.compliment && (
                                        <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                            COMPLIMENT
                                        </th>
                                    )}
                                    <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                        NET SALES
                                    </th>
                                    {showCols.tax && (
                                        <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                            TAX
                                        </th>
                                    )}
                                    {showCols.service && (
                                        <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                            SERVICE
                                        </th>
                                    )}
                                    {showCols.pembulatan && (
                                        <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                            PEMBULATAN
                                        </th>
                                    )}
                                    {showCols.payment && (
                                        <th rowSpan={2} className="border border-slate-300 px-2 py-2 text-right">
                                            PAYMENT
                                        </th>
                                    )}
                                    {showCols.noteKet && (
                                        <th rowSpan={2} className="border border-slate-300 px-2 py-2">
                                            NOTE / PASIEN
                                        </th>
                                    )}
                                </tr>
                                <tr className="bg-[#d9dee4] text-center font-bold text-slate-800">
                                    <th className="border border-slate-300 px-2 py-1">ITEM</th>
                                    <th className="border border-slate-300 px-2 py-1">BILLING</th>
                                </tr>
                            </thead>
                            <tbody>
                                {filteredInvoices.map((inv, idx) => (
                                    <tr key={inv.id} className="hover:bg-sky-50/50">
                                        <td className="border border-slate-300 px-2 py-1.5 text-center tabular-nums">
                                            {(reportPage - 1) * perPage + idx + 1}
                                        </td>
                                        <td className="border border-slate-300 px-2 py-1.5 whitespace-nowrap">
                                            {formatDateId(inv.issuedAt)}
                                        </td>
                                        <td className="border border-slate-300 px-2 py-1.5 font-mono">
                                            {inv.invoiceNumber}
                                        </td>
                                        <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                            {fmtNum(inv.grandTotal)}
                                        </td>
                                        <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                            0
                                        </td>
                                        <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                            {fmtNum(inv.discountTotal)}
                                        </td>
                                        {showCols.compliment && (
                                            <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                                0
                                            </td>
                                        )}
                                        <td className="border border-slate-300 px-2 py-1.5 text-right font-semibold tabular-nums">
                                            {fmtNum(inv.grandTotal - inv.discountTotal)}
                                        </td>
                                        {showCols.tax && (
                                            <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                                {fmtNum(inv.taxTotal)}
                                            </td>
                                        )}
                                        {showCols.service && (
                                            <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                                0
                                            </td>
                                        )}
                                        {showCols.pembulatan && (
                                            <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                                0
                                            </td>
                                        )}
                                        {showCols.payment && (
                                            <td className="border border-slate-300 px-2 py-1.5 text-right tabular-nums">
                                                {fmtNum(inv.paidAmount)}
                                            </td>
                                        )}
                                        {showCols.noteKet && (
                                            <td className="border border-slate-300 px-2 py-1.5">
                                                {inv.patientName}
                                                {/* The printed discount report is what gets signed and filed, so
                                                    the reason has to be on paper, not only on screen. */}
                                                {reportKey === 'report-discount' && inv.discountReason && (
                                                    <span className="mt-0.5 block text-[10px] leading-tight text-amber-700">
                                                        {inv.discountReason}
                                                    </span>
                                                )}
                                            </td>
                                        )}
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}

                    {(reportKey === 'report-recap' || reportKey === 'report-ssr') && (
                        <div className="space-y-4">
                            <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                                <div className="rounded border border-slate-300 bg-slate-50 p-3">
                                    <p className="text-[11px] text-slate-500">Total Tagihan (Billing)</p>
                                    <p className="text-base font-bold tabular-nums">
                                        <Money amount={totalGrand} />
                                    </p>
                                </div>
                                <div className="rounded border border-slate-300 bg-slate-50 p-3">
                                    <p className="text-[11px] text-slate-500">Total Penerimaan (Paid)</p>
                                    <p className="text-base font-bold text-emerald-700 tabular-nums">
                                        <Money amount={totalPaid} />
                                    </p>
                                </div>
                                <div className="rounded border border-slate-300 bg-slate-50 p-3">
                                    <p className="text-[11px] text-slate-500">Jumlah Invoice</p>
                                    <p className="text-base font-bold tabular-nums">{filteredInvoices.length}</p>
                                </div>
                            </div>

                            <table className="w-full border-collapse border border-slate-300 text-left text-[11px]">
                                <thead>
                                    <tr className="bg-[#d9dee4] font-bold text-slate-800">
                                        <th className="border border-slate-300 px-3 py-2">Metode Pembayaran</th>
                                        <th className="border border-slate-300 px-3 py-2 text-right">
                                            Jumlah Transaksi
                                        </th>
                                        <th className="border border-slate-300 px-3 py-2 text-right">Total Nominal</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {methodRecap.map((m) => (
                                        <tr key={m.paymentMethod === 'reward' ? 'Saldo Anggota' : m.paymentMethod}>
                                            <td className="border border-slate-300 px-3 py-2 font-semibold uppercase">
                                                {m.paymentMethod === 'reward' ? 'Saldo Anggota' : m.paymentMethod}
                                            </td>
                                            <td className="border border-slate-300 px-3 py-2 text-right tabular-nums">
                                                {m.txCount}
                                            </td>
                                            <td className="border border-slate-300 px-3 py-2 text-right font-bold tabular-nums">
                                                <Money amount={m.totalAmount} />
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}

                    {reportKey === 'report-product' && (
                        <table className="w-full border-collapse border border-slate-300 text-left text-[11px]">
                            <thead>
                                <tr className="bg-[#d9dee4] font-bold text-slate-800">
                                    <th className="border border-slate-300 px-3 py-2">Produk / Layanan</th>
                                    <th className="border border-slate-300 px-3 py-2">Kategori</th>
                                    <th className="border border-slate-300 px-3 py-2 text-right">Total Qty</th>
                                    <th className="border border-slate-300 px-3 py-2 text-right">Total Penjualan</th>
                                </tr>
                            </thead>
                            <tbody>
                                {productSales.map((p) => (
                                    <tr key={`${p.description}-${p.itemType}`}>
                                        <td className="border border-slate-300 px-3 py-2 font-medium">
                                            {p.description}
                                        </td>
                                        <td className="border border-slate-300 px-3 py-2 uppercase">{p.itemType}</td>
                                        <td className="border border-slate-300 px-3 py-2 text-right tabular-nums">
                                            {p.totalQty}
                                        </td>
                                        <td className="border border-slate-300 px-3 py-2 text-right font-semibold tabular-nums">
                                            <Money amount={p.totalAmount} />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}

                    {reportKey === 'report-commission' && (
                        <table className="w-full border-collapse border border-slate-300 text-left text-[11px]">
                            <thead>
                                <tr className="bg-[#d9dee4] font-bold text-slate-800">
                                    <th className="border border-slate-300 px-3 py-2">No. Bill</th>
                                    <th className="border border-slate-300 px-3 py-2">Karyawan Perekomendasi</th>
                                    <th className="border border-slate-300 px-3 py-2">Pelanggan</th>
                                    <th className="border border-slate-300 px-3 py-2 text-right">Nilai Penjualan</th>
                                    <th className="border border-slate-300 px-3 py-2">Status</th>
                                </tr>
                            </thead>
                            <tbody>
                                {commissions.map((c) => (
                                    <tr key={c.billNumber}>
                                        <td className="border border-slate-300 px-3 py-2 font-mono">{c.billNumber}</td>
                                        <td className="border border-slate-300 px-3 py-2 font-semibold">
                                            {c.recommenderName}
                                        </td>
                                        <td className="border border-slate-300 px-3 py-2">{c.customerName}</td>
                                        <td className="border border-slate-300 px-3 py-2 text-right font-semibold tabular-nums">
                                            <Money amount={c.grandTotal} />
                                        </td>
                                        <td className="border border-slate-300 px-3 py-2">{c.handoverStatus}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}

                    {reportKey === 'report-commission-recap' && (
                        <table className="w-full border-collapse border border-slate-300 text-left text-[11px]">
                            <thead>
                                <tr className="bg-[#d9dee4] font-bold text-slate-800">
                                    <th className="border border-slate-300 px-3 py-2">Karyawan Perekomendasi</th>
                                    <th className="border border-slate-300 px-3 py-2 text-right">Jumlah Transaksi</th>
                                    <th className="border border-slate-300 px-3 py-2 text-right">
                                        Total Omzet Rekomendasi
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {commissionRecap.map((r) => (
                                    <tr key={r.recommenderName}>
                                        <td className="border border-slate-300 px-3 py-2 font-semibold">
                                            {r.recommenderName}
                                        </td>
                                        <td className="border border-slate-300 px-3 py-2 text-right tabular-nums">
                                            {r.count}
                                        </td>
                                        <td className="border border-slate-300 px-3 py-2 text-right font-bold tabular-nums">
                                            <Money amount={r.total} />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}
                </div>

                {(reportKey === 'report-sales' || reportKey === 'report-discount' || reportKey === 'report-cancel') && (
                    <div className="shrink-0 flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 bg-slate-50 px-4 py-2 text-[11px] text-slate-600">
                        <div className="flex items-center gap-2">
                            <span>
                                {orderDir === 'asc' ? 'Halaman Terakhir · ' : `Halaman ${reportPage} · `}
                                Est.{' '}
                                <strong>
                                    {formatNumber(remoteData?.estimatedTotal ?? filteredInvoices.length)}
                                </strong>{' '}
                                transaksi
                            </span>
                            <select
                                aria-label="Limit per halaman"
                                value={perPage}
                                onChange={(e) => {
                                    const nextLimit = Number(e.target.value) || 25;
                                    void fetchReportPage(1, nextLimit, appliedRange, orderDir);
                                }}
                                className="h-7 rounded border border-slate-300 bg-white px-1.5 text-[11px]"
                            >
                                <option value={25}>25 / hal</option>
                                <option value={50}>50 / hal</option>
                                <option value={100}>100 / hal</option>
                                <option value={1000}>All (1.000 terbaru)</option>
                            </select>
                        </div>
                        <div className="flex items-center gap-1.5">
                            <button
                                type="button"
                                disabled={isLoadingPage || (reportPage <= 1 && orderDir === 'desc')}
                                onClick={() => void fetchReportPage(1, perPage, appliedRange, 'desc')}
                                className="h-7 rounded border border-slate-300 bg-white px-2.5 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                « First
                            </button>
                            <button
                                type="button"
                                disabled={isLoadingPage || reportPage <= 1}
                                onClick={() => void fetchReportPage(reportPage - 1, perPage, appliedRange, orderDir)}
                                className="h-7 rounded border border-slate-300 bg-white px-2.5 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                ‹ Prev
                            </button>
                            <button
                                type="button"
                                disabled={isLoadingPage || !(remoteData?.hasMore ?? false)}
                                onClick={() => void fetchReportPage(reportPage + 1, perPage, appliedRange, orderDir)}
                                className="h-7 rounded border border-slate-300 bg-white px-2.5 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Next ›
                            </button>
                            <button
                                type="button"
                                disabled={isLoadingPage || (orderDir === 'asc' && reportPage === 1)}
                                onClick={() => void fetchReportPage(1, perPage, appliedRange, 'asc')}
                                className="h-7 rounded border border-slate-300 bg-white px-2.5 font-semibold hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Last »
                            </button>
                        </div>
                    </div>
                )}
            </div>
        </div>
    );
}
