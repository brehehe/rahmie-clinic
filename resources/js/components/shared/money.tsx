import { cn } from '@/lib/cn';
import { formatRupiah } from '@/lib/formatters';

interface MoneyProps {
    amount: number | null | undefined;
    className?: string;
}

export function Money({ amount, className }: MoneyProps) {
    return <span className={cn('tabular-nums', className)}>{formatRupiah(amount)}</span>;
}
