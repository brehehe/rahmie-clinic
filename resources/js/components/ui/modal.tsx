import { type ReactNode, useEffect } from 'react';
import { Icon } from '@/components/ui/icon';
import { cn } from '@/lib/cn';

interface ModalProps {
    open: boolean;
    onClose: () => void;
    title: string;
    description?: string;
    children: ReactNode;
    footer?: ReactNode;
    size?: 'md' | 'lg' | 'xl' | '2xl' | 'full';
}

const sizeClasses: Record<NonNullable<ModalProps['size']>, string> = {
    md: 'max-w-md',
    lg: 'max-w-2xl',
    xl: 'max-w-4xl',
    '2xl': 'max-w-7xl',
    full: 'h-dvh max-h-dvh max-w-none rounded-none sm:rounded-none',
};

export function Modal({ open, onClose, title, description, children, footer, size = 'lg' }: ModalProps) {
    useEffect(() => {
        if (!open) return;
        const onKeyDown = (e: KeyboardEvent) => {
            if (e.key === 'Escape') onClose();
        };
        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, [open, onClose]);

    if (!open) return null;

    return (
        <div
            className={cn(
                'fixed inset-0 z-[var(--z-dialog)] flex items-end justify-center p-0 sm:items-center',
                size === 'full' ? 'sm:p-0' : 'sm:p-4',
            )}
            role="dialog"
            aria-modal="true"
            aria-labelledby="modal-title"
        >
            <div className="fixed inset-0 bg-slate-900/55 backdrop-blur-[1px]" onClick={onClose} aria-hidden="true" />
            <div
                className={cn(
                    'relative z-10 flex max-h-[92dvh] w-full flex-col overflow-hidden rounded-t-2xl border border-[var(--color-border)] bg-[var(--color-surface)] shadow-xl sm:rounded-[var(--radius-dialog)]',
                    sizeClasses[size],
                )}
            >
                <div className="flex items-start justify-between gap-3 border-b border-[var(--color-border)] px-5 py-4">
                    <div className="min-w-0">
                        <h2 id="modal-title" className="text-lg font-bold text-[var(--color-text)]">
                            {title}
                        </h2>
                        {description && (
                            <p className="mt-0.5 text-xs leading-relaxed text-[var(--color-text-muted)]">
                                {description}
                            </p>
                        )}
                    </div>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label="Tutup modal"
                        className="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg text-[var(--color-text-muted)] hover:bg-[var(--color-surface-muted)] hover:text-[var(--color-text)]"
                    >
                        <Icon name="x" size={18} />
                    </button>
                </div>

                <div
                    className={cn(
                        'flex-1 overflow-y-auto px-5 py-4',
                        !footer && 'pb-[max(1rem,env(safe-area-inset-bottom))]',
                    )}
                >
                    {children}
                </div>
                {footer && (
                    <div className="shrink-0 border-t border-[var(--color-border)] bg-[var(--color-surface)] px-5 py-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
                        {footer}
                    </div>
                )}
            </div>
        </div>
    );
}
