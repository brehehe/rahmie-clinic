import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface PromotionRow {
    id: string;
    name: string;
    description: string | null;
    startAt: string;
    endAt: string;
    isActive: boolean;
    itemCount: number;
}

interface Summary {
    totalCount: number;
    activeCount: number;
    totalItems: number;
}

export default function MarketingEvents({
    promotions,
    summary,
    filters,
}: {
    promotions: PromotionRow[];
    summary: Summary;
    filters: { status?: string | null; search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');

    const applyFilter = (nextStatus: string, nextSearch: string) => {
        router.get(
            '/marketing/events',
            {
                status: nextStatus !== 'all' ? nextStatus : undefined,
                search: nextSearch.trim() || undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const columns: ColumnDef<PromotionRow>[] = [
        {
            key: 'name',
            header: 'Nama Event Promo',
            render: (r) => (
                <div>
                    <Link href={`/marketing/events/${r.id}`} className="font-semibold text-teal-700 hover:underline">
                        {r.name}
                    </Link>
                    {r.description && <p className="line-clamp-1 text-xs text-slate-500">{r.description}</p>}
                </div>
            ),
        },
        {
            key: 'startAt',
            header: 'Periode',
            render: (r) => (
                <span className="text-xs text-slate-600">
                    {formatDateId(r.startAt)} — {formatDateId(r.endAt)}
                </span>
            ),
        },
        {
            key: 'itemCount',
            header: 'Item Promo',
            align: 'right',
            render: (r) => `${formatNumber(r.itemCount)} item`,
        },
        {
            key: 'isActive',
            header: 'Status',
            render: (r) => (
                <StatusBadge label={r.isActive ? 'Aktif' : 'Nonaktif'} tone={r.isActive ? 'success' : 'neutral'} />
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    <Link href={`/marketing/events/${r.id}`}>
                        <Button type="button" size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    <Link href={`/marketing/events/${r.id}/edit`}>
                        <Button type="button" size="sm" variant="outline">
                            Edit
                        </Button>
                    </Link>
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() =>
                            router.post(
                                `/marketing/events/${r.id}/toggle`,
                                {},
                                {
                                    preserveScroll: true,
                                    onSuccess: () => toast.success(`Status event ${r.name} diperbarui.`),
                                },
                            )
                        }
                    >
                        {r.isActive ? 'Nonaktifkan' : 'Aktifkan'}
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Daftar Event Promo — Rahmie Clinic" />
            <PageHeader
                title="Daftar Event Promo"
                description="Kelola kampanye promosi klinik, periode berlaku, dan aturan diskon produk/tindakan."
                actions={
                    <Link href="/marketing/events/create">
                        <Button type="button">
                            <Icon name="plus" size={16} />
                            Buat Event Promo
                        </Button>
                    </Link>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-3">
                <StatCard label="Total Event" value={formatNumber(summary.totalCount)} icon="sparkles" />
                <StatCard
                    label="Event Aktif"
                    value={formatNumber(summary.activeCount)}
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard label="Total Item Diskon" value={formatNumber(summary.totalItems)} icon="tag" tone="info" />
            </div>

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    applyFilter(status, search);
                }}
                className="mb-4 flex flex-wrap items-center gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="min-w-[200px] flex-1">
                    <Input
                        placeholder="Cari nama atau deskripsi event promo..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </div>
                <div className="w-40">
                    <SelectSearch
                        label=""
                        value={status}
                        onChange={(v) => {
                            setStatus(v);
                            applyFilter(v, search);
                        }}
                        options={[
                            { value: 'all', label: 'Semua Status' },
                            { value: 'active', label: 'Aktif' },
                            { value: 'inactive', label: 'Nonaktif' },
                        ]}
                    />
                </div>
                <Button type="submit" variant="secondary">
                    <Icon name="search" size={15} />
                    Cari
                </Button>
            </form>

            <DataTable
                caption="Daftar Event Promo Rahmie Clinic"
                columns={columns}
                rows={promotions}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada event promo"
                emptyDescription="Klik '+ Buat Event Promo' untuk membuat kampanye diskon baru."
            />
        </AppShell>
    );
}
