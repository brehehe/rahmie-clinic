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
    const date = parsePgOrIsoDate(iso);
    if (!date) {
        return '—';
    }
    return new Intl.DateTimeFormat('id-ID', {
        timeZone: 'Asia/Jakarta',
        day: '2-digit',
        month: 'short',
        year: 'numeric',
    }).format(date);
}

function parsePgOrIsoDate(raw: string): Date | null {
    const trimmed = raw.trim();
    if (!trimmed) return null;
    if (/^\d{4}-\d{2}-\d{2}$/.test(trimmed)) {
        return new Date(`${trimmed}T00:00:00+07:00`);
    }
    // PostgreSQL timestamp without time zone ::text looks like "2026-12-21 22:56:00" (stored in UTC).
    let normalized = /^\d{4}-\d{2}-\d{2} \d{2}:\d{2}/.test(trimmed) ? trimmed.replace(' ', 'T') : trimmed;
    if (!/(Z|[+-]\d{2}(?::?\d{2})?)$/i.test(normalized)) {
        normalized = `${normalized}Z`;
    }
    const date = new Date(normalized);
    return Number.isNaN(date.getTime()) ? null : date;
}

export function formatDateWib(iso: string | null | undefined): string {
    if (!iso) return '';
    const trimmed = iso.trim();
    if (/^\d{4}-\d{2}-\d{2}$/.test(trimmed)) return trimmed;
    const date = parsePgOrIsoDate(trimmed);
    if (!date) return trimmed.slice(0, 10);
    return new Intl.DateTimeFormat('en-CA', {
        timeZone: 'Asia/Jakarta',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    }).format(date);
}

export function formatDateTimeWib(iso: string | null | undefined): string {
    if (!iso) return '';
    const trimmed = iso.trim();
    if (/^\d{4}-\d{2}-\d{2}$/.test(trimmed)) return trimmed;
    const date = parsePgOrIsoDate(trimmed);
    if (!date) return trimmed;
    const parts = new Intl.DateTimeFormat('en-CA', {
        timeZone: 'Asia/Jakarta',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        hour12: false,
    }).formatToParts(date);
    const get = (type: string) => parts.find((p) => p.type === type)?.value ?? '';
    return `${get('year')}-${get('month')}-${get('day')} ${get('hour')}:${get('minute')} WIB`;
}
