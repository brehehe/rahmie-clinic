import { Link, router, usePage } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { visibleNavigation } from '@/components/layout/sidebar';
import { BranchSelector } from '@/components/shared/branch-selector';
import { Icon } from '@/components/ui/icon';
import type { SharedProps } from '@/types';

interface TopbarProps {
    onToggleSidebar: () => void;
    onOpenMobileMenu: () => void;
}

export function Topbar({ onToggleSidebar, onOpenMobileMenu }: TopbarProps) {
    const { auth } = usePage<SharedProps>().props;
    const user = auth?.user;
    const branches = auth?.branches ?? [];
    const activeBranchId = auth?.activeBranchId ?? null;
    const permissions = auth?.permissions ?? [];
    const roles = auth?.roles ?? [];
    const primaryRole = roles[0] ?? (user ? `@${user.username}` : '');

    const [searchQuery, setSearchQuery] = useState('');
    const [searchOpen, setSearchOpen] = useState(false);

    const searchableRoutes = useMemo(() => {
        const items: { label: string; group: string; href: string }[] = [];
        for (const item of visibleNavigation(permissions, roles)) {
            items.push({ label: item.label, group: 'Menu Utama', href: item.href });
            if (item.children) {
                for (const sub of item.children) {
                    items.push({ label: sub.label, group: item.label, href: sub.href });
                }
            }
        }
        return items;
    }, [permissions, roles]);

    const filteredResults = useMemo(() => {
        const q = searchQuery.trim().toLowerCase();
        if (!q) return [];
        return searchableRoutes
            .filter((item) => item.label.toLowerCase().includes(q) || item.group.toLowerCase().includes(q))
            .slice(0, 6);
    }, [searchQuery, searchableRoutes]);

    const handleLogout = () => {
        router.post('/logout');
    };

    return (
        <header className="sticky top-0 z-[var(--z-header)] flex h-[var(--header-height)] items-center justify-between gap-3 border-b border-[var(--color-border)] bg-[var(--color-surface)] px-4 lg:px-6">
            <div className="flex min-w-0 items-center gap-3">
                <button
                    type="button"
                    onClick={onOpenMobileMenu}
                    aria-label="Buka menu navigasi"
                    className="flex h-11 w-11 items-center justify-center rounded-[var(--radius-control)] text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)] lg:hidden"
                >
                    <Icon name="menu" size={20} />
                </button>
                <button
                    type="button"
                    onClick={onToggleSidebar}
                    aria-label="Ubah lebar sidebar"
                    className="hidden h-10 w-10 items-center justify-center rounded-[var(--radius-control)] text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)] lg:flex"
                >
                    <Icon name="menu" size={20} />
                </button>

                <BranchSelector branches={branches} activeBranchId={activeBranchId} className="hidden sm:block" />
            </div>

            {/* Global Quick Search (Desktop) */}
            <div className="relative hidden max-w-md flex-1 md:block">
                <div className="relative">
                    <input
                        type="search"
                        value={searchQuery}
                        onFocus={() => setSearchOpen(true)}
                        onBlur={() => setTimeout(() => setSearchOpen(false), 160)}
                        onChange={(e) => {
                            setSearchQuery(e.target.value);
                            setSearchOpen(true);
                        }}
                        placeholder="Cari menu..."
                        aria-label="Cari menu"
                        className="h-10 w-full rounded-full border border-[var(--color-border)] bg-[var(--color-surface-muted)]/70 py-2 pr-10 pl-4 text-sm text-[var(--color-text)] placeholder:text-[var(--color-text-muted)] focus:border-[var(--color-primary)] focus:bg-[var(--color-surface)] focus:outline-none"
                    />
                    <Icon
                        name="search"
                        size={16}
                        className="pointer-events-none absolute top-1/2 right-3.5 -translate-y-1/2 text-[var(--color-text-muted)]"
                    />
                </div>

                {searchOpen && filteredResults.length > 0 && (
                    <div className="absolute inset-x-0 top-12 z-30 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-1.5 shadow-lg">
                        {filteredResults.map((res) => (
                            <Link
                                key={`${res.group}-${res.href}-${res.label}`}
                                href={res.href}
                                onClick={() => {
                                    setSearchQuery('');
                                    setSearchOpen(false);
                                }}
                                className="flex items-center justify-between rounded-lg px-3 py-2 text-sm hover:bg-[var(--color-primary-soft)]"
                            >
                                <span className="font-medium text-[var(--color-text)]">{res.label}</span>
                                <span className="text-xs text-[var(--color-text-muted)]">{res.group}</span>
                            </Link>
                        ))}
                    </div>
                )}
            </div>

            <div className="flex items-center gap-1.5 sm:gap-2.5">
                {permissions.includes('prescriptions.verify') && (
                    <Link
                        href="/pharmacy/orders"
                        aria-label="Notifikasi operasional"
                        title="Antrean & Notifikasi"
                        className="relative flex h-11 w-11 items-center justify-center rounded-[var(--radius-control)] text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)] md:h-10 md:w-10"
                    >
                        <Icon name="bell" size={20} />
                    </Link>
                )}
                {permissions.includes('reports.view') && (
                    <Link
                        href="/reports/pharmacy-summary"
                        aria-label="Pusat bantuan & laporan"
                        title="Laporan Operasional"
                        className="hidden h-10 w-10 items-center justify-center rounded-[var(--radius-control)] text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)] sm:flex"
                    >
                        <Icon name="help-circle" size={20} />
                    </Link>
                )}

                {user && (
                    <div className="flex items-center gap-2.5 border-l border-[var(--color-border)] pl-3">
                        <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[var(--color-primary-soft)] text-sm font-semibold text-[var(--color-primary-active)]">
                            {user.name.slice(0, 1).toUpperCase()}
                        </div>
                        <div className="hidden text-left md:block">
                            <p className="max-w-[150px] truncate text-sm font-semibold text-[var(--color-text)]">
                                {user.name}
                            </p>
                            <p className="max-w-[150px] truncate text-xs text-[var(--color-text-muted)]">
                                {primaryRole}
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={handleLogout}
                            aria-label="Keluar dari akun"
                            title="Keluar"
                            className="flex h-11 w-11 items-center justify-center rounded-[var(--radius-control)] text-[var(--color-text-muted)] hover:bg-[var(--color-danger-soft)] hover:text-[var(--color-danger)] md:h-10 md:w-10"
                        >
                            <Icon name="log-out" size={18} />
                        </button>
                    </div>
                )}
            </div>
        </header>
    );
}
