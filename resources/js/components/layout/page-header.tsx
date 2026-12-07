import type { ReactNode } from 'react';

interface PageHeaderProps {
    title: string;
    description?: string;
    actions?: ReactNode;
}

export function PageHeader({ title, description, actions }: PageHeaderProps) {
    return (
        <div className="mb-6 flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
            <div className="min-w-0 flex-1">
                <h1 className="text-balance text-2xl font-bold tracking-tight text-[var(--color-text)] md:text-[26px]">
                    {title}
                </h1>
                {description && <p className="mt-1 text-sm text-[var(--color-text-muted)]">{description}</p>}
            </div>
            {actions && <div className="flex shrink-0 flex-wrap items-center gap-2 lg:justify-end">{actions}</div>}
        </div>
    );
}
