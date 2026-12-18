import { Link, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { Icon, type IconName } from '@/components/ui/icon';
import { cn } from '@/lib/cn';
import type { SharedProps } from '@/types';

export interface SubNavItem {
    label: string;
    href: string;
    permission?: string;
    anyPermission?: string[];
    hideForDoctor?: boolean;
}

export interface NavItem {
    key: string;
    label: string;
    href: string;
    icon: IconName;
    permission?: string;
    hideForDoctor?: boolean;
    children?: SubNavItem[];
    anyPermission?: string[];
}

export const navItems: NavItem[] = [
    { key: 'dashboard', label: 'Dashboard', href: '/dashboard', icon: 'home' },
    {
        key: 'registrations',
        label: 'Pendaftaran',
        href: '/registrations',
        icon: 'calendar',
        permission: 'visits.view',
        hideForDoctor: true,
        children: [
            { label: 'Pendaftaran & Antrean', href: '/registrations' },
            { label: 'History Pendaftaran', href: '/registrations/history' },
            { label: 'Daftar Booking Terjadwal', href: '/registrations/bookings' },
            { label: 'Monitor Antrean TV', href: '/queue-display' },
        ],
    },
    {
        key: 'patients',
        label: 'Data Pasien',
        href: '/patients',
        icon: 'users',
        permission: 'patients.view',
        hideForDoctor: true,
        children: [
            { label: 'Master Data Pasien', href: '/patients' },
            { label: 'Posisi Anggota & Rekomendasi', href: '/patients/membership' },
            { label: 'Saldo Anggota / Reward', href: '/patients/rewards' },
        ],
    },
    {
        key: 'clinical',
        label: 'Rekam Medis',
        href: '/clinical/queue',
        icon: 'stethoscope',
        permission: 'medical_records.view',
        children: [
            { label: 'Antrian Pemeriksaan', href: '/clinical/queue' },
            { label: 'History Pasien', href: '/clinical/history' },
        ],
    },
    {
        key: 'treatments',
        label: 'Treatment / Layanan',
        href: '/treatments/orders',
        icon: 'sparkles',
        permission: 'treatments.view',
        children: [
            { label: 'Antrean Tindakan', href: '/treatments/orders' },
            { label: 'Master Tindakan & Tarif', href: '/treatments/master', hideForDoctor: true },
            { label: 'Komisi Rekomendasi', href: '/treatments/commissions', hideForDoctor: true },
        ],
    },
    {
        key: 'pharmacy',
        label: 'Apotek',
        href: '/pharmacy/orders',
        icon: 'pill',
        anyPermission: ['prescriptions.verify', 'prescriptions.dispense'],
        children: [
            { label: 'Resep Masuk', href: '/pharmacy/orders', permission: 'prescriptions.verify' },
            { label: 'Penjualan Langsung (BP-02)', href: '/pharmacy/direct-sales', permission: 'prescriptions.verify' },
            {
                label: 'Penyerahan Barang',
                href: '/pharmacy/handovers',
                anyPermission: ['prescriptions.verify', 'prescriptions.dispense'],
            },
        ],
    },
    {
        key: 'pos',
        label: 'Kasir / POS',
        href: '/pos',
        icon: 'credit-card',
        permission: 'payments.collect',
    },
    {
        key: 'refunds',
        label: 'Refund POS',
        href: '/pos/refunds',
        icon: 'credit-card',
        anyPermission: ['payments.refund', 'payments.approve'],
    },
    {
        key: 'finance',
        label: 'Keuangan',
        href: '/finance/deposits',
        icon: 'wallet',
        anyPermission: ['deposits.view', 'finance.manage'],
        children: [
            { label: 'Deposit Pasien', href: '/finance/deposits', permission: 'deposits.view' },
            {
                label: 'Pendapatan (Non-POS)',
                href: '/finance/incomes',
                anyPermission: ['deposits.view', 'finance.manage'],
            },
            {
                label: 'Biaya Operasional',
                href: '/finance/expenses',
                anyPermission: ['deposits.view', 'finance.manage'],
            },
        ],
    },
    {
        key: 'inventory',
        label: 'Persediaan',
        href: '/inventory/stocks',
        icon: 'package',
        permission: 'inventory.view',
        children: [
            { label: 'Stok Gudang', href: '/inventory/stocks' },
            { label: 'Produk', href: '/inventory/products' },
            { label: 'Harga Jual', href: '/inventory/prices' },
            { label: 'Supplier', href: '/inventory/suppliers' },
            { label: 'Pembelian (PO)', href: '/inventory/purchases' },
            { label: 'Penerimaan (LPB)', href: '/inventory/receipts' },
            { label: 'Mutasi Produk (BKB)', href: '/inventory/mutations' },
            { label: 'Stock Opname (STO)', href: '/inventory/opnames' },
            { label: 'Stok Masuk', href: '/inventory/stock-in' },
            { label: 'Stok Keluar', href: '/inventory/stock-out' },
        ],
    },
    {
        key: 'hr',
        label: 'SDM & Karyawan',
        href: '/hr/employees',
        icon: 'user-cog',
        anyPermission: ['users.manage', 'roles.manage'],
        children: [
            { label: 'Data Karyawan & User', href: '/hr/employees', permission: 'users.manage' },
            { label: 'Role & Penempatan Cabang', href: '/hr/roles', permission: 'roles.manage' },
            { label: 'Jadwal Dokter (Rutin & Ad-Hoc)', href: '/hr/schedules', permission: 'users.manage' },
        ],
    },
    {
        key: 'marketing',
        label: 'Promo & Marketing',
        href: '/marketing/events',
        icon: 'tag',
        permission: 'marketing.manage',
        children: [
            { label: 'Daftar Event', href: '/marketing/events' },
            { label: 'Diskon by Event Produk', href: '/marketing/event-discounts' },
            { label: 'Diskon by Posisi Anggota', href: '/marketing/member-discounts' },
        ],
    },
    {
        key: 'ecommerce',
        label: 'Ecommerce CMS',
        href: '/ecommerce/allocations',
        icon: 'shopping-bag',
        permission: 'ecommerce.manage',
        children: [
            { label: 'Alokasi Stok Ecommerce', href: '/ecommerce/allocations' },
            { label: 'Katalog & Order Online', href: '/ecommerce/orders' },
            { label: 'CMS Konten & Banner', href: '/ecommerce/cms' },
        ],
    },
    {
        key: 'reports',
        label: 'Laporan',
        href: '/reports/pharmacy-summary',
        icon: 'bar-chart',
        permission: 'reports.view',
        children: [
            { label: 'Penjualan Apotek (Rekap)', href: '/reports/pharmacy-summary' },
            { label: 'Penjualan Apotek (Detail)', href: '/reports/pharmacy-detail' },
            { label: 'Perawatan (Rekap)', href: '/reports/treatments' },
            { label: 'Perawatan (Detail)', href: '/reports/treatments-detail' },
            { label: 'Mutasi Produk (Rekap)', href: '/reports/inventory' },
            { label: 'Mutasi Produk (Detail)', href: '/reports/mutations-detail' },
            { label: 'Rekap Komisi Karyawan', href: '/reports/payroll' },
            { label: 'Rekap Aktivitas Operasional', href: '/reports/attendance' },
            { label: 'Pendapatan Laporan', href: '/reports/incomes' },
            { label: 'Laporan Transaksi', href: '/reports/transactions' },
            { label: 'Biaya Laporan', href: '/reports/expenses' },
            { label: 'Kasir & Shift', href: '/reports/cashier' },
            { label: 'Keuangan & Laba Rugi', href: '/reports/finance' },
            { label: 'Kunjungan Pasien & Antrean', href: '/reports/visits' },
        ],
    },
    {
        key: 'branches',
        label: 'Multi Cabang',
        href: '/branches',
        icon: 'building',
        anyPermission: ['users.manage', 'roles.manage'],
        children: [
            { label: 'Master Cabang', href: '/branches', permission: 'users.manage' },
            { label: 'Pengaturan Hak Akses Menu', href: '/branches/permissions', permission: 'roles.manage' },
        ],
    },
];

export function visibleNavigation(permissions: readonly string[], roles: readonly string[]): NavItem[] {
    const roleNames = roles.map((role) => role.toLowerCase());
    const isDoctorOnly = roleNames.length > 0 && roleNames.every((role) => role === 'dokter' || role === 'doctor');
    const allowed = (item: SubNavItem) =>
        (!item.permission || permissions.includes(item.permission)) &&
        (!item.anyPermission || item.anyPermission.some((permission) => permissions.includes(permission))) &&
        (!item.hideForDoctor || !isDoctorOnly);

    return navItems.filter(allowed).flatMap((item) => {
        if (!item.children) return [item];
        const children = item.children.filter(allowed);
        return children.length ? [{ ...item, href: children[0].href, children }] : [];
    });
}

interface SidebarProps {
    collapsed: boolean;
    mobileOpen: boolean;
    onCloseMobile: () => void;
}

export function Sidebar({ collapsed, mobileOpen, onCloseMobile }: SidebarProps) {
    const { url, props } = usePage<SharedProps>();
    const permissions = props.auth?.permissions ?? [];
    const roles = props.auth?.roles ?? [];

    const visibleItems = useMemo(() => visibleNavigation(permissions, roles), [permissions, roles]);

    const matchesHref = (cleanUrl: string, href: string) => {
        const base = href.split('?')[0];
        return cleanUrl === base || cleanUrl.startsWith(`${base}/`);
    };

    const activeParentKey = useMemo(() => {
        const cleanUrl = url.split('?')[0];
        const found =
            visibleItems.find((item) => cleanUrl === item.href) ??
            visibleItems.find(
                (item) => matchesHref(cleanUrl, item.href) || item.children?.some((c) => matchesHref(cleanUrl, c.href)),
            );
        return found?.key ?? 'dashboard';
    }, [url, visibleItems]);

    const [openGroups, setOpenGroups] = useState<Record<string, boolean>>({});
    const navRef = useRef<HTMLElement | null>(null);

    useEffect(() => {
        if (activeParentKey && activeParentKey !== 'dashboard') {
            setOpenGroups((prev) => ({ ...prev, [activeParentKey]: true }));
        }
    }, [activeParentKey]);

    useEffect(() => {
        const timer = window.setTimeout(() => {
            const activeEl = navRef.current?.querySelector<HTMLElement>('[data-active-nav="true"]');
            activeEl?.scrollIntoView({ block: 'center', behavior: 'smooth' });
        }, 50);
        return () => window.clearTimeout(timer);
    }, [url, openGroups, collapsed]);

    const toggleGroup = (key: string) => {
        setOpenGroups((prev) => ({ ...prev, [key]: !prev[key] }));
    };

    const content = (
        <div className="relative flex h-full flex-col overflow-hidden bg-[#0B4249] text-white">
            {/* Brand Header */}
            <div className="relative z-10 flex h-[var(--header-height)] shrink-0 items-center justify-between border-b border-white/10 px-4">
                <Link href="/dashboard" className="flex items-center gap-3 overflow-hidden" onClick={onCloseMobile}>
                    <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-white/15 p-1.5 ring-1 ring-white/20">
                        <img
                            src="/asset/rahmie/icons/mark-white.svg"
                            alt="Rahmie Clinic"
                            className="h-full w-full object-contain"
                        />
                    </div>
                    {!collapsed && (
                        <div className="min-w-0">
                            <p className="truncate text-sm font-bold leading-tight">Rahmie Clinic</p>
                            <p className="truncate text-[11px] text-white/75">Klinik Kecantikan</p>
                        </div>
                    )}
                </Link>
                <button
                    type="button"
                    onClick={onCloseMobile}
                    aria-label="Tutup menu navigasi"
                    className="flex h-10 w-10 items-center justify-center rounded-lg text-white/80 hover:bg-white/10 lg:hidden"
                >
                    <Icon name="x" size={20} />
                </button>
            </div>

            {/* Scrollable Navigation with Submenus */}
            <nav
                ref={navRef}
                aria-label="Menu utama"
                className="relative z-10 flex-1 space-y-0.5 overflow-y-auto px-2.5 py-3"
            >
                {visibleItems.map((item) => {
                    const hasChildren = Boolean(item.children?.length);
                    const isParentActive = activeParentKey === item.key;
                    const isExpanded = Boolean(openGroups[item.key]);

                    if (!hasChildren || collapsed) {
                        return (
                            <Link
                                key={item.key}
                                href={item.href}
                                onClick={onCloseMobile}
                                data-active-nav={isParentActive ? 'true' : undefined}
                                title={collapsed ? item.label : undefined}
                                className={cn(
                                    'flex min-h-10 items-center gap-3 rounded-[var(--radius-control)] px-3 py-2 text-[13px] font-medium transition-colors',
                                    isParentActive
                                        ? 'bg-[#146C70] text-white shadow-xs'
                                        : 'text-white/85 hover:bg-white/10 hover:text-white',
                                )}
                            >
                                <Icon name={item.icon} size={18} />
                                {!collapsed && <span className="truncate">{item.label}</span>}
                            </Link>
                        );
                    }

                    return (
                        <div key={item.key} className="space-y-0.5">
                            <button
                                type="button"
                                onClick={() => toggleGroup(item.key)}
                                aria-expanded={isExpanded}
                                className={cn(
                                    'flex min-h-10 w-full items-center justify-between gap-2 rounded-[var(--radius-control)] px-3 py-2 text-left text-[13px] font-medium transition-colors',
                                    isParentActive
                                        ? 'bg-[#146C70] text-white shadow-xs'
                                        : 'text-white/85 hover:bg-white/10 hover:text-white',
                                )}
                            >
                                <span className="flex min-w-0 items-center gap-3">
                                    <Icon name={item.icon} size={18} />
                                    <span className="truncate">{item.label}</span>
                                </span>
                                <Icon
                                    name={isExpanded ? 'chevron-down' : 'chevron-right'}
                                    size={15}
                                    className="text-white/65"
                                />
                            </button>

                            {isExpanded && item.children && (
                                <div className="ml-4 space-y-0.5 border-l border-white/15 pl-3 py-0.5">
                                    {item.children.map((sub) => {
                                        const cleanUrl = url.split('?')[0];
                                        const subBase = sub.href.split('?')[0];
                                        const hasLongerSiblingMatch = item.children?.some((other) => {
                                            const otherBase = other.href.split('?')[0];
                                            return (
                                                otherBase.length > subBase.length && matchesHref(cleanUrl, other.href)
                                            );
                                        });
                                        const isSubActive = sub.href.includes('?')
                                            ? url === sub.href
                                            : matchesHref(cleanUrl, sub.href) && !hasLongerSiblingMatch;
                                        return (
                                            <Link
                                                key={sub.href}
                                                href={sub.href}
                                                onClick={onCloseMobile}
                                                data-active-nav={isSubActive ? 'true' : undefined}
                                                className={cn(
                                                    'flex min-h-9 items-center rounded-md px-2.5 py-1.5 text-xs transition-colors',
                                                    isSubActive
                                                        ? 'bg-white/15 font-semibold text-white'
                                                        : 'text-white/75 hover:bg-white/10 hover:text-white',
                                                )}
                                            >
                                                <span className="truncate">{sub.label}</span>
                                            </Link>
                                        );
                                    })}
                                </div>
                            )}
                        </div>
                    );
                })}
            </nav>
        </div>
    );

    return (
        <>
            <aside
                className={cn(
                    'hidden shrink-0 transition-[width] duration-[var(--duration-normal)] lg:block',
                    collapsed ? 'w-[var(--sidebar-rail-width)]' : 'w-[var(--sidebar-width)]',
                )}
            >
                <div className="sticky top-0 h-dvh">{content}</div>
            </aside>

            {mobileOpen && (
                <div className="fixed inset-0 z-[var(--z-drawer)] flex lg:hidden" role="dialog" aria-modal="true">
                    <div className="fixed inset-0 bg-slate-900/50" onClick={onCloseMobile} aria-hidden="true" />
                    <div className="relative z-10 w-[272px] max-w-[85vw]">{content}</div>
                </div>
            )}
        </>
    );
}
