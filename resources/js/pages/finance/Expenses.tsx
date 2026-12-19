import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { formatValidationErrorSummary } from '@/lib/validation-id';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatCard } from '@/components/cards/stat-card';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber, formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface ExpenseRow {
    id: string;
    invoiceNumber: string;
    title: string;
    categoryName: string;
    recordedOn: string;
    amount: number;
    status: string;
    createdByName: string;
    approvedByName: string | null;
}

interface CategoryOption {
    id: string;
    name: string;
}

interface ExpensesSummary {
    pendingCount: number;
    approvedCount: number;
    rejectedCount: number;
    approvedAmount: number;
}

interface ExpensesProps {
    expenses: ExpenseRow[];
    categories: CategoryOption[];
    summary: ExpensesSummary;
    branchName: string;
    filters: { search?: string | null; status?: string | null; categoryId?: string | null };
}

export default function FinanceExpenses({ expenses, categories, summary, branchName, filters }: ExpensesProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');
    const [categoryId, setCategoryId] = useState(filters.categoryId ?? 'all');

    const [openCreate, setOpenCreate] = useState(false);
    const [formCategoryId, setFormCategoryId] = useState('');
    const [title, setTitle] = useState('');
    const [recordedOn, setRecordedOn] = useState(new Date().toISOString().slice(0, 10));
    const [amountDigits, setAmountDigits] = useState(0);
    const [submitting, setSubmitting] = useState(false);

    const applyFilter = (nextSearch: string, nextStatus: string, nextCat: string) => {
        router.get(
            '/finance/expenses',
            {
                search: nextSearch.trim() || undefined,
                status: nextStatus !== 'all' ? nextStatus : undefined,
                category_id: nextCat !== 'all' ? nextCat : undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!title.trim() || amountDigits <= 0) {
            toast.error('Isi judul biaya dan nominal lebih dari 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/finance/expenses',
            {
                category_id: formCategoryId || null,
                title: title.trim(),
                recorded_on: recordedOn,
                amount: amountDigits,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Pengajuan biaya operasional berhasil dibuat.');
                    setOpenCreate(false);
                    setTitle('');
                    setAmountDigits(0);
                },
                onError: (errors) =>
                    toast.error('Gagal mencatat biaya operasional.', formatValidationErrorSummary(errors)),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const handleDecision = (id: string, action: 'approve' | 'reject') => {
        router.post(
            `/finance/expenses/${id}/${action}`,
            {},
            {
                preserveScroll: true,
                onSuccess: () =>
                    toast.success(action === 'approve' ? 'Biaya operasional disetujui.' : 'Biaya operasional ditolak.'),
                onError: (errors) =>
                    toast.error('Gagal memperbarui status biaya.', formatValidationErrorSummary(errors)),
            },
        );
    };

    const columns: ColumnDef<ExpenseRow>[] = [
        {
            key: 'invoiceNumber',
            header: 'No. Faktur',
            render: (r) => <span className="font-mono text-xs font-semibold text-slate-800">{r.invoiceNumber}</span>,
        },
        { key: 'title', header: 'Keterangan Biaya', render: (r) => r.title },
        { key: 'categoryName', header: 'Kategori', render: (r) => r.categoryName },
        { key: 'recordedOn', header: 'Tanggal', render: (r) => formatDateId(r.recordedOn) },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status === 'approved' ? 'Disetujui' : r.status === 'rejected' ? 'Ditolak' : 'Menunggu'}
                    tone={r.status === 'approved' ? 'success' : r.status === 'rejected' ? 'danger' : 'warning'}
                />
            ),
        },
        { key: 'amount', header: 'Jumlah (Rp)', align: 'right', render: (r) => <Money amount={r.amount} /> },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) =>
                r.status === 'pending' ? (
                    <div className="flex justify-end gap-1.5">
                        <Button type="button" size="sm" onClick={() => handleDecision(r.id, 'approve')}>
                            Setujui
                        </Button>
                        <Button type="button" size="sm" variant="danger" onClick={() => handleDecision(r.id, 'reject')}>
                            Tolak
                        </Button>
                    </div>
                ) : (
                    <span className="text-xs text-slate-500">{r.approvedByName ?? r.createdByName}</span>
                ),
        },
    ];

    return (
        <AppShell>
            <Head title="Daftar Biaya — Rahmie Clinic" />
            <PageHeader
                title={`Daftar Biaya Operasional (${branchName})`}
                description="Pengajuan, persetujuan, dan pemantauan pengeluaran operasional cabang."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Catat Biaya
                    </Button>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-4">
                <StatCard
                    label="Menunggu Approval"
                    value={formatNumber(summary.pendingCount)}
                    tone="warning"
                    icon="calendar"
                />
                <StatCard
                    label="Biaya Disetujui"
                    value={formatNumber(summary.approvedCount)}
                    tone="primary"
                    icon="check-circle"
                />
                <StatCard
                    label="Total Biaya Disetujui"
                    value={`Rp ${formatNumber(Math.round(summary.approvedAmount))}`}
                    icon="credit-card"
                />
                <StatCard
                    label="Ditolak"
                    value={formatNumber(summary.rejectedCount)}
                    tone="danger"
                    icon="alert-triangle"
                />
            </div>

            <div className="mb-4 flex flex-wrap items-end gap-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        applyFilter(search, status, categoryId);
                    }}
                    className="flex flex-1 flex-wrap items-center gap-2"
                >
                    <div className="min-w-[200px] flex-1">
                        <Input
                            placeholder="Cari no. faktur atau keterangan biaya..."
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                        />
                    </div>
                    <div className="w-40">
                        <SelectSearch
                            label=""
                            value={status}
                            onChange={(val) => {
                                setStatus(val);
                                applyFilter(search, val, categoryId);
                            }}
                            options={[
                                { value: 'all', label: 'Semua Status' },
                                { value: 'pending', label: 'Menunggu' },
                                { value: 'approved', label: 'Disetujui' },
                                { value: 'rejected', label: 'Ditolak' },
                            ]}
                        />
                    </div>
                    <div className="w-48">
                        <SelectSearch
                            label=""
                            value={categoryId}
                            onChange={(val) => {
                                setCategoryId(val);
                                applyFilter(search, status, val);
                            }}
                            options={[
                                { value: 'all', label: 'Semua Kategori' },
                                ...categories.map((c) => ({ value: c.id, label: c.name })),
                            ]}
                        />
                    </div>
                    <Button type="submit" variant="secondary">
                        <Icon name="search" size={15} />
                        Cari
                    </Button>
                </form>
            </div>

            <DataTable
                caption="Daftar biaya operasional"
                columns={columns}
                rows={expenses}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada catatan biaya"
                emptyDescription="Klik '+ Catat Biaya' untuk mengajukan pengeluaran operasional."
            />

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Catat Biaya Operasional" size="md">
                <form onSubmit={handleSubmit} className="space-y-3.5">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Keterangan Biaya{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            required
                            value={title}
                            onChange={(e) => setTitle(e.target.value)}
                            placeholder="Mis. Listrik & Air Klinik / Pembelian ATK"
                        />
                    </div>
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <SelectSearch
                                label="Kategori (Opsional)"
                                value={formCategoryId}
                                onChange={setFormCategoryId}
                                options={[
                                    { value: '', label: 'Operasional' },
                                    ...categories.map((c) => ({ value: c.id, label: c.name })),
                                ]}
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Tanggal{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input
                                type="date"
                                required
                                value={recordedOn}
                                onChange={(e) => setRecordedOn(e.target.value)}
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nominal (Rp){' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            required
                            inputMode="numeric"
                            value={formatThousandsId(amountDigits)}
                            onChange={(e) => setAmountDigits(parseDigitsId(e.target.value))}
                            className="text-right font-semibold tabular-nums"
                        />
                    </div>
                    <div className="flex justify-end gap-2 pt-2">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Ajukan Biaya'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
