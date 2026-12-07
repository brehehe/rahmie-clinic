import { useEffect, useState } from 'react';
import { Icon, type IconName } from '@/components/ui/icon';
import { cn } from '@/lib/cn';

export type ToastTone = 'success' | 'error' | 'warning' | 'info';

export interface ToastItem {
    id: string;
    title: string;
    message?: string;
    tone: ToastTone;
}

type Listener = (items: ToastItem[]) => void;

let currentToasts: ToastItem[] = [];
const listeners = new Set<Listener>();

function emit() {
    for (const listener of listeners) {
        listener(currentToasts);
    }
}

export function dismissToast(id: string) {
    currentToasts = currentToasts.filter((t) => t.id !== id);
    emit();
}

export function pushToast(item: Omit<ToastItem, 'id'>) {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    currentToasts = [...currentToasts, { ...item, id }];
    emit();
    if (typeof window !== 'undefined') {
        window.setTimeout(() => dismissToast(id), 4000);
    }
}

export const toast = {
    success: (title: string, message?: string) => pushToast({ title, message, tone: 'success' }),
    error: (title: string, message?: string) => pushToast({ title, message, tone: 'error' }),
    warning: (title: string, message?: string) => pushToast({ title, message, tone: 'warning' }),
    info: (title: string, message?: string) => pushToast({ title, message, tone: 'info' }),
};

const toneStyles: Record<ToastTone, { box: string; icon: IconName }> = {
    success: {
        box: 'border-[#BBF7D0] bg-[#ECFDF5] text-[#166534]',
        icon: 'check-circle',
    },
    error: {
        box: 'border-[#FECACA] bg-[#FEF2F2] text-[#B91C1C]',
        icon: 'alert-triangle',
    },
    warning: {
        box: 'border-[#FDE68A] bg-[#FFFBEB] text-[#92400E]',
        icon: 'alert-triangle',
    },
    info: {
        box: 'border-[#BFDBFE] bg-[#EFF6FF] text-[#1D4ED8]',
        icon: 'info',
    },
};

export function ToastViewport() {
    const [items, setItems] = useState<ToastItem[]>(currentToasts);

    useEffect(() => {
        listeners.add(setItems);
        return () => {
            listeners.delete(setItems);
        };
    }, []);

    if (items.length === 0) return null;

    return (
        <div
            aria-live="polite"
            className="pointer-events-none fixed right-4 bottom-20 z-[var(--z-toast)] flex w-[calc(100vw-2rem)] max-w-sm flex-col gap-2 lg:top-20 lg:right-6 lg:bottom-auto"
        >
            {items.map((t) => {
                const style = toneStyles[t.tone];
                return (
                    <div
                        key={t.id}
                        role="status"
                        className={cn(
                            'pointer-events-auto flex items-start justify-between gap-2.5 rounded-[var(--radius-card)] border p-3.5 shadow-lg',
                            style.box,
                        )}
                    >
                        <div className="flex items-start gap-2.5">
                            <Icon name={style.icon} size={18} className="mt-0.5 shrink-0" />
                            <div className="min-w-0 text-xs">
                                <p className="font-bold">{t.title}</p>
                                {t.message && <p className="mt-0.5 opacity-90">{t.message}</p>}
                            </div>
                        </div>
                        <button
                            type="button"
                            onClick={() => dismissToast(t.id)}
                            aria-label="Tutup notifikasi"
                            className="rounded p-0.5 opacity-75 hover:opacity-100"
                        >
                            <Icon name="x" size={14} />
                        </button>
                    </div>
                );
            })}
        </div>
    );
}
