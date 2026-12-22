import { useEffect, useMemo, useRef, useState } from 'react';
import { Icon } from '@/components/ui/icon';
import { cn } from '@/lib/cn';

export interface SelectSearchMultipleOption {
    value: string;
    label: string;
    description?: string;
}

interface SelectSearchMultipleProps {
    label?: string;
    options: SelectSearchMultipleOption[];
    values: string[];
    onChange: (values: string[]) => void;
    placeholder?: string;
    searchPlaceholder?: string;
    emptyMessage?: string;
    disabled?: boolean;
    lockedValues?: string[];
    error?: string;
    className?: string;
}

export function SelectSearchMultiple({
    label,
    options,
    values,
    onChange,
    placeholder = 'Pilih satu atau lebih...',
    searchPlaceholder = 'Cari...',
    emptyMessage = 'Data tidak ditemukan.',
    disabled = false,
    lockedValues = [],
    error,
    className,
}: SelectSearchMultipleProps) {
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const rootRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        const handleClickOutside = (e: MouseEvent) => {
            if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
                setOpen(false);
            }
        };
        document.addEventListener('mousedown', handleClickOutside);
        return () => document.removeEventListener('mousedown', handleClickOutside);
    }, []);

    const selectedSet = useMemo(() => new Set(values), [values]);
    const lockedSet = useMemo(() => new Set(lockedValues), [lockedValues]);

    const filtered = useMemo(() => {
        const q = query.trim().toLowerCase();
        if (!q) return options;
        return options.filter(
            (o) => o.label.toLowerCase().includes(q) || o.description?.toLowerCase().includes(q),
        );
    }, [options, query]);

    const toggleValue = (val: string) => {
        if (lockedSet.has(val) && selectedSet.has(val)) return;
        if (selectedSet.has(val)) {
            onChange(values.filter((v) => v !== val));
        } else {
            onChange([...values, val]);
        }
    };

    const selectedOptions = useMemo(
        () => options.filter((o) => selectedSet.has(o.value)),
        [options, selectedSet],
    );

    return (
        <div ref={rootRef} className={cn('relative', className)}>
            {label && <label className="mb-1 block text-xs font-medium text-slate-700">{label}</label>}

            <button
                type="button"
                disabled={disabled}
                onClick={() => setOpen((prev) => !prev)}
                className={cn(
                    'flex min-h-10 w-full items-center justify-between gap-2 rounded-lg border bg-white px-3 py-1.5 text-left text-sm transition-colors',
                    error
                        ? 'border-rose-400 focus:outline-none'
                        : 'border-slate-300 hover:border-slate-400 focus:border-[var(--color-primary)] focus:outline-none',
                    disabled && 'cursor-not-allowed bg-slate-100 opacity-70',
                )}
            >
                <div className="flex flex-wrap gap-1.5">
                    {selectedOptions.length === 0 ? (
                        <span className="text-slate-400">{placeholder}</span>
                    ) : (
                        selectedOptions.map((opt) => (
                            <span
                                key={opt.value}
                                className="inline-flex items-center gap-1 rounded-md bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-800 ring-1 ring-teal-200"
                            >
                                {opt.label}
                                {lockedSet.has(opt.value) && (
                                    <span className="text-[10px] text-teal-600">(Utama)</span>
                                )}
                            </span>
                        ))
                    )}
                </div>
                <Icon name="chevron-down" size={16} className="shrink-0 text-slate-400" />
            </button>

            {open && !disabled && (
                <div className="absolute z-40 mt-1 w-full rounded-lg border border-slate-200 bg-white shadow-lg">
                    <div className="border-b border-slate-100 p-2">
                        <input
                            type="text"
                            value={query}
                            onChange={(e) => setQuery(e.target.value)}
                            placeholder={searchPlaceholder}
                            className="w-full rounded-md border border-slate-200 px-2.5 py-1.5 text-xs focus:border-[var(--color-primary)] focus:outline-none"
                            autoFocus
                        />
                    </div>
                    <div className="max-h-56 overflow-y-auto p-1">
                        {filtered.length === 0 ? (
                            <div className="px-3 py-2 text-xs text-slate-500">{emptyMessage}</div>
                        ) : (
                            filtered.map((opt) => {
                                const checked = selectedSet.has(opt.value);
                                const isLocked = lockedSet.has(opt.value);
                                return (
                                    <label
                                        key={opt.value}
                                        className={cn(
                                            'flex cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-1.5 text-sm hover:bg-slate-50',
                                            isLocked && 'bg-teal-50/40',
                                        )}
                                    >
                                        <input
                                            type="checkbox"
                                            checked={checked}
                                            disabled={isLocked && checked}
                                            onChange={() => toggleValue(opt.value)}
                                            className="h-4 w-4 rounded border-slate-300 accent-[var(--color-primary)]"
                                        />
                                        <div className="min-w-0 flex-1">
                                            <div className="truncate font-medium text-slate-800">{opt.label}</div>
                                            {opt.description && (
                                                <div className="truncate text-xs text-slate-500">{opt.description}</div>
                                            )}
                                        </div>
                                    </label>
                                );
                            })
                        )}
                    </div>
                </div>
            )}

            {error && <p className="mt-1 text-xs text-rose-600">{error}</p>}
        </div>
    );
}
