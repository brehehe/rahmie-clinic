const idrFormatter = new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    maximumFractionDigits: 0,
});

const numberFormatter = new Intl.NumberFormat('id-ID');

export function formatRupiah(amount: number | null | undefined): string {
    if (amount === null || amount === undefined || Number.isNaN(amount)) {
        return '—';
    }
    return idrFormatter.format(amount);
}

export function formatRupiahCompact(amount: number | null | undefined): string {
    if (amount === null || amount === undefined || Number.isNaN(amount)) {
        return '—';
    }
    const abs = Math.abs(amount);
    const sign = amount < 0 ? '-' : '';
    const fmt = (val: number) =>
        val
            .toFixed(2)
            .replace(/\.?0+$/, '')
            .replace('.', ',');
    if (abs >= 1_000_000_000) {
        return `${sign}Rp ${fmt(abs / 1_000_000_000)} M`;
    }
    if (abs >= 1_000_000) {
        return `${sign}Rp ${fmt(abs / 1_000_000)} jt`;
    }
    return idrFormatter.format(amount);
}

export function formatNumber(value: number | null | undefined): string {
    if (value === null || value === undefined || Number.isNaN(value)) {
        return '—';
    }
    return numberFormatter.format(value);
}

export function formatThousandsId(value: number): string {
    return numberFormatter.format(Math.max(0, Math.round(value)));
}

export function parseDigitsId(value: string): number {
    const cleaned = value.replace(/[^\d]/g, '');
    return cleaned ? Number(cleaned) : 0;
}

export function formatDateId(iso: string | null | undefined): string {
    if (!iso) {
        return '—';
    }
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) {
        return '—';
    }
    return new Intl.DateTimeFormat('id-ID', {
        timeZone: 'Asia/Jakarta',
        day: '2-digit',
        month: 'short',
        year: 'numeric',
    }).format(date);
}
