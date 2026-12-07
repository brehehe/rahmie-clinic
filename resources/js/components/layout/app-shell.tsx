import { useState, type ReactNode } from 'react';
import { ToastViewport } from '@/components/feedback/toast';
import { MobileNav } from '@/components/layout/mobile-nav';
import { Sidebar } from '@/components/layout/sidebar';
import { Topbar } from '@/components/layout/topbar';

interface AppShellProps {
    children: ReactNode;
}

export function AppShell({ children }: AppShellProps) {
    const [collapsed, setCollapsed] = useState(false);
    const [mobileOpen, setMobileOpen] = useState(false);

    return (
        <div className="flex min-h-dvh bg-[var(--color-background)] text-[var(--color-text)]">
            <Sidebar collapsed={collapsed} mobileOpen={mobileOpen} onCloseMobile={() => setMobileOpen(false)} />

            <div className="flex min-w-0 flex-1 flex-col">
                <Topbar onToggleSidebar={() => setCollapsed((c) => !c)} onOpenMobileMenu={() => setMobileOpen(true)} />

                <main className="min-w-0 flex-1 px-4 py-5 pb-24 sm:px-6 lg:px-8 lg:py-6 lg:pb-8">{children}</main>
            </div>

            <MobileNav onOpenMenu={() => setMobileOpen(true)} />
            <ToastViewport />
        </div>
    );
}
