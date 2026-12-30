import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatRupiah, formatThousandsId, parseDigitsId } from '@/lib/formatters';
import { formatValidationErrorSummary } from '@/lib/validation-id';

interface TreatmentConsumableRow {
    productId: string;
    productName: string;
    sku: string;
    qty: number;
}

interface TreatmentProductOption {
    id: string;
    sku: string;
    name: string;
}

interface ConsumableDraft {
    product_id: string;
    qty: number;
}

interface MasterTreatmentRow {
    id: string;
    code: string;
    name: string;
    categoryId: string | null;
    categoryName: string;
    serviceType: string;
    basePrice: number;
    commissionRate: number;
    recommendationRate: number;
    durationMinutes: number;
    requiresDoctor: boolean;
    usesStock: boolean;
    stockMode: 'none' | 'self' | 'consumables';
    selfStockQty: number;
    consumables: TreatmentConsumableRow[];
    isActive: boolean;
}

interface CategoryOption {
    id: string;
    name: string;
}

interface MasterProps {
    treatments: MasterTreatmentRow[];
    categories: CategoryOption[];
    products: TreatmentProductOption[];
    filters: { search: string | null; categoryId: string | null };
}

const SERVICE_TYPE_OPTIONS: SelectSearchOption[] = [
    { value: 'consultation', label: 'Konsultasi Dokter' },
    { value: 'facial', label: 'Facial & Perawatan Kulit' },
    { value: 'aesthetic', label: 'Tindakan Estetika Medis' },
    { value: 'laser', label: 'Laser & Alat Medis' },
    { value: 'injection', label: 'Injeksi / Skin Booster' },
];

type StockMode = 'none' | 'self' | 'consumables';

function StockModeEditor({
    stockMode,
    onChangeStockMode,
    initialStockQty,
    onChangeInitialStockQty,
    consumables,
    onChangeConsumables,
    productOptions,
    defaultProductId,
    isCreate = false,
}: {
    stockMode: StockMode;
    onChangeStockMode: (mode: StockMode) => void;
    initialStockQty?: number;
    onChangeInitialStockQty?: (qty: number) => void;
    consumables: ConsumableDraft[];
    onChangeConsumables: (next: ConsumableDraft[]) => void;
    productOptions: SelectSearchOption[];
    defaultProductId: string;
    isCreate?: boolean;
}) {
    return (
        <div className="md:col-span-2 rounded-xl border border-slate-200 bg-slate-50/70 p-3 space-y-3">
            <div>
                <div className="mb-1.5 text-xs font-semibold text-slate-700">Mode Stok Tindakan</div>
                <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
                    {(
                        [
                            { value: 'none', label: 'Non-Stok (Jasa Murni)' },
                            { value: 'self', label: 'Stok Mandiri Tindakan' },
                            { value: 'consumables', label: 'Pakai Bahan Produk (BOM)' },
                        ] as const
                    ).map((opt) => (
                        <button
                            key={opt.value}
                            type="button"
                            onClick={() => {
                                onChangeStockMode(opt.value);
                                if (opt.value === 'consumables' && consumables.length === 0 && defaultProductId) {
                                    onChangeConsumables([{ product_id: defaultProductId, qty: 1 }]);
                                }
                            }}
                            className={`rounded-lg border px-3 py-2 text-left text-xs font-medium transition ${
                                stockMode === opt.value
                                    ? 'border-teal-600 bg-teal-50 text-teal-900 ring-1 ring-teal-500/30'
                                    : 'border-slate-200 bg-white text-slate-700 hover:border-slate-300'
                            }`}
                        >
                            {opt.label}
                        </button>
                    ))}
                </div>
            </div>

            {stockMode === 'self' && (
                <div className="border-t border-slate-200 pt-3">
                    {isCreate && onChangeInitialStockQty ? (
                        <div className="max-w-xs">
                            <TextField
                                name="initial_stock_qty"
                                label="Stok Awal Cabang Aktif"
                                value={String(initialStockQty ?? 0)}
                                onChange={(val) =>
                                    onChangeInitialStockQty(Math.max(0, Number(val.replace(/\D/g, '')) || 0))
                                }
                                placeholder="0"
                            />
                        </div>
                    ) : (
                        <p className="text-xs text-slate-600">
                            Gunakan tombol <strong>Stok Masuk / Keluar</strong> pada tabel untuk menambah atau
                            mengurangi stok tindakan ini di cabang aktif.
                        </p>
                    )}
                </div>
            )}

            {stockMode === 'consumables' && (
                <div className="space-y-2 border-t border-slate-200 pt-3">
                    <div className="flex items-center justify-between">
                        <span className="text-xs font-semibold text-slate-700">
                            Kebutuhan Produk / Bahan per 1× Tindakan
                        </span>
                        <Button
                            type="button"
                            size="sm"
                            variant="secondary"
                            disabled={productOptions.length === 0}
                            onClick={() =>
                                onChangeConsumables([...consumables, { product_id: defaultProductId, qty: 1 }])
                            }
                        >
                            + Tambah Bahan
                        </Button>
                    </div>
                    {consumables.map((row, idx) => (
                        <div key={idx} className="grid grid-cols-1 gap-2 sm:grid-cols-[1fr_100px_auto] sm:items-end">
                            <SelectSearch
                                id={`consumable_prod_${idx}`}
                                label="Produk / Bahan"
                                value={row.product_id}
                                onChange={(val) =>
                                    onChangeConsumables(
                                        consumables.map((item, i) => (i === idx ? { ...item, product_id: val } : item)),
                                    )
                                }
                                options={productOptions}
                                searchPlaceholder="Cari produk..."
                            />
                            <TextField
                                name={`consumable_qty_${idx}`}
                                label="Qty"
                                value={String(row.qty)}
                                onChange={(val) => {
                                    const n = Math.max(1, Number(val.replace(/\D/g, '')) || 1);
                                    onChangeConsumables(
                                        consumables.map((item, i) => (i === idx ? { ...item, qty: n } : item)),
                                    );
                                }}
                            />
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                onClick={() => onChangeConsumables(consumables.filter((_, i) => i !== idx))}
                            >
                                Hapus
                            </Button>
                        </div>
                    ))}
                </div>
            )}
        </div>
    );
}

export default function TreatmentsMaster({ treatments, categories, products, filters }: MasterProps) {
    const [showCreateModal, setShowCreateModal] = useState(false);
    const [editingItem, setEditingItem] = useState<MasterTreatmentRow | null>(null);
    const [stockModalItem, setStockModalItem] = useState<MasterTreatmentRow | null>(null);
    const [search, setSearch] = useState(filters.search ?? '');
    const [categoryId, setCategoryId] = useState(filters.categoryId ?? 'all');

    const form = useForm({
        code: '',
        name: '',
        category_id: categories[0]?.id ?? '',
        service_type: 'facial',
        base_price: 150000,
        commission_rate: 5,
        recommendation_rate: 0,
        duration_minutes: 45,
        requires_doctor: false,
        uses_stock: false,
        stock_mode: 'none' as StockMode,
        initial_stock_qty: 0,
        consumables: [] as ConsumableDraft[],
    });

    const editForm = useForm({
        name: '',
        category_id: '',
        service_type: 'facial',
        base_price: 150000,
        commission_rate: 5,
        recommendation_rate: 0,
        duration_minutes: 45,
        requires_doctor: false,
        uses_stock: false,
        stock_mode: 'none' as StockMode,
        consumables: [] as ConsumableDraft[],
        is_active: true,
    });

    const stockForm = useForm({
        direction: 'in' as 'in' | 'out',
        qty: 1,
        notes: '',
    });

    const openEditModal = (row: MasterTreatmentRow) => {
        setEditingItem(row);
        editForm.setData({
            name: row.name,
            category_id: row.categoryId ?? '',
            service_type: row.serviceType || 'facial',
            base_price: row.basePrice,
            commission_rate: row.commissionRate,
            recommendation_rate: row.recommendationRate,
            duration_minutes: row.durationMinutes,
            requires_doctor: row.requiresDoctor,
            uses_stock: row.usesStock,
            stock_mode: row.stockMode ?? (row.usesStock ? 'consumables' : 'none'),
            consumables: row.consumables.map((c) => ({ product_id: c.productId, qty: c.qty })),
            is_active: row.isActive,
        });
    };

    const productOptions: SelectSearchOption[] = useMemo(
        () => products.map((p) => ({ value: p.id, label: `${p.sku} — ${p.name}` })),
        [products],
    );

    const categoryFilterOptions: SelectSearchOption[] = useMemo(
        () => [{ value: 'all', label: 'Semua Kategori' }, ...categories.map((c) => ({ value: c.id, label: c.name }))],
        [categories],
    );

    const categoryOptions: SelectSearchOption[] = useMemo(
        () => categories.map((c) => ({ value: c.id, label: c.name })),
        [categories],
    );

    const applyFilter = (nextSearch: string, nextCat: string) => {
        router.get(
            '/treatments/master',
            { search: nextSearch || undefined, category_id: nextCat === 'all' ? undefined : nextCat },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, categoryId);
    };

    const handleCreate = (e: FormEvent) => {
        e.preventDefault();
        form.post('/treatments/master', {
            onSuccess: () => {
                form.reset();
                setShowCreateModal(false);
                toast.success('Tindakan ditambahkan', 'Master layanan baru siap digunakan dokter & kasir.');
            },
            onError: (errors) => {
                toast.error('Gagal menambah tindakan', formatValidationErrorSummary(errors));
            },
        });
    };

    const handleUpdate = (e: FormEvent) => {
        e.preventDefault();
        if (!editingItem) return;
        editForm.post(`/treatments/master/${editingItem.id}/update`, {
            onSuccess: () => {
                setEditingItem(null);
                toast.success('Tindakan diperbarui', 'Tarif layanan dan persentase komisi berhasil disimpan.');
            },
            onError: (errors) => {
                toast.error('Gagal memperbarui tindakan', formatValidationErrorSummary(errors));
            },
        });
    };

    const handleAdjustStock = (e: FormEvent) => {
        e.preventDefault();
        if (!stockModalItem) return;
        stockForm.post(`/treatments/master/${stockModalItem.id}/stock`, {
            onSuccess: () => {
                stockForm.reset();
                setStockModalItem(null);
                toast.success('Stok tindakan diperbarui', 'Mutasi stok masuk/keluar tindakan berhasil dicatat.');
            },
            onError: (errors) => {
                toast.error('Gagal memperbarui stok tindakan', formatValidationErrorSummary(errors));
            },
        });
    };

    const columns: ColumnDef<MasterTreatmentRow>[] = [
        {
            key: 'code',
            header: 'Kode',
            render: (t) => <span className="font-mono text-xs font-semibold">{t.code}</span>,
        },
        { key: 'name', header: 'Nama Tindakan', render: (t) => <span className="font-medium">{t.name}</span> },
        { key: 'categoryName', header: 'Kategori', render: (t) => t.categoryName },
        { key: 'durationMinutes', header: 'Durasi', render: (t) => `${t.durationMinutes} mnt` },
        {
            key: 'basePrice',
            header: 'Tarif Dasar',
            align: 'right',
            render: (t) => <span className="font-semibold tabular-nums">{formatRupiah(t.basePrice)}</span>,
        },
        {
            key: 'commissionRate',
            header: 'Komisi Dokter / Rek.',
            align: 'right',
            render: (t) => (
                <span className="text-xs tabular-nums">
                    {t.commissionRate}% / {t.recommendationRate}%
                </span>
            ),
        },
        {
            key: 'requiresDoctor',
            header: 'Pelaksana',
            render: (t) => (
                <StatusBadge
                    label={t.requiresDoctor ? 'Wajib Dokter' : 'Dokter / Therapist'}
                    tone={t.requiresDoctor ? 'warning' : 'info'}
                />
            ),
        },
        {
            key: 'usesStock',
            header: 'Stok',
            render: (t) =>
                t.stockMode === 'self' ? (
                    <StatusBadge
                        label={`Stok Mandiri: ${t.selfStockQty}`}
                        tone={t.selfStockQty > 0 ? 'success' : 'warning'}
                    />
                ) : t.stockMode === 'consumables' ? (
                    <StatusBadge label={`Pakai Bahan (${t.consumables.length})`} tone="info" />
                ) : (
                    <StatusBadge label="Non-Stok" tone="neutral" />
                ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (t) => (
                <div className="flex justify-end gap-2">
                    {t.stockMode === 'self' && (
                        <Button
                            type="button"
                            size="sm"
                            variant="secondary"
                            onClick={() => {
                                stockForm.setData({ direction: 'in', qty: 1, notes: '' });
                                setStockModalItem(t);
                            }}
                        >
                            Stok Masuk / Keluar
                        </Button>
                    )}
                    <Button type="button" size="sm" variant="outline" onClick={() => openEditModal(t)}>
                        Atur Tarif &amp; Komisi
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Master Tindakan & Tarif — Rahmie Clinic" />

            <PageHeader
                title="Master Tindakan & Tarif"
                description="Kelola daftar layanan perawatan, estetika medis, durasi, dan tarif dasar klinik."
                actions={
                    <Button className="whitespace-nowrap" onClick={() => setShowCreateModal(true)}>
                        <Icon name="plus" size={18} />
                        <span>Tambah Tindakan</span>
                    </Button>
                }
            />

            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Tindakan"
                    value={search}
                    onChange={setSearch}
                    placeholder="Ketik kode atau nama tindakan..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_category"
                    label="Kategori Layanan"
                    value={categoryId}
                    onChange={(v) => {
                        setCategoryId(v);
                        applyFilter(search, v);
                    }}
                    options={categoryFilterOptions}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<MasterTreatmentRow>
                caption="Master tindakan dan tarif Rahmie Clinic"
                columns={columns}
                rows={treatments}
                getRowId={(t) => t.id}
                emptyTitle="Belum ada master tindakan"
                emptyDescription="Klik 'Tambah Tindakan' untuk menambahkan layanan baru."
            />

            <Modal
                open={showCreateModal}
                onClose={() => setShowCreateModal(false)}
                title="Tambah Master Tindakan Baru"
                size="lg"
            >
                <form onSubmit={handleCreate} className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    {Object.keys(form.errors).length > 0 && (
                        <div className="md:col-span-2 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-800">
                            <div className="font-semibold">Mohon periksa isian berikut:</div>
                            <ul className="mt-1 list-disc pl-4">
                                {Object.entries(form.errors).map(([key, msg]) => (
                                    <li key={key}>{msg}</li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <TextField
                        name="code"
                        label="Kode Tindakan"
                        value={form.data.code}
                        onChange={(v) => form.setData('code', v)}
                        placeholder="Mis. FAC-01"
                        required
                        error={form.errors.code}
                    />
                    <TextField
                        name="name"
                        label="Nama Tindakan"
                        value={form.data.name}
                        onChange={(v) => form.setData('name', v)}
                        placeholder="Mis. Facial Brightening"
                        required
                        error={form.errors.name}
                    />
                    <SelectSearch
                        id="master_category_id"
                        label="Kategori"
                        value={form.data.category_id}
                        onChange={(v) => form.setData('category_id', v)}
                        options={categoryOptions}
                        emptyOptionLabel="— Umum —"
                    />
                    <SelectSearch
                        id="master_service_type"
                        label="Tipe Layanan"
                        value={form.data.service_type}
                        onChange={(v) => form.setData('service_type', v)}
                        options={SERVICE_TYPE_OPTIONS}
                    />
                    <TextField
                        name="base_price"
                        label="Tarif Dasar (Rp)"
                        value={formatThousandsId(form.data.base_price)}
                        onChange={(v) => form.setData('base_price', parseDigitsId(v))}
                        required
                        error={form.errors.base_price}
                    />
                    <TextField
                        name="duration_minutes"
                        label="Durasi (Menit)"
                        value={String(form.data.duration_minutes)}
                        onChange={(v) => form.setData('duration_minutes', Number(v) || 30)}
                        required
                        error={form.errors.duration_minutes}
                    />
                    <TextField
                        name="commission_rate"
                        label="Komisi Dokter / Pelaksana (%)"
                        value={String(form.data.commission_rate)}
                        onChange={(v) => form.setData('commission_rate', Number(v) || 0)}
                        error={form.errors.commission_rate}
                    />
                    <TextField
                        name="recommendation_rate"
                        label="Komisi Rekomendasi (%)"
                        value={String(form.data.recommendation_rate)}
                        onChange={(v) => form.setData('recommendation_rate', Number(v) || 0)}
                        error={form.errors.recommendation_rate}
                    />
                    <label className="inline-flex min-h-10 cursor-pointer items-center gap-2 text-sm md:col-span-2">
                        <input
                            type="checkbox"
                            checked={form.data.requires_doctor}
                            onChange={(e) => form.setData('requires_doctor', e.target.checked)}
                            className="h-4 w-4 accent-[var(--color-primary)]"
                        />
                        <span>Wajib dikerjakan oleh Dokter (bukan therapist)</span>
                    </label>
                    <StockModeEditor
                        stockMode={form.data.stock_mode}
                        onChangeStockMode={(mode) => {
                            form.setData('stock_mode', mode);
                            form.setData('uses_stock', mode !== 'none');
                        }}
                        initialStockQty={form.data.initial_stock_qty}
                        onChangeInitialStockQty={(qty) => form.setData('initial_stock_qty', qty)}
                        consumables={form.data.consumables}
                        onChangeConsumables={(next) => form.setData('consumables', next)}
                        productOptions={productOptions}
                        defaultProductId={products[0]?.id ?? ''}
                        isCreate
                    />
                    <div className="md:col-span-2">
                        <FormActions
                            submitLabel="Simpan Tindakan"
                            submitting={form.processing}
                            onCancel={() => setShowCreateModal(false)}
                        />
                    </div>
                </form>
            </Modal>

            <Modal
                open={editingItem !== null}
                onClose={() => setEditingItem(null)}
                title={editingItem ? `Atur Tarif & Komisi — ${editingItem.code}` : 'Edit Tindakan'}
                size="lg"
            >
                <form onSubmit={handleUpdate} className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    {Object.keys(editForm.errors).length > 0 && (
                        <div className="md:col-span-2 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-800">
                            <div className="font-semibold">Mohon periksa isian berikut:</div>
                            <ul className="mt-1 list-disc pl-4">
                                {Object.entries(editForm.errors).map(([key, msg]) => (
                                    <li key={key}>{msg}</li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <TextField
                        name="edit_name"
                        label="Nama Tindakan"
                        value={editForm.data.name}
                        onChange={(v) => editForm.setData('name', v)}
                        required
                        error={editForm.errors.name}
                    />
                    <SelectSearch
                        id="edit_category_id"
                        label="Kategori"
                        value={editForm.data.category_id}
                        onChange={(v) => editForm.setData('category_id', v)}
                        options={categoryOptions}
                        emptyOptionLabel="— Umum —"
                    />
                    <SelectSearch
                        id="edit_service_type"
                        label="Tipe Layanan"
                        value={editForm.data.service_type}
                        onChange={(v) => editForm.setData('service_type', v)}
                        options={SERVICE_TYPE_OPTIONS}
                    />
                    <TextField
                        name="edit_base_price"
                        label="Tarif Dasar (Rp)"
                        value={formatThousandsId(editForm.data.base_price)}
                        onChange={(v) => editForm.setData('base_price', parseDigitsId(v))}
                        required
                        error={editForm.errors.base_price}
                    />
                    <TextField
                        name="edit_duration_minutes"
                        label="Durasi (Menit)"
                        value={String(editForm.data.duration_minutes)}
                        onChange={(v) => editForm.setData('duration_minutes', Number(v) || 30)}
                        required
                        error={editForm.errors.duration_minutes}
                    />
                    <TextField
                        name="edit_commission_rate"
                        label="Komisi Dokter / Pelaksana (%)"
                        value={String(editForm.data.commission_rate)}
                        onChange={(v) => editForm.setData('commission_rate', Number(v) || 0)}
                        error={editForm.errors.commission_rate}
                    />
                    <TextField
                        name="edit_recommendation_rate"
                        label="Komisi Rekomendasi (%)"
                        value={String(editForm.data.recommendation_rate)}
                        onChange={(v) => editForm.setData('recommendation_rate', Number(v) || 0)}
                        error={editForm.errors.recommendation_rate}
                    />
                    <label className="inline-flex min-h-10 cursor-pointer items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={editForm.data.requires_doctor}
                            onChange={(e) => editForm.setData('requires_doctor', e.target.checked)}
                            className="h-4 w-4 accent-[var(--color-primary)]"
                        />
                        <span>Wajib dikerjakan oleh Dokter</span>
                    </label>
                    <label className="inline-flex min-h-10 cursor-pointer items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={editForm.data.is_active}
                            onChange={(e) => editForm.setData('is_active', e.target.checked)}
                            className="h-4 w-4 accent-[var(--color-primary)]"
                        />
                        <span>Layanan Aktif</span>
                    </label>
                    <StockModeEditor
                        stockMode={editForm.data.stock_mode}
                        onChangeStockMode={(mode) => {
                            editForm.setData('stock_mode', mode);
                            editForm.setData('uses_stock', mode !== 'none');
                        }}
                        consumables={editForm.data.consumables}
                        onChangeConsumables={(next) => editForm.setData('consumables', next)}
                        productOptions={productOptions}
                        defaultProductId={products[0]?.id ?? ''}
                    />
                    <div className="md:col-span-2">
                        <FormActions
                            submitLabel="Simpan Perubahan"
                            submitting={editForm.processing}
                            onCancel={() => setEditingItem(null)}
                        />
                    </div>
                </form>
            </Modal>

            <Modal
                open={stockModalItem !== null}
                onClose={() => setStockModalItem(null)}
                title={stockModalItem ? `Stok Masuk / Keluar — ${stockModalItem.name}` : 'Mutasi Stok Tindakan'}
                description={
                    stockModalItem
                        ? `Stok tersedia di cabang aktif saat ini: ${stockModalItem.selfStockQty}`
                        : undefined
                }
                size="md"
            >
                <form onSubmit={handleAdjustStock} className="grid grid-cols-1 gap-4">
                    {Object.keys(stockForm.errors).length > 0 && (
                        <div className="rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-800">
                            <div className="font-semibold">Mohon periksa isian berikut:</div>
                            <ul className="mt-1 list-disc pl-4">
                                {Object.entries(stockForm.errors).map(([key, msg]) => (
                                    <li key={key}>{msg}</li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <SelectSearch
                        id="stock_direction"
                        label="Jenis Mutasi"
                        value={stockForm.data.direction}
                        onChange={(v) => stockForm.setData('direction', v as 'in' | 'out')}
                        options={[
                            { value: 'in', label: 'Stok Masuk (+)' },
                            { value: 'out', label: 'Stok Keluar (-)' },
                        ]}
                    />
                    <TextField
                        name="stock_qty"
                        label="Jumlah"
                        value={String(stockForm.data.qty)}
                        onChange={(v) => stockForm.setData('qty', Math.max(1, Number(v.replace(/\D/g, '')) || 1))}
                        required
                    />
                    <TextField
                        name="stock_notes"
                        label="Catatan / Keterangan"
                        value={stockForm.data.notes}
                        onChange={(v) => stockForm.setData('notes', v)}
                        placeholder="Mis. Pembelian langsung / penyesuaian stok"
                    />
                    <FormActions
                        submitLabel={stockForm.data.direction === 'in' ? 'Simpan Stok Masuk' : 'Simpan Stok Keluar'}
                        submitting={stockForm.processing}
                        onCancel={() => setStockModalItem(null)}
                    />
                </form>
            </Modal>
        </AppShell>
    );
}
