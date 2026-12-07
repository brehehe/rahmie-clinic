import { router } from '@inertiajs/react';
import { Icon } from '@/components/ui/icon';
import type { BranchSummary } from '@/types';

interface BranchSelectorProps {
    branches: BranchSummary[];
    activeBranchId: string | null;
    className?: string;
}

export function BranchSelector({ branches, activeBranchId, className }: BranchSelectorProps) {
    if (branches.length === 0) {
        return null;
    }

    const handleChange = (branchId: string) => {
        if (!branchId || branchId === activeBranchId) {
            return;
        }
        router.post('/branch-switch', { branch_id: branchId }, { preserveScroll: true });
    };

    return (
        <div className={className}>
            <label htmlFor="branch-selector" className="sr-only">
                Pilih cabang aktif
            </label>
            <div className="relative flex items-center">
                <Icon
                    name="building"
                    size={16}
                    className="pointer-events-none absolute left-3 text-[var(--color-primary)]"
                />
                <select
                    id="branch-selector"
                    value={activeBranchId ?? branches[0]?.id ?? ''}
                    onChange={(e) => handleChange(e.target.value)}
                    disabled={branches.length <= 1}
                    className="min-h-10 appearance-none rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] py-1.5 pr-8 pl-9 text-sm font-medium text-[var(--color-text)] disabled:cursor-default disabled:bg-[var(--color-surface-muted)]"
                >
                    {branches.map((branch) => (
                        <option key={branch.id} value={branch.id}>
                            {branch.code} — {branch.name}
                        </option>
                    ))}
                </select>
                {branches.length > 1 && (
                    <Icon
                        name="chevron-down"
                        size={16}
                        className="pointer-events-none absolute right-2.5 text-[var(--color-text-muted)]"
                    />
                )}
            </div>
        </div>
    );
}
