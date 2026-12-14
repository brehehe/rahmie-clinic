import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';

interface MethodTotals {
    method: string;
    received: number;
    refunded: number;
    topups: number;
    paymentCount: number;
    moneyMovement: boolean;
}

interface ShiftReport {
    id: string;
    cashierName: string;
    status: string;
    openedAt: string;
    closedAt: string | null;
    openingCash: number;
    expectedCash: number;
    actualCash: number | null;
    varianceAmount: number | null;
    varianceReason: string | null;
    methods: MethodTotals[];
}

interface DailyCashierReport {
    date: string;
    methods: MethodTotals[];
    shifts: ShiftReport[];
}

const methods = {
    cash: 'Tunai',
    qris: 'QRIS',
    transfer: 'Transfer bank',
    card: 'Kartu / EDC',
    deposit: 'Pemakaian deposit',
    reward: 'Pemakaian saldo anggota',
};

function MethodTable({ rows }: { rows: MethodTotals[] }) {
    const byMethod = new Map(rows.map((row) => [row.method, row]));
    const keys = new Set([...Object.keys(methods), ...byMethod.keys()]);

    return (
        <div className="overflow-x-auto rounded-lg border border-slate-200">
            <table className="w-full min-w-[31rem] text-left text-sm">
                <thead className="bg-slate-50 text-xs text-slate-600">
                    <tr>
                        <th scope="col" className="px-3 py-2">
                            Metode
                        </th>
                        <th scope="col" className="px-3 py-2 text-right">
                            Pembayaran
                        </th>
                        <th scope="col" className="px-3 py-2 text-right">
                            Diterima
                        </th>
                        <th scope="col" className="px-3 py-2 text-right">
                            Top-up deposit
                        </th>
                        <th scope="col" className="px-3 py-2 text-right">
                            Refund
                        </th>
                    </tr>
                </thead>
                <tbody className="divide-y divide-slate-100 tabular-nums">
                    {Array.from(keys, (method) => {
                        const row = byMethod.get(method);
                        return (
                            <tr key={method}>
                                <th scope="row" className="px-3 py-2 font-medium">
                                    {methods[method as keyof typeof methods] ?? method}
                                </th>
                                <td className="px-3 py-2 text-right">{row?.paymentCount ?? 0}</td>
                                <td className="px-3 py-2 text-right whitespace-nowrap">
                                    <Money amount={row?.received ?? 0} />
                                </td>
                                <td className="px-3 py-2 text-right whitespace-nowrap">
                                    <Money amount={row?.topups ?? 0} />
                                </td>
                                <td className="px-3 py-2 text-right whitespace-nowrap">
                                    <Money amount={row?.refunded ?? 0} />
                                </td>
                            </tr>
                        );
                    })}
                </tbody>
            </table>
        </div>
    );
}

export function DailyCashierReportPanel() {
    const [date, setDate] = useState('');
    const [report, setReport] = useState<DailyCashierReport | null>(null);
    const [loading, setLoading] = useState(true);
    const [failed, setFailed] = useState(false);
    const [revision, setRevision] = useState(0);

    useEffect(() => router.on('success', () => setRevision((current) => current + 1)), []);
    useEffect(() => {
        const controller = new AbortController();
        const params = new URLSearchParams(date ? { date } : {});
        setLoading(true);
        setFailed(false);
        fetch(`/pos/reports/daily?${params}`, {
            signal: controller.signal,
            headers: { Accept: 'application/json' },
            cache: 'no-store',
        })
            .then(async (response) => {
                if (!response.ok) throw new Error('Laporan tidak tersedia');
                const data: DailyCashierReport = await response.json();
                if (!controller.signal.aborted) setReport(data);
            })
            .catch(() => {
                if (!controller.signal.aborted) setFailed(true);
            })
            .finally(() => {
                if (!controller.signal.aborted) setLoading(false);
            });
        return () => controller.abort();
    }, [date, revision]);

    const money = report?.methods.filter((row) => row.moneyMovement) ?? [];
    const received = money.reduce((amount, row) => amount + row.received, 0);
    const refunded = money.reduce((amount, row) => amount + row.refunded, 0);

    const printDailyReport = () => {
        const sheetEl = document.getElementById('daily-cashier-report-printable');
        if (!sheetEl || !report) return;

        const clone = sheetEl.cloneNode(true) as HTMLElement;
        clone.querySelectorAll('details').forEach((el) => {
            el.setAttribute('open', '');
        });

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

        doc.open();
        doc.write(`<!doctype html>
<html>
<head>
<meta charset="utf-8" />
<title>Laporan Harian Kasir - ${report.date}</title>
<style>
  @page { size: A4 portrait; margin: 12mm; }
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; color: #0f172a; margin: 0; font-size: 11px; }
  h1 { font-size: 16px; margin: 0 0 2px 0; }
  .meta { color: #475569; font-size: 11px; margin-bottom: 12px; }
  h4 { font-size: 12px; margin: 14px 0 6px 0; }
  dl { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; margin: 0 0 12px 0; padding: 8px; background: #f8fafc; border: 1px solid #cbd5e1; border-radius: 6px; }
  details dl { grid-template-columns: repeat(4, 1fr); margin-top: 8px; }
  dt { font-size: 10px; color: #475569; }
  dd { margin: 2px 0 0 0; font-size: 12px; font-weight: 700; }
  table { width: 100%; border-collapse: collapse; margin-top: 4px; }
  th, td { border: 1px solid #cbd5e1; padding: 5px 7px; text-align: left; }
  thead th { background: #f1f5f9; font-size: 10px; }
  .text-right { text-align: right; }
  details { border: 1px solid #cbd5e1; border-radius: 6px; padding: 8px; margin-top: 8px; }
  summary { font-weight: 600; list-style: none; margin-bottom: 6px; }
  p { margin: 4px 0; color: #475569; font-size: 10px; }
</style>
</head>
<body>
  <h1>Laporan Harian Kasir — Rahmie Clinic</h1>
  <div class="meta">Tanggal transaksi (WIB): ${report.date}</div>
  ${clone.innerHTML}
</body>
</html>`);
        doc.close();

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

    return (
        <section className="flex min-h-0 flex-1 flex-col bg-white text-slate-900">
            <div className="flex flex-wrap items-end justify-between gap-3 border-b border-slate-200 px-4 py-3 sm:px-5">
                <h3 className="text-lg font-semibold">Laporan Harian Kasir</h3>
                <div className="flex flex-wrap items-end gap-2">
                    <label className="grid gap-1 text-xs font-medium text-slate-700">
                        Tanggal transaksi (WIB)
                        <input
                            type="date"
                            value={date || report?.date || ''}
                            onChange={(event) => setDate(event.target.value)}
                            className="min-h-9 rounded-md border border-slate-300 px-2 text-sm"
                        />
                    </label>
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={loading}
                        onClick={() => setRevision((current) => current + 1)}
                    >
                        Muat ulang
                    </Button>
                    <Button type="button" size="sm" disabled={loading || failed || !report} onClick={printDailyReport}>
                        <Icon name="file-text" size={14} />
                        Cetak
                    </Button>
                </div>
            </div>
            <div
                id="daily-cashier-report-printable"
                className="min-h-0 flex-1 space-y-5 overflow-auto p-4 sm:p-5"
                aria-busy={loading}
            >
                {loading ? (
                    <p role="status" className="text-sm text-slate-600">
                        Memuat laporan…
                    </p>
                ) : failed || !report ? (
                    <p role="alert" className="text-sm text-red-700">
                        Laporan gagal dimuat. Klik Muat ulang untuk mencoba lagi.
                    </p>
                ) : (
                    <>
                        <dl className="grid gap-2 rounded-lg bg-slate-50 p-3 sm:grid-cols-3">
                            <div>
                                <dt className="text-xs text-slate-600">Uang masuk</dt>
                                <dd className="text-base font-semibold">
                                    <Money amount={received} />
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs text-slate-600">Uang dikembalikan</dt>
                                <dd className="text-base font-semibold">
                                    <Money amount={refunded} />
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs text-slate-600">Penerimaan bersih</dt>
                                <dd className="text-base font-semibold text-teal-800">
                                    <Money amount={received - refunded} />
                                </dd>
                            </div>
                        </dl>
                        <div className="space-y-2">
                            <h4 className="text-sm font-semibold">Rincian metode pembayaran</h4>
                            <MethodTable rows={report.methods} />
                            <p className="text-xs text-slate-600">
                                Top-up termasuk dalam nilai diterima. Pemakaian deposit dan saldo anggota tercatat
                                sebagai pelunasan dari saldo.
                            </p>
                        </div>
                        <div className="space-y-2">
                            <h4 className="text-sm font-semibold">Buka dan tutup shift</h4>
                            {report.shifts.length === 0 ? (
                                <p className="text-sm text-slate-600">Belum ada shift pada tanggal ini.</p>
                            ) : (
                                <>
                                    <p className="text-xs text-slate-600">
                                        Rincian tiap shift mencakup seluruh durasi shift, termasuk saat melewati tengah
                                        malam.
                                    </p>
                                    {report.shifts.map((shift) => (
                                        <details key={shift.id} className="rounded-lg border border-slate-200">
                                            <summary className="cursor-pointer px-3 py-3 text-sm">
                                                <span className="ml-1 font-semibold">{shift.cashierName}</span>
                                                <span className="mx-2">
                                                    <StatusBadge
                                                        label={shift.status === 'open' ? 'Terbuka' : 'Ditutup'}
                                                        tone={shift.status === 'open' ? 'primary' : 'neutral'}
                                                    />
                                                </span>
                                                <span className="text-xs text-slate-600">
                                                    Buka {shift.openedAt}
                                                    {shift.closedAt && ` · Tutup ${shift.closedAt}`}
                                                </span>
                                            </summary>
                                            <div className="space-y-3 border-t border-slate-100 px-3 py-3">
                                                <dl className="grid grid-cols-2 gap-2 text-sm sm:grid-cols-4">
                                                    {(
                                                        [
                                                            ['Modal awal', shift.openingCash],
                                                            ['Kas seharusnya', shift.expectedCash],
                                                            ['Kas fisik', shift.actualCash],
                                                            ['Selisih kas', shift.varianceAmount],
                                                        ] as const
                                                    ).map(([label, amount]) => (
                                                        <div key={label}>
                                                            <dt className="text-xs text-slate-600">{label}</dt>
                                                            <dd className="font-semibold">
                                                                {amount === null ? '—' : <Money amount={amount} />}
                                                            </dd>
                                                        </div>
                                                    ))}
                                                </dl>
                                                {shift.varianceReason && (
                                                    <p className="text-xs text-slate-700">{shift.varianceReason}</p>
                                                )}
                                                <MethodTable rows={shift.methods} />
                                            </div>
                                        </details>
                                    ))}
                                </>
                            )}
                        </div>
                    </>
                )}
            </div>
        </section>
    );
}
