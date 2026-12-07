import { Link } from '@inertiajs/react';
import { Icon } from '@/components/ui/icon';

interface PermissionDeniedProps {
    title?: string;
    description?: string;
}

export function PermissionDenied({
    title = 'Akses dibatasi',
    description = 'Anda tidak memiliki izin untuk mengakses halaman atau data ini.',
}: PermissionDeniedProps) {
    return (
        <div className="flex flex-col items-center justify-center rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] px-6 py-12 text-center">
            <span className="flex h-12 w-12 items-center justify-center rounded-full bg-[var(--color-warning-soft)] text-[var(--color-warning)]">
                <Icon name="alert-triangle" size={24} />
            </span>
            <h2 className="mt-3 text-lg font-semibold text-[var(--color-text)]">{title}</h2>
            <p className="mt-1 max-w-md text-sm text-[var(--color-text-muted)]">{description}</p>
            <Link
                href="/dashboard"
                className="mt-4 inline-flex min-h-10 items-center rounded-[var(--radius-control)] bg-[var(--color-primary)] px-4 text-sm font-medium text-white hover:bg-[var(--color-primary-hover)]"
            >
                Kembali ke Dashboard
            </Link>
        </div>
    );
}
