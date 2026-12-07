import { Head, Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId, formatNumber } from '@/lib/formatters';

interface PurchaseItem {
    id: string;
    productId: string;
    sku: string;
    productName: string;
    unit: string;
    qty: number;
    unitCost: number;
    subtotal: number;
    batchNumber: string | null;
    expiredDate: string | null;
}

interface ReceivablePoOption {
    id: string;
    poNumber: string;
    warehouseName: string;
    supplierName: string;
    totalAmount: number;
    createdAt: string;
    items: PurchaseItem[];
}

export default function ReceiptCreate({ pendingPos = [] }: { pendingPos?: ReceivablePoOption[] }) {
    const [selectedPoId, setSelectedPoId] = useState(pendingPos[0]?.id ?? '');
    const [deliveryNoteNo, setDeliveryNoteNo] = useState('');
    const [submitting, setSubmitting] = useState(false);

    const selectedPo = useMemo(
        () => pendingPos.find((po) => po.id === selectedPoId) ?? null,
        [pendingPos, selectedPoId],
    );

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!selectedPo) {
            toast.error('Pilih nomor Purchase Order (PO) terlebih dahulu.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/inventory/receipts',
            {
                purchase_order_id: selectedPo.id,
                delivery_note_no: deliveryNoteNo.trim() || null,
            },
            {
                onSuccess: () => toast.success('Draft penerimaan (LPB) dibuat & menunggu approval.'),
                onError: () => toast.error('Gagal membuat dokumen penerimaan barang.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const itemColumns: ColumnDef<PurchaseItem>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        { key: 'productName', header: 'Produk', render: (r) => <span className="font-medium">{r.productName}</span> },
        {
            key: 'qty',
            header: 'Qty Diterima',
            align: 'right',
            render: (r) => (
                <strong className="text-emerald-700">
                    {formatNumber(r.qty)} {r.unit}
                </strong>
            ),
        },
        { key: 'unitCost', header: 'Harga Beli', align: 'right', render: (r) => <Money amount={r.unitCost} /> },
        {
            key: 'batchNumber',
            header: 'Batch / Exp',
            render: (r) => (
                <span className="text-xs text-slate-600">
                    {r.batchNumber ?? '—'} {r.expiredDate ? `• Exp: ${r.expiredDate}` : ''}
                </span>
            ),
        },
        {
            key: 'subtotal',
            header: 'Subtotal',
            align: 'right',
            render: (r) => (
                <strong>
                    <Money amount={r.subtotal} />
                </strong>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Terima Barang dari PO (LPB) — Rahmie Clinic" />
            <PageHeader
                title="Terima Barang dari PO (LPB)"
                description="Pilih nomor Purchase Order (PO) yang sudah dibuat untuk mengklaim barang masuk ke stok gudang secara otomatis."
                actions={
                    <Link href="/inventory/receipts">
                        <Button type="button" variant="secondary">
                            ← Kembali
                        </Button>
                    </Link>
                }
            />

            {pendingPos.length === 0 ? (
                <div className="rounded-xl border border-slate-200 bg-white p-8 text-center">
                    <p className="text-sm font-semibold text-slate-800">
                        Belum ada Purchase Order (PO) yang menunggu penerimaan.
                    </p>
                    <p className="mt-1 text-xs text-slate-500">
                        Buat PO baru dengan status Draft terlebih dahulu di menu Pembelian (PO), lalu klaim barangnya di
                        halaman ini.
                    </p>
                    <div className="mt-4 flex justify-center gap-2">
                        <Link href="/inventory/purchases/create">
                            <Button type="button">
                                <Icon name="plus" size={16} />
                                Buat Pembelian (PO) Baru
                            </Button>
                        </Link>
                    </div>
                </div>
            ) : (
                <form onSubmit={handleSubmit} className="space-y-5">
                    <div className="rounded-xl border border-slate-200 bg-white p-5">
                        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                            <SelectSearch
                                label="Pilih Nomor Pembelian (PO) *"
                                value={selectedPoId}
                                onChange={setSelectedPoId}
                                options={pendingPos.map((po) => ({
                                    value: po.id,
                                    label: `${po.poNumber} — ${po.supplierName} (${po.warehouseName})`,
                                }))}
                                createHref="/inventory/purchases/create"
                                createLabel="Buat Pembelian (PO) Baru"
                            />
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    No. Surat Jalan Supplier (Opsional)
                                </label>
                                <Input
                                    value={deliveryNoteNo}
                                    onChange={(e) => setDeliveryNoteNo(e.target.value)}
                                    placeholder="Contoh: SJ/2026/12/001"
                                />
                            </div>
                        </div>

                        {selectedPo && (
                            <div className="mt-4 grid grid-cols-2 gap-3 rounded-lg border border-slate-200 bg-slate-50 p-3.5 text-sm md:grid-cols-4">
                                <div>
                                    <p className="text-xs text-slate-500">Supplier</p>
                                    <p className="font-semibold text-slate-900">{selectedPo.supplierName}</p>
                                </div>
                                <div>
                                    <p className="text-xs text-slate-500">Gudang Tujuan</p>
                                    <p className="font-semibold text-slate-900">{selectedPo.warehouseName}</p>
                                </div>
                                <div>
                                    <p className="text-xs text-slate-500">Tanggal PO</p>
                                    <p className="font-medium text-slate-800">{formatDateId(selectedPo.createdAt)}</p>
                                </div>
                                <div>
                                    <p className="text-xs text-slate-500">Total Nilai PO</p>
                                    <p className="font-bold text-teal-700">
                                        <Money amount={selectedPo.totalAmount} />
                                    </p>
                                </div>
                            </div>
                        )}
                    </div>

                    {selectedPo && (
                        <DataTable
                            caption={`Item barang dari ${selectedPo.poNumber} yang akan diklaim masuk ke ${selectedPo.warehouseName}`}
                            columns={itemColumns}
                            rows={selectedPo.items}
                            getRowId={(r) => r.id}
                            emptyTitle="PO ini belum memiliki item"
                            emptyDescription="Tambahkan item pada PO terlebih dahulu."
                        />
                    )}

                    <div className="flex justify-end gap-2">
                        <Link href="/inventory/receipts">
                            <Button type="button" variant="secondary">
                                Batal
                            </Button>
                        </Link>
                        <Button type="submit" disabled={submitting || !selectedPo || selectedPo.items.length === 0}>
                            <Icon name="check-circle" size={16} />
                            {submitting ? 'Memproses...' : 'Buat Draft Penerimaan (Menunggu Approval)'}
                        </Button>
                    </div>
                </form>
            )}
        </AppShell>
    );
}
