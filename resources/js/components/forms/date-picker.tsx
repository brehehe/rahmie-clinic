import { useEffect, useMemo, useRef, useState } from 'react';
import { Icon } from '@/components/ui/icon';

const MONTHS_ID = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
] as const;

const MONTHS_SHORT_ID = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'] as const;

const WEEKDAYS_ID = ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'] as const;

function parseYmd(value: string): { year: number; month: number; day: number } | null {
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value.trim());
    if (!m) return null;
    const year = Number(m[1]);
    const month = Number(m[2]) - 1;
    const day = Number(m[3]);
    if (month < 0 || month > 11 || day < 1 || day > 31) return null;
    return { year, month, day };
}

function toYmd(year: number, month: number, day: number): string {
    return `${String(year).padStart(4, '0')}-${String(month + 1).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
}

function formatDisplayDate(value: string): string {
    const parsed = parseYmd(value);
    if (!parsed) return 'Pilih tanggal';
    return `${String(parsed.day).padStart(2, '0')} ${MONTHS_SHORT_ID[parsed.month]} ${parsed.year}`;
}

function getTodayYmd(): string {
    const now = new Date();
    return toYmd(now.getFullYear(), now.getMonth(), now.getDate());
}

export function DatePicker({
    label,
    value,
    onChange,
    min,
    max,
}: {
    label?: string;
    value: string;
    onChange: (nextValue: string) => void;
    min?: string;
    max?: string;
}) {
    const todayYmd = useMemo(() => getTodayYmd(), []);
    const parsedValue = useMemo(() => parseYmd(value), [value]);
    const parsedToday = useMemo(() => parseYmd(todayYmd)!, [todayYmd]);

    const [open, setOpen] = useState(false);
    const [viewYear, setViewYear] = useState(parsedValue?.year ?? parsedToday.year);
    const [viewMonth, setViewMonth] = useState(parsedValue?.month ?? parsedToday.month);
    const rootRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (parsedValue) {
            setViewYear(parsedValue.year);
            setViewMonth(parsedValue.month);
        }
    }, [parsedValue]);

    useEffect(() => {
        if (!open) return;
        const onPointerDown = (e: MouseEvent) => {
            if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
                setOpen(false);
            }
        };
        const onKeyDown = (e: KeyboardEvent) => {
            if (e.key === 'Escape') setOpen(false);
        };
        document.addEventListener('mousedown', onPointerDown);
        document.addEventListener('keydown', onKeyDown);
        return () => {
            document.removeEventListener('mousedown', onPointerDown);
            document.removeEventListener('keydown', onKeyDown);
        };
    }, [open]);

    const calendarCells = useMemo(() => {
        const firstDayOfMonth = new Date(viewYear, viewMonth, 1).getDay();
        const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
        const daysInPrevMonth = new Date(viewYear, viewMonth, 0).getDate();
        const cells: { ymd: string; day: number; inMonth: boolean }[] = [];

        for (let i = firstDayOfMonth - 1; i >= 0; i--) {
            const d = daysInPrevMonth - i;
            const prevMonth = viewMonth === 0 ? 11 : viewMonth - 1;
            const prevYear = viewMonth === 0 ? viewYear - 1 : viewYear;
            cells.push({ ymd: toYmd(prevYear, prevMonth, d), day: d, inMonth: false });
        }

        for (let d = 1; d <= daysInMonth; d++) {
            cells.push({ ymd: toYmd(viewYear, viewMonth, d), day: d, inMonth: true });
        }

        const remaining = 42 - cells.length;
        for (let d = 1; d <= remaining; d++) {
            const nextMonth = viewMonth === 11 ? 0 : viewMonth + 1;
            const nextYear = viewMonth === 11 ? viewYear + 1 : viewYear;
            cells.push({ ymd: toYmd(nextYear, nextMonth, d), day: d, inMonth: false });
        }

        return cells;
    }, [viewYear, viewMonth]);

    const yearOptions = useMemo(() => {
        const base = parsedToday.year;
        const years: number[] = [];
        for (let y = base - 5; y <= base + 2; y++) years.push(y);
        if (!years.includes(viewYear)) years.push(viewYear);
        return years.sort((a, b) => a - b);
    }, [parsedToday.year, viewYear]);

    const stepMonth = (delta: number) => {
        const next = new Date(viewYear, viewMonth + delta, 1);
        setViewYear(next.getFullYear());
        setViewMonth(next.getMonth());
    };

    return (
        <div ref={rootRef} className="relative">
            {label && <label className="mb-1 block text-xs font-medium text-slate-700">{label}</label>}
            <button
                type="button"
                onClick={() => setOpen((prev) => !prev)}
                className="flex h-9 w-full items-center justify-between gap-2 rounded-lg border border-slate-200 bg-white px-3 text-left text-sm text-slate-800 shadow-xs transition hover:border-slate-300 focus:border-teal-600 focus:outline-none focus:ring-2 focus:ring-teal-600/15"
            >
                <span className={parsedValue ? 'font-medium text-slate-800' : 'text-slate-400'}>
                    {formatDisplayDate(value)}
                </span>
                <Icon name="calendar" size={15} className="shrink-0 text-slate-400" />
            </button>

            {open && (
                <div className="absolute left-0 top-full z-50 mt-1.5 w-72 rounded-xl border border-slate-200 bg-white p-3 shadow-lg">
                    <div className="mb-2.5 flex items-center justify-between gap-1.5">
                        <button
                            type="button"
                            onClick={() => stepMonth(-1)}
                            aria-label="Bulan sebelumnya"
                            className="flex h-7 w-7 items-center justify-center rounded-md border border-slate-200 text-xs font-semibold text-slate-600 hover:bg-slate-100"
                        >
                            ‹
                        </button>
                        <div className="flex items-center gap-1">
                            <select
                                aria-label="Pilih bulan"
                                value={viewMonth}
                                onChange={(e) => setViewMonth(Number(e.target.value))}
                                className="h-7 rounded-md border border-slate-200 bg-white px-1.5 text-xs font-medium text-slate-800 focus:border-teal-600 focus:outline-none"
                            >
                                {MONTHS_ID.map((mName, idx) => (
                                    <option key={mName} value={idx}>
                                        {mName}
                                    </option>
                                ))}
                            </select>
                            <select
                                aria-label="Pilih tahun"
                                value={viewYear}
                                onChange={(e) => setViewYear(Number(e.target.value))}
                                className="h-7 rounded-md border border-slate-200 bg-white px-1.5 text-xs font-medium text-slate-800 focus:border-teal-600 focus:outline-none"
                            >
                                {yearOptions.map((y) => (
                                    <option key={y} value={y}>
                                        {y}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <button
                            type="button"
                            onClick={() => stepMonth(1)}
                            aria-label="Bulan berikutnya"
                            className="flex h-7 w-7 items-center justify-center rounded-md border border-slate-200 text-xs font-semibold text-slate-600 hover:bg-slate-100"
                        >
                            ›
                        </button>
                    </div>

                    <div className="mb-1 grid grid-cols-7 text-center text-[11px] font-medium text-slate-400">
                        {WEEKDAYS_ID.map((day) => (
                            <div key={day} className="py-1">
                                {day}
                            </div>
                        ))}
                    </div>

                    <div className="grid grid-cols-7 gap-0.5 text-center text-xs">
                        {calendarCells.map((cell) => {
                            const disabled =
                                (min !== undefined && min !== '' && cell.ymd < min) ||
                                (max !== undefined && max !== '' && cell.ymd > max);
                            const isSelected = cell.ymd === value;
                            const isToday = cell.ymd === todayYmd;

                            return (
                                <button
                                    key={cell.ymd}
                                    type="button"
                                    disabled={disabled}
                                    onClick={() => {
                                        onChange(cell.ymd);
                                        setOpen(false);
                                    }}
                                    className={`flex h-8 w-full items-center justify-center rounded-md transition ${
                                        isSelected
                                            ? 'bg-teal-600 font-semibold text-white'
                                            : disabled
                                              ? 'cursor-not-allowed text-slate-300'
                                              : cell.inMonth
                                                ? 'text-slate-800 hover:bg-teal-50 hover:text-teal-700'
                                                : 'text-slate-400 hover:bg-slate-100'
                                    } ${isToday && !isSelected ? 'ring-1 ring-teal-500/60 font-semibold' : ''}`}
                                >
                                    {cell.day}
                                </button>
                            );
                        })}
                    </div>

                    <div className="mt-2.5 flex items-center justify-between border-t border-slate-100 pt-2">
                        <span className="text-[11px] text-slate-400">
                            {parsedValue ? formatDisplayDate(value) : 'Belum dipilih'}
                        </span>
                        <button
                            type="button"
                            onClick={() => {
                                onChange(todayYmd);
                                setOpen(false);
                            }}
                            className="rounded-md px-2 py-1 text-xs font-medium text-teal-700 hover:bg-teal-50"
                        >
                            Hari Ini
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}
