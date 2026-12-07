import { useState } from 'react';
import { formatDateId, formatNumber } from '@/lib/formatters';

export interface FinanceChartPoint {
    date: string;
    income: number;
    expense: number;
    net: number;
}

export interface PaymentMethodBreakdown {
    paymentMethod: string;
    txCount: number;
    totalAmount: number;
}

export interface TransactionChartPoint {
    date: string;
    txCount: number;
    grandTotal: number;
    paidAmount: number;
}

function formatCompactRp(value: number): string {
    const abs = Math.abs(value);
    if (abs >= 1_000_000_000) return `${(value / 1_000_000_000).toFixed(1)}M`;
    if (abs >= 1_000_000) return `${(value / 1_000_000).toFixed(1)}Jt`;
    if (abs >= 1_000) return `${(value / 1_000).toFixed(0)}Rb`;
    return String(Math.round(value));
}

export function CashflowTrendChart({ data }: { data: FinanceChartPoint[] }) {
    const [hoverIdx, setHoverIdx] = useState<number | null>(null);
    const maxVal = Math.max(1, ...data.flatMap((d) => [d.income, d.expense]));
    const active = hoverIdx !== null ? data[hoverIdx] : null;

    return (
        <div className="rounded-xl border border-slate-200 bg-white p-4">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h3 className="text-sm font-semibold text-slate-900">Tren Arus Kas Harian</h3>
                    <p className="text-xs text-slate-500">Perbandingan pemasukan dan pengeluaran operasional</p>
                </div>
                <div className="flex items-center gap-4 text-xs">
                    <span className="flex items-center gap-1.5 text-slate-600">
                        <span className="h-2.5 w-2.5 rounded-sm bg-teal-600" />
                        Pemasukan
                    </span>
                    <span className="flex items-center gap-1.5 text-slate-600">
                        <span className="h-2.5 w-2.5 rounded-sm bg-rose-500" />
                        Pengeluaran
                    </span>
                </div>
            </div>

            {data.length === 0 ? (
                <div className="flex h-44 items-center justify-center text-xs text-slate-400">
                    Belum ada data tren arus kas pada periode ini.
                </div>
            ) : (
                <>
                    <div className="relative flex h-44 items-end gap-1.5 overflow-x-auto pb-5 pt-2">
                        {data.map((pt, idx) => {
                            const incPct = Math.max(pt.income > 0 ? 4 : 0, (pt.income / maxVal) * 100);
                            const expPct = Math.max(pt.expense > 0 ? 4 : 0, (pt.expense / maxVal) * 100);
                            return (
                                <div
                                    key={pt.date}
                                    onMouseEnter={() => setHoverIdx(idx)}
                                    onMouseLeave={() => setHoverIdx(null)}
                                    className={`group relative flex h-full min-w-6 flex-1 cursor-pointer flex-col items-center justify-end rounded-md px-0.5 transition ${
                                        hoverIdx === idx ? 'bg-slate-50' : ''
                                    }`}
                                >
                                    <div className="flex h-full w-full items-end justify-center gap-0.5">
                                        <div
                                            style={{ height: `${incPct}%` }}
                                            className="w-2.5 rounded-t bg-teal-600 transition-all group-hover:bg-teal-500"
                                        />
                                        <div
                                            style={{ height: `${expPct}%` }}
                                            className="w-2.5 rounded-t bg-rose-500 transition-all group-hover:bg-rose-400"
                                        />
                                    </div>
                                    <span className="mt-1.5 text-[10px] text-slate-400">{pt.date.slice(5)}</span>
                                </div>
                            );
                        })}
                    </div>

                    <div className="mt-1 flex min-h-6 flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-2 text-xs text-slate-600">
                        {active ? (
                            <>
                                <span className="font-medium text-slate-800">{formatDateId(active.date)}</span>
                                <div className="flex flex-wrap gap-3">
                                    <span>
                                        Masuk:{' '}
                                        <strong className="text-teal-700">Rp {formatNumber(active.income)}</strong>
                                    </span>
                                    <span>
                                        Keluar:{' '}
                                        <strong className="text-rose-600">Rp {formatNumber(active.expense)}</strong>
                                    </span>
                                    <span>
                                        Net: <strong className="text-slate-900">Rp {formatNumber(active.net)}</strong>
                                    </span>
                                </div>
                            </>
                        ) : (
                            <>
                                <span>Arahkan kursor ke grafik untuk melihat detail harian</span>
                                <span className="text-slate-400">Skala maks: Rp {formatCompactRp(maxVal)}</span>
                            </>
                        )}
                    </div>
                </>
            )}
        </div>
    );
}

export function PaymentMethodBreakdownCard({ items }: { items: PaymentMethodBreakdown[] }) {
    const total = items.reduce((sum, item) => sum + item.totalAmount, 0);

    return (
        <div className="rounded-xl border border-slate-200 bg-white p-4">
            <h3 className="text-sm font-semibold text-slate-900">Rincian Metode Pembayaran</h3>
            <p className="mb-3 text-xs text-slate-500">Kontribusi pembayaran kasir &amp; invoice lunas</p>

            {items.length === 0 ? (
                <div className="flex h-44 items-center justify-center text-xs text-slate-400">
                    Belum ada pembayaran pada periode ini.
                </div>
            ) : (
                <div className="space-y-3">
                    {items.map((item) => {
                        const pct = total > 0 ? Math.round((item.totalAmount / total) * 1000) / 10 : 0;
                        return (
                            <div key={item.paymentMethod}>
                                <div className="mb-1 flex items-center justify-between text-xs">
                                    <span className="font-semibold text-slate-800">
                                        {item.paymentMethod || 'LAINNYA'}{' '}
                                        <span className="font-normal text-slate-400">
                                            ({formatNumber(item.txCount)}x)
                                        </span>
                                    </span>
                                    <span className="font-medium text-slate-700">
                                        Rp {formatNumber(item.totalAmount)}{' '}
                                        <span className="text-slate-400">({pct}%)</span>
                                    </span>
                                </div>
                                <div className="h-2 w-full overflow-hidden rounded-full bg-slate-100">
                                    <div
                                        style={{ width: `${Math.min(100, pct)}%` }}
                                        className="h-full rounded-full bg-teal-600"
                                    />
                                </div>
                            </div>
                        );
                    })}
                </div>
            )}
        </div>
    );
}

export function TransactionTrendChart({ data }: { data: TransactionChartPoint[] }) {
    const [hoverIdx, setHoverIdx] = useState<number | null>(null);
    const maxVal = Math.max(1, ...data.map((d) => d.grandTotal));
    const active = hoverIdx !== null ? data[hoverIdx] : null;

    return (
        <div className="mb-5 rounded-xl border border-slate-200 bg-white p-4">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h3 className="text-sm font-semibold text-slate-900">Tren Transaksi &amp; Omzet Harian</h3>
                    <p className="text-xs text-slate-500">Total nilai tagihan vs pembayaran masuk per hari</p>
                </div>
                <div className="flex items-center gap-4 text-xs">
                    <span className="flex items-center gap-1.5 text-slate-600">
                        <span className="h-2.5 w-2.5 rounded-sm bg-slate-300" />
                        Total Tagihan
                    </span>
                    <span className="flex items-center gap-1.5 text-slate-600">
                        <span className="h-2.5 w-2.5 rounded-sm bg-teal-600" />
                        Terbayar
                    </span>
                </div>
            </div>

            {data.length === 0 ? (
                <div className="flex h-40 items-center justify-center text-xs text-slate-400">
                    Belum ada transaksi pada periode ini.
                </div>
            ) : (
                <>
                    <div className="relative flex h-40 items-end gap-1.5 overflow-x-auto pb-5 pt-2">
                        {data.map((pt, idx) => {
                            const grandPct = Math.max(pt.grandTotal > 0 ? 4 : 0, (pt.grandTotal / maxVal) * 100);
                            const paidPct = Math.max(pt.paidAmount > 0 ? 4 : 0, (pt.paidAmount / maxVal) * 100);
                            return (
                                <div
                                    key={pt.date}
                                    onMouseEnter={() => setHoverIdx(idx)}
                                    onMouseLeave={() => setHoverIdx(null)}
                                    className={`group relative flex h-full min-w-6 flex-1 cursor-pointer flex-col items-center justify-end rounded-md px-0.5 transition ${
                                        hoverIdx === idx ? 'bg-slate-50' : ''
                                    }`}
                                >
                                    <div className="flex h-full w-full items-end justify-center gap-0.5">
                                        <div
                                            style={{ height: `${grandPct}%` }}
                                            className="w-2.5 rounded-t bg-slate-300 transition-all group-hover:bg-slate-400"
                                        />
                                        <div
                                            style={{ height: `${paidPct}%` }}
                                            className="w-2.5 rounded-t bg-teal-600 transition-all group-hover:bg-teal-500"
                                        />
                                    </div>
                                    <span className="mt-1.5 text-[10px] text-slate-400">{pt.date.slice(5)}</span>
                                </div>
                            );
                        })}
                    </div>

                    <div className="mt-1 flex min-h-6 flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-2 text-xs text-slate-600">
                        {active ? (
                            <>
                                <span className="font-medium text-slate-800">
                                    {formatDateId(active.date)} ({formatNumber(active.txCount)} invoice)
                                </span>
                                <div className="flex flex-wrap gap-3">
                                    <span>
                                        Tagihan:{' '}
                                        <strong className="text-slate-900">Rp {formatNumber(active.grandTotal)}</strong>
                                    </span>
                                    <span>
                                        Terbayar:{' '}
                                        <strong className="text-teal-700">Rp {formatNumber(active.paidAmount)}</strong>
                                    </span>
                                </div>
                            </>
                        ) : (
                            <>
                                <span>Arahkan kursor ke grafik untuk melihat detail transaksi harian</span>
                                <span className="text-slate-400">Skala maks: Rp {formatCompactRp(maxVal)}</span>
                            </>
                        )}
                    </div>
                </>
            )}
        </div>
    );
}
