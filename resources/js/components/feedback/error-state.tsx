import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';

interface ErrorStateProps {
    title?: string;
    description: string;
    onRetry?: () => void;
}

export function ErrorState({ title = 'Terjadi gangguan memuat data', description, onRetry }: ErrorStateProps) {
    return (
        <div
            role="alert"
            className="flex flex-col items-center justify-center rounded-[var(--radius-card)] border border-[#fecaca] bg-[var(--color-danger-soft)] px-6 py-8 text-center"
        >
            <Icon name="alert-triangle" size={28} className="text-[var(--color-danger)]" />
            <h3 className="mt-2.5 text-base font-semibold text-[var(--color-danger)]">{title}</h3>
            <p className="mt-1 max-w-md text-sm text-[var(--color-text)]">{description}</p>
            {onRetry && (
                <Button variant="outline" size="sm" onClick={onRetry} className="mt-4">
                    Coba Lagi
                </Button>
            )}
        </div>
    );
}
