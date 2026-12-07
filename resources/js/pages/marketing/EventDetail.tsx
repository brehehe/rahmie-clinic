import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { formatDateId, formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface PromotionRow {
    id: string;
    name: string;
    description: string | null;
    startAt: string;
    endAt: string;
    isActive: boolean;
}

interface PromotionItemRow {
    id: string;
    targetType: string;
    targetName: string;
    discountType: string;
    discountAmount: number;
}

interface MarketingOption {
    id: string;
    name: string;
    extra?: string | null;
}

export default function EventDetailView({
    promotion,
    items,
    products,
    treatments,
}: {
    promotion: PromotionRow;
    items: PromotionItemRow[];
    products: MarketingOption[];
    treatments: MarketingOption[];
}) {
    const [targetType, setTargetType] = useState<'product' | 'treatment'>('product');
    const [targetId, setTargetId] = useState(products[0]?.id ?? '');
    const [discountType, setDiscountType] = useState<'nominal' | 'percent'>('nominal');
    const [discountAmount, setDiscountAmount] = useState(0);
    const [submitting, setSubmitting] = useState(false);

    const targetOptions = (targetType === 'product' ? products : treatments).map((o) => ({
        value: o.id,
        label: o.extra ? `${o.extra} — ${o.name}` : o.name,
    }));

    const handleAddItem = (e: React.FormEvent) => {
        e.preventDefault();
        if (!targetId || discountAmount <= 0) {
            toast.error('Pilih produk/tindakan dan isi nilai diskon > 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/marketing/event-discounts',
            {
                promotion_id: promotion.id,
                target_type: targetType,
                target_id: targetId,
                discount_type: discountType,
                discount_amount: discountAmount,
            },
            {
                onSuccess: () => {
                    toast.success('Item diskon event berhasil ditambahkan.');
                    setDiscountAmount(0);
                },
                onError: () => toast.error('Gagal menambahkan item diskon.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<PromotionItemRow>[] = [
        {
            key: 'targetType',
            header: 'Tipe',
            render: (r) => (
                <StatusBadge
                    label={r.targetType === 'treatment' ? 'Tindakan' : 'Produk'}
                    tone={r.targetType === 'treatment' ? 'info' : 'primary'}
                />
            ),
        },
        {
            key: 'targetName',
            header: 'Produk / Tindakan',
            render: (r) => <span className="font-medium">{r.targetName}</span>,
        },
        {
            key: 'discountAmount',
            header: 'Potongan Diskon',
            align: 'right',
            render: (r) =>
                r.discountType === 'percent' ? (
                    <strong className="text-rose-600">{r.discountAmount}%</strong>
                ) : (
                    <strong className="text-rose-600">
                        <Money amount={r.discountAmount} />
                    </strong>
                ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Button
                    type="button"
                    size="sm"
                    variant="danger"
                    onClick={() =>
                        router.post(`/marketing/event-discounts/${r.id}/delete`, {}, { preserveScroll: true })
                    }
                >
                    Hapus
                </Button>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title={`${promotion.name} — Rahmie Clinic`} />
            <PageHeader
                title={promotion.name}
                description={`Periode: ${formatDateId(promotion.startAt)} — ${formatDateId(promotion.endAt)}`}
                actions={
                    <div className="flex gap-2">
                        <Link href="/marketing/events">
                            <Button type="button" variant="secondary">
                                ← Daftar Event
                            </Button>
                        </Link>
                        <Link href={`/marketing/events/${promotion.id}/edit`}>
                            <Button type="button" variant="outline">
                                Edit Event
                            </Button>
                        </Link>
                    </div>
                }
            />

            <div className="mb-5 flex items-center justify-between rounded-xl border border-slate-200 bg-white p-4">
                <p className="text-sm text-slate-600">{promotion.description ?? 'Tidak ada deskripsi tambahan.'}</p>
                <StatusBadge
                    label={promotion.isActive ? 'Aktif' : 'Nonaktif'}
                    tone={promotion.isActive ? 'success' : 'neutral'}
                />
            </div>

            <form
                onSubmit={handleAddItem}
                className="mb-5 grid grid-cols-1 gap-3 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-12 sm:items-end"
            >
                <div className="sm:col-span-2">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Target</label>
                    <select
                        value={targetType}
                        onChange={(e) => {
                            const next = e.target.value === 'treatment' ? 'treatment' : 'product';
                            setTargetType(next);
                            setTargetId((next === 'product' ? products : treatments)[0]?.id ?? '');
                        }}
                        className="h-10 w-full rounded-lg border border-slate-300 bg-white px-2.5 text-sm"
                    >
                        <option value="product">Produk</option>
                        <option value="treatment">Tindakan</option>
                    </select>
                </div>
                <div className="sm:col-span-4">
                    <SelectSearch
                        label={targetType === 'product' ? 'Pilih Produk' : 'Pilih Tindakan'}
                        value={targetId}
                        onChange={setTargetId}
                        options={targetOptions}
                    />
                </div>
                <div className="sm:col-span-2">
                    <label className="mb-1 block text-xs font-medium text-slate-700">Tipe Diskon</label>
                    <select
                        value={discountType}
                        onChange={(e) => setDiscountType(e.target.value === 'percent' ? 'percent' : 'nominal')}
                        className="h-10 w-full rounded-lg border border-slate-300 bg-white px-2.5 text-sm"
                    >
                        <option value="nominal">Nominal (Rp)</option>
                        <option value="percent">Persen (%)</option>
                    </select>
                </div>
                <div className="sm:col-span-2">
                    <label className="mb-1 block text-xs font-medium text-slate-700">
                        Nilai {discountType === 'percent' ? '(%)' : '(Rp)'}
                    </label>
                    <input
                        type="text"
                        inputMode="numeric"
                        value={discountType === 'percent' ? discountAmount : formatThousandsId(discountAmount)}
                        onChange={(e) =>
                            setDiscountAmount(
                                discountType === 'percent'
                                    ? Math.min(100, Math.max(0, Number(e.target.value) || 0))
                                    : parseDigitsId(e.target.value),
                            )
                        }
                        className="h-10 w-full rounded-lg border border-slate-300 px-3 text-sm"
                    />
                </div>
                <div className="sm:col-span-2">
                    <Button type="submit" className="w-full" disabled={submitting}>
                        + Tambah Diskon
                    </Button>
                </div>
            </form>

            <DataTable
                caption="Daftar Item Diskon pada Event Ini"
                columns={columns}
                rows={items}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada item diskon"
                emptyDescription="Tambahkan produk atau tindakan yang mendapat diskon pada event ini."
            />
        </AppShell>
    );
}
