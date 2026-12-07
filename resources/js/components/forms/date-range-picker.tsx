import { useEffect, useMemo, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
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

function toLocalYmd(d: Date): string {
    return toYmd(d.getFullYear(), d.getMonth(), d.getDate());
}

function formatShortDate(value: string): string {
    const parsed = parseYmd(value);
    if (!parsed) return '-';
    return `${String(parsed.day).padStart(2, '0')} ${MONTHS_SHORT_ID[parsed.month]} ${parsed.year}`;
}

function buildMonthCells(year: number, month: number): { ymd: string; day: number; inMonth: boolean }[] {
    const firstDay = new Date(year, month, 1).getDay();
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    const daysInPrev = new Date(year, month, 0).getDate();
    const cells: { ymd: string; day: number; inMonth: boolean }[] = [];

    for (let i = firstDay - 1; i >= 0; i--) {
        const d = daysInPrev - i;
        const pm = month === 0 ? 11 : month - 1;
        const py = month === 0 ? year - 1 : year;
        cells.push({ ymd: toYmd(py, pm, d), day: d, inMonth: false });
    }
    for (let d = 1; d <= daysInMonth; d++) {
        cells.push({ ymd: toYmd(year, month, d), day: d, inMonth: true });
    }
    const remaining = 42 - cells.length;
    for (let d = 1; d <= remaining; d++) {
        const nm = month === 11 ? 0 : month + 1;
        const ny = month === 11 ? year + 1 : year;
        cells.push({ ymd: toYmd(ny, nm, d), day: d, inMonth: false });
    }
    return cells;
}

function buildPresets(): { label: string; start: string; end: string }[] {
    const now = new Date();
    const today = toLocalYmd(now);
    const d7 = new Date(now);
    d7.setDate(now.getDate() - 6);
    const d30 = new Date(now);
    d30.setDate(now.getDate() - 29);
    const monthStart = toLocalYmd(new Date(now.getFullYear(), now.getMonth(), 1));
    const prevMonthStart = toLocalYmd(new Date(now.getFullYear(), now.getMonth() - 1, 1));
    const prevMonthEnd = toLocalYmd(new Date(now.getFullYear(), now.getMonth(), 0));
    const yearStart = toLocalYmd(new Date(now.getFullYear(), 0, 1));

    return [
        { label: 'Hari Ini', start: today, end: today },
        { label: '7 Hari Terakhir', start: toLocalYmd(d7), end: today },
        { label: '30 Hari Terakhir', start: toLocalYmd(d30), end: today },
        { label: 'Bulan Ini', start: monthStart, end: today },
        { label: 'Bulan Lalu', start: prevMonthStart, end: prevMonthEnd },
        { label: 'Tahun Ini', start: yearStart, end: today },
    ];
}

export function DateRangePicker({
    label = 'Rentang Tanggal',
    startDate,
    endDate,
    onApply,
}: {
    label?: string;
    startDate: string;
    endDate: string;
    onApply: (nextStart: string, nextEnd: string) => void;
}) {
    const todayYmd = useMemo(() => toLocalYmd(new Date()), []);
    const presets = useMemo(() => buildPresets(), []);

    const [open, setOpen] = useState(false);
    const [draftStart, setDraftStart] = useState(startDate);
    const [draftEnd, setDraftEnd] = useState(endDate);
    const [hoverDate, setHoverDate] = useState<string | null>(null);
    const [pickingEnd, setPickingEnd] = useState(false);

    const initialBase = parseYmd(startDate) ?? parseYmd(todayYmd)!;
    const [leftYear, setLeftYear] = useState(initialBase.year);
    const [leftMonth, setLeftMonth] = useState(initialBase.month);

    const rootRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        setDraftStart(startDate);
        setDraftEnd(endDate);
    }, [startDate, endDate]);

    useEffect(() => {
        if (!open) return;
        const onPointerDown = (e: MouseEvent) => {
            if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
                setOpen(false);
                setPickingEnd(false);
                setHoverDate(null);
            }
        };
        const onKeyDown = (e: KeyboardEvent) => {
            if (e.key === 'Escape') {
                setOpen(false);
                setPickingEnd(false);
                setHoverDate(null);
            }
        };
        document.addEventListener('mousedown', onPointerDown);
        document.addEventListener('keydown', onKeyDown);
        return () => {
            document.removeEventListener('mousedown', onPointerDown);
            document.removeEventListener('keydown', onKeyDown);
        };
    }, [open]);

    const rightMonth = leftMonth === 11 ? 0 : leftMonth + 1;
    const rightYear = leftMonth === 11 ? leftYear + 1 : leftYear;

    const leftCells = useMemo(() => buildMonthCells(leftYear, leftMonth), [leftYear, leftMonth]);
    const rightCells = useMemo(() => buildMonthCells(rightYear, rightMonth), [rightYear, rightMonth]);

    const stepMonths = (delta: number) => {
        const next = new Date(leftYear, leftMonth + delta, 1);
        setLeftYear(next.getFullYear());
        setLeftMonth(next.getMonth());
    };

    const handleDayClick = (ymd: string) => {
        if (!pickingEnd) {
            setDraftStart(ymd);
            setDraftEnd('');
            setPickingEnd(true);
            return;
        }
        if (ymd < draftStart) {
            setDraftEnd(draftStart);
            setDraftStart(ymd);
        } else {
            setDraftEnd(ymd);
        }
        setPickingEnd(false);
        setHoverDate(null);
    };

    const effectiveEnd = pickingEnd && hoverDate ? hoverDate : draftEnd;
    const rangeMin = draftStart && effectiveEnd ? (draftStart <= effectiveEnd ? draftStart : effectiveEnd) : draftStart;
    const rangeMax = draftStart && effectiveEnd ? (draftStart <= effectiveEnd ? effectiveEnd : draftStart) : draftStart;

    const renderMonth = (
        year: number,
        month: number,
        cells: { ymd: string; day: number; inMonth: boolean }[],
        nav: 'left' | 'right',
    ) => (
        <div className="w-60">
            <div className="mb-2 flex items-center justify-between">
                {nav === 'left' ? (
                    <button
                        type="button"
                        onClick={() => stepMonths(-1)}
                        aria-label="Bulan sebelumnya"
                        className="flex h-7 w-7 items-center justify-center rounded-md border border-slate-200 text-xs font-semibold text-slate-600 hover:bg-slate-100"
                    >
                        ‹
                    </button>
                ) : (
                    <span className="w-7" />
                )}
                <span className="text-xs font-semibold text-slate-800">
                    {MONTHS_ID[month]} {year}
                </span>
                {nav === 'right' ? (
                    <button
                        type="button"
                        onClick={() => stepMonths(1)}
                        aria-label="Bulan berikutnya"
                        className="flex h-7 w-7 items-center justify-center rounded-md border border-slate-200 text-xs font-semibold text-slate-600 hover:bg-slate-100"
                    >
                        ›
                    </button>
                ) : (
                    <span className="w-7" />
                )}
            </div>
            <div className="mb-1 grid grid-cols-7 text-center text-[11px] font-medium text-slate-400">
                {WEEKDAYS_ID.map((d) => (
                    <div key={d} className="py-1">
                        {d}
                    </div>
                ))}
            </div>
            <div className="grid grid-cols-7 gap-y-0.5 text-center text-xs">
                {cells.map((cell) => {
                    const isStart = Boolean(rangeMin && cell.ymd === rangeMin);
                    const isEnd = Boolean(rangeMax && cell.ymd === rangeMax);
                    const inRange = Boolean(rangeMin && rangeMax && cell.ymd > rangeMin && cell.ymd < rangeMax);
                    const isToday = cell.ymd === todayYmd;

                    return (
                        <button
                            key={cell.ymd}
                            type="button"
                            onClick={() => handleDayClick(cell.ymd)}
                            onMouseEnter={() => {
                                if (pickingEnd) setHoverDate(cell.ymd);
                            }}
                            className={`flex h-8 w-full items-center justify-center transition ${
                                isStart || isEnd
                                    ? 'rounded-md bg-teal-600 font-semibold text-white'
                                    : inRange
                                      ? 'bg-teal-50 font-medium text-teal-800'
                                      : cell.inMonth
                                        ? 'rounded-md text-slate-800 hover:bg-slate-100'
                                        : 'rounded-md text-slate-400 hover:bg-slate-50'
                            } ${isToday && !isStart && !isEnd ? 'ring-1 ring-teal-500/60 font-semibold' : ''}`}
                        >
                            {cell.day}
                        </button>
                    );
                })}
            </div>
        </div>
    );

    const hasRange = Boolean(startDate && endDate);

    return (
        <div ref={rootRef} className="relative">
            {label && <label className="mb-1 block text-xs font-medium text-slate-700">{label}</label>}
            <button
                type="button"
                onClick={() => {
                    if (!open) {
                        setDraftStart(startDate);
                        setDraftEnd(endDate);
                        setPickingEnd(false);
                        setHoverDate(null);
                        const parsed = parseYmd(startDate) ?? parseYmd(todayYmd)!;
                        setLeftYear(parsed.year);
                        setLeftMonth(parsed.month);
                    }
                    setOpen((prev) => !prev);
                }}
                className="flex h-9 min-w-64 items-center justify-between gap-2.5 rounded-lg border border-slate-200 bg-white px-3 text-left text-sm text-slate-800 shadow-xs transition hover:border-slate-300 focus:border-teal-600 focus:outline-none focus:ring-2 focus:ring-teal-600/15"
            >
                <span className="flex items-center gap-2">
                    <Icon name="calendar" size={15} className="shrink-0 text-teal-600" />
                    <span className={hasRange ? 'font-medium text-slate-800' : 'text-slate-400'}>
                        {hasRange
                            ? `${formatShortDate(startDate)} – ${formatShortDate(endDate)}`
                            : 'Pilih rentang tanggal'}
                    </span>
                </span>
                <Icon name="chevron-down" size={14} className="shrink-0 text-slate-400" />
            </button>

            {open && (
                <div className="absolute left-0 top-full z-50 mt-1.5 rounded-xl border border-slate-200 bg-white p-3.5 shadow-xl">
                    <div className="flex flex-col gap-4 sm:flex-row">
                        <div className="flex flex-wrap gap-1 border-b border-slate-100 pb-3 sm:w-36 sm:flex-col sm:border-b-0 sm:border-r sm:pb-0 sm:pr-3">
                            <span className="mb-1 hidden text-[11px] font-semibold uppercase tracking-wide text-slate-400 sm:block">
                                Periode Cepat
                            </span>
                            {presets.map((preset) => {
                                const active = startDate === preset.start && endDate === preset.end;
                                return (
                                    <button
                                        key={preset.label}
                                        type="button"
                                        onClick={() => {
                                            setDraftStart(preset.start);
                                            setDraftEnd(preset.end);
                                            setPickingEnd(false);
                                            setOpen(false);
                                            onApply(preset.start, preset.end);
                                        }}
                                        className={`rounded-md px-2.5 py-1.5 text-left text-xs font-medium transition ${
                                            active
                                                ? 'bg-teal-600 text-white'
                                                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
                                        }`}
                                    >
                                        {preset.label}
                                    </button>
                                );
                            })}
                        </div>

                        <div>
                            <div className="flex flex-col gap-4 md:flex-row">
                                {renderMonth(leftYear, leftMonth, leftCells, 'left')}
                                {renderMonth(rightYear, rightMonth, rightCells, 'right')}
                            </div>

                            <div className="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-2.5">
                                <span className="text-xs text-slate-500">
                                    {pickingEnd ? (
                                        <span className="font-medium text-teal-700">
                                            Pilih tanggal akhir (mulai: {formatShortDate(draftStart)})
                                        </span>
                                    ) : draftStart && draftEnd ? (
                                        <>
                                            <strong className="text-slate-800">{formatShortDate(draftStart)}</strong>
                                            {' – '}
                                            <strong className="text-slate-800">{formatShortDate(draftEnd)}</strong>
                                        </>
                                    ) : (
                                        'Pilih tanggal mulai'
                                    )}
                                </span>
                                <div className="flex items-center gap-1.5">
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="outline"
                                        onClick={() => {
                                            setOpen(false);
                                            setPickingEnd(false);
                                            setHoverDate(null);
                                        }}
                                    >
                                        Batal
                                    </Button>
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="primary"
                                        disabled={!draftStart}
                                        onClick={() => {
                                            const finalStart = draftStart;
                                            const finalEnd = draftEnd || draftStart;
                                            setOpen(false);
                                            setPickingEnd(false);
                                            setHoverDate(null);
                                            onApply(finalStart, finalEnd);
                                        }}
                                    >
                                        Terapkan
                                    </Button>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}
