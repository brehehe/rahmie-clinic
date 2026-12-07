import { Link } from '@inertiajs/react';
import { Card } from '@/components/cards/card';
import { Icon, type IconName } from '@/components/ui/icon';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

type StatTone = 'primary' | 'info' | 'danger' | 'treatment' | 'warning';

interface StatCardProps {
    label: string;
    value: string;
    periodLabel?: string;
    delta?: string | null;
    deltaTone?: 'positive' | 'negative' | 'neutral';
    icon: IconName;
    tone?: StatTone;
    loading?: boolean;
    href?: string;
}

const iconToneClasses: Record<StatTone, string> = {
    primary: 'bg-[var(--color-primary-soft)] text-[var(--color-primary)]',
    info: 'bg-[var(--color-info-soft)] text-[var(--color-info)]',
    danger: 'bg-[var(--color-danger-soft)] text-[var(--color-danger)]',
    treatment: 'bg-[var(--color-treatment-soft)] text-[var(--color-treatment)]',
    warning: 'bg-[var(--color-warning-soft)] text-[var(--color-warning)]',
};

const deltaToneClasses = {
    positive: 'text-[var(--color-success)]',
    negative: 'text-[var(--color-danger)]',
    neutral: 'text-[var(--color-text-muted)]',
};

export function StatCard({
    label,
    value,
    periodLabel,
    delta,
    deltaTone = 'neutral',
    icon,
    tone = 'primary',
    loading = false,
    href,
}: StatCardProps) {
    if (loading) {
        return (
            <Card className="flex flex-col gap-3">
                <Skeleton className="h-4 w-24" />
                <Skeleton className="h-8 w-32" />
                <Skeleton className="h-3 w-20" />
            </Card>
        );
    }

    const content = (
        <div className="flex items-start gap-3.5">
            <div
                className={cn('flex h-11 w-11 shrink-0 items-center justify-center rounded-xl', iconToneClasses[tone])}
            >
                <Icon name={icon} size={22} />
            </div>
            <div className="min-w-0 flex-1">
                <p className="truncate text-xs font-medium text-[var(--color-text-muted)]">{label}</p>
                <p className="mt-1 text-xl font-bold tracking-tight text-[var(--color-text)] tabular-nums md:text-2xl">
                    {value}
                </p>
                {(delta || periodLabel) && (
                    <div className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs">
                        {delta && (
                            <span className={cn('font-semibold tabular-nums', deltaToneClasses[deltaTone])}>
                                {delta}
                            </span>
                        )}
                        {periodLabel && <span className="text-[var(--color-text-muted)]">{periodLabel}</span>}
                    </div>
                )}
            </div>
        </div>
    );

    if (href) {
        return (
            <Link
                href={href}
                className="block rounded-[var(--radius-card)] transition-shadow hover:shadow-md focus-visible:outline-2"
            >
                <Card>{content}</Card>
            </Link>
        );
    }

    return <Card>{content}</Card>;
}
