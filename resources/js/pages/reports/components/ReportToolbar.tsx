import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { DateRangePicker } from '@/components/forms/date-range-picker';
import { SelectSearch } from '@/components/forms/select-search';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import type { SharedProps } from '@/types';

export { downloadCsv } from '@/lib/csv-export';

interface Option {
    id: string;
    name: string;
}

export interface ReportFilterSelectConfig {
    label: string;
    allLabel?: string;
    options: { value: string; label: string }[];
}

interface ReportPagination {
    page: number;
    perPage: number;
    total: number;
    totalPages: number;
    from: number;
    to: number;
    hasMore: boolean;
}

const PER_PAGE_OPTIONS = [10, 25, 50, 100, 200] as const;

function buildPageItems(current: number, totalPages: number): (number | 'ellipsis')[] {
    if (totalPages <= 7) {
        return Array.from({ length: totalPages }, (_, i) => i + 1);
    }
    const items: (number | 'ellipsis')[] = [1];
    const start = Math.max(2, current - 1);
    const end = Math.min(totalPages - 1, current + 1);
    if (start > 2) items.push('ellipsis');
    for (let p = start; p <= end; p++) items.push(p);
    if (end < totalPages - 1) items.push('ellipsis');
    items.push(totalPages);
    return items;
}

export function ReportToolbar({
    basePath,
    options,
    optionParamName = 'branch_id',
    optionAllLabel = 'Cabang aktif',
    initialOptionId,
    initialStartDate,
    initialEndDate,
    initialSearch,
    initialStatus,
    initialCategory,
    initialMethod,
    searchPlaceholder,
    statusFilter,
    categoryFilter,
    methodFilter,
    showDateRange = true,
    exportScopeLabel = 'halaman ini',
    reportKey,
    onExportPdf,
    onExportCsv,
    rowCount,
}: {
    basePath: string;
    options: Option[];
    optionParamName?: 'branch_id' | 'warehouse_id';
    optionAllLabel?: string;
    initialOptionId?: string | null;
    initialStartDate?: string | null;
    initialEndDate?: string | null;
    initialSearch?: string | null;
    initialStatus?: string | null;
    initialCategory?: string | null;
    initialMethod?: string | null;
    searchPlaceholder?: string;
    statusFilter?: ReportFilterSelectConfig;
    categoryFilter?: ReportFilterSelectConfig;
    methodFilter?: ReportFilterSelectConfig;
    showDateRange?: boolean;
    exportScopeLabel?: string;
    reportKey?: string;
    onExportPdf: () => void;
    onExportCsv: () => void;
    rowCount?: number;
}) {
    const { props } = usePage<SharedProps & { pagination?: ReportPagination }>();
    const { pagination } = props;
    const canExport = props.auth.permissions.includes('reports.export');
    const selectedId = initialOptionId ?? '';
    const startDate = initialStartDate ?? '';
    const endDate = initialEndDate ?? '';
    const selectedStatus = initialStatus ?? '';
    const selectedCategory = initialCategory ?? '';
    const selectedMethod = initialMethod ?? '';
    const [searchText, setSearchText] = useState(initialSearch ?? '');
    const currentPerPage = pagination?.perPage ?? 10;
    const [isFiltering, setIsFiltering] = useState(false);
    const requestId = useRef(0);

    useEffect(() => {
        setSearchText(initialSearch ?? '');
    }, [initialSearch]);

    const hasDetailFilters = Boolean(
        (initialSearch ?? '').trim() || selectedStatus || selectedCategory || selectedMethod,
    );

    // The CSV/PDF is built in the browser, so log the access server-side for audit.
    const traceExport = (format: 'csv' | 'pdf') => {
        if (!reportKey) return;
        router.post(
            '/reports/export-log',
            {
                report_key: reportKey,
                format,
                branch_id: selectedId || null,
                start_date: showDateRange && startDate ? startDate : null,
                end_date: showDateRange && endDate ? endDate : null,
                row_count: rowCount ?? pagination?.total ?? 0,
            },
            { preserveScroll: true, preserveState: true },
        );
    };

    const handleExportCsv = () => {
        onExportCsv();
        traceExport('csv');
    };
    const handleExportPdf = () => {
        onExportPdf();
        traceExport('pdf');
    };

    const applyFilter = (
        nextId: string,
        nextStart: string,
        nextEnd: string,
        pageNum = 1,
        perPageNum = currentPerPage,
        detailOverrides?: {
            search?: string;
            status?: string;
            category?: string;
            method?: string;
        },
    ) => {
        const nextSearch = (detailOverrides?.search ?? searchText).trim();
        const nextStatus = detailOverrides?.status ?? selectedStatus;
        const nextCategory = detailOverrides?.category ?? selectedCategory;
        const nextMethod = detailOverrides?.method ?? selectedMethod;
        const id = ++requestId.current;
        router.get(
            basePath,
            {
                [optionParamName]: nextId || undefined,
                start_date: showDateRange && nextStart ? nextStart : undefined,
                end_date: showDateRange && nextEnd ? nextEnd : undefined,
                search: nextSearch || undefined,
                status: nextStatus || undefined,
                category: nextCategory || undefined,
                method: nextMethod || undefined,
                page: pageNum > 1 ? pageNum : undefined,
                per_page: perPageNum !== 10 ? perPageNum : undefined,
            },
            {
                preserveState: true,
                replace: true,
                onStart: () => setIsFiltering(true),
                onFinish: () => {
                    if (requestId.current === id) setIsFiltering(false);
                },
            },
        );
    };

    return (
        <div className="mb-4 space-y-2.5">
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    applyFilter(selectedId, startDate, endDate, 1);
                }}
                className="flex flex-wrap items-end gap-2.5 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="w-56">
                    <SelectSearch
                        label={optionParamName === 'warehouse_id' ? 'Gudang' : 'Cabang'}
                        value={selectedId}
                        onChange={(v) => applyFilter(v, startDate, endDate, 1)}
                        options={[
                            { value: '', label: optionAllLabel },
                            ...options.map((o) => ({ value: o.id, label: o.name })),
                        ]}
                    />
                </div>
                {showDateRange && (
                    <DateRangePicker
                        label="Periode Tanggal"
                        startDate={startDate}
                        endDate={endDate}
                        onApply={(nextStart, nextEnd) => applyFilter(selectedId, nextStart, nextEnd, 1)}
                    />
                )}
                {categoryFilter && (
                    <div className="w-48">
                        <SelectSearch
                            label={categoryFilter.label}
                            value={selectedCategory}
                            onChange={(v) =>
                                applyFilter(selectedId, startDate, endDate, 1, currentPerPage, { category: v })
                            }
                            options={[
                                { value: '', label: categoryFilter.allLabel ?? `Semua ${categoryFilter.label}` },
                                ...categoryFilter.options,
                            ]}
                        />
                    </div>
                )}
                {statusFilter && (
                    <div className="w-48">
                        <SelectSearch
                            label={statusFilter.label}
                            value={selectedStatus}
                            onChange={(v) =>
                                applyFilter(selectedId, startDate, endDate, 1, currentPerPage, { status: v })
                            }
                            options={[
                                { value: '', label: statusFilter.allLabel ?? `Semua ${statusFilter.label}` },
                                ...statusFilter.options,
                            ]}
                        />
                    </div>
                )}
                {methodFilter && (
                    <div className="w-44">
                        <SelectSearch
                            label={methodFilter.label}
                            value={selectedMethod}
                            onChange={(v) =>
                                applyFilter(selectedId, startDate, endDate, 1, currentPerPage, { method: v })
                            }
                            options={[
                                { value: '', label: methodFilter.allLabel ?? `Semua ${methodFilter.label}` },
                                ...methodFilter.options,
                            ]}
                        />
                    </div>
                )}
                {searchPlaceholder && (
                    <div className="flex min-w-[230px] flex-1 items-end gap-1.5 sm:max-w-xs">
                        <div className="flex-1 space-y-1">
                            <label
                                htmlFor="report-toolbar-search"
                                className="block text-xs font-semibold text-slate-700"
                            >
                                Cari Detail
                            </label>
                            <Input
                                id="report-toolbar-search"
                                value={searchText}
                                onChange={(e) => setSearchText(e.target.value)}
                                placeholder={searchPlaceholder}
                            />
                        </div>
                        <Button type="submit" variant="outline" disabled={isFiltering}>
                            Cari
                        </Button>
                    </div>
                )}
                {hasDetailFilters && (
                    <Button
                        type="button"
                        variant="ghost"
                        disabled={isFiltering}
                        onClick={() => {
                            setSearchText('');
                            applyFilter(selectedId, startDate, endDate, 1, currentPerPage, {
                                search: '',
                                status: '',
                                category: '',
                                method: '',
                            });
                        }}
                    >
                        Reset Filter
                    </Button>
                )}
                {canExport && (
                    <div className="ml-auto flex flex-wrap items-center gap-2">
                        <span className="text-xs text-slate-600">
                            {isFiltering ? 'Memuat data…' : `Ekspor ${exportScopeLabel}`}
                        </span>
                        <Button type="button" variant="outline" disabled={isFiltering} onClick={handleExportCsv}>
                            Export CSV
                        </Button>
                        <Button type="button" disabled={isFiltering} onClick={handleExportPdf}>
                            <Icon name="file-text" size={15} />
                            Export PDF
                        </Button>
                    </div>
                )}
            </form>

            {pagination && (
                <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 bg-white px-4 py-2.5 text-xs text-slate-600">
                    <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                        {pagination.total > 0 ? (
                            <span>
                                Menampilkan{' '}
                                <strong className="text-slate-900">
                                    {pagination.from.toLocaleString('id-ID')}–{pagination.to.toLocaleString('id-ID')}
                                </strong>{' '}
                                dari{' '}
                                <strong className="text-slate-900">{pagination.total.toLocaleString('id-ID')}</strong>{' '}
                                data
                            </span>
                        ) : (
                            <span>Tidak ada data yang cocok</span>
                        )}
                        <span className="text-slate-300">·</span>
                        <span>
                            Halaman{' '}
                            <strong className="text-slate-900">{pagination.page.toLocaleString('id-ID')}</strong> dari{' '}
                            <strong className="text-slate-900">{pagination.totalPages.toLocaleString('id-ID')}</strong>
                        </span>
                    </div>

                    <div className="flex flex-wrap items-center gap-3">
                        <label className="flex items-center gap-1.5">
                            <span>Per halaman</span>
                            <select
                                aria-label="Jumlah baris per halaman"
                                value={pagination.perPage}
                                onChange={(e) => {
                                    const nextPer = Number(e.target.value) || 10;
                                    applyFilter(selectedId, startDate, endDate, 1, nextPer);
                                }}
                                className="h-8 rounded-md border border-slate-200 bg-white px-2 text-xs font-medium text-slate-800 focus:border-slate-400 focus:outline-none"
                            >
                                {PER_PAGE_OPTIONS.map((opt) => (
                                    <option key={opt} value={opt}>
                                        {opt}
                                    </option>
                                ))}
                            </select>
                        </label>

                        <div className="flex items-center gap-1">
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                title="Halaman pertama"
                                disabled={pagination.page <= 1}
                                onClick={() => applyFilter(selectedId, startDate, endDate, 1)}
                            >
                                «
                            </Button>
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                title="Halaman sebelumnya"
                                disabled={pagination.page <= 1}
                                onClick={() => applyFilter(selectedId, startDate, endDate, pagination.page - 1)}
                            >
                                ‹
                            </Button>
                            {buildPageItems(pagination.page, pagination.totalPages).map((item, idx) =>
                                item === 'ellipsis' ? (
                                    <span key={`ellipsis-${idx}`} className="px-1.5 text-slate-400">
                                        …
                                    </span>
                                ) : (
                                    <Button
                                        key={item}
                                        type="button"
                                        size="sm"
                                        variant={item === pagination.page ? 'primary' : 'outline'}
                                        onClick={() => applyFilter(selectedId, startDate, endDate, item)}
                                    >
                                        {item.toLocaleString('id-ID')}
                                    </Button>
                                ),
                            )}
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                title="Halaman berikutnya"
                                disabled={!pagination.hasMore}
                                onClick={() => applyFilter(selectedId, startDate, endDate, pagination.page + 1)}
                            >
                                ›
                            </Button>
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                title="Halaman terakhir"
                                disabled={pagination.page >= pagination.totalPages}
                                onClick={() => applyFilter(selectedId, startDate, endDate, pagination.totalPages)}
                            >
                                »
                            </Button>
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}
