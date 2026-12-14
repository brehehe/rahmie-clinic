import { Link } from '@inertiajs/react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { FormField } from '@/components/forms/form-field';
import { Icon } from '@/components/ui/icon';
import { cn } from '@/lib/cn';

export interface SelectSearchOption {
    value: string;
    label: string;
    description?: string;
}

interface SelectSearchProps {
    id?: string;
    label?: string;
    hideLabel?: boolean;
    compact?: boolean;
    dropdownMinWidth?: number;
    triggerClassName?: string;
    value: string;
    onChange: (value: string) => void;
    options: SelectSearchOption[];
    placeholder?: string;
    emptyOptionLabel?: string;
    required?: boolean;
    disabled?: boolean;
    error?: string;
    searchPlaceholder?: string;
    onSearchChange?: (query: string) => void;
    emptyResultsLabel?: string;
    onCreateNew?: (initialQuery: string) => void;
    createHref?: string;
    createLabel?: string;
}

interface DropdownRect {
    top: number;
    left: number;
    width: number;
    openUpward: boolean;
}

export function SelectSearch({
    id,
    label = '',
    hideLabel = false,
    compact = false,
    dropdownMinWidth,
    triggerClassName,
    value,
    onChange,
    options,
    placeholder = 'Pilih opsi...',
    emptyOptionLabel,
    required,
    disabled,
    error,
    searchPlaceholder = 'Ketik untuk mencari...',
    onSearchChange,
    emptyResultsLabel,
    onCreateNew,
    createHref,
    createLabel = 'Tambah Data Baru',
}: SelectSearchProps) {
    const fieldId = id ?? (label ? label.toLowerCase().replace(/[^a-z0-9]+/g, '-') : undefined);
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [rect, setRect] = useState<DropdownRect | null>(null);
    const triggerRef = useRef<HTMLButtonElement>(null);
    const dropdownRef = useRef<HTMLDivElement>(null);
    const inputRef = useRef<HTMLInputElement>(null);

    const updatePosition = useCallback(() => {
        const el = triggerRef.current;
        if (!el) return;
        const r = el.getBoundingClientRect();
        const spaceBelow = window.innerHeight - r.bottom;
        const openUpward = spaceBelow < 260 && r.top > spaceBelow;
        const width = Math.max(r.width, dropdownMinWidth ?? 0);
        const left = Math.max(8, Math.min(r.left, window.innerWidth - width - 8));
        setRect({
            top: openUpward ? r.top - 6 : r.bottom + 6,
            left,
            width,
            openUpward,
        });
    }, [dropdownMinWidth]);

    useEffect(() => {
        if (!open) return;
        updatePosition();
        const onDocClick = (e: MouseEvent) => {
            const target = e.target as Node;
            if (triggerRef.current?.contains(target) || dropdownRef.current?.contains(target)) {
                return;
            }
            setOpen(false);
        };
        const onReposition = () => updatePosition();
        document.addEventListener('mousedown', onDocClick);
        window.addEventListener('scroll', onReposition, true);
        window.addEventListener('resize', onReposition);
        return () => {
            document.removeEventListener('mousedown', onDocClick);
            window.removeEventListener('scroll', onReposition, true);
            window.removeEventListener('resize', onReposition);
        };
    }, [open, updatePosition]);

    useEffect(() => {
        if (open) {
            setTimeout(() => inputRef.current?.focus(), 10);
        } else {
            setQuery('');
            onSearchChange?.('');
        }
    }, [open, onSearchChange]);

    const selected = useMemo(() => options.find((o) => o.value === value) ?? null, [options, value]);

    const filtered = useMemo(() => {
        const q = query.trim().toLowerCase();
        if (!q || onSearchChange) return options;
        return options.filter(
            (o) =>
                o.label.toLowerCase().includes(q) || (o.description ? o.description.toLowerCase().includes(q) : false),
        );
    }, [options, query, onSearchChange]);

    const dropdownNode =
        open && rect && typeof document !== 'undefined'
            ? createPortal(
                  <div
                      ref={dropdownRef}
                      style={{
                          position: 'fixed',
                          top: rect.top,
                          left: rect.left,
                          width: rect.width,
                          transform: rect.openUpward ? 'translateY(-100%)' : undefined,
                      }}
                      className="z-[70] overflow-hidden rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] shadow-xl"
                  >
                      <div className="border-b border-[var(--color-border)] p-2">
                          <div className="relative">
                              <Icon
                                  name="search"
                                  size={14}
                                  className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-[var(--color-text-muted)]"
                              />
                              <input
                                  ref={inputRef}
                                  type="search"
                                  value={query}
                                  onChange={(e) => {
                                      setQuery(e.target.value);
                                      onSearchChange?.(e.target.value);
                                  }}
                                  placeholder={searchPlaceholder}
                                  className="h-9 w-full rounded-md border border-[var(--color-border)] bg-[var(--color-surface-muted)]/60 pr-2.5 pl-8 text-sm text-[var(--color-text)] focus:border-[var(--color-primary)] focus:bg-[var(--color-surface)] focus:outline-none"
                              />
                          </div>
                      </div>

                      <ul className="max-h-56 overflow-y-auto p-1 text-sm">
                          {emptyOptionLabel && (
                              <li>
                                  <button
                                      type="button"
                                      onClick={() => {
                                          onChange('');
                                          setOpen(false);
                                      }}
                                      className={cn(
                                          'flex w-full items-center justify-between rounded-md px-2.5 py-2 text-left text-xs font-medium hover:bg-[var(--color-primary-soft)]',
                                          value === '' && 'bg-[var(--color-primary-soft)] text-[var(--color-primary)]',
                                      )}
                                  >
                                      <span>{emptyOptionLabel}</span>
                                  </button>
                              </li>
                          )}

                          {filtered.length === 0 ? (
                              <li className="px-3 py-4 text-center text-xs text-[var(--color-text-muted)]">
                                  {emptyResultsLabel ?? `Tidak ditemukan hasil untuk “${query}”`}
                              </li>
                          ) : (
                              filtered.map((opt) => {
                                  const active = opt.value === value;
                                  return (
                                      <li key={opt.value}>
                                          <button
                                              type="button"
                                              onClick={() => {
                                                  onChange(opt.value);
                                                  setOpen(false);
                                              }}
                                              className={cn(
                                                  'flex w-full items-center justify-between gap-2 rounded-md px-2.5 py-2 text-left transition-colors hover:bg-[var(--color-primary-soft)]',
                                                  active &&
                                                      'bg-[var(--color-primary-soft)] font-semibold text-[var(--color-primary)]',
                                              )}
                                          >
                                              <div className="min-w-0">
                                                  <p className="truncate text-xs font-medium">{opt.label}</p>
                                                  {opt.description && (
                                                      <p className="truncate text-[11px] text-[var(--color-text-muted)]">
                                                          {opt.description}
                                                      </p>
                                                  )}
                                              </div>
                                              {active && <Icon name="check-circle" size={14} className="shrink-0" />}
                                          </button>
                                      </li>
                                  );
                              })
                          )}
                      </ul>
                      {(onCreateNew || createHref) && (
                          <div className="border-t border-[var(--color-border)] bg-[var(--color-surface-muted)]/40 p-1.5">
                              {onCreateNew ? (
                                  <button
                                      type="button"
                                      onClick={() => {
                                          const currentQuery = query.trim();
                                          setOpen(false);
                                          onCreateNew(currentQuery);
                                      }}
                                      className="flex w-full items-center gap-1.5 rounded-md px-2.5 py-2 text-left text-xs font-semibold text-[var(--color-primary)] transition-colors hover:bg-[var(--color-primary-soft)]"
                                  >
                                      <Icon name="plus" size={14} />
                                      <span className="truncate">{createLabel}</span>
                                  </button>
                              ) : (
                                  <Link
                                      href={createHref!}
                                      onClick={() => setOpen(false)}
                                      className="flex w-full items-center gap-1.5 rounded-md px-2.5 py-2 text-left text-xs font-semibold text-[var(--color-primary)] transition-colors hover:bg-[var(--color-primary-soft)]"
                                  >
                                      <Icon name="plus" size={14} />
                                      <span className="truncate">{createLabel}</span>
                                  </Link>
                              )}
                          </div>
                      )}
                  </div>,
                  document.body,
              )
            : null;

    const controlNode = (
        <div className="relative">
            <button
                ref={triggerRef}
                id={fieldId}
                type="button"
                disabled={disabled}
                aria-expanded={open}
                onClick={() => setOpen((o) => !o)}
                className={cn(
                    'flex w-full items-center justify-between gap-2 rounded-[var(--radius-control)] border bg-[var(--color-surface)] text-left text-[var(--color-text)] transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-focus)] disabled:cursor-not-allowed disabled:opacity-60',
                    compact ? 'min-h-9 px-2.5 text-xs' : 'min-h-11 px-3 text-base md:min-h-10 md:text-sm',
                    error ? 'border-[var(--color-danger)]' : 'border-[var(--color-control-border)]',
                    triggerClassName,
                )}
            >
                <span className={cn('truncate', !selected && !emptyOptionLabel && 'text-[var(--color-text-muted)]')}>
                    {selected ? selected.label : (emptyOptionLabel ?? placeholder)}
                </span>
                <Icon
                    name="chevron-down"
                    size={compact ? 14 : 16}
                    className="shrink-0 text-[var(--color-text-muted)]"
                />
            </button>
            {dropdownNode}
        </div>
    );

    if (!label || hideLabel) {
        return controlNode;
    }

    return (
        <FormField id={fieldId ?? 'select-search'} label={label} required={required} error={error}>
            {controlNode}
        </FormField>
    );
}
