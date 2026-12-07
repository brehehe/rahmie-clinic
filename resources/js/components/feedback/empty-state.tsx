import type { ReactNode } from 'react';
import { Icon, type IconName } from '@/components/ui/icon';

interface EmptyStateProps {
    title: string;
    description: string;
    icon?: IconName;
    action?: ReactNode;
}

export function EmptyState({ title, description, icon = 'info', action }: EmptyStateProps) {
    return (
        <div className="flex flex-col items-center justify-center rounded-[var(--radius-card)] border border-dashed border-[var(--color-border)] bg-[var(--color-surface)] px-6 py-10 text-center">
            <span className="flex h-12 w-12 items-center justify-center rounded-full bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
                <Icon name={icon} size={24} />
            </span>
            <h3 className="mt-3 text-base font-semibold text-[var(--color-text)]">{title}</h3>
            <p className="mt-1 max-w-md text-sm text-[var(--color-text-muted)]">{description}</p>
            {action && <div className="mt-4">{action}</div>}
        </div>
    );
}
