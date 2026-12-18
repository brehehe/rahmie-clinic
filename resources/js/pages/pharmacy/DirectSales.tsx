import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatRupiah } from '@/lib/formatters';

interface PharmacyOrderRow {
    id: string;
    billNumber: string;
    customerName: string;
    customerPhone: string | null;
    grandTotal: number;
    handoverStatus: string;
    canEdit: boolean;
    recommendedByName: string | null;
    createdAt: string;
}

interface ProductCatalogOption {
    id: string;
    sku: string;
    name: string;
    unit: string;
    sellPrice: number;
    availableStock: number;
}

interface PatientOption {
    id: string;
    patient_code: string;
    name: string;
    phone: string | null;
}

interface RecommenderOption {
    id: string;
    name: string;
    roleLabel: string;
}

interface DirectSalesProps {
    orders: PharmacyOrderRow[];
    products: ProductCatalogOption[];
    patients: PatientOption[];
    recommenders: RecommenderOption[];
    branchName: string;
    filters: { search: string | null; status: string | null };
}

const STATUS_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'waiting_payment', label: 'Menunggu Bayar Kasir' },
    { value: 'ready_for_pickup', label: 'Lunas — Siap Diserahkan' },
    { value: 'handed_over', label: 'Sudah Diserahkan' },
];

export default function PharmacyDirectSales({
    orders,
    products,
    patients,
    recommenders,
    branchName,
    filters,
}: DirectSalesProps) {
    const [showModal, setShowModal] = useState(false);
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');

    const form = useForm({
        patient_id: '',
        customer_name: '',
        customer_phone: '',
        recommended_by_employee_id: '',
        product_id: products[0]?.id ?? '',
        product_name: products[0]?.name ?? '',
        qty: '1',
        unit_price: String(products[0]?.sellPrice ?? 0),
    });

    const patientOptions: SelectSearchOption[] = useMemo(
        () =>
            patients.map((p) => ({
                value: p.id,
                label: `${p.patient_code} — ${p.name}`,
                description: p.phone ?? undefined,
            })),
        [patients],
    );

    const productOptions: SelectSearchOption[] = useMemo(
        () =>
            products.map((p) => ({
                value: p.id,
                label: `${p.sku} — ${p.name}`,
                description: `${formatRupiah(p.sellPrice)} · Stok ${p.availableStock} ${p.unit}`,
            })),
        [products],
    );

    const recommenderOptions: SelectSearchOption[] = useMemo(
        () =>
            recommenders.map((r) => ({
                value: r.id,
                label: r.name,
                description: r.roleLabel,
            })),
        [recommenders],
    );

    const applyFilter = (nextSearch: string, nextStatus: string) => {
        router.get(
            '/pharmacy/direct-sales',
            { search: nextSearch || undefined, status: nextStatus === 'all' ? undefined : nextStatus },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, status);
    };

    const handlePatientSelect = (pid: string) => {
        const found = patients.find((p) => p.id === pid);
        form.setData((prev) => ({
            ...prev,
            patient_id: pid,
            customer_name: found ? found.name : prev.customer_name,
            customer_phone: found?.phone ? found.phone : prev.customer_phone,
        }));
    };

    const handleProductSelect = (prodId: string) => {
        const found = products.find((p) => p.id === prodId);
        if (found) {
            form.setData((prev) => ({
                ...prev,
                product_id: found.id,
                product_name: found.name,
                unit_price: String(found.sellPrice),
            }));
        }
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        router.post(
            '/pharmacy/direct-sales',
            {
                patient_id: form.data.patient_id || null,
                recommended_by_employee_id: form.data.recommended_by_employee_id || null,
                customer_name: form.data.customer_name,
                customer_phone: form.data.customer_phone,
                items: [
                    {
                        product_id: form.data.product_id || null,
                        product_name: form.data.product_name,
                        qty: Number(form.data.qty) || 1,
                        unit_price: form.data.unit_price,
                    },
                ],
            },
            {
                onSuccess: () => {
                    form.reset();
                    setShowModal(false);
                    toast.success(
                        'Tagihan penjualan langsung dibuat',
                        'Pelanggan dapat langsung membayar di Kasir. Promo produk aktif sudah diterapkan bila ada.',
                    );
                },
                onError: () => {
                    toast.error(
                        'Gagal membuat penjualan langsung',
                        'Pastikan produk bukan obat wajib resep dokter dan data lengkap.',
                    );
                },
            },
        );
    };

    const columns: ColumnDef<PharmacyOrderRow>[] = [
        {
            key: 'billNumber',
            header: 'No. Bill',
            render: (r) => (
                <span className="font-mono text-xs font-semibold text-[var(--color-primary)]">{r.billNumber}</span>
            ),
        },
        { key: 'customerName', header: 'Pelanggan', render: (r) => r.customerName },
        { key: 'customerPhone', header: 'No. HP', render: (r) => r.customerPhone ?? '—' },
        { key: 'recommendedByName', header: 'Rekomendasi', render: (r) => r.recommendedByName ?? '—' },
        {
            key: 'grandTotal',
            header: 'Total',
            align: 'right',
            render: (r) => <Money amount={r.grandTotal} />,
        },
        {
            key: 'handoverStatus',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.handoverStatus}
                    tone={
                        r.handoverStatus === 'handed_over'
                            ? 'success'
                            : r.handoverStatus === 'ready_for_pickup'
                              ? 'primary'
                              : 'warning'
                    }
                />
            ),
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex items-center justify-end gap-2">
                    <Link
                        href={`/pharmacy/direct-sales/${r.id}`}
                        className="inline-flex items-center gap-1 rounded-[var(--radius-control)] border border-[var(--color-border)] px-2.5 py-1 text-xs font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)]"
                    >
                        Detail
                    </Link>
                    {r.canEdit && (
                        <Link
                            href={`/pharmacy/direct-sales/${r.id}/edit`}
                            className="inline-flex items-center gap-1 rounded-[var(--radius-control)] border border-[var(--color-border)] px-2.5 py-1 text-xs font-medium text-[var(--color-primary)] hover:bg-[var(--color-surface-muted)]"
                        >
                            Edit
                        </Link>
                    )}
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Penjualan Langsung Apotek (BP-02) — Rahmie Clinic" />

            <PageHeader
                title="Penjualan Langsung Apotek (BP-02)"
                description={`Pembelian produk skincare/obat bebas tanpa konsultasi dokter — ${branchName}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2">
                        <Button variant="secondary" className="whitespace-nowrap" onClick={() => setShowModal(true)}>
                            <Icon name="shopping-bag" size={16} />
                            Input Cepat
                        </Button>
                        <Link
                            href="/pharmacy/direct-sales/create"
                            className="inline-flex min-h-10 items-center gap-2 whitespace-nowrap rounded-[var(--radius-control)] bg-[var(--color-primary)] px-3.5 text-sm font-semibold text-white hover:bg-[var(--color-primary-hover)]"
                        >
                            <Icon name="plus" size={16} />
                            Buat Penjualan
                        </Link>
                    </div>
                }
            />

            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Penjualan Langsung"
                    value={search}
                    onChange={setSearch}
                    placeholder="Cari No. Bill, nama, atau No. HP..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_direct_status"
                    label="Status"
                    value={status}
                    onChange={(v) => {
                        setStatus(v);
                        applyFilter(search, v);
                    }}
                    options={STATUS_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<PharmacyOrderRow>
                caption="Daftar penjualan langsung apotek"
                columns={columns}
                rows={orders}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada penjualan langsung"
                emptyDescription="Klik 'Buat Penjualan Langsung' untuk mencatat pembelian produk tanpa konsultasi."
            />

            <Modal
                open={showModal}
                onClose={() => setShowModal(false)}
                title="Buat Penjualan Langsung (Tanpa Konsultasi)"
                description="Produk bertanda wajib resep dokter otomatis diblokir pada alur penjualan langsung."
                size="lg"
            >
                <form onSubmit={handleSubmit} className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    <SelectSearch
                        id="direct_patient_id"
                        label="Pilih Pasien / Anggota (Opsional)"
                        value={form.data.patient_id}
                        onChange={handlePatientSelect}
                        options={patientOptions}
                        emptyOptionLabel="— Pelanggan Walk-In Baru —"
                        searchPlaceholder="Cari nama atau kode PL..."
                    />
                    <SelectSearch
                        id="direct_recommender"
                        label="Direkomendasikan Oleh (Opsional)"
                        value={form.data.recommended_by_employee_id}
                        onChange={(v) => form.setData('recommended_by_employee_id', v)}
                        options={recommenderOptions}
                        emptyOptionLabel="— Tidak Ada Rekomendasi —"
                        searchPlaceholder="Cari perawat / beauty therapist..."
                    />
                    <TextField
                        name="customer_name"
                        label="Nama Pelanggan"
                        value={form.data.customer_name}
                        onChange={(v) => form.setData('customer_name', v)}
                        required
                    />
                    <TextField
                        name="customer_phone"
                        label="Nomor HP"
                        type="tel"
                        value={form.data.customer_phone}
                        onChange={(v) => form.setData('customer_phone', v)}
                        required
                    />
                    {products.length > 0 ? (
                        <SelectSearch
                            id="direct_product_id"
                            label="Pilih Produk (Non-Resep)"
                            value={form.data.product_id}
                            onChange={handleProductSelect}
                            options={productOptions}
                            required
                            searchPlaceholder="Cari SKU atau nama produk..."
                        />
                    ) : (
                        <TextField
                            name="product_name"
                            label="Nama Produk"
                            value={form.data.product_name}
                            onChange={(v) => form.setData('product_name', v)}
                            required
                        />
                    )}
                    <div className="grid grid-cols-2 gap-3">
                        <TextField
                            name="qty"
                            label="Qty"
                            value={form.data.qty}
                            onChange={(v) => form.setData('qty', v)}
                            required
                        />
                        <TextField
                            name="unit_price"
                            label="Harga Satuan (Rp)"
                            value={form.data.unit_price}
                            onChange={(v) => form.setData('unit_price', v)}
                            disabled={products.length > 0}
                            required
                        />
                    </div>
                    <div className="md:col-span-2">
                        <FormActions
                            submitLabel="Terbitkan Tagihan ke Kasir"
                            submitting={form.processing}
                            onCancel={() => setShowModal(false)}
                        />
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
