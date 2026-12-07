import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

interface CardProps {
    className?: string;
    children: ReactNode;
}

export function Card({ className, children }: CardProps) {
    return (
        <div
            className={cn(
                'rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 shadow-[var(--shadow-card)] md:p-5',
                className,
            )}
        >
            {children}
        </div>
    );
}

export function CardHeader({ className, children }: CardProps) {
    return <div className={cn('mb-3 flex items-center justify-between gap-3', className)}>{children}</div>;
}

export function CardTitle({ className, children }: CardProps) {
    return <h2 className={cn('text-base font-semibold text-[var(--color-text)]', className)}>{children}</h2>;
}
