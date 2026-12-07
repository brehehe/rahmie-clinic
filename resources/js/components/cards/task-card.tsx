import { Link } from '@inertiajs/react';
import { Card } from '@/components/cards/card';
import { Icon, type IconName } from '@/components/ui/icon';
import { cn } from '@/lib/cn';

export interface TaskMetric {
    label: string;
    count: number;
    tone?: 'normal' | 'warning' | 'danger';
}

interface TaskCardProps {
    title: string;
    icon: IconName;
    href?: string;
    metrics: TaskMetric[];
}

const countToneClasses = {
    normal: 'text-[var(--color-text)]',
    warning: 'text-[var(--color-warning)]',
    danger: 'text-[var(--color-danger)]',
};

export function TaskCard({ title, icon, href, metrics }: TaskCardProps) {
    const inner = (
        <div className="flex flex-col gap-3">
            <div className="flex items-center justify-between gap-2 border-b border-[var(--color-border)] pb-2.5">
                <div className="flex items-center gap-2">
                    <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
                        <Icon name={icon} size={18} />
                    </span>
                    <h3 className="text-sm font-semibold text-[var(--color-text)]">{title}</h3>
                </div>
                {href && <Icon name="chevron-right" size={16} className="text-[var(--color-text-muted)]" />}
            </div>
            <dl className="flex flex-col gap-2">
                {metrics.map((metric) => (
                    <div key={metric.label} className="flex items-center justify-between gap-2 text-xs">
                        <dt className="text-[var(--color-text-muted)]">{metric.label}</dt>
                        <dd className={cn('font-semibold tabular-nums', countToneClasses[metric.tone ?? 'normal'])}>
                            {metric.count}
                        </dd>
                    </div>
                ))}
            </dl>
        </div>
    );

    if (href) {
        return (
            <Link href={href} className="block rounded-[var(--radius-card)] transition-shadow hover:shadow-md">
                <Card>{inner}</Card>
            </Link>
        );
    }

    return <Card>{inner}</Card>;
}
