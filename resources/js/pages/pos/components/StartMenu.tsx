import { Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Icon, type IconName } from '@/components/ui/icon';
import type { PosWindowKey } from '../types';

interface StartMenuProps {
    open: boolean;
    cashierName: string;
    branchName: string;
    onClose: () => void;
    onOpenWindow: (key: PosWindowKey) => void;
    onOpenShift: () => void;
    onCloseShift: () => void;
    onShowDesktop: () => void;
}

type CategoryKey = 'master-app' | 'master-pos' | 'cashier' | 'reports';
type ReportGroupKey = 'billing' | 'product' | 'komisi';

const CATEGORIES: Array<{ key: CategoryKey; label: string; icon: IconName }> = [
    { key: 'master-app', label: '1. Master Aplikasi', icon: 'settings' },
    { key: 'master-pos', label: '2. Master POS', icon: 'package' },
    { key: 'cashier', label: '3. Cashier', icon: 'credit-card' },
    { key: 'reports', label: '6. Reports', icon: 'bar-chart' },
];

export function StartMenu({
    open,
    cashierName,
    branchName,
    onClose,
    onOpenWindow,
    onOpenShift,
    onCloseShift,
    onShowDesktop,
}: StartMenuProps) {
    const [activeCategory, setActiveCategory] = useState<CategoryKey | null>(null);
    const [activeReportGroup, setActiveReportGroup] = useState<ReportGroupKey | null>(null);

    useEffect(() => {
        if (!open) {
            setActiveCategory(null);
            setActiveReportGroup(null);
        }
    }, [open]);

    if (!open) return null;

    const triggerWindow = (key: PosWindowKey) => {
        onOpenWindow(key);
        onClose();
    };

    return (
        <>
            <div className="fixed inset-0 z-40" onClick={onClose} />
            <div className="fixed bottom-10 left-1 z-50 flex w-[500px] max-w-[96vw] flex-col overflow-visible rounded-t-[6px] border border-[#12558e] bg-white shadow-[0_14px_34px_rgba(0,0,0,0.45)] ring-1 ring-inset ring-white/50">
                {/* Classic Windows Aero Top User Header */}
                <div
                    style={{
                        background: 'linear-gradient(to bottom, #4ea6ea 0%, #267ec6 48%, #1668b0 52%, #2178c2 100%)',
                    }}
                    className="flex items-center justify-between rounded-t-[5px] border-b border-[#115086] px-3.5 py-2.5 text-white"
                >
                    <div className="flex items-center gap-2.5">
                        <div className="flex h-8 w-8 items-center justify-center rounded-[4px] border border-white/60 bg-gradient-to-b from-white/35 to-white/10 text-xs font-bold shadow-sm">
                            {cashierName.slice(0, 1).toUpperCase()}
                        </div>
                        <div>
                            <p className="text-sm font-bold leading-tight drop-shadow-[0_1px_1px_rgba(0,0,0,0.45)]">
                                {cashierName}
                            </p>
                            <p className="text-[11px] text-white/90">{branchName}</p>
                        </div>
                    </div>
                </div>

                {/* Main Split Body */}
                <div className="relative flex min-h-[290px] bg-white text-[13px] text-slate-800">
                    {/* Left Menu Categories + Flyout Wrapper */}
                    <div
                        className="w-[56%] border-r border-[#cbd5e1] bg-white py-1.5"
                        onMouseLeave={() => {
                            setActiveCategory(null);
                            setActiveReportGroup(null);
                        }}
                    >
                        {CATEGORIES.map((cat) => {
                            const isSelected = activeCategory === cat.key;
                            return (
                                <button
                                    key={cat.key}
                                    type="button"
                                    onMouseEnter={() => {
                                        setActiveCategory(cat.key);
                                        if (cat.key !== 'reports') setActiveReportGroup(null);
                                    }}
                                    onClick={() => setActiveCategory((prev) => (prev === cat.key ? null : cat.key))}
                                    className={`mx-1 flex w-[calc(100%-8px)] items-center justify-between rounded-[3px] border px-2.5 py-2 text-left transition-colors ${
                                        isSelected
                                            ? 'border-[#9ec6e8] bg-gradient-to-b from-[#eef6fd] to-[#d9ecfb] font-semibold text-[#0d5fa6]'
                                            : 'border-transparent hover:border-[#cbe2f5] hover:bg-[#f2f8fe]'
                                    }`}
                                >
                                    <span className="flex items-center gap-2.5">
                                        <span className="flex h-6 w-6 items-center justify-center rounded-[3px] border border-slate-200 bg-slate-50 text-[#1778c2]">
                                            <Icon name={cat.icon} size={14} />
                                        </span>
                                        <span>{cat.label}</span>
                                    </span>
                                    <Icon name="chevron-right" size={12} className="text-slate-400" />
                                </button>
                            );
                        })}

                        {/* Flyout Submenu Level 2 (only visible when hovering/selecting a category) */}
                        {activeCategory && (
                            <div
                                className="absolute left-[56%] z-50 w-[235px] rounded-[3px] border border-[#2b7ec1] bg-white py-1 shadow-[0_8px_22px_rgba(0,0,0,0.25)]"
                                style={{
                                    top:
                                        activeCategory === 'master-app'
                                            ? '6px'
                                            : activeCategory === 'master-pos'
                                              ? '46px'
                                              : activeCategory === 'cashier'
                                                ? '86px'
                                                : '126px',
                                }}
                            >
                                {activeCategory === 'master-app' && (
                                    <button
                                        type="button"
                                        onClick={() => triggerWindow('printer-manager')}
                                        className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                    >
                                        <Icon name="file-text" size={13} className="text-[#1778c2]" />
                                        <span>Printer Manager</span>
                                    </button>
                                )}

                                {activeCategory === 'master-pos' && (
                                    <button
                                        type="button"
                                        onClick={() => triggerWindow('master-pos')}
                                        className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                    >
                                        <Icon name="tag" size={13} className="text-[#1778c2]" />
                                        <span>Daftar Harga Produk &amp; Treatment</span>
                                    </button>
                                )}

                                {activeCategory === 'cashier' && (
                                    <>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                onOpenShift();
                                                onClose();
                                            }}
                                            className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                        >
                                            <Icon name="check-circle" size={13} className="text-emerald-600" />
                                            <span>Open Cashier (Shift)</span>
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                onCloseShift();
                                                onClose();
                                            }}
                                            className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                        >
                                            <Icon name="lock" size={13} className="text-rose-600" />
                                            <span>Close Cashier (Shift)</span>
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => triggerWindow('shift-list')}
                                            className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                        >
                                            <Icon name="clipboard-check" size={13} className="text-[#1778c2]" />
                                            <span>List Open Close Cashier</span>
                                        </button>
                                        <div className="my-1 border-t border-slate-200" />
                                        <button
                                            type="button"
                                            onClick={() => triggerWindow('cashier')}
                                            className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs font-semibold text-[#0d5fa6] hover:bg-[#e3f0fb]"
                                        >
                                            <Icon name="credit-card" size={13} className="text-[#1778c2]" />
                                            <span>Cashier</span>
                                        </button>
                                    </>
                                )}

                                {activeCategory === 'reports' && (
                                    <div className="relative">
                                        <button
                                            type="button"
                                            onClick={() => triggerWindow('daily-report')}
                                            className="mx-1 flex w-[calc(100%-8px)] items-center gap-2 rounded-[2px] px-2.5 py-1.5 text-left text-xs hover:bg-slate-100"
                                        >
                                            <Icon name="bar-chart" size={13} className="text-[#1778c2]" />
                                            Laporan Harian Kasir
                                        </button>
                                        {[
                                            { key: 'billing' as const, label: 'Sales (Billing)' },
                                            { key: 'product' as const, label: 'Sales (Product)' },
                                            { key: 'komisi' as const, label: 'Sales (Komisi)' },
                                        ].map((rg) => (
                                            <button
                                                key={rg.key}
                                                type="button"
                                                onMouseEnter={() => setActiveReportGroup(rg.key)}
                                                onClick={() => setActiveReportGroup(rg.key)}
                                                className={`mx-1 flex w-[calc(100%-8px)] items-center justify-between rounded-[2px] px-2.5 py-1.5 text-left text-xs ${
                                                    activeReportGroup === rg.key
                                                        ? 'bg-[#e3f0fb] font-semibold text-[#0d5fa6]'
                                                        : 'hover:bg-slate-100'
                                                }`}
                                            >
                                                <span className="flex items-center gap-2">
                                                    <Icon name="bar-chart" size={13} className="text-[#1778c2]" />
                                                    <span>{rg.label}</span>
                                                </span>
                                                <Icon name="chevron-right" size={11} className="text-slate-400" />
                                            </button>
                                        ))}

                                        {/* Level 3 Flyout for Reports */}
                                        {activeReportGroup && (
                                            <div className="absolute top-0 left-full w-[215px] rounded-[3px] border border-[#2b7ec1] bg-white py-1 shadow-[0_8px_22px_rgba(0,0,0,0.25)]">
                                                {activeReportGroup === 'billing' && (
                                                    <>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-sales')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Sales Report
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-recap')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Sales Report (Recap)
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-discount')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Sales By Discount
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-ssr')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Sales Summary Report (SSR)
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-cancel')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Cancel Billing Report
                                                        </button>
                                                    </>
                                                )}
                                                {activeReportGroup === 'product' && (
                                                    <button
                                                        type="button"
                                                        onClick={() => triggerWindow('report-product')}
                                                        className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                    >
                                                        Product Sales Report
                                                    </button>
                                                )}
                                                {activeReportGroup === 'komisi' && (
                                                    <>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-commission')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Komisi
                                                        </button>
                                                        <button
                                                            type="button"
                                                            onClick={() => triggerWindow('report-commission-recap')}
                                                            className="block w-full px-3 py-1.5 text-left text-xs hover:bg-[#e3f0fb] hover:text-[#0d5fa6]"
                                                        >
                                                            Komisi (Recap)
                                                        </button>
                                                    </>
                                                )}
                                            </div>
                                        )}
                                    </div>
                                )}
                            </div>
                        )}
                    </div>

                    {/* Right Utility Shortcuts (Classic Windows Cool-Gray Pane) */}
                    <div
                        onMouseEnter={() => {
                            setActiveCategory(null);
                            setActiveReportGroup(null);
                        }}
                        style={{
                            background: 'linear-gradient(to bottom, #eff4fa 0%, #dee6f0 100%)',
                        }}
                        className="flex w-[44%] flex-col gap-2 p-2.5"
                    >
                        <button
                            type="button"
                            onClick={() => {
                                onShowDesktop();
                                onClose();
                            }}
                            style={{
                                background: 'linear-gradient(to bottom, #ffffff 0%, #f1f5f9 55%, #e2e8f0 100%)',
                            }}
                            className="flex items-center gap-2 rounded-[3px] border border-[#b4c1d0] px-3 py-2 text-left text-xs font-semibold text-slate-700 shadow-xs hover:border-[#7da2ce]"
                        >
                            <Icon name="home" size={14} className="text-[#1778c2]" />
                            <span>Desktop Shortcuts</span>
                        </button>

                        <Link
                            href="/pharmacy/handovers"
                            style={{
                                background: 'linear-gradient(to bottom, #ffffff 0%, #f1f5f9 55%, #e2e8f0 100%)',
                            }}
                            className="flex items-center gap-2 rounded-[3px] border border-[#b4c1d0] px-3 py-2 text-left text-xs font-semibold text-slate-700 shadow-xs hover:border-[#7da2ce]"
                        >
                            <Icon name="pill" size={14} className="text-[#1778c2]" />
                            <span>Serah Terima Apotek</span>
                        </Link>

                        <Link
                            href="/dashboard"
                            style={{
                                background: 'linear-gradient(to bottom, #ffffff 0%, #f1f5f9 55%, #e2e8f0 100%)',
                            }}
                            className="flex items-center gap-2 rounded-[3px] border border-[#b4c1d0] px-3 py-2 text-left text-xs font-semibold text-slate-700 shadow-xs hover:border-[#7da2ce]"
                        >
                            <Icon name="building" size={14} className="text-[#1778c2]" />
                            <span>Kembali ke Dashboard</span>
                        </Link>

                        <div className="mt-auto border-t border-[#c4cfdd] pt-2">
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                style={{
                                    background: 'linear-gradient(to bottom, #ffffff 0%, #f1f5f9 55%, #e2e8f0 100%)',
                                }}
                                className="flex w-full items-center gap-2 rounded-[3px] border border-[#b4c1d0] px-3 py-2 text-left text-xs font-semibold text-rose-700 shadow-xs hover:border-rose-300"
                            >
                                <Icon name="log-out" size={14} className="text-rose-600" />
                                <span>Logout</span>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </>
    );
}
