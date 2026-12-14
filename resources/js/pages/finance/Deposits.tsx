import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { DepositTransactionModal, TOPUP_METHODS } from '@/components/shared/deposit-transaction-modal';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId, formatNumber } from '@/lib/formatters';

import type { SharedProps } from '@/types';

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
    invoiceNumber: string | null;
    paymentMethod: string | null;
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
    const permissions = usePage<SharedProps>().props.auth?.permissions ?? [];
    const canManage = permissions.includes('deposits.manage');
    const canTopup = canManage || permissions.includes('payments.collect');
    const [search, setSearch] = useState(filters.search ?? '');
    const [serviceType, setServiceType] = useState(filters.serviceType ?? 'all');

    const [openTopup, setOpenTopup] = useState(false);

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
                        label={
                            r.txType === 'refund_restore'
                                ? 'Pengembalian Refund POS'
                                : r.txType === 'topup'
                                  ? 'Top-up'
                                  : r.invoiceNumber
                                    ? 'Pembayaran Invoice'
                                    : 'Pemakaian / Penyesuaian'
                        }
                        tone={r.txType === 'refund_restore' ? 'success' : r.txType === 'topup' ? 'info' : 'warning'}
                    />
                    <div className="mt-0.5 text-xs font-semibold text-slate-800">{r.depositLabel}</div>
                    {r.invoiceNumber && <div className="text-xs text-slate-600">{r.invoiceNumber}</div>}
                    {r.txType === 'topup' && r.paymentMethod && (
                        <div className="text-xs text-slate-600">
                            {TOPUP_METHODS.find((method) => method.value === r.paymentMethod)?.label ?? r.paymentMethod}
                        </div>
                    )}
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
                description="Kelola saldo deposit pasien (BKM) dan lihat riwayat perubahannya."
                actions={
                    canTopup && (
                        <Button type="button" onClick={() => setOpenTopup(true)}>
                            <Icon name="plus" size={16} />
                            Tambah Transaksi
                        </Button>
                    )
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

            <DepositTransactionModal
                open={openTopup}
                onClose={() => setOpenTopup(false)}
                postUrl="/finance/deposits"
                patients={patients}
                treatments={treatments}
                products={products}
                canManage={canManage}
            />
        </AppShell>
    );
}
