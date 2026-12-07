import { Link, usePage } from '@inertiajs/react';
import { Icon, type IconName } from '@/components/ui/icon';
import { cn } from '@/lib/cn';
import type { SharedProps } from '@/types';

interface MobileNavProps {
    onOpenMenu: () => void;
}

interface BottomNavItem {
    label: string;
    href?: string;
    icon: IconName;
    permission?: string;
    action?: 'menu';
}

const bottomItems: BottomNavItem[] = [
    { label: 'Dashboard', href: '/dashboard', icon: 'home' },
    { label: 'Pendaftaran', href: '/registrations', icon: 'calendar', permission: 'visits.view' },
    { label: 'Transaksi', href: '/pos', icon: 'credit-card', permission: 'payments.collect' },
    { label: 'Persediaan', href: '/inventory/stocks', icon: 'package', permission: 'inventory.view' },
    { label: 'Laporan', href: '/reports/pharmacy-summary', icon: 'bar-chart', permission: 'reports.view' },
    { label: 'Menu', icon: 'menu', action: 'menu' },
];

export function MobileNav({ onOpenMenu }: MobileNavProps) {
    const { url, props } = usePage<SharedProps>();
    const permissions = props.auth?.permissions ?? [];

    const visible = bottomItems.filter((item) => !item.permission || permissions.includes(item.permission)).slice(0, 5);

    return (
        <nav
            aria-label="Navigasi bawah mobile"
            className="fixed inset-x-0 bottom-0 z-[var(--z-header)] border-t border-[var(--color-border)] bg-[var(--color-surface)] pb-[env(safe-area-inset-bottom)] lg:hidden"
        >
            <div
                className="grid h-[var(--bottom-nav-height)] items-center px-1"
                style={{ gridTemplateColumns: `repeat(${Math.max(visible.length, 1)}, minmax(0, 1fr))` }}
            >
                {visible.map((item) => {
                    if (item.action === 'menu') {
                        return (
                            <button
                                key={item.label}
                                type="button"
                                onClick={onOpenMenu}
                                className="flex min-h-11 flex-col items-center justify-center gap-0.5 rounded-lg text-[11px] font-medium text-[var(--color-text-muted)]"
                            >
                                <Icon name={item.icon} size={20} />
                                <span>{item.label}</span>
                            </button>
                        );
                    }

                    const active = item.href ? url === item.href || url.startsWith(`${item.href}/`) : false;
                    return (
                        <Link
                            key={item.label}
                            href={item.href ?? '/dashboard'}
                            className={cn(
                                'flex min-h-11 flex-col items-center justify-center gap-0.5 rounded-lg px-1 text-[11px] font-medium',
                                active ? 'font-semibold text-[var(--color-primary)]' : 'text-[var(--color-text-muted)]',
                            )}
                        >
                            <Icon name={item.icon} size={20} />
                            <span className="max-w-full truncate">{item.label}</span>
                        </Link>
                    );
                })}
            </div>
        </nav>
    );
}
