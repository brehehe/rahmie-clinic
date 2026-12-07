import type { InputHTMLAttributes } from 'react';
import { cn } from '@/lib/cn';

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
    hasError?: boolean;
}

export function Input({ hasError = false, className, ...props }: InputProps) {
    return (
        <input
            aria-invalid={hasError || undefined}
            className={cn(
                'min-h-11 w-full rounded-[var(--radius-control)] border bg-[var(--color-surface)] px-3.5 py-2 text-base text-[var(--color-text)] placeholder:text-[var(--color-text-muted)] md:min-h-10 md:text-sm',
                hasError ? 'border-[var(--color-danger)]' : 'border-[var(--color-control-border)]',
                'disabled:cursor-not-allowed disabled:bg-[var(--color-surface-muted)] disabled:opacity-70',
                className,
            )}
            {...props}
        />
    );
}
