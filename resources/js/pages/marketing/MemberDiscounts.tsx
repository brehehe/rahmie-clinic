import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface MemberDiscountRow {
    id: string;
    membershipTier: string;
    targetType: string;
    discountType: string;
    discountValue: number;
    minSpend: number;
    isActive: boolean;
}

const TIER_OPTIONS = [
    { value: 'anggota', label: 'Anggota' },
    { value: 'keluarga', label: 'Keluarga' },
    { value: 'reseller', label: 'Reseller' },
];

export default function MemberDiscounts({
    discounts,
    checkoutEnabled,
}: {
    discounts: MemberDiscountRow[];
    checkoutEnabled: boolean;
}) {
    const [openCreate, setOpenCreate] = useState(false);
    const [tier, setTier] = useState('anggota');
    const [targetType, setTargetType] = useState<'all' | 'product' | 'treatment'>('all');
    const [discountType, setDiscountType] = useState<'percent' | 'nominal'>('percent');
    const [discountValue, setDiscountValue] = useState(0);
    const [minSpend, setMinSpend] = useState(0);
    const [submitting, setSubmitting] = useState(false);

    const handleCreate = (e: React.FormEvent) => {
        e.preventDefault();
        if (discountValue <= 0) {
            toast.error('Nilai diskon harus > 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/marketing/member-discounts',
            {
                membership_tier: tier,
                target_type: targetType,
                discount_type: discountType,
                discount_value: discountValue,
                min_spend: minSpend,
            },
            {
                onSuccess: () => {
                    toast.success(`Aturan diskon tier ${tier} berhasil disimpan.`);
                    setOpenCreate(false);
                },
                onError: () => toast.error('Gagal menyimpan aturan diskon anggota.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<MemberDiscountRow>[] = [
        {
            key: 'membershipTier',
            header: 'Posisi / Tier Anggota',
            render: (r) => <span className="font-semibold text-slate-900">{r.membershipTier}</span>,
        },
        {
            key: 'targetType',
            header: 'Berlaku Untuk',
            render: (r) => (
                <StatusBadge
                    label={
                        r.targetType === 'product' ? 'Produk' : r.targetType === 'treatment' ? 'Tindakan' : 'Semua Item'
                    }
                    tone="info"
                />
            ),
        },
        {
            key: 'discountValue',
            header: 'Potongan Diskon',
            align: 'right',
            render: (r) =>
                r.discountType === 'percent' ? (
                    <strong className="text-teal-700">{r.discountValue}%</strong>
                ) : (
                    <strong className="text-teal-700">
                        <Money amount={r.discountValue} />
                    </strong>
                ),
        },
        {
            key: 'minSpend',
            header: 'Min. Transaksi',
            align: 'right',
            render: (r) => (r.minSpend > 0 ? <Money amount={r.minSpend} /> : 'Tanpa minimum'),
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
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() =>
                            router.post(`/marketing/member-discounts/${r.id}/toggle`, {}, { preserveScroll: true })
                        }
                    >
                        {r.isActive ? 'Nonaktifkan' : 'Aktifkan'}
                    </Button>
                    <Button
                        type="button"
                        size="sm"
                        variant="danger"
                        onClick={() =>
                            router.post(`/marketing/member-discounts/${r.id}/delete`, {}, { preserveScroll: true })
                        }
                    >
                        Hapus
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Diskon by Posisi Anggota — Rahmie Clinic" />
            <PageHeader
                title="Diskon by Posisi Anggota"
                description="Konfigurasi benefit potongan harga otomatis berdasarkan tier keanggotaan pasien."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Tambah Aturan Diskon Tier
                    </Button>
                }
            />

            <div className="mb-5 rounded-xl border border-slate-200 bg-slate-50 px-4 py-3 text-sm text-slate-700">
                {checkoutEnabled
                    ? 'Aturan aktif berlaku di billing POS mandiri dan penjualan langsung apotek. Potongan terbesar per baris yang dipakai.'
                    : 'Penerapan di kasir masih nonaktif. Aturan dapat disiapkan di sini.'}
            </div>

            <DataTable
                caption="Daftar Aturan Diskon Berdasarkan Tier Anggota"
                columns={columns}
                rows={discounts}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada aturan diskon anggota"
                emptyDescription="Tambahkan aturan untuk posisi Anggota, Keluarga, atau Reseller."
            />

            <Modal
                open={openCreate}
                onClose={() => setOpenCreate(false)}
                title="Tambah Diskon Posisi Anggota"
                size="md"
            >
                <form onSubmit={handleCreate} className="space-y-3.5">
                    <div className="grid grid-cols-2 gap-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Tier Anggota{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <select
                                value={tier}
                                onChange={(e) => setTier(e.target.value)}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            >
                                {TIER_OPTIONS.map((t) => (
                                    <option key={t.value} value={t.value}>
                                        {t.label}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Berlaku Untuk</label>
                            <select
                                value={targetType}
                                onChange={(e) =>
                                    setTargetType(
                                        e.target.value === 'product'
                                            ? 'product'
                                            : e.target.value === 'treatment'
                                              ? 'treatment'
                                              : 'all',
                                    )
                                }
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            >
                                <option value="all">Semua (Produk &amp; Tindakan)</option>
                                <option value="product">Produk Saja</option>
                                <option value="treatment">Tindakan Saja</option>
                            </select>
                        </div>
                    </div>
                    <div className="grid grid-cols-2 gap-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Tipe Diskon</label>
                            <select
                                value={discountType}
                                onChange={(e) => setDiscountType(e.target.value === 'nominal' ? 'nominal' : 'percent')}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            >
                                <option value="percent">Persen (%)</option>
                                <option value="nominal">Nominal per unit (Rp)</option>
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Nilai {discountType === 'percent' ? '(%)' : '(Rp)'}
                            </label>
                            <input
                                type="text"
                                inputMode="numeric"
                                value={discountType === 'percent' ? discountValue : formatThousandsId(discountValue)}
                                onChange={(e) =>
                                    setDiscountValue(
                                        discountType === 'percent'
                                            ? Math.min(100, Math.max(0, Number(e.target.value) || 0))
                                            : parseDigitsId(e.target.value),
                                    )
                                }
                                className="h-10 w-full rounded-lg border border-slate-300 px-3 text-sm"
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Minimum subtotal sebelum diskon (Rp)
                        </label>
                        <input
                            type="text"
                            inputMode="numeric"
                            value={formatThousandsId(minSpend)}
                            onChange={(e) => setMinSpend(parseDigitsId(e.target.value))}
                            className="h-10 w-full rounded-lg border border-slate-300 px-3 text-sm"
                        />
                    </div>
                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Aturan'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
