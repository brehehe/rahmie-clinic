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
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface PromotionItemRow {
    id: string;
    promotionId: string;
    promotionName: string;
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

export default function EventDiscounts({
    items,
    promotions,
    products,
    treatments,
    filters,
}: {
    items: PromotionItemRow[];
    promotions: MarketingOption[];
    products: MarketingOption[];
    treatments: MarketingOption[];
    filters: { promotion_id?: string | null; target_type?: string | null };
}) {
    const [promoFilter, setPromoFilter] = useState(filters.promotion_id ?? '');
    const [typeFilter, setTypeFilter] = useState(filters.target_type ?? 'all');
    const [openCreate, setOpenCreate] = useState(false);

    const [promotionId, setPromotionId] = useState(promotions[0]?.id ?? '');
    const [targetType, setTargetType] = useState<'product' | 'treatment'>('product');
    const [targetId, setTargetId] = useState(products[0]?.id ?? '');
    const [discountType, setDiscountType] = useState<'nominal' | 'percent'>('nominal');
    const [discountAmount, setDiscountAmount] = useState(0);
    const [submitting, setSubmitting] = useState(false);

    const applyFilter = (nextPromo: string, nextType: string) => {
        router.get(
            '/marketing/event-discounts',
            {
                promotion_id: nextPromo || undefined,
                target_type: nextType !== 'all' ? nextType : undefined,
            },
            { preserveState: true, replace: true },
        );
    };

    const handleCreate = (e: React.FormEvent) => {
        e.preventDefault();
        if (!promotionId || !targetId || discountAmount <= 0) {
            toast.error('Pilih event, item, dan nilai diskon > 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/marketing/event-discounts',
            {
                promotion_id: promotionId,
                target_type: targetType,
                target_id: targetId,
                discount_type: discountType,
                discount_amount: discountAmount,
            },
            {
                onSuccess: () => {
                    toast.success('Diskon event produk berhasil ditambahkan.');
                    setOpenCreate(false);
                    setDiscountAmount(0);
                },
                onError: () => toast.error('Gagal menambahkan diskon event.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<PromotionItemRow>[] = [
        {
            key: 'promotionName',
            header: 'Event Promo',
            render: (r) => (
                <Link href={`/marketing/events/${r.promotionId}`} className="font-medium text-teal-700 hover:underline">
                    {r.promotionName}
                </Link>
            ),
        },
        {
            key: 'targetType',
            header: 'Kategori',
            render: (r) => (
                <StatusBadge
                    label={r.targetType === 'treatment' ? 'Tindakan' : 'Produk'}
                    tone={r.targetType === 'treatment' ? 'info' : 'primary'}
                />
            ),
        },
        { key: 'targetName', header: 'Produk / Tindakan', render: (r) => r.targetName },
        {
            key: 'discountAmount',
            header: 'Nilai Diskon',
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
            <Head title="Diskon by Event Produk — Rahmie Clinic" />
            <PageHeader
                title="Diskon by Event Produk"
                description="Atur potongan harga khusus produk dan tindakan berdasarkan event promo aktif."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Tambah Diskon Event
                    </Button>
                }
            />

            <div className="mb-4 flex flex-wrap gap-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <div className="w-64">
                    <SelectSearch
                        label=""
                        value={promoFilter}
                        onChange={(v) => {
                            setPromoFilter(v);
                            applyFilter(v, typeFilter);
                        }}
                        options={[
                            { value: '', label: 'Semua Event Promo' },
                            ...promotions.map((p) => ({ value: p.id, label: p.name })),
                        ]}
                    />
                </div>
                <div className="w-44">
                    <SelectSearch
                        label=""
                        value={typeFilter}
                        onChange={(v) => {
                            setTypeFilter(v);
                            applyFilter(promoFilter, v);
                        }}
                        options={[
                            { value: 'all', label: 'Produk & Tindakan' },
                            { value: 'product', label: 'Produk Saja' },
                            { value: 'treatment', label: 'Tindakan Saja' },
                        ]}
                    />
                </div>
            </div>

            <DataTable
                caption="Daftar Diskon Event Produk & Tindakan"
                columns={columns}
                rows={items}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada aturan diskon event"
                emptyDescription="Klik '+ Tambah Diskon Event' untuk menetapkan potongan harga pada produk/tindakan."
            />

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Tambah Diskon Event Produk" size="md">
                <form onSubmit={handleCreate} className="space-y-3.5">
                    <SelectSearch
                        label="Event Promo *"
                        value={promotionId}
                        onChange={setPromotionId}
                        options={promotions.map((p) => ({ value: p.id, label: p.name }))}
                        createHref="/marketing/events/create"
                        createLabel="Buat Event Promo Baru"
                    />
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Target</label>
                        <select
                            value={targetType}
                            onChange={(e) => {
                                const next = e.target.value === 'treatment' ? 'treatment' : 'product';
                                setTargetType(next);
                                setTargetId((next === 'product' ? products : treatments)[0]?.id ?? '');
                            }}
                            className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                        >
                            <option value="product">Produk</option>
                            <option value="treatment">Tindakan</option>
                        </select>
                    </div>
                    <SelectSearch
                        label={targetType === 'product' ? 'Produk *' : 'Tindakan *'}
                        value={targetId}
                        onChange={setTargetId}
                        options={(targetType === 'product' ? products : treatments).map((o) => ({
                            value: o.id,
                            label: o.extra ? `${o.extra} — ${o.name}` : o.name,
                        }))}
                    />
                    <div className="grid grid-cols-2 gap-3">
                        <div>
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
                        <div>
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
                    </div>
                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Diskon'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
