import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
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
import { formatDateId, formatNumber, formatRupiah } from '@/lib/formatters';
import type { SharedProps } from '@/types';

interface OrderRow {
    id: string;
    orderNumber: string;
    status: string;
    patientName: string;
    patientCode: string;
    doctorName: string;
    itemsSummary: string;
    requiresDoctor: boolean;
    totalAmount: number;
    createdAt: string;
}

interface ExecutorOption {
    id: string;
    name: string;
    roleLabel: string;
    isDoctor: boolean;
}

interface TreatmentsIndexProps {
    orders: OrderRow[];
    executors: ExecutorOption[];
    summary: {
        pending: number;
        inProgress: number;
        completed: number;
        total: number;
    };
    branchName: string;
    filters: { search: string | null; status: string | null };
}

const STATUS_FILTER_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'pending', label: 'Menunggu (Pending)' },
    { value: 'in_progress', label: 'Sedang Dikerjakan' },
    { value: 'completed', label: 'Selesai' },
];

export default function TreatmentsIndex({ orders, executors, summary, branchName, filters }: TreatmentsIndexProps) {
    const { auth } = usePage<SharedProps>().props;
    const canExecute = auth?.permissions?.includes('treatments.execute');
    const isDoctor = executors.some((executor) => executor.id === auth?.user?.id && executor.isDoctor);
    const [search, setSearch] = useState(filters.search ?? '');
    const [statusFilter, setStatusFilter] = useState(filters.status ?? 'all');
    const [startTarget, setStartTarget] = useState<OrderRow | null>(null);
    const [completeTarget, setCompleteTarget] = useState<OrderRow | null>(null);

    const startForm = useForm({
        executor_id: executors[0]?.id ?? '',
    });

    const completeForm = useForm({
        recommended_by_employee_id: '',
        notes: '',
    });

    const executorOptions = useMemo(
        () =>
            executors.map((e) => ({
                value: e.id,
                label: e.name,
                description: e.roleLabel,
                isDoctor: e.isDoctor,
            })),
        [executors],
    );

    const eligibleExecutorOptions = executorOptions.filter((option) => !startTarget?.requiresDoctor || option.isDoctor);

    const applyFilter = (nextSearch: string, nextStatus: string) => {
        router.get(
            '/treatments/orders',
            { search: nextSearch || undefined, status: nextStatus === 'all' ? undefined : nextStatus },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, statusFilter);
    };

    const handleStartSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (!startTarget) return;
        startForm.post(`/treatments/orders/${startTarget.id}/start`, {
            onSuccess: () => {
                setStartTarget(null);
                toast.success('Tindakan dimulai', 'Pelaksana sudah ditugaskan dan status menjadi in_progress.');
            },
            onError: () => {
                toast.error('Gagal memulai tindakan');
            },
        });
    };

    const handleCompleteSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (!completeTarget) return;
        completeForm.post(`/treatments/orders/${completeTarget.id}/complete`, {
            onSuccess: () => {
                setCompleteTarget(null);
                completeForm.reset();
                toast.success('Tindakan selesai', 'Komisi layanan & catatan rekomendasi berhasil dicatat.');
            },
            onError: () => {
                toast.error('Gagal menyelesaikan tindakan');
            },
        });
    };

    const columns: ColumnDef<OrderRow>[] = [
        {
            key: 'orderNumber',
            header: 'No. Order',
            render: (r) => (
                <div className="max-w-[16ch]">
                    <span
                        title={r.orderNumber}
                        className="block truncate font-mono text-xs font-semibold text-[var(--color-primary)]"
                    >
                        {r.orderNumber}
                    </span>
                </div>
            ),
        },
        {
            key: 'patientName',
            header: 'Pasien',
            render: (r) => (
                <div className="grid min-w-[140px] gap-0.5">
                    <span className="font-semibold text-[var(--color-text)]">{r.patientName}</span>
                    <span className="font-mono text-xs text-[var(--color-primary)]">{r.patientCode}</span>
                </div>
            ),
        },
        {
            key: 'itemsSummary',
            header: 'Rincian Tindakan',
            render: (r) => (
                <div className="min-w-[190px] text-xs">
                    <p className="font-medium text-[var(--color-text)]">{r.itemsSummary}</p>
                    <p className="mt-0.5 text-[var(--color-text-muted)]">Dokter: {r.doctorName}</p>
                </div>
            ),
        },
        {
            key: 'totalAmount',
            header: 'Nilai',
            align: 'right',
            render: (r) => (
                <span className="whitespace-nowrap font-semibold tabular-nums">{formatRupiah(r.totalAmount)}</span>
            ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={
                        r.status === 'completed'
                            ? 'Selesai'
                            : r.status === 'in_progress'
                              ? 'Berjalan'
                              : r.status === 'ordered' || r.status === 'pending'
                                ? 'Menunggu'
                                : r.status
                    }
                    tone={r.status === 'completed' ? 'success' : r.status === 'in_progress' ? 'warning' : 'treatment'}
                />
            ),
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => (
                <span className="whitespace-nowrap text-xs text-[var(--color-text-muted)]">
                    {formatDateId(r.createdAt)}
                </span>
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex items-center justify-end gap-2 whitespace-nowrap">
                    {canExecute && (r.status === 'pending' || r.status === 'ordered') && (
                        <Button
                            type="button"
                            size="sm"
                            className="whitespace-nowrap"
                            onClick={() => {
                                startForm.setData(
                                    'executor_id',
                                    executors.find((executor) => !r.requiresDoctor || executor.isDoctor)?.id ?? '',
                                );
                                setStartTarget(r);
                            }}
                        >
                            Mulai &amp; Tugaskan
                        </Button>
                    )}
                    {canExecute &&
                        (r.status === 'in_progress' ||
                            ((!r.requiresDoctor || isDoctor) &&
                                (r.status === 'pending' || r.status === 'ordered'))) && (
                            <Button
                                type="button"
                                size="sm"
                                variant="secondary"
                                className="whitespace-nowrap"
                                onClick={() => setCompleteTarget(r)}
                            >
                                Selesaikan
                            </Button>
                        )}
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Antrean Tindakan — Rahmie Clinic" />

            <PageHeader
                title="Antrean Pelaksanaan Tindakan"
                description={`Order tindakan dokter untuk pelaksanaan oleh Dokter, Perawat, dan Beauty Therapist — ${branchName}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2 xl:flex-nowrap">
                        <Link
                            href="/treatments/master"
                            className="inline-flex min-h-11 items-center gap-2 whitespace-nowrap rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] px-3.5 text-sm font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)] md:min-h-10"
                        >
                            <Icon name="sparkles" size={16} className="text-[var(--color-primary)]" />
                            <span>Master Tindakan</span>
                        </Link>
                        <Link
                            href="/treatments/commissions"
                            className="inline-flex min-h-11 items-center gap-2 whitespace-nowrap rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] px-3.5 text-sm font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)] md:min-h-10"
                        >
                            <Icon name="wallet" size={16} className="text-[var(--color-primary)]" />
                            <span>Komisi Rekomendasi</span>
                        </Link>
                    </div>
                }
            />

            <section className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard
                    label="Menunggu"
                    value={formatNumber(summary.pending)}
                    periodLabel="Siap dikerjakan"
                    icon="calendar"
                    tone="treatment"
                />
                <StatCard
                    label="Sedang Berlangsung"
                    value={formatNumber(summary.inProgress)}
                    periodLabel="Di ruang tindakan"
                    icon="sparkles"
                    tone="warning"
                />
                <StatCard
                    label="Selesai"
                    value={formatNumber(summary.completed)}
                    periodLabel="Tindakan tuntas"
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Total Order"
                    value={formatNumber(summary.total)}
                    periodLabel="Cabang terpilih"
                    icon="activity"
                    tone="info"
                />
            </section>

            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Order Tindakan"
                    value={search}
                    onChange={setSearch}
                    placeholder="Ketik No. Order, nama pasien, atau ID PL..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_treatment_status"
                    label="Status Order"
                    value={statusFilter}
                    onChange={(v) => {
                        setStatusFilter(v);
                        applyFilter(search, v);
                    }}
                    options={STATUS_FILTER_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<OrderRow>
                caption="Daftar order tindakan"
                columns={columns}
                rows={orders}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada order tindakan"
                emptyDescription="Order tindakan akan muncul setelah dokter menyelesaikan pemeriksaan."
            />

            {/* Modal: Mulai & Tugaskan Pelaksana */}
            <Modal
                open={Boolean(startTarget)}
                onClose={() => setStartTarget(null)}
                title={`Mulai Tindakan — ${startTarget?.orderNumber ?? ''}`}
                description={
                    startTarget?.requiresDoctor
                        ? 'Order ini memuat tindakan yang hanya boleh dikerjakan dokter.'
                        : 'Pilih pelaksana tindakan dari cabang ini.'
                }
                size="md"
            >
                {startTarget && (
                    <form onSubmit={handleStartSubmit} className="grid grid-cols-1 gap-4">
                        <SelectSearch
                            id="executor_id"
                            label="Pelaksana Tindakan"
                            value={startForm.data.executor_id}
                            onChange={(v) => startForm.setData('executor_id', v)}
                            options={eligibleExecutorOptions}
                            required
                            error={startForm.errors.executor_id}
                            searchPlaceholder="Cari nama dokter/perawat/therapist..."
                        />
                        <FormActions
                            submitLabel="Mulai Tindakan"
                            submitting={startForm.processing}
                            disabled={!startForm.data.executor_id}
                            onCancel={() => setStartTarget(null)}
                        />
                    </form>
                )}
            </Modal>

            {/* Modal: Selesaikan Tindakan & Rekomendasi Produk */}
            <Modal
                open={Boolean(completeTarget)}
                onClose={() => setCompleteTarget(null)}
                title={`Selesaikan Tindakan — ${completeTarget?.orderNumber ?? ''}`}
                description="Konfirmasi tindakan selesai dan catat perawat/therapist perekomendasi produk (bila ada)."
                size="md"
            >
                {completeTarget && (
                    <form onSubmit={handleCompleteSubmit} className="grid grid-cols-1 gap-4">
                        <SelectSearch
                            id="recommended_by_employee_id"
                            label="Direkomendasikan Oleh (Opsional)"
                            value={completeForm.data.recommended_by_employee_id}
                            onChange={(v) => completeForm.setData('recommended_by_employee_id', v)}
                            options={executorOptions}
                            emptyOptionLabel="— Tidak Ada Rekomendasi Produk —"
                            searchPlaceholder="Cari perawat / therapist..."
                        />
                        <TextField
                            name="notes"
                            label="Catatan Pelaksanaan (Opsional)"
                            value={completeForm.data.notes}
                            onChange={(v) => completeForm.setData('notes', v)}
                            placeholder="Mis. Pasien disarankan lanjut serum brightening"
                        />
                        <FormActions
                            submitLabel="Selesaikan & Catat Komisi"
                            submitting={completeForm.processing}
                            onCancel={() => setCompleteTarget(null)}
                        />
                    </form>
                )}
            </Modal>
        </AppShell>
    );
}
