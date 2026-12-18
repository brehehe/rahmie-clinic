import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { formatValidationErrorSummary } from '@/lib/validation-id';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatCard } from '@/components/cards/stat-card';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber, formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface IncomeRow {
    id: string;
    invoiceNumber: string;
    title: string;
    categoryName: string;
    recordedOn: string;
    amount: number;
    notes: string | null;
    createdByName: string;
}

interface CategoryOption {
    id: string;
    name: string;
}

interface IncomesSummary {
    totalRecords: number;
    totalAmount: number;
    monthAmount: number;
}

interface IncomesProps {
    incomes: IncomeRow[];
    categories: CategoryOption[];
    summary: IncomesSummary;
    branchName: string;
    filters: { search?: string | null; categoryId?: string | null };
}

export default function FinanceIncomes({ incomes, categories, summary, branchName, filters }: IncomesProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [categoryId, setCategoryId] = useState(filters.categoryId ?? 'all');

    const [openCreate, setOpenCreate] = useState(false);
    const [formCategoryId, setFormCategoryId] = useState('');
    const [title, setTitle] = useState('');
    const [recordedOn, setRecordedOn] = useState(new Date().toISOString().slice(0, 10));
    const [amountDigits, setAmountDigits] = useState(0);
    const [notes, setNotes] = useState('');
    const [submitting, setSubmitting] = useState(false);

    const applyFilter = (nextSearch: string, nextCat: string) => {
        router.get(
            '/finance/incomes',
            {
                search: nextSearch.trim() || undefined,
                category_id: nextCat !== 'all' ? nextCat : undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!title.trim() || amountDigits <= 0) {
            toast.error('Isi judul pendapatan dan nominal lebih dari 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/finance/incomes',
            {
                category_id: formCategoryId || null,
                title: title.trim(),
                recorded_on: recordedOn,
                amount: amountDigits,
                notes: notes.trim() || null,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Pendapatan non-POS berhasil dicatat.');
                    setOpenCreate(false);
                    setTitle('');
                    setAmountDigits(0);
                    setNotes('');
                },
                onError: (errors) =>
                    toast.error('Gagal menyimpan pendapatan non-POS.', formatValidationErrorSummary(errors)),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<IncomeRow>[] = [
        {
            key: 'invoiceNumber',
            header: 'No. Faktur',
            render: (r) => <span className="font-mono text-xs font-semibold text-slate-800">{r.invoiceNumber}</span>,
        },
        {
            key: 'title',
            header: 'Pendapatan',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.title}</div>
                    {r.notes && <div className="text-xs text-slate-500">{r.notes}</div>}
                </div>
            ),
        },
        { key: 'categoryName', header: 'Kategori', render: (r) => r.categoryName },
        { key: 'recordedOn', header: 'Tanggal', render: (r) => formatDateId(r.recordedOn) },
        { key: 'createdByName', header: 'Dicatat Oleh', render: (r) => r.createdByName },
        { key: 'amount', header: 'Jumlah (Rp)', align: 'right', render: (r) => <Money amount={r.amount} /> },
    ];

    return (
        <AppShell>
            <Head title="Daftar Pendapatan — Rahmie Clinic" />
            <PageHeader
                title={`Daftar Pendapatan Non-POS (${branchName})`}
                description="Pencatatan pendapatan operasional di luar transaksi kasir POS (sewa ruang, kemitraan, dll)."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Catat Pendapatan
                    </Button>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard label="Total Transaksi" value={formatNumber(summary.totalRecords)} icon="file-text" />
                <StatCard
                    label="Pendapatan Bulan Ini"
                    value={`Rp ${formatNumber(Math.round(summary.monthAmount))}`}
                    tone="primary"
                    icon="trending-up"
                />
                <StatCard
                    label="Akumulasi Total"
                    value={`Rp ${formatNumber(Math.round(summary.totalAmount))}`}
                    icon="wallet"
                />
            </div>

            <div className="mb-4 flex flex-wrap items-end gap-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        applyFilter(search, categoryId);
                    }}
                    className="flex flex-1 flex-wrap items-center gap-2"
                >
                    <div className="min-w-[220px] flex-1">
                        <Input
                            placeholder="Cari no. faktur atau keterangan pendapatan..."
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                        />
                    </div>
                    <div className="w-52">
                        <SelectSearch
                            label=""
                            value={categoryId}
                            onChange={(val) => {
                                setCategoryId(val);
                                applyFilter(search, val);
                            }}
                            options={[
                                { value: 'all', label: 'Semua Kategori' },
                                ...categories.map((c) => ({ value: c.id, label: c.name })),
                            ]}
                            placeholder="Kategori"
                        />
                    </div>
                    <Button type="submit" variant="secondary">
                        <Icon name="search" size={15} />
                        Cari
                    </Button>
                </form>
            </div>

            <DataTable
                caption="Daftar pendapatan non-POS"
                columns={columns}
                rows={incomes}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada pendapatan non-POS"
                emptyDescription="Klik '+ Catat Pendapatan' untuk menambahkan pendapatan di luar kasir POS."
            />

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Catat Pendapatan Non-POS" size="md">
                <form onSubmit={handleSubmit} className="space-y-3.5">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Judul Pendapatan{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            required
                            value={title}
                            onChange={(e) => setTitle(e.target.value)}
                            placeholder="Mis. Sewa Booth Event / Kerjasama Brand"
                        />
                    </div>
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <SelectSearch
                                label="Kategori (Opsional)"
                                value={formCategoryId}
                                onChange={setFormCategoryId}
                                options={[
                                    { value: '', label: 'Umum' },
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
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Catatan (Opsional)</label>
                        <Input
                            value={notes}
                            onChange={(e) => setNotes(e.target.value)}
                            placeholder="Keterangan tambahan..."
                        />
                    </div>
                    <div className="flex justify-end gap-2 pt-2">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Pendapatan'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
