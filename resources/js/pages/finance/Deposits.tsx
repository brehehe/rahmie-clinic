import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatDateId, formatNumber, formatThousandsId, parseDigitsId } from '@/lib/formatters';

interface DepositRow {
    id: string;
    patientId: string;
    patientName: string;
    patientCode: string;
    serviceType: string;
    label: string;
    balance: number;
    remainingQty: number;
    updatedAt: string;
}

interface DepositTxRow {
    id: string;
    documentNumber: string;
    patientName: string;
    patientCode: string;
    depositLabel: string;
    txType: string;
    amount: number;
    qtyDelta: number;
    balanceAfter: number;
    createdByName: string;
    createdAt: string;
}

interface DepositsSummary {
    totalAccounts: number;
    totalBalance: number;
    activePatients: number;
}

interface PatientOption {
    id: string;
    name: string;
    patientCode: string;
}

interface CatalogOption {
    id: string;
    name: string;
    price: number;
}

interface DepositsProps {
    deposits: DepositRow[];
    transactions: DepositTxRow[];
    summary: DepositsSummary;
    patients: PatientOption[];
    treatments: CatalogOption[];
    products: CatalogOption[];
    branchName: string;
    filters: { search?: string | null; serviceType?: string | null };
}

export default function DepositsIndex({
    deposits,
    transactions,
    summary,
    patients,
    treatments,
    products,
    branchName,
    filters,
}: DepositsProps) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [serviceType, setServiceType] = useState(filters.serviceType ?? 'all');

    const [openTopup, setOpenTopup] = useState(false);
    const [patientId, setPatientId] = useState('');
    const [recordedDate, setRecordedDate] = useState(new Date().toISOString().slice(0, 10));
    const [topupType, setTopupType] = useState<'treatment' | 'product'>('treatment');
    const [selectedCatalogId, setSelectedCatalogId] = useState('');
    const [txType, setTxType] = useState<'topup' | 'usage'>('topup');
    const [topupMethod, setTopupMethod] = useState<'cash' | 'qris' | 'transfer' | 'card'>('cash');
    const [totalQty, setTotalQty] = useState(1);
    const [usedQty, setUsedQty] = useState(0);
    const [amountDigits, setAmountDigits] = useState(0);
    const [notes, setNotes] = useState('');
    const [attachmentName, setAttachmentName] = useState('');
    const [submitting, setSubmitting] = useState(false);

    const catalogList = topupType === 'treatment' ? treatments : products;
    const selectedItem = catalogList.find((c) => c.id === selectedCatalogId);
    const saldoQty = Math.max(0, totalQty - usedQty);

    const applyFilter = (nextSearch: string, nextType: string) => {
        router.get(
            '/finance/deposits',
            {
                search: nextSearch.trim() || undefined,
                service_type: nextType !== 'all' ? nextType : undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handleCatalogChange = (id: string) => {
        setSelectedCatalogId(id);
        const found = catalogList.find((c) => c.id === id);
        if (found && found.price > 0) {
            setAmountDigits(Math.round(found.price) * Math.max(1, totalQty));
        }
    };

    const handleTopupSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        const labelText = selectedItem?.name || notes.trim() || 'Deposit Saldo Klinik';
        if (!patientId || amountDigits <= 0) {
            toast.error('Pilih Nama Pasien dan masukkan Jumlah (Rp) lebih dari 0.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/finance/deposits',
            {
                patient_id: patientId,
                service_type: topupType,
                tx_type: txType,
                label: labelText,
                amount: amountDigits,
                qty_delta: txType === 'topup' ? saldoQty : usedQty,
                payment_method: txType === 'topup' ? topupMethod : undefined,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Transaksi Deposit (BKM) berhasil disimpan.');
                    setOpenTopup(false);
                    setPatientId('');
                    setSelectedCatalogId('');
                    setTotalQty(1);
                    setUsedQty(0);
                    setAmountDigits(0);
                    setNotes('');
                    setAttachmentName('');
                    setTopupMethod('cash');
                },
                onError: () => toast.error('Gagal menyimpan transaksi deposit. Periksa saldo & input.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const depositColumns: ColumnDef<DepositRow>[] = [
        {
            key: 'patient',
            header: 'Pasien',
            render: (r) => (
                <div>
                    <div className="font-semibold text-slate-900">{r.patientName}</div>
                    <div className="font-mono text-xs text-slate-500">{r.patientCode}</div>
                </div>
            ),
        },
        {
            key: 'serviceType',
            header: 'Jenis Layanan',
            render: (r) => <StatusBadge label={r.serviceType === 'treatment' ? 'Perawatan' : 'Produk'} tone="info" />,
        },
        { key: 'label', header: 'Transaksi Layanan', render: (r) => <span className="font-medium">{r.label}</span> },
        {
            key: 'remainingQty',
            header: 'Saldo (Qty)',
            align: 'right',
            render: (r) => <span className="tabular-nums font-semibold">[{formatNumber(r.remainingQty)}]</span>,
        },
        {
            key: 'balance',
            header: 'Saldo (Rp)',
            align: 'right',
            render: (r) => <Money amount={r.balance} />,
        },
        {
            key: 'updatedAt',
            header: 'Tanggal Update',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.updatedAt)}</span>,
        },
    ];

    const txColumns: ColumnDef<DepositTxRow>[] = [
        {
            key: 'documentNumber',
            header: 'No. Bukti Transaksi',
            render: (r) => <span className="font-mono text-xs font-semibold text-slate-800">{r.documentNumber}</span>,
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-600">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'patient',
            header: 'Nama Pasien',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.patientName}</div>
                    <div className="font-mono text-[11px] text-slate-500">{r.patientCode}</div>
                </div>
            ),
        },
        {
            key: 'txType',
            header: 'Transaksi',
            render: (r) => (
                <div>
                    <StatusBadge
                        label={r.txType === 'topup' ? 'Deposit' : 'Pemakaian'}
                        tone={r.txType === 'topup' ? 'info' : 'warning'}
                    />
                    <div className="mt-0.5 text-xs font-semibold text-slate-800">{r.depositLabel}</div>
                </div>
            ),
        },
        {
            key: 'amount',
            header: 'Transaksi (Rp) / [Qty]',
            align: 'right',
            render: (r) => (
                <div className="text-right">
                    <Money amount={r.amount} />
                    <div className="text-[11px] text-slate-500">[ {r.qtyDelta} ]</div>
                </div>
            ),
        },
        {
            key: 'balanceAfter',
            header: 'Saldo (Rp)',
            align: 'right',
            render: (r) => <Money amount={r.balanceAfter} />,
        },
        {
            key: 'createdByName',
            header: 'Petugas',
            render: (r) => <span className="text-xs text-slate-600">{r.createdByName}</span>,
        },
    ];

    return (
        <AppShell>
            <Head title="Daftar Deposit — Rahmie Clinic" />
            <PageHeader
                title={`Daftar Deposit Pasien (${branchName})`}
                description="Kelola saldo deposit uang (BKM), paket perawatan/produk, dan riwayat mutasi transaksi keuangan pasien."
                actions={
                    <Button type="button" onClick={() => setOpenTopup(true)}>
                        <Icon name="plus" size={16} />
                        Tambah Transaksi
                    </Button>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard label="Total Akun Deposit" value={formatNumber(summary.totalAccounts)} icon="wallet" />
                <StatCard
                    label="Total Saldo Mengendap"
                    value={`Rp ${formatNumber(Math.round(summary.totalBalance))}`}
                    tone="primary"
                    icon="wallet"
                />
                <StatCard label="Pasien Berdeposit Aktif" value={formatNumber(summary.activePatients)} icon="users" />
            </div>

            <div className="mb-4 flex flex-wrap items-end gap-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        applyFilter(search, serviceType);
                    }}
                    className="flex flex-1 flex-wrap items-center gap-2"
                >
                    <div className="min-w-[220px] flex-1">
                        <Input
                            placeholder="Cari nama pasien, no. RM, no. bukti BKM, atau keterangan..."
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                        />
                    </div>
                    <div className="w-48">
                        <SelectSearch
                            label=""
                            value={serviceType}
                            onChange={(val) => {
                                setServiceType(val);
                                applyFilter(search, val);
                            }}
                            options={[
                                { value: 'all', label: 'Semua Jenis Layanan' },
                                { value: 'treatment', label: 'Perawatan' },
                                { value: 'product', label: 'Produk' },
                            ]}
                            placeholder="Jenis Layanan"
                        />
                    </div>
                    <Button type="submit" variant="secondary">
                        <Icon name="search" size={15} />
                        Cari
                    </Button>
                </form>
            </div>

            <div className="space-y-6">
                <DataTable
                    caption="Daftar saldo deposit aktif pasien"
                    columns={depositColumns}
                    rows={deposits}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada data deposit"
                    emptyDescription="Klik '+ Tambah Transaksi' untuk mencatat deposit pasien baru."
                />

                <div>
                    <h2 className="mb-2.5 text-sm font-semibold text-slate-800">
                        Riwayat Transaksi Keuangan &amp; Mutasi Deposit (BKM)
                    </h2>
                    <DataTable
                        caption="Riwayat mutasi deposit"
                        columns={txColumns}
                        rows={transactions}
                        getRowId={(r) => r.id}
                        emptyTitle="Belum ada mutasi deposit"
                        emptyDescription="Setiap transaksi BKM dan pemakaian deposit di kasir akan tercatat di sini."
                    />
                </div>
            </div>

            <Modal open={openTopup} onClose={() => setOpenTopup(false)} title="Tambah Transaksi Keuangan" size="xl">
                <form onSubmit={handleTopupSubmit} className="space-y-4">
                    <div className="grid grid-cols-1 gap-x-6 gap-y-4 md:grid-cols-2">
                        {/* Kolom Kiri */}
                        <div className="space-y-3.5">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    No.Bukti Transaksi
                                </label>
                                <input
                                    readOnly
                                    disabled
                                    value="auto"
                                    className="h-9 w-full rounded-lg border border-slate-200 bg-slate-100 px-3 text-sm text-slate-500"
                                />
                            </div>

                            <div>
                                <SelectSearch
                                    label="Nama Pasien *"
                                    value={patientId}
                                    onChange={setPatientId}
                                    options={patients.map((p) => ({
                                        value: p.id,
                                        label: `${p.name} (${p.patientCode})`,
                                    }))}
                                    placeholder="Cari & pilih pasien..."
                                />
                            </div>

                            <div>
                                <SelectSearch
                                    label={topupType === 'treatment' ? 'Tindakan Perawatan *' : 'Produk *'}
                                    value={selectedCatalogId}
                                    onChange={handleCatalogChange}
                                    options={[
                                        { value: '', label: 'Pilih' },
                                        ...catalogList.map((item) => ({
                                            value: item.id,
                                            label: `${item.name} — Rp ${formatNumber(Math.round(item.price))}`,
                                        })),
                                    ]}
                                    placeholder="Pilih"
                                />
                            </div>

                            {txType === 'topup' && (
                                <div>
                                    <SelectSearch
                                        label="Metode Pembayaran Top-up *"
                                        value={topupMethod}
                                        onChange={(val) =>
                                            setTopupMethod(
                                                val === 'qris'
                                                    ? 'qris'
                                                    : val === 'transfer'
                                                      ? 'transfer'
                                                      : val === 'card'
                                                        ? 'card'
                                                        : 'cash',
                                            )
                                        }
                                        options={[
                                            { value: 'cash', label: 'Tunai' },
                                            { value: 'qris', label: 'QRIS' },
                                            { value: 'transfer', label: 'Transfer Bank' },
                                            { value: 'card', label: 'Kartu EDC' },
                                        ]}
                                    />
                                </div>
                            )}

                            <div>
                                <SelectSearch
                                    label="Jenis Transaksi *"
                                    value={txType}
                                    onChange={(val) => setTxType(val === 'usage' ? 'usage' : 'topup')}
                                    options={[
                                        { value: 'topup', label: 'Deposit' },
                                        { value: 'usage', label: 'Pemakaian / Penyesuaian' },
                                    ]}
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">Keterangan</label>
                                <textarea
                                    rows={3}
                                    value={notes}
                                    onChange={(e) => setNotes(e.target.value)}
                                    placeholder="Keterangan tambahan atau nama paket kustom..."
                                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-teal-600 focus:outline-none"
                                />
                            </div>
                        </div>

                        {/* Kolom Kanan */}
                        <div className="space-y-3.5">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    Tanggal <span className="text-rose-500">*</span>
                                </label>
                                <Input
                                    type="date"
                                    required
                                    value={recordedDate}
                                    onChange={(e) => setRecordedDate(e.target.value)}
                                />
                            </div>

                            <div>
                                <SelectSearch
                                    label="Jenis Layanan *"
                                    value={topupType}
                                    onChange={(val) => {
                                        setTopupType(val === 'product' ? 'product' : 'treatment');
                                        setSelectedCatalogId('');
                                    }}
                                    options={[
                                        { value: 'treatment', label: 'Perawatan' },
                                        { value: 'product', label: 'Produk' },
                                    ]}
                                />
                            </div>

                            <div className="grid grid-cols-3 gap-2.5">
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-slate-700">
                                        Total (Qty) <span className="text-rose-500">*</span>
                                    </label>
                                    <input
                                        type="number"
                                        min={0}
                                        required
                                        value={totalQty}
                                        onChange={(e) => setTotalQty(Math.max(0, Number(e.target.value) || 0))}
                                        className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm tabular-nums"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-slate-700">
                                        Digunakan <span className="text-rose-500">*</span>
                                    </label>
                                    <input
                                        type="number"
                                        min={0}
                                        required
                                        value={usedQty}
                                        onChange={(e) => setUsedQty(Math.max(0, Number(e.target.value) || 0))}
                                        className="h-9 w-full rounded-lg border border-slate-300 bg-slate-100 px-3 text-sm tabular-nums"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-slate-700">
                                        Saldo <span className="text-rose-500">*</span>
                                    </label>
                                    <input
                                        readOnly
                                        value={saldoQty}
                                        className="h-9 w-full rounded-lg border border-slate-200 bg-slate-100 px-3 text-sm font-semibold tabular-nums text-slate-700"
                                    />
                                </div>
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    Jumlah (Rp) <span className="text-rose-500">*</span>
                                </label>
                                <input
                                    required
                                    inputMode="numeric"
                                    value={formatThousandsId(amountDigits)}
                                    onChange={(e) => setAmountDigits(parseDigitsId(e.target.value))}
                                    className="h-9 w-full rounded-lg border border-slate-300 bg-white px-3 text-right text-sm font-semibold tabular-nums"
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-700">
                                    Melampirkan Dokumen
                                </label>
                                <label className="flex h-10 cursor-pointer items-center justify-center gap-2 rounded-lg border border-dashed border-slate-300 bg-slate-50 px-3 text-xs text-slate-500 hover:border-teal-500 hover:bg-teal-50/40">
                                    <Icon name="file-text" size={14} />
                                    <span className="truncate">{attachmentName || 'Drop a file here or click'}</span>
                                    <input
                                        type="file"
                                        className="hidden"
                                        onChange={(e) => setAttachmentName(e.target.files?.[0]?.name ?? '')}
                                    />
                                </label>
                            </div>
                        </div>
                    </div>

                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenTopup(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
