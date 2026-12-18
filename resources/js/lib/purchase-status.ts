import type { BadgeTone } from '@/components/ui/badge';

const statuses: { value: string; label: string; tone: BadgeTone }[] = [
    { value: 'draft', label: 'Draft', tone: 'neutral' },
    { value: 'approved', label: 'Disetujui', tone: 'primary' },
    { value: 'sent', label: 'Dikirim', tone: 'info' },
    { value: 'pending', label: 'Menunggu persetujuan LPB', tone: 'warning' },
    { value: 'partially_received', label: 'Diterima sebagian', tone: 'warning' },
    { value: 'received', label: 'Diterima', tone: 'success' },
    { value: 'cancelled', label: 'Dibatalkan', tone: 'danger' },
];

export const purchaseStatusOptions = statuses.map(({ value, label }) => ({ value, label }));

export function purchaseStatus(status: string) {
    const match = statuses.find(({ value }) => value === status);
    return { label: match?.label ?? (status || 'Tidak diketahui'), tone: match?.tone ?? 'neutral' };
}
