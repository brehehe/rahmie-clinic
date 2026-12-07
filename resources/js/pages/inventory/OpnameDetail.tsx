import { Head, Link, router } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { PermissionGate } from '@/components/shared/permission-gate';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface OpnameItem {
    id: string;
    sku: string;
    productName: string;
    unit: string;
    systemQty: number;
    physicalQty: number;
    varianceQty: number;
}

interface OpnameDetail {
    id: string;
    documentNumber: string;
    warehouseName: string;
    picName: string;
    status: string;
    notes: string | null;
    createdByName: string;
    createdAt: string;
    items: OpnameItem[];
}

export default function OpnameDetailView({ opname }: { opname: OpnameDetail }) {
    const columns: ColumnDef<OpnameItem>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        {
            key: 'systemQty',
            header: 'Stok Sistem',
            align: 'right',
            render: (r) => `${formatNumber(r.systemQty)} ${r.unit}`,
        },
        {
            key: 'physicalQty',
            header: 'Hitung Fisik',
            align: 'right',
            render: (r) => `${formatNumber(r.physicalQty)} ${r.unit}`,
        },
        {
            key: 'varianceQty',
            header: 'Selisih',
            align: 'right',
            render: (r) => (
                <strong
                    className={
                        r.varianceQty === 0
                            ? 'text-slate-600'
                            : r.varianceQty > 0
                              ? 'text-emerald-700'
                              : 'text-rose-600'
                    }
                >
                    {r.varianceQty > 0 ? `+${r.varianceQty}` : r.varianceQty}
                </strong>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title={`Detail ${opname.documentNumber} — Rahmie Clinic`} />
            <PageHeader
                title={`Stok Opname ${opname.documentNumber}`}
                description={`Gudang: ${opname.warehouseName} · PIC: ${opname.picName}`}
                actions={
                    <div className="flex gap-2">
                        <Link href="/inventory/opnames">
                            <Button type="button" variant="secondary">
                                ← Daftar Opname
                            </Button>
                        </Link>
                        {opname.status !== 'done' && opname.status !== 'cancelled' && (
                            <PermissionGate permission="inventory.approve">
                                <Button onClick={() => router.post(`/inventory/opnames/${opname.id}/approve`, {})}>
                                    Approve (Maker-Checker)
                                </Button>
                            </PermissionGate>
                        )}
                    </div>
                }
            />
            <div className="mb-5 grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-4 sm:grid-cols-3">
                <div>
                    <div className="text-xs text-slate-500">Status</div>
                    <div className="mt-1">
                        <StatusBadge label={opname.status} tone={opname.status === 'done' ? 'success' : 'warning'} />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Dibuat Oleh</div>
                    <div className="mt-1 font-semibold">{opname.createdByName}</div>
                    <div className="text-xs text-slate-400">{formatDateId(opname.createdAt)}</div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Catatan</div>
                    <div className="mt-1 text-sm text-slate-700">{opname.notes ?? '—'}</div>
                </div>
            </div>
            <DataTable
                caption="Rincian item stok opname"
                columns={columns}
                rows={opname.items}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada item"
                emptyDescription="Dokumen opname ini belum memiliki rincian item."
            />
        </AppShell>
    );
}
