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

interface MasterTreatmentRow {
    id: string;
    code: string;
    name: string;
    categoryName: string;
    serviceType: string;
    basePrice: number;
    durationMinutes: number;
    requiresDoctor: boolean;
    isActive: boolean;
}

interface CategoryOption {
    id: string;
    name: string;
}

interface MasterProps {
    treatments: MasterTreatmentRow[];
    categories: CategoryOption[];
    filters: { search: string | null; categoryId: string | null };
}

const SERVICE_TYPE_OPTIONS: SelectSearchOption[] = [
    { value: 'facial', label: 'Facial & Perawatan Kulit' },
    { value: 'aesthetic', label: 'Tindakan Estetika Medis' },
    { value: 'laser', label: 'Laser & Alat Medis' },
    { value: 'injection', label: 'Injeksi / Skin Booster' },
];

export default function TreatmentsMaster({ treatments, categories, filters }: MasterProps) {
    const [showCreateModal, setShowCreateModal] = useState(false);
    const [search, setSearch] = useState(filters.search ?? '');
    const [categoryId, setCategoryId] = useState(filters.categoryId ?? 'all');

    const form = useForm({
        code: '',
        name: '',
        category_id: categories[0]?.id ?? '',
        service_type: 'facial',
        base_price: 150000,
        duration_minutes: 45,
        requires_doctor: false,
    });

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
            onError: () => {
                toast.error('Gagal menambah tindakan', 'Periksa kode dan nama tindakan.');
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
            key: 'requiresDoctor',
            header: 'Pelaksana',
            render: (t) => (
                <StatusBadge
                    label={t.requiresDoctor ? 'Wajib Dokter' : 'Dokter / Therapist'}
                    tone={t.requiresDoctor ? 'warning' : 'info'}
                />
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
                    />
                    <TextField
                        name="duration_minutes"
                        label="Durasi (Menit)"
                        value={String(form.data.duration_minutes)}
                        onChange={(v) => form.setData('duration_minutes', Number(v) || 30)}
                        required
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
                    <div className="md:col-span-2">
                        <FormActions
                            submitLabel="Simpan Tindakan"
                            submitting={form.processing}
                            onCancel={() => setShowCreateModal(false)}
                        />
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
