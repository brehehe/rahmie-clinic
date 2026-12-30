import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

export type BadgeTone = 'neutral' | 'primary' | 'success' | 'warning' | 'danger' | 'info' | 'treatment';

const toneClasses: Record<BadgeTone, string> = {
    neutral: 'bg-[var(--color-surface-muted)] text-[var(--color-text-muted)] border-[var(--color-border)]',
    primary: 'bg-[var(--color-primary-soft)] text-[var(--color-primary-active)] border-[#b7e1d8]',
    success: 'bg-[var(--color-success-soft)] text-[var(--color-success)] border-[#bbf7d0]',
    warning: 'bg-[var(--color-warning-soft)] text-[var(--color-warning)] border-[#fde68a]',
    danger: 'bg-[var(--color-danger-soft)] text-[var(--color-danger)] border-[#fecaca]',
    info: 'bg-[var(--color-info-soft)] text-[var(--color-info)] border-[#bfdbfe]',
    treatment: 'bg-[var(--color-treatment-soft)] text-[var(--color-treatment)] border-[#e9d5ff]',
};

interface BadgeProps {
    tone?: BadgeTone;
    className?: string;
    children: ReactNode;
}

export function Badge({ tone = 'neutral', className, children }: BadgeProps) {
    return (
        <span
            className={cn(
                'inline-flex items-center gap-1.5 whitespace-nowrap rounded-full border px-2.5 py-0.5 text-xs font-medium',
                toneClasses[tone],
                className,
            )}
        >
            {children}
        </span>
    );
}
