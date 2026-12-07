import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId } from '@/lib/formatters';

interface ReceiptRow {
    id: string;
    documentNumber: string;
    poId: string | null;
    poNumber: string | null;
    warehouseName: string;
    supplierName: string;
    deliveryNoteNo: string | null;
    status: string;
    receivedByName: string;
    receivedAt: string;
    approvedByName?: string | null;
    approvedAt?: string | null;
}

const RECEIPT_STATUS: Record<string, { label: string; tone: 'warning' | 'success' | 'danger' }> = {
    pending: { label: 'Menunggu Approval', tone: 'warning' },
    approved: { label: 'Disetujui', tone: 'success' },
    rejected: { label: 'Ditolak', tone: 'danger' },
};

export default function InventoryReceipts({
    receipts,
    filters,
}: {
    receipts: ReceiptRow[];
    filters: { search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');

    const columns: ColumnDef<ReceiptRow>[] = [
        {
            key: 'documentNumber',
            header: 'No. Penerimaan (LPB)',
            render: (r) => (
                <Link
                    href={`/inventory/receipts/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.documentNumber}
                </Link>
            ),
        },
        {
            key: 'poNumber',
            header: 'Ref. PO',
            render: (r) =>
                r.poId && r.poNumber ? (
                    <Link
                        href={`/inventory/purchases/${r.poId}`}
                        className="font-mono text-xs text-slate-700 hover:underline"
                    >
                        {r.poNumber}
                    </Link>
                ) : (
                    '—'
                ),
        },
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'supplierName', header: 'Supplier', render: (r) => r.supplierName },
        { key: 'deliveryNoteNo', header: 'Surat Jalan', render: (r) => r.deliveryNoteNo ?? '—' },
        {
            key: 'status',
            header: 'Status',
            render: (r) => {
                const st = RECEIPT_STATUS[r.status] ?? { label: r.status, tone: 'warning' as const };
                return <StatusBadge label={st.label} tone={st.tone} />;
            },
        },
        { key: 'receivedByName', header: 'Dibuat Oleh', render: (r) => r.receivedByName },
        {
            key: 'receivedAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.receivedAt)}</span>,
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    {r.status === 'pending' && (
                        <Button
                            type="button"
                            size="sm"
                            onClick={() =>
                                router.post(
                                    `/inventory/receipts/${r.id}/approve`,
                                    {},
                                    {
                                        onSuccess: () =>
                                            toast.success(`LPB ${r.documentNumber} disetujui & stok masuk gudang.`),
                                        onError: () => toast.error('Gagal menyetujui penerimaan.'),
                                    },
                                )
                            }
                        >
                            Approve
                        </Button>
                    )}
                    <Link href={`/inventory/receipts/${r.id}`}>
                        <Button type="button" size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Penerimaan Barang (LPB) — Rahmie Clinic" />
            <PageHeader
                title="Penerimaan Barang (LPB)"
                description="Daftar bukti penerimaan barang dari Purchase Order supplier ke gudang."
                actions={
                    <Link href="/inventory/receipts/create">
                        <Button type="button">
                            <Icon name="plus" size={16} />
                            Terima Barang dari PO
                        </Button>
                    </Link>
                }
            />
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    router.get(
                        '/inventory/receipts',
                        { search: search.trim() || undefined },
                        { preserveState: true, replace: true },
                    );
                }}
                className="mb-4 flex gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="flex-1">
                    <Input
                        placeholder="Cari no. LPB, no. PO, atau supplier..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </div>
                <Button type="submit" variant="secondary">
                    <Icon name="search" size={15} />
                    Cari
                </Button>
            </form>
            <DataTable
                caption="Daftar penerimaan barang"
                columns={columns}
                rows={receipts}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada dokumen penerimaan"
                emptyDescription="Penerimaan barang dari PO akan tercatat di sini."
            />
        </AppShell>
    );
}
