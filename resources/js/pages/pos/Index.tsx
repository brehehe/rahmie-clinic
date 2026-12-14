import { Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { ToastViewport } from '@/components/feedback/toast';
import { Money } from '@/components/shared/money';
import { CashierTerminalPanel } from './components/CashierTerminalPanel';
import { DailyCashierReportPanel } from './components/DailyCashierReportPanel';
import { DesktopShortcuts } from './components/DesktopShortcuts';
import { DesktopWindow } from './components/DesktopWindow';
import { MasterPosPanel, PrinterManagerPanel, ShiftListPanel } from './components/PosDesktopPanels';
import { PosReceiptModal } from './components/PosReceiptModal';
import { PosReportsPanel } from './components/PosReportsPanel';
import { CloseSessionModal, OpenSessionModal } from './components/PosSessionModals';
import { StartMenu } from './components/StartMenu';
import type { PosInvoiceRow, PosPageProps, PosWindowKey } from './types';

interface WindowInstance {
    key: PosWindowKey;
    title: string;
    minimized: boolean;
    maximized: boolean;
    zIndex: number;
}

const WINDOW_TITLES: Record<PosWindowKey, string> = {
    cashier: 'Cashier — Billing & Pembayaran POS',
    'daily-report': 'Laporan Harian Kasir',
    'shift-list': 'List Open Close Cashier',
    'printer-manager': 'Printer Manager',
    'master-pos': 'Master POS — Daftar Produk & Treatment',
    'report-sales': 'Sales Report',
    'report-recap': 'Sales Report (Recap)',
    'report-discount': 'Sales By Discount',
    'report-ssr': 'Sales Summary Report (SSR)',
    'report-cancel': 'Cancel Billing Report',
    'report-product': 'Product Sales Report',
    'report-commission': 'Komisi',
    'report-commission-recap': 'Komisi (Recap)',
};

export default function PosIndex({
    invoices,
    pagination,
    activeSession,
    sessionsHistory,
    catalogItems,
    patients,
    methodRecap,
    productSales,
    commissions,
    branchName,
    cashierName,
    filters,
    billingPolis,
}: PosPageProps) {
    const [windows, setWindows] = useState<WindowInstance[]>([]);
    const [activeWindowKey, setActiveWindowKey] = useState<PosWindowKey | null>(null);
    const [topZ, setTopZ] = useState(10);
    const [startMenuOpen, setStartMenuOpen] = useState(false);
    const [shortcutResetCount, setShortcutResetCount] = useState(0);

    const [showOpenShift, setShowOpenShift] = useState(false);
    const [showCloseShift, setShowCloseShift] = useState(false);
    const [receiptInvoice, setReceiptInvoice] = useState<PosInvoiceRow | null>(null);
    const [clock, setClock] = useState(() =>
        new Date().toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit' }),
    );

    useEffect(() => {
        const timer = setInterval(() => {
            setClock(new Date().toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit' }));
        }, 30000);
        return () => clearInterval(timer);
    }, []);

    const openOrFocusWindow = (key: PosWindowKey) => {
        const nextZ = topZ + 1;
        setTopZ(nextZ);
        setActiveWindowKey(key);
        setWindows((prev) => {
            const exists = prev.find((w) => w.key === key);
            if (exists) {
                return prev.map((w) => (w.key === key ? { ...w, minimized: false, zIndex: nextZ } : w));
            }
            return [
                ...prev,
                {
                    key,
                    title: WINDOW_TITLES[key],
                    minimized: false,
                    maximized: false,
                    zIndex: nextZ,
                },
            ];
        });
    };

    const minimizeAllToDesktop = () => {
        setWindows((prev) => prev.map((w) => ({ ...w, minimized: true })));
        setActiveWindowKey(null);
    };

    return (
        <div className="flex h-dvh w-full flex-col overflow-hidden select-none">
            <Head title="Kasir / Web POS — Rahmie Clinic" />

            <div
                className="relative min-h-0 flex-1 overflow-hidden"
                style={{
                    background: 'radial-gradient(circle at 65% 30%, #4b9ae0 0%, #2773ba 45%, #164f8a 100%)',
                }}
            >
                {/* Subtle Diagonal Aero Light Beams */}
                <svg
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-0 h-full w-full opacity-25"
                    preserveAspectRatio="none"
                    viewBox="0 0 1200 800"
                >
                    <path d="M0,780 Q520,520 1200,120 L1200,260 Q580,620 0,800 Z" fill="url(#beam1)" />
                    <path d="M180,0 Q300,360 120,800 L220,800 Q380,360 260,0 Z" fill="url(#beam2)" />
                    <defs>
                        <linearGradient id="beam1" x1="0%" y1="100%" x2="100%" y2="0%">
                            <stop offset="0%" stopColor="#ffffff" stopOpacity="0" />
                            <stop offset="50%" stopColor="#ffffff" stopOpacity="0.35" />
                            <stop offset="100%" stopColor="#ffffff" stopOpacity="0" />
                        </linearGradient>
                        <linearGradient id="beam2" x1="0%" y1="0%" x2="0%" y2="100%">
                            <stop offset="0%" stopColor="#ffffff" stopOpacity="0.2" />
                            <stop offset="100%" stopColor="#ffffff" stopOpacity="0" />
                        </linearGradient>
                    </defs>
                </svg>
                <DesktopShortcuts onOpen={openOrFocusWindow} resetCount={shortcutResetCount} />

                {/* Floating / Maximized Windows */}
                {windows
                    .filter((w) => !w.minimized)
                    .map((win, idx) => (
                        <DesktopWindow
                            key={win.key}
                            windowId={win.key}
                            title={win.title}
                            isActive={activeWindowKey === win.key}
                            isMaximized={win.maximized}
                            zIndex={win.zIndex}
                            initialOffset={{ x: 110 + idx * 28, y: 24 + idx * 24 }}
                            onFocus={() => openOrFocusWindow(win.key)}
                            onMinimize={() => {
                                setWindows((prev) =>
                                    prev.map((w) => (w.key === win.key ? { ...w, minimized: true } : w)),
                                );
                                if (activeWindowKey === win.key) setActiveWindowKey(null);
                            }}
                            onToggleMaximize={() =>
                                setWindows((prev) =>
                                    prev.map((w) => (w.key === win.key ? { ...w, maximized: !w.maximized } : w)),
                                )
                            }
                            onClose={() => {
                                setWindows((prev) => prev.filter((w) => w.key !== win.key));
                                if (activeWindowKey === win.key) setActiveWindowKey(null);
                            }}
                        >
                            {win.key === 'cashier' && (
                                <CashierTerminalPanel
                                    invoices={invoices}
                                    pagination={pagination}
                                    catalogItems={catalogItems}
                                    patients={patients}
                                    filters={filters}
                                    billingPolis={billingPolis}
                                    hasActiveShift={Boolean(activeSession)}
                                    onOpenShift={() => setShowOpenShift(true)}
                                    onOpenReceipt={(inv) => setReceiptInvoice(inv)}
                                />
                            )}
                            {win.key === 'printer-manager' && <PrinterManagerPanel />}
                            {win.key === 'daily-report' && <DailyCashierReportPanel />}
                            {win.key === 'shift-list' && (
                                <ShiftListPanel
                                    sessions={sessionsHistory}
                                    hasActiveShift={Boolean(activeSession)}
                                    onOpenShift={() => setShowOpenShift(true)}
                                    onCloseShift={() => setShowCloseShift(true)}
                                />
                            )}
                            {win.key === 'master-pos' && <MasterPosPanel items={catalogItems} />}
                            {win.key.startsWith('report-') && (
                                <PosReportsPanel
                                    reportKey={win.key}
                                    invoices={invoices}
                                    methodRecap={methodRecap}
                                    productSales={productSales}
                                    commissions={commissions}
                                    branchName={branchName}
                                    cashierName={cashierName}
                                />
                            )}
                        </DesktopWindow>
                    ))}
            </div>

            {/* Classic Windows / ExtJS Bottom Taskbar */}
            <footer
                style={{
                    background: 'linear-gradient(to bottom, #ffffff 0%, #eff3f8 45%, #dbe3ee 100%)',
                }}
                className="relative z-50 flex h-10 shrink-0 items-center justify-between border-t border-[#94a3b8] px-1.5 text-xs text-slate-800 shadow-[0_-1px_4px_rgba(0,0,0,0.12)]"
            >
                <div className="flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto">
                    <button
                        type="button"
                        onClick={() => setStartMenuOpen((o) => !o)}
                        style={{
                            background: startMenuOpen
                                ? 'linear-gradient(to bottom, #cfe4fa 0%, #a5ccf4 100%)'
                                : 'linear-gradient(to bottom, #ffffff 0%, #eef2f6 50%, #d7dfe9 100%)',
                        }}
                        className={`flex h-7 shrink-0 items-center gap-1.5 rounded-[3px] border px-3 font-bold shadow-xs transition-colors ${
                            startMenuOpen
                                ? 'border-[#1778c2] text-[#0d5fa6] shadow-inner'
                                : 'border-[#94a3b8] text-slate-800 hover:border-[#64748b]'
                        }`}
                    >
                        <svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true" className="shrink-0">
                            <rect x="1" y="1" width="6.5" height="6.5" rx="0.8" fill="#e0533c" />
                            <rect x="8.5" y="1" width="6.5" height="6.5" rx="0.8" fill="#63b145" />
                            <rect x="1" y="8.5" width="6.5" height="6.5" rx="0.8" fill="#2b84d2" />
                            <rect x="8.5" y="8.5" width="6.5" height="6.5" rx="0.8" fill="#f0b429" />
                        </svg>
                        <span>Start Menu</span>
                    </button>

                    <span className="h-5 w-px bg-slate-300" />

                    {windows.map((win) => {
                        const isFocused = activeWindowKey === win.key && !win.minimized;
                        return (
                            <button
                                key={win.key}
                                type="button"
                                onClick={() => openOrFocusWindow(win.key)}
                                style={{
                                    background: isFocused
                                        ? 'linear-gradient(to bottom, #d6e8fb 0%, #b7d7f7 100%)'
                                        : 'linear-gradient(to bottom, #ffffff 0%, #f1f5f9 100%)',
                                }}
                                className={`flex h-7 max-w-[200px] shrink-0 items-center gap-1.5 truncate rounded-[3px] border px-2.5 text-[11px] ${
                                    isFocused
                                        ? 'border-[#1778c2] font-semibold text-[#0d5fa6] shadow-inner'
                                        : 'border-[#94a3b8] font-medium text-slate-700 hover:border-[#64748b]'
                                }`}
                            >
                                <span className="inline-block h-2.5 w-2.5 shrink-0 rounded-[2px] border border-[#1778c2]/60 bg-[#1778c2]/20" />
                                <span className="truncate">{win.title}</span>
                            </button>
                        );
                    })}
                </div>

                <div className="flex shrink-0 items-center gap-2.5 border-l border-slate-300 pl-2.5 text-[11px]">
                    <button
                        type="button"
                        onClick={() => setShortcutResetCount((count) => count + 1)}
                        title="Kembalikan ikon menu POS ke susunan awal"
                        className="shrink-0 rounded border border-slate-300 bg-white/70 px-2 py-0.5 font-semibold text-slate-700 hover:border-slate-400 hover:bg-white"
                    >
                        Reset Ikon
                    </button>
                    {activeSession ? (
                        <button
                            type="button"
                            onClick={() => setShowCloseShift(true)}
                            className="hidden items-center gap-1.5 rounded border border-emerald-300 bg-emerald-50 px-2 py-0.5 font-semibold text-emerald-800 sm:flex"
                        >
                            <span className="h-2 w-2 rounded-full bg-emerald-500" />
                            Shift Aktif · <Money amount={activeSession.expectedCash} />
                        </button>
                    ) : (
                        <button
                            type="button"
                            onClick={() => setShowOpenShift(true)}
                            className="hidden items-center gap-1.5 rounded border border-amber-300 bg-amber-50 px-2 py-0.5 font-semibold text-amber-800 sm:flex"
                        >
                            <span className="h-2 w-2 rounded-full bg-amber-500" />
                            Buka Shift
                        </button>
                    )}

                    <span className="hidden font-medium text-slate-600 md:inline">{branchName}</span>
                    <span className="font-mono font-semibold text-slate-800">{clock}</span>
                    <span className="hidden font-mono text-[10px] text-slate-500 sm:inline">POS Web</span>
                </div>
            </footer>

            <StartMenu
                open={startMenuOpen}
                cashierName={cashierName}
                branchName={branchName}
                onClose={() => setStartMenuOpen(false)}
                onOpenWindow={openOrFocusWindow}
                onOpenShift={() => setShowOpenShift(true)}
                onCloseShift={() => setShowCloseShift(true)}
                onShowDesktop={minimizeAllToDesktop}
            />

            <OpenSessionModal open={showOpenShift} onClose={() => setShowOpenShift(false)} />
            <CloseSessionModal open={showCloseShift} onClose={() => setShowCloseShift(false)} session={activeSession} />
            <PosReceiptModal
                open={Boolean(receiptInvoice)}
                onClose={() => setReceiptInvoice(null)}
                invoice={receiptInvoice}
                branchName={branchName}
            />
            <ToastViewport />
        </div>
    );
}
