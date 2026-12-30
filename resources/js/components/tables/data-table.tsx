import type { ReactNode } from 'react';
import { EmptyState } from '@/components/feedback/empty-state';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

export interface ColumnDef<T> {
    key: string;
    header: string;
    align?: 'left' | 'right';
    render: (row: T) => ReactNode;
}

interface DataTableProps<T> {
    caption: string;
    columns: ColumnDef<T>[];
    rows: T[];
    getRowId: (row: T) => string;
    loading?: boolean;
    emptyTitle?: string;
    emptyDescription?: string;
    mobileRenderer?: (row: T) => ReactNode;
}

export function DataTable<T>({
    caption,
    columns,
    rows,
    getRowId,
    loading = false,
    emptyTitle = 'Belum ada data',
    emptyDescription = 'Data akan tampil di sini setelah ditambahkan.',
    mobileRenderer,
}: DataTableProps<T>) {
    if (loading) {
        return (
            <div className="space-y-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4">
                <Skeleton className="h-10 w-full" />
                <Skeleton className="h-12 w-full" />
                <Skeleton className="h-12 w-full" />
            </div>
        );
    }

    if (rows.length === 0) {
        return <EmptyState title={emptyTitle} description={emptyDescription} />;
    }

    return (
        <div className="rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] shadow-[var(--shadow-card)]">
            {mobileRenderer && (
                <div className="divide-y divide-[var(--color-border)] md:hidden">
                    {rows.map((row) => (
                        <div key={getRowId(row)} className="p-4">
                            {mobileRenderer(row)}
                        </div>
                    ))}
                </div>
            )}

            <div className={cn('overflow-x-auto', mobileRenderer ? 'hidden md:block' : 'block')}>
                <table className="w-full border-collapse text-left text-sm">
                    <caption className="sr-only">{caption}</caption>
                    <thead>
                        <tr className="border-b border-[var(--color-border)] bg-[var(--color-surface-muted)]">
                            {columns.map((col) => (
                                <th
                                    key={col.key}
                                    scope="col"
                                    className={cn(
                                        'whitespace-nowrap px-4 py-3 text-xs font-semibold uppercase tracking-wide text-[var(--color-text-muted)]',
                                        col.align === 'right' && 'text-right',
                                    )}
                                >
                                    {col.header}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[var(--color-border)]">
                        {rows.map((row) => (
                            <tr key={getRowId(row)} className="hover:bg-[var(--color-surface-muted)]/60">
                                {columns.map((col) => (
                                    <td
                                        key={col.key}
                                        className={cn(
                                            'whitespace-nowrap px-4 py-3 text-[var(--color-text)]',
                                            col.align === 'right' && 'text-right tabular-nums',
                                        )}
                                    >
                                        {col.render(row)}
                                    </td>
                                ))}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </div>
    );
}
