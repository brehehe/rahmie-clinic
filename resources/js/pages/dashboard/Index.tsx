import { Head, Link, router, usePage } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { AppShell } from '@/components/layout/app-shell';
import { Icon, type IconName } from '@/components/ui/icon';
import { cn } from '@/lib/cn';
import { formatNumber, formatRupiah } from '@/lib/formatters';
import type { SharedProps } from '@/types';

interface RoleCountItem {
    code: string;
    name: string;
    count: number;
}

interface CalendarEventItem {
    id: string;
    title: string;
    category: string;
    startDate: string;
    endDate: string;
}

interface PromotionItem {
    id: string;
    name: string;
    startDate: string;
    endDate: string;
}

interface RecentActivityItem {
    id: string;
    kind: string;
    title: string;
    occurredAt: string;
    href: string;
}

interface LowStockAlertItem {
    id: string;
    productName: string;
    warehouseName: string;
    availableQty: number;
    minStock: number;
}

interface DashboardProps {
    filters: {
        period: string;
        branchId: string;
        month: string;
    };
    summary: {
        activeBranches: number;
        activeWarehouses: number;
        activeUsers: number;
        activeBranchName: string;
        canViewFinance: boolean;
        totalRevenue: number | null;
        revenueDeltaPct: number | null;
        totalExpenses: number | null;
        expensesDeltaPct: number | null;
        totalPatients: number;
        patientsDeltaPct: number | null;
        totalTreatments: number;
        treatmentsDeltaPct: number | null;
        productSales: number | null;
        productSalesDeltaPct: number | null;
    };
    operationalQueues: {
        waitingVisits: number;
        inExamination: number;
        pendingTreatments: number;
        pendingPharmacy: number;
        unpaidInvoices: number;
        inTransitTransfers: number;
        pendingOpnames: number;
    };
    roleCounts: RoleCountItem[];
    calendarEvents: CalendarEventItem[];
    upcomingPromotions: PromotionItem[];
    recentActivities: RecentActivityItem[];
    lowStockAlerts: LowStockAlertItem[];
}

const MONTH_NAMES_ID = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
];

const DAY_HEADERS = ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'];

function formatMonthLabel(ym: string): string {
    const [yStr, mStr] = ym.split('-');
    const y = Number(yStr) || 2026;
    const m = (Number(mStr) || 12) - 1;
    return `${MONTH_NAMES_ID[m] ?? 'Desember'} ${y}`;
}

function shiftMonth(ym: string, delta: number): string {
    const [yStr, mStr] = ym.split('-');
    const d = new Date(Number(yStr) || 2026, (Number(mStr) || 12) - 1 + delta, 1);
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
}

function buildCalendarGrid(ym: string): { dateStr: string; day: number; inMonth: boolean }[] {
    const [yStr, mStr] = ym.split('-');
    const year = Number(yStr) || 2026;
    const monthIdx = (Number(mStr) || 12) - 1;
    const firstDay = new Date(year, monthIdx, 1);
    const startOffset = firstDay.getDay();
    const daysInMonth = new Date(year, monthIdx + 1, 0).getDate();
    const totalCells = Math.ceil((startOffset + daysInMonth) / 7) * 7;

    const cells: { dateStr: string; day: number; inMonth: boolean }[] = [];
    for (let i = 0; i < totalCells; i++) {
        const d = new Date(year, monthIdx, 1 - startOffset + i);
        const dateStr = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
        cells.push({
            dateStr,
            day: d.getDate(),
            inMonth: d.getMonth() === monthIdx,
        });
    }
    return cells;
}

function roleIcon(code: string): IconName {
    if (code.includes('dokter')) return 'stethoscope';
    if (code.includes('apotek')) return 'pill';
    if (code.includes('therapist') || code.includes('perawat')) return 'sparkles';
    if (code.includes('keuangan') || code.includes('akunting')) return 'wallet';
    if (code.includes('kasir')) return 'credit-card';
    if (code.includes('gudang')) return 'package';
    if (code.includes('ecommerce')) return 'shopping-bag';
    if (code.includes('resepsionis')) return 'headphones';
    return 'user-cog';
}

function formatDateShort(dateStr: string): string {
    if (!dateStr || dateStr.length < 10) return dateStr;
    const [y, m, d] = dateStr.slice(0, 10).split('-');
    const mName = MONTH_NAMES_ID[(Number(m) || 1) - 1]?.slice(0, 3) ?? m;
    return `${Number(d)} ${mName} ${y}`;
}

export default function Dashboard({
    filters,
    summary,
    operationalQueues,
    roleCounts,
    calendarEvents,
    upcomingPromotions,
    recentActivities,
    lowStockAlerts,
}: DashboardProps) {
    const { auth } = usePage<SharedProps>().props;
    const branches = auth?.branches ?? [];
    const permissions = auth?.permissions ?? [];
    const primaryRole = auth?.roles?.[0] ?? 'Operasional';

    const [calendarView, setCalendarView] = useState<'month' | 'week' | 'day'>('month');

    const updateFilters = (patch: Partial<{ period: string; branch_id: string; month: string }>) => {
        router.get(
            '/dashboard',
            {
                period: patch.period ?? filters.period,
                branch_id: patch.branch_id ?? filters.branchId,
                month: patch.month ?? filters.month,
            },
            { preserveState: true, preserveScroll: true },
        );
    };

    const calendarCells = useMemo(() => buildCalendarGrid(filters.month), [filters.month]);

    const visibleCalendarCells = useMemo(() => {
        if (calendarView === 'month') return calendarCells;
        if (calendarView === 'week') return calendarCells.slice(0, 7);
        const todayStr = new Date().toISOString().slice(0, 10);
        const match = calendarCells.find((c) => c.dateStr === todayStr);
        return match ? [match] : calendarCells.slice(0, 1);
    }, [calendarCells, calendarView]);

    const allQuickActions: { label: string; href: string; icon: IconName; permission?: string }[] = [
        { label: 'Pendaftaran Pasien', href: '/registrations', icon: 'calendar', permission: 'visits.view' },
        { label: 'Transaksi Kasir', href: '/pos', icon: 'credit-card', permission: 'payments.collect' },
        { label: 'Penjualan Apotek', href: '/pharmacy/orders', icon: 'pill', permission: 'prescriptions.verify' },
        { label: 'Mutasi Produk', href: '/inventory/mutations', icon: 'repeat', permission: 'inventory.view' },
        { label: 'Stok Opname', href: '/inventory/opnames', icon: 'clipboard-check', permission: 'inventory.view' },
        {
            label: 'Laporan Penjualan',
            href: '/reports/pharmacy-summary',
            icon: 'bar-chart',
            permission: 'reports.view',
        },
    ];
    const quickActions = allQuickActions.filter((a) => !a.permission || permissions.includes(a.permission));

    const queueBadges = [
        {
            label: 'Menunggu Dokter',
            count: operationalQueues.waitingVisits,
            href: '/clinical/queue',
            perm: 'medical_records.view',
        },
        {
            label: 'Pemeriksaan Aktif',
            count: operationalQueues.inExamination,
            href: '/clinical/queue',
            perm: 'medical_records.view',
        },
        {
            label: 'Antrean Treatment',
            count: operationalQueues.pendingTreatments,
            href: '/treatments/orders',
            perm: 'treatments.view',
        },
        {
            label: 'Antrean Apotek',
            count: operationalQueues.pendingPharmacy,
            href: '/pharmacy/orders',
            perm: 'prescriptions.verify',
        },
        {
            label: 'Tagihan Belum Lunas',
            count: operationalQueues.unpaidInvoices,
            href: '/pos',
            perm: 'payments.collect',
        },
        {
            label: 'Mutasi In-Transit',
            count: operationalQueues.inTransitTransfers,
            href: '/inventory/mutations',
            perm: 'inventory.view',
        },
        {
            label: 'Opname Pending',
            count: operationalQueues.pendingOpnames,
            href: '/inventory/opnames',
            perm: 'inventory.view',
        },
    ].filter((q) => permissions.includes(q.perm));

    const dashboardTitle = primaryRole.toLowerCase().includes('admin') ? 'Dashboard Admin' : `Dashboard ${primaryRole}`;

    return (
        <AppShell>
            <Head title={`${dashboardTitle} — Rahmie Clinic`} />

            {/* Mobile Greeting Banner (Gambar 2) */}
            <div className="relative -mx-4 -mt-5 mb-4 overflow-hidden bg-gradient-to-r from-[#0B4249] via-[#0F5D63] to-[#146C70] px-4 py-5 text-white sm:-mx-6 sm:px-6 lg:hidden">
                <img
                    src="/images/clinic-interior.jpg"
                    alt=""
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-y-0 right-0 h-full w-1/2 object-cover opacity-30"
                />
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-0 bg-gradient-to-r from-[#0B4249] via-[#0B4249]/85 to-transparent"
                />
                <div className="relative z-10">
                    <h1 className="text-xl font-bold leading-tight">{dashboardTitle}</h1>
                    <p className="mt-1 max-w-xs text-xs text-white/85">
                        Ringkasan operasional Klinik Kecantikan Rahmie Clinic — {summary.activeBranchName}
                    </p>
                </div>
            </div>

            {/* Desktop Header + Period & Branch Filters (Gambar 1) */}
            <div className="mb-5 flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
                <div className="hidden lg:block">
                    <h1 className="text-2xl font-bold tracking-tight text-[var(--color-text)]">{dashboardTitle}</h1>
                    <p className="mt-0.5 text-sm text-[var(--color-text-muted)]">
                        Ringkasan operasional Klinik Kecantikan Rahmie Clinic — {summary.activeBranchName}
                    </p>
                </div>

                <div className="grid grid-cols-2 gap-2.5 sm:flex sm:items-center">
                    <div className="relative">
                        <Icon
                            name="calendar"
                            size={15}
                            className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-[var(--color-text-muted)]"
                        />
                        <select
                            aria-label="Filter periode dashboard"
                            value={filters.period}
                            onChange={(e) => updateFilters({ period: e.target.value })}
                            className="min-h-11 w-full appearance-none rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] py-2 pr-8 pl-9 text-xs font-medium text-[var(--color-text)] shadow-2xs sm:min-h-10 sm:w-auto sm:text-sm"
                        >
                            <option value="month">30 Hari / Bulan Ini</option>
                            <option value="7d">7 Hari Terakhir</option>
                            <option value="today">Hari Ini</option>
                        </select>
                        <Icon
                            name="chevron-down"
                            size={14}
                            className="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 text-[var(--color-text-muted)]"
                        />
                    </div>

                    <div className="relative">
                        <Icon
                            name="map-pin"
                            size={15}
                            className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-[var(--color-text-muted)]"
                        />
                        <select
                            aria-label="Filter cabang dashboard"
                            value={filters.branchId}
                            onChange={(e) => updateFilters({ branch_id: e.target.value })}
                            className="min-h-11 w-full appearance-none rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] py-2 pr-8 pl-9 text-xs font-medium text-[var(--color-text)] shadow-2xs sm:min-h-10 sm:w-auto sm:text-sm"
                        >
                            {branches.length > 1 && <option value="all">Semua Cabang</option>}
                            {branches.map((b) => (
                                <option key={b.id} value={b.id}>
                                    {b.code} — {b.name}
                                </option>
                            ))}
                        </select>
                        <Icon
                            name="chevron-down"
                            size={14}
                            className="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 text-[var(--color-text-muted)]"
                        />
                    </div>
                </div>
            </div>

            {/* 5 KPI Cards (Gambar 1 & 2, 100% Real DB Data) */}
            <section aria-label="Indikator Kinerja Utama" className="grid grid-cols-2 gap-3 xl:grid-cols-5">
                {summary.canViewFinance && summary.totalRevenue !== null && (
                    <KpiTile
                        label="Total Pendapatan"
                        value={formatRupiah(summary.totalRevenue)}
                        delta={summary.revenueDeltaPct}
                        icon="wallet"
                        bgClass="bg-[#ECFDF5] border-[#BBF7D0]"
                        iconClass="bg-[#D1FAE5] text-[#059669]"
                    />
                )}

                {summary.canViewFinance && summary.totalExpenses !== null && (
                    <KpiTile
                        label="Total Biaya"
                        value={formatRupiah(summary.totalExpenses)}
                        delta={summary.expensesDeltaPct}
                        icon="credit-card"
                        bgClass="bg-[#FFF1F2] border-[#FECDD3]"
                        iconClass="bg-[#FFE4E6] text-[#E11D48]"
                        invertDeltaColor
                    />
                )}

                <KpiTile
                    label="Total Pasien"
                    value={formatNumber(summary.totalPatients)}
                    delta={summary.patientsDeltaPct}
                    icon="users"
                    bgClass="bg-[#EFF6FF] border-[#BFDBFE]"
                    iconClass="bg-[#DBEAFE] text-[#2563EB]"
                />

                <KpiTile
                    label="Total Treatment"
                    value={formatNumber(summary.totalTreatments)}
                    delta={summary.treatmentsDeltaPct}
                    icon="sparkles"
                    bgClass="bg-[#F5F3FF] border-[#DDD6FE]"
                    iconClass="bg-[#EDE9FE] text-[#7C3AED]"
                />

                {summary.canViewFinance && summary.productSales !== null && (
                    <KpiTile
                        label="Penjualan Produk"
                        value={formatRupiah(summary.productSales)}
                        delta={summary.productSalesDeltaPct}
                        icon="shopping-bag"
                        bgClass="col-span-2 bg-[#FFFBEB] border-[#FDE68A] xl:col-span-1"
                        iconClass="bg-[#FEF3C7] text-[#D97706]"
                    />
                )}
            </section>

            {/* Operational Queues Strip (Klik-langsung sesuai DESIGN.md) */}
            {queueBadges.length > 0 && (
                <section aria-label="Antrean operasional aktif" className="mt-4 flex flex-wrap gap-2">
                    {queueBadges.map((q) => (
                        <Link
                            key={q.label}
                            href={q.href}
                            className="inline-flex min-h-9 items-center gap-2 rounded-full border border-[var(--color-border)] bg-[var(--color-surface)] px-3 py-1.5 text-xs font-medium text-[var(--color-text)] transition-colors hover:border-[var(--color-primary)] hover:bg-[var(--color-primary-soft)]"
                        >
                            <span>{q.label}</span>
                            <span
                                className={cn(
                                    'rounded-full px-2 py-0.5 text-[11px] font-bold tabular-nums',
                                    q.count > 0
                                        ? 'bg-[var(--color-primary)] text-white'
                                        : 'bg-[var(--color-surface-muted)] text-[var(--color-text-muted)]',
                                )}
                            >
                                {q.count}
                            </span>
                        </Link>
                    ))}
                </section>
            )}

            {/* Main Grid: Calendar + Bottom Panels (Left) & Role Counts (Right) */}
            <div className="mt-5 grid grid-cols-1 gap-5 xl:grid-cols-[1fr_300px]">
                <div className="min-w-0 space-y-5">
                    {/* Kalender Program & Jadwal */}
                    <section className="rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 shadow-[var(--shadow-card)] sm:p-5">
                        <div className="mb-4 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                            <div className="flex flex-wrap items-center gap-3">
                                <div className="flex items-center gap-2">
                                    <Icon name="calendar" size={18} className="text-[var(--color-primary)]" />
                                    <h2 className="text-base font-semibold text-[var(--color-text)]">
                                        Kalender Program &amp; Jadwal
                                    </h2>
                                </div>
                                <div className="flex items-center gap-3 text-xs text-[var(--color-text-muted)]">
                                    <span className="inline-flex items-center gap-1.5">
                                        <span className="h-2.5 w-2.5 rounded-full bg-rose-400" />
                                        Promo
                                    </span>
                                    <span className="inline-flex items-center gap-1.5">
                                        <span className="h-2.5 w-2.5 rounded-full bg-emerald-500" />
                                        Treatment
                                    </span>
                                </div>
                            </div>

                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <div className="flex items-center gap-1">
                                    <button
                                        type="button"
                                        onClick={() => updateFilters({ month: shiftMonth(filters.month, -1) })}
                                        aria-label="Bulan sebelumnya"
                                        className="flex h-8 w-8 items-center justify-center rounded-md border border-[var(--color-border)] text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)]"
                                    >
                                        ‹
                                    </button>
                                    <span className="min-w-[116px] text-center text-xs font-semibold text-[var(--color-text)]">
                                        {formatMonthLabel(filters.month)}
                                    </span>
                                    <button
                                        type="button"
                                        onClick={() => updateFilters({ month: shiftMonth(filters.month, 1) })}
                                        aria-label="Bulan berikutnya"
                                        className="flex h-8 w-8 items-center justify-center rounded-md border border-[var(--color-border)] text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)]"
                                    >
                                        ›
                                    </button>
                                </div>

                                <div className="inline-flex rounded-lg border border-[var(--color-border)] bg-[var(--color-surface-muted)] p-0.5 text-xs font-medium">
                                    {(['month', 'week', 'day'] as const).map((mode) => (
                                        <button
                                            key={mode}
                                            type="button"
                                            onClick={() => setCalendarView(mode)}
                                            className={cn(
                                                'rounded-md px-2.5 py-1 capitalize transition-colors',
                                                calendarView === mode
                                                    ? 'bg-[var(--color-primary)] text-white shadow-2xs'
                                                    : 'text-[var(--color-text-muted)] hover:text-[var(--color-text)]',
                                            )}
                                        >
                                            {mode === 'month' ? 'Bulan' : mode === 'week' ? 'Minggu' : 'Hari'}
                                        </button>
                                    ))}
                                </div>
                            </div>
                        </div>

                        <div className="overflow-x-auto">
                            <div className="min-w-[560px]">
                                <div className="grid grid-cols-7 border-b border-[var(--color-border)] bg-[var(--color-surface-muted)]/60 text-center text-xs font-semibold text-[var(--color-text-muted)]">
                                    {DAY_HEADERS.map((d) => (
                                        <div key={d} className="py-2">
                                            {d}
                                        </div>
                                    ))}
                                </div>
                                <div className="grid grid-cols-7 divide-x divide-y divide-[var(--color-border)] border-x border-b border-[var(--color-border)]">
                                    {visibleCalendarCells.map((cell) => {
                                        const dayEvents = calendarEvents.filter(
                                            (ev) => ev.startDate <= cell.dateStr && cell.dateStr <= ev.endDate,
                                        );
                                        return (
                                            <div
                                                key={cell.dateStr}
                                                className={cn(
                                                    'min-h-[76px] p-1.5 text-xs',
                                                    !cell.inMonth &&
                                                        'bg-[var(--color-surface-muted)]/40 text-slate-400',
                                                )}
                                            >
                                                <div className="font-semibold tabular-nums">{cell.day}</div>
                                                <div className="mt-1 space-y-1">
                                                    {dayEvents.slice(0, 2).map((ev) => (
                                                        <div
                                                            key={`${cell.dateStr}-${ev.id}`}
                                                            title={ev.title}
                                                            className={cn(
                                                                'truncate rounded px-1.5 py-0.5 text-[10px] font-medium',
                                                                ev.category === 'promo'
                                                                    ? 'bg-rose-100 text-rose-800'
                                                                    : 'bg-emerald-100 text-emerald-800',
                                                            )}
                                                        >
                                                            {ev.title}
                                                        </div>
                                                    ))}
                                                    {dayEvents.length > 2 && (
                                                        <div className="text-[10px] font-medium text-[var(--color-text-muted)]">
                                                            +{dayEvents.length - 2} lainnya
                                                        </div>
                                                    )}
                                                </div>
                                            </div>
                                        );
                                    })}
                                </div>
                            </div>
                        </div>
                    </section>

                    {/* Aktivitas Terbaru & Promo Mendatang */}
                    <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
                        <section className="rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 shadow-[var(--shadow-card)] sm:p-5">
                            <div className="mb-3 flex items-center justify-between">
                                <div className="flex items-center gap-2">
                                    <Icon name="activity" size={18} className="text-[var(--color-primary)]" />
                                    <h2 className="text-base font-semibold text-[var(--color-text)]">
                                        Aktivitas Terbaru
                                    </h2>
                                </div>
                                <Link
                                    href="/registrations"
                                    className="text-xs font-semibold text-[var(--color-primary)] hover:underline"
                                >
                                    Lihat Semua →
                                </Link>
                            </div>

                            {recentActivities.length === 0 ? (
                                <p className="py-6 text-center text-xs text-[var(--color-text-muted)]">
                                    Belum ada aktivitas transaksi pada cabang terpilih.
                                </p>
                            ) : (
                                <ul className="divide-y divide-[var(--color-border)]">
                                    {recentActivities.map((act) => (
                                        <li key={act.id} className="py-2.5">
                                            <Link
                                                href={act.href}
                                                className="flex items-start justify-between gap-2 rounded-md transition-colors hover:text-[var(--color-primary)]"
                                            >
                                                <div className="flex min-w-0 items-start gap-2.5">
                                                    <span className="mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
                                                        <Icon
                                                            name={
                                                                act.kind === 'pharmacy'
                                                                    ? 'pill'
                                                                    : act.kind === 'mutation'
                                                                      ? 'package'
                                                                      : 'users'
                                                            }
                                                            size={14}
                                                        />
                                                    </span>
                                                    <p className="truncate text-xs font-medium text-[var(--color-text)]">
                                                        {act.title}
                                                    </p>
                                                </div>
                                                <span className="shrink-0 text-[11px] text-[var(--color-text-muted)] tabular-nums">
                                                    {act.occurredAt.slice(0, 10)}
                                                </span>
                                            </Link>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>

                        <section className="rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 shadow-[var(--shadow-card)] sm:p-5">
                            <div className="mb-3 flex items-center justify-between">
                                <div className="flex items-center gap-2">
                                    <Icon name="tag" size={18} className="text-[var(--color-primary)]" />
                                    <h2 className="text-base font-semibold text-[var(--color-text)]">
                                        Promo &amp; Program Mendatang
                                    </h2>
                                </div>
                                <Link
                                    href="/marketing/events"
                                    className="text-xs font-semibold text-[var(--color-primary)] hover:underline"
                                >
                                    Lihat Semua →
                                </Link>
                            </div>

                            {upcomingPromotions.length === 0 ? (
                                <p className="py-6 text-center text-xs text-[var(--color-text-muted)]">
                                    Belum ada promo atau event aktif yang dijadwalkan.
                                </p>
                            ) : (
                                <ul className="space-y-2">
                                    {upcomingPromotions.map((promo, idx) => (
                                        <li
                                            key={promo.id}
                                            className={cn(
                                                'flex items-center justify-between gap-2 rounded-lg px-3 py-2 text-xs',
                                                idx % 3 === 0
                                                    ? 'bg-rose-50 text-rose-900'
                                                    : idx % 3 === 1
                                                      ? 'bg-sky-50 text-sky-900'
                                                      : 'bg-amber-50 text-amber-900',
                                            )}
                                        >
                                            <span className="flex min-w-0 items-center gap-2 font-medium">
                                                <Icon name="tag" size={13} />
                                                <span className="truncate">{promo.name}</span>
                                            </span>
                                            <span className="shrink-0 text-[11px] opacity-80 tabular-nums">
                                                {formatDateShort(promo.startDate)} – {formatDateShort(promo.endDate)}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>
                    </div>
                </div>

                {/* Right Sidebar Panel: Jumlah Karyawan per Role & Stok Perlu Perhatian */}
                <aside className="space-y-5">
                    <div className="rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 shadow-[var(--shadow-card)] sm:p-5">
                        <div className="mb-3 flex items-center gap-2">
                            <Icon name="users" size={18} className="text-[var(--color-primary)]" />
                            <h2 className="text-base font-semibold text-[var(--color-text)]">
                                Jumlah Karyawan per Role
                            </h2>
                        </div>

                        {roleCounts.length === 0 ? (
                            <p className="py-6 text-center text-xs text-[var(--color-text-muted)]">
                                Data role belum tersedia.
                            </p>
                        ) : (
                            <ul className="divide-y divide-[var(--color-border)]">
                                {roleCounts.map((role) => (
                                    <li
                                        key={role.code}
                                        className="flex items-center justify-between gap-2 py-2.5 text-sm"
                                    >
                                        <span className="flex min-w-0 items-center gap-2.5">
                                            <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
                                                <Icon name={roleIcon(role.code)} size={14} />
                                            </span>
                                            <span className="truncate text-xs font-medium text-[var(--color-text)]">
                                                {role.name}
                                            </span>
                                        </span>
                                        <span className="rounded-md bg-[var(--color-surface-muted)] px-2 py-0.5 text-xs font-bold text-[var(--color-text)] tabular-nums">
                                            {role.count}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>

                    {(permissions.includes('inventory.view') ||
                        permissions.includes('prescriptions.verify') ||
                        permissions.includes('reports.view')) && (
                        <div className="rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 shadow-[var(--shadow-card)] sm:p-5">
                            <div className="mb-3 flex items-center justify-between">
                                <div className="flex items-center gap-2">
                                    <Icon name="alert-triangle" size={18} className="text-amber-600" />
                                    <h2 className="text-base font-semibold text-[var(--color-text)]">
                                        Stok Perlu Perhatian
                                    </h2>
                                </div>
                                <Link
                                    href="/inventory/stocks"
                                    className="text-xs font-semibold text-[var(--color-primary)] hover:underline"
                                >
                                    Cek Stok →
                                </Link>
                            </div>

                            {lowStockAlerts.length === 0 ? (
                                <p className="py-4 text-center text-xs text-[var(--color-text-muted)]">
                                    Semua stok produk berada di atas batas minimum.
                                </p>
                            ) : (
                                <ul className="divide-y divide-[var(--color-border)]">
                                    {lowStockAlerts.map((item) => (
                                        <li
                                            key={item.id}
                                            className="flex items-center justify-between gap-2 py-2 text-xs"
                                        >
                                            <div className="min-w-0">
                                                <p className="truncate font-medium text-[var(--color-text)]">
                                                    {item.productName}
                                                </p>
                                                <p className="truncate text-[11px] text-[var(--color-text-muted)]">
                                                    {item.warehouseName} · Min {item.minStock}
                                                </p>
                                            </div>
                                            <span className="shrink-0 rounded-md bg-[var(--color-danger-soft)] px-2 py-0.5 font-bold text-[var(--color-danger)] tabular-nums">
                                                {item.availableQty}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </div>
                    )}
                </aside>
            </div>

            {/* Bottom Quick Actions Strip (Gambar 1) */}
            {quickActions.length > 0 && (
                <section aria-label="Aksi cepat" className="mt-5 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                    {quickActions.map((act) => (
                        <Link
                            key={act.label}
                            href={act.href}
                            className="flex min-h-[76px] flex-col items-center justify-center gap-2 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-3 text-center text-xs font-semibold text-[var(--color-text)] shadow-2xs transition-colors hover:border-[var(--color-primary)] hover:bg-[var(--color-primary-soft)]/50"
                        >
                            <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
                                <Icon name={act.icon} size={18} />
                            </span>
                            <span className="leading-tight">{act.label}</span>
                        </Link>
                    ))}
                </section>
            )}
        </AppShell>
    );
}

interface KpiTileProps {
    label: string;
    value: string;
    delta: number | null;
    icon: IconName;
    bgClass: string;
    iconClass: string;
    invertDeltaColor?: boolean;
}

function KpiTile({ label, value, delta, icon, bgClass, iconClass, invertDeltaColor = false }: KpiTileProps) {
    const isPositive = delta !== null && delta >= 0;
    const good = invertDeltaColor ? !isPositive : isPositive;

    return (
        <div
            className={cn(
                'relative overflow-hidden rounded-[var(--radius-card)] border p-3.5 shadow-[var(--shadow-card)] sm:p-4',
                bgClass,
            )}
        >
            <div className="flex items-start gap-3">
                <div className={cn('flex h-10 w-10 shrink-0 items-center justify-center rounded-xl', iconClass)}>
                    <Icon name={icon} size={20} />
                </div>
                <div className="min-w-0 flex-1">
                    <p className="truncate text-xs font-medium text-[var(--color-text-muted)]">{label}</p>
                    <div className="mt-0.5 flex items-center justify-between gap-2">
                        <p className="truncate text-lg font-bold tracking-tight text-[var(--color-text)] tabular-nums sm:text-xl">
                            {value}
                        </p>
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 64 24"
                            className="hidden h-6 w-14 shrink-0 opacity-65 sm:block"
                            fill="none"
                        >
                            <path
                                d={
                                    invertDeltaColor
                                        ? 'M2 18 C14 16, 20 8, 30 12 C40 16, 48 6, 62 10'
                                        : 'M2 20 C14 14, 22 18, 34 10 C44 4, 52 8, 62 3'
                                }
                                stroke="currentColor"
                                strokeWidth="2"
                                strokeLinecap="round"
                                className={
                                    invertDeltaColor
                                        ? 'text-rose-500'
                                        : label.includes('Pendapatan')
                                          ? 'text-emerald-600'
                                          : label.includes('Pasien')
                                            ? 'text-blue-600'
                                            : label.includes('Treatment')
                                              ? 'text-violet-600'
                                              : 'text-amber-600'
                                }
                            />
                        </svg>
                    </div>
                    {delta !== null ? (
                        <p
                            className={cn(
                                'mt-1 flex items-center gap-1 text-[11px] font-semibold tabular-nums',
                                good ? 'text-[#166534]' : 'text-[#B91C1C]',
                            )}
                        >
                            <span>{delta >= 0 ? '▲' : '▼'}</span>
                            <span>
                                {delta >= 0 ? '+' : ''}
                                {delta}% dari periode lalu
                            </span>
                        </p>
                    ) : (
                        <p className="mt-1 text-[11px] text-[var(--color-text-muted)]">Data periode berjalan</p>
                    )}
                </div>
            </div>
        </div>
    );
}
