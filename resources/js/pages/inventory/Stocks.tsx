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

interface StockRow {
    id: string;
    warehouseId: string;
    warehouseName: string;
    productId: string;
    sku: string;
    productName: string;
    unit: string;
    minStock: number;
    onHandQty: number;
    reservedQty: number;
    inTransitQty: number;
    quarantinedQty: number;
    availableQty: number;
}

interface PurchaseRow {
    id: string;
    poNumber: string;
    warehouseName: string;
    supplierName: string;
    status: string;
    totalAmount: number;
    orderedByName: string;
    createdAt: string;
}

interface ProductRow {
    id: string;
    sku: string;
    name: string;
    categoryName: string;
    unit: string;
    purchasePrice: number;
    sellPrice: number;
    minStock: number;
    requiresPrescription: boolean;
    trackExpiry: boolean;
    isActive: boolean;
}

interface SupplierRow {
    id: string;
    code: string;
    name: string;
    contactName: string | null;
    phone: string | null;
    email: string | null;
    paymentTermsDays: number;
}

interface MovementRow {
    id: string;
    documentNumber: string;
    warehouseName: string;
    productName: string;
    sku: string;
    movementType: string;
    qtyDelta: number;
    balanceAfter: number;
    createdAt: string;
}

interface OptionItem {
    id: string;
    name: string;
    extra: string | null;
}

interface StocksProps {
    stocks: StockRow[];
    purchases: PurchaseRow[];
    products: ProductRow[];
    suppliers: SupplierRow[];
    movements: MovementRow[];
    warehouses: OptionItem[];
    categories: OptionItem[];
    summary: {
        totalStockRows: number;
        lowStockCount: number;
        inTransitQty: number;
        poCount: number;
    };
    filters: { warehouse_id: string | null; search: string | null; tab: string | null };
}

type TabKey = 'stocks' | 'purchases' | 'products' | 'suppliers' | 'movements';

export default function InventoryStocks({
    stocks,
    purchases,
    products,
    suppliers,
    movements,
    warehouses,
    categories,
    summary,
    filters,
}: StocksProps) {
    const initialTab: TabKey =
        filters.tab === 'purchases' ||
        filters.tab === 'products' ||
        filters.tab === 'suppliers' ||
        filters.tab === 'movements'
            ? filters.tab
            : 'stocks';

    const [activeTab, setActiveTab] = useState<TabKey>(initialTab);
    const [search, setSearch] = useState(filters.search ?? '');
    const [warehouseId, setWarehouseId] = useState(filters.warehouse_id ?? '');

    // Purchase Modal State
    const [openPurchase, setOpenPurchase] = useState(false);
    const [poWarehouseId, setPoWarehouseId] = useState(warehouses[0]?.id ?? '');
    const [poSupplierId, setPoSupplierId] = useState(suppliers[0]?.id ?? '');
    const [deliveryNoteNo, setDeliveryNoteNo] = useState('');
    const [poLines, setPoLines] = useState<
        Array<{ product_id: string; qty: number; unit_cost: number; batch_number: string; expired_date: string }>
    >([
        {
            product_id: products[0]?.id ?? '',
            qty: 10,
            unit_cost: products[0]?.purchasePrice ?? 0,
            batch_number: '',
            expired_date: '',
        },
    ]);
    const [submittingPo, setSubmittingPo] = useState(false);

    // Product Modal State
    const [openProduct, setOpenProduct] = useState(false);
    const [prodSku, setProdSku] = useState('');
    const [prodName, setProdName] = useState('');
    const [prodCatId, setProdCatId] = useState('');
    const [prodUnit, setProdUnit] = useState('pcs');
    const [prodBuyPrice, setProdBuyPrice] = useState(0);
    const [prodSellPrice, setProdSellPrice] = useState(0);
    const [prodMinStock, setProdMinStock] = useState(5);
    const [prodRequiresRx, setProdRequiresRx] = useState(false);
    const [prodTrackExpiry, setProdTrackExpiry] = useState(true);
    const [submittingProd, setSubmittingProd] = useState(false);

    // Supplier Modal State
    const [openSupplier, setOpenSupplier] = useState(false);
    const [supCode, setSupCode] = useState('');
    const [supName, setSupName] = useState('');
    const [supContact, setSupContact] = useState('');
    const [supPhone, setSupPhone] = useState('');
    const [supEmail, setSupEmail] = useState('');
    const [supTerms, setSupTerms] = useState(14);
    const [supAddress, setSupAddress] = useState('');
    const [submittingSup, setSubmittingSup] = useState(false);

    const navigateWithFilters = (nextWh: string, nextSearch: string, nextTab: TabKey) => {
        setActiveTab(nextTab);
        router.get(
            '/inventory/stocks',
            {
                warehouse_id: nextWh || undefined,
                search: nextSearch.trim() || undefined,
                tab: nextTab !== 'stocks' ? nextTab : undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handlePurchaseSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!poWarehouseId || !poSupplierId || poLines.some((l) => !l.product_id || l.qty <= 0)) {
            toast.error('Pilih gudang, supplier, produk, dan qty > 0.');
            return;
        }
        setSubmittingPo(true);
        router.post(
            '/inventory/purchases',
            {
                warehouse_id: poWarehouseId,
                supplier_id: poSupplierId,
                delivery_note_no: deliveryNoteNo.trim() || null,
                items: poLines.map((l) => ({
                    product_id: l.product_id,
                    qty: l.qty,
                    unit_cost: l.unit_cost,
                    batch_number: l.batch_number.trim() || null,
                    expired_date: l.expired_date || null,
                })),
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Pembelian & Penerimaan Stok (PO/LPB) berhasil dicatat.');
                    setOpenPurchase(false);
                    setDeliveryNoteNo('');
                },
                onError: () => toast.error('Gagal menyimpan pembelian stok.'),
                onFinish: () => setSubmittingPo(false),
            },
        );
    };

    const handleProductSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!prodSku.trim() || !prodName.trim()) {
            toast.error('Isi SKU dan Nama Produk.');
            return;
        }
        setSubmittingProd(true);
        router.post(
            '/inventory/products',
            {
                category_id: prodCatId || null,
                sku: prodSku.trim(),
                name: prodName.trim(),
                unit: prodUnit.trim() || 'pcs',
                purchase_price: prodBuyPrice,
                sell_price: prodSellPrice,
                min_stock: prodMinStock,
                requires_prescription: prodRequiresRx,
                track_expiry: prodTrackExpiry,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Master Produk baru berhasil ditambahkan.');
                    setOpenProduct(false);
                    setProdSku('');
                    setProdName('');
                },
                onError: () => toast.error('Gagal menambahkan produk. Pastikan SKU unik.'),
                onFinish: () => setSubmittingProd(false),
            },
        );
    };

    const handleSupplierSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!supCode.trim() || !supName.trim()) {
            toast.error('Isi Kode dan Nama Supplier.');
            return;
        }
        setSubmittingSup(true);
        router.post(
            '/inventory/suppliers',
            {
                code: supCode.trim(),
                name: supName.trim(),
                contact_name: supContact.trim() || null,
                phone: supPhone.trim() || null,
                email: supEmail.trim() || null,
                address: supAddress.trim() || null,
                payment_terms_days: supTerms,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Master Supplier berhasil ditambahkan.');
                    setOpenSupplier(false);
                    setSupCode('');
                    setSupName('');
                },
                onError: () => toast.error('Gagal menambahkan supplier. Pastikan kode unik.'),
                onFinish: () => setSubmittingSup(false),
            },
        );
    };

    const stockColumns: ColumnDef<StockRow>[] = [
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs">{r.sku}</span> },
        {
            key: 'productName',
            header: 'Produk',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.productName}</div>
                    <div className="text-[11px] text-slate-500">
                        Min. Stok: {r.minStock} {r.unit}
                    </div>
                </div>
            ),
        },
        { key: 'onHandQty', header: 'Fisik', align: 'right', render: (r) => formatNumber(r.onHandQty) },
        { key: 'reservedQty', header: 'Reserved', align: 'right', render: (r) => formatNumber(r.reservedQty) },
        { key: 'inTransitQty', header: 'In-Transit', align: 'right', render: (r) => formatNumber(r.inTransitQty) },
        {
            key: 'availableQty',
            header: 'Tersedia',
            align: 'right',
            render: (r) => <strong>{formatNumber(r.availableQty)}</strong>,
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) =>
                r.availableQty <= 0 ? (
                    <StatusBadge label="Stok Habis" tone="danger" />
                ) : r.availableQty <= r.minStock ? (
                    <StatusBadge label="Stok Minim" tone="warning" />
                ) : (
                    <StatusBadge label="Tersedia" tone="success" />
                ),
        },
    ];

    const purchaseColumns: ColumnDef<PurchaseRow>[] = [
        {
            key: 'poNumber',
            header: 'No. PO',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.poNumber}</span>,
        },
        { key: 'warehouseName', header: 'Gudang Tujuan', render: (r) => r.warehouseName },
        { key: 'supplierName', header: 'Supplier', render: (r) => r.supplierName },
        { key: 'status', header: 'Status', render: (r) => <StatusBadge label={r.status} tone="success" /> },
        { key: 'totalAmount', header: 'Total (Rp)', align: 'right', render: (r) => <Money amount={r.totalAmount} /> },
        {
            key: 'createdAt',
            header: 'Petugas / Tanggal',
            render: (r) => (
                <div className="text-xs text-slate-600">
                    <div>{r.orderedByName}</div>
                    <div className="text-slate-400">{formatDateId(r.createdAt)}</div>
                </div>
            ),
        },
    ];

    const productColumns: ColumnDef<ProductRow>[] = [
        { key: 'sku', header: 'SKU', render: (r) => <span className="font-mono text-xs font-semibold">{r.sku}</span> },
        { key: 'name', header: 'Nama Produk', render: (r) => <span className="font-medium">{r.name}</span> },
        { key: 'categoryName', header: 'Kategori', render: (r) => r.categoryName },
        { key: 'unit', header: 'Satuan', render: (r) => r.unit },
        {
            key: 'purchasePrice',
            header: 'Harga Beli',
            align: 'right',
            render: (r) => <Money amount={r.purchasePrice} />,
        },
        { key: 'sellPrice', header: 'Harga Jual', align: 'right', render: (r) => <Money amount={r.sellPrice} /> },
        {
            key: 'requiresPrescription',
            header: 'Tipe',
            render: (r) => (
                <StatusBadge
                    label={r.requiresPrescription ? 'Wajib Resep' : 'OTC / Skincare'}
                    tone={r.requiresPrescription ? 'warning' : 'info'}
                />
            ),
        },
    ];

    const supplierColumns: ColumnDef<SupplierRow>[] = [
        {
            key: 'code',
            header: 'Kode',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.code}</span>,
        },
        { key: 'name', header: 'Nama Supplier', render: (r) => <span className="font-medium">{r.name}</span> },
        { key: 'contactName', header: 'PIC / Kontak', render: (r) => r.contactName ?? '—' },
        { key: 'phone', header: 'No. HP', render: (r) => r.phone ?? '—' },
        { key: 'paymentTermsDays', header: 'TOP (Hari)', align: 'right', render: (r) => `${r.paymentTermsDays} hr` },
    ];

    const movementColumns: ColumnDef<MovementRow>[] = [
        {
            key: 'documentNumber',
            header: 'No. Dokumen',
            render: (r) => <span className="font-mono text-xs">{r.documentNumber}</span>,
        },
        { key: 'warehouseName', header: 'Gudang', render: (r) => r.warehouseName },
        { key: 'productName', header: 'Produk', render: (r) => `${r.productName} (${r.sku})` },
        {
            key: 'movementType',
            header: 'Jenis',
            render: (r) => <StatusBadge label={r.movementType} tone={r.qtyDelta >= 0 ? 'success' : 'warning'} />,
        },
        {
            key: 'qtyDelta',
            header: 'Delta',
            align: 'right',
            render: (r) => (
                <strong className={r.qtyDelta >= 0 ? 'text-emerald-700' : 'text-rose-600'}>
                    {r.qtyDelta > 0 ? `+${r.qtyDelta}` : r.qtyDelta}
                </strong>
            ),
        },
        { key: 'balanceAfter', header: 'Saldo Akhir', align: 'right', render: (r) => formatNumber(r.balanceAfter) },
        {
            key: 'createdAt',
            header: 'Waktu',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
    ];

    const poGrandTotal = poLines.reduce((s, l) => s + Math.max(0, l.qty) * Math.max(0, l.unit_cost), 0);

    return (
        <AppShell>
            <Head title="Persediaan & Pembelian — Rahmie Clinic" />

            <PageHeader
                title="Persediaan, Pembelian (PO), & Master Produk"
                description="Kelola stok fisik per gudang, pembelian & penerimaan PO supplier, katalog produk, supplier, dan kartu stok."
                actions={
                    <div className="flex flex-wrap gap-2">
                        <Button type="button" variant="secondary" onClick={() => setOpenSupplier(true)}>
                            <Icon name="plus" size={15} />
                            Supplier
                        </Button>
                        <Button type="button" variant="secondary" onClick={() => setOpenProduct(true)}>
                            <Icon name="plus" size={15} />
                            Produk
                        </Button>
                        <Button type="button" onClick={() => setOpenPurchase(true)}>
                            <Icon name="plus" size={15} />
                            Pembelian / Terima PO
                        </Button>
                    </div>
                }
            />

            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard label="Item Stok Gudang" value={formatNumber(summary.totalStockRows)} icon="package" />
                <StatCard
                    label="Stok Minim / Habis"
                    value={formatNumber(summary.lowStockCount)}
                    tone="warning"
                    icon="alert-triangle"
                />
                <StatCard
                    label="Stok In-Transit"
                    value={formatNumber(summary.inTransitQty)}
                    tone="info"
                    icon="package"
                />
                <StatCard
                    label="Purchase Order"
                    value={formatNumber(summary.poCount)}
                    tone="primary"
                    icon="file-text"
                />
            </div>

            {/* Filter & Tab Bar */}
            <div className="mb-4 space-y-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <div className="flex flex-wrap gap-1.5 border-b border-slate-200 pb-3">
                    {(
                        [
                            { key: 'stocks', label: `Stok Gudang (${stocks.length})` },
                            { key: 'purchases', label: `Pembelian / PO (${purchases.length})` },
                            { key: 'products', label: `Master Produk (${products.length})` },
                            { key: 'suppliers', label: `Supplier (${suppliers.length})` },
                            { key: 'movements', label: `Kartu Stok (${movements.length})` },
                        ] as const
                    ).map((t) => (
                        <button
                            key={t.key}
                            type="button"
                            onClick={() => navigateWithFilters(warehouseId, search, t.key)}
                            className={`rounded-lg px-3 py-1.5 text-xs font-semibold transition ${
                                activeTab === t.key
                                    ? 'bg-teal-700 text-white'
                                    : 'bg-slate-100 text-slate-600 hover:bg-slate-200'
                            }`}
                        >
                            {t.label}
                        </button>
                    ))}
                </div>

                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        navigateWithFilters(warehouseId, search, activeTab);
                    }}
                    className="flex flex-wrap items-center gap-2"
                >
                    <div className="min-w-[220px] flex-1">
                        <Input
                            placeholder="Cari SKU, nama produk, no. PO, supplier, atau dokumen..."
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                        />
                    </div>
                    <div className="w-56">
                        <SelectSearch
                            label=""
                            value={warehouseId}
                            onChange={(val) => {
                                setWarehouseId(val);
                                navigateWithFilters(val, search, activeTab);
                            }}
                            options={[
                                { value: '', label: 'Semua Gudang' },
                                ...warehouses.map((w) => ({ value: w.id, label: w.name })),
                            ]}
                        />
                    </div>
                    <Button type="submit" variant="secondary">
                        <Icon name="search" size={15} />
                        Cari
                    </Button>
                </form>
            </div>

            {activeTab === 'stocks' && (
                <DataTable
                    caption="Daftar stok produk per gudang"
                    columns={stockColumns}
                    rows={stocks}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada data stok"
                    emptyDescription="Buat transaksi Pembelian / Terima PO untuk mengisi stok gudang."
                />
            )}

            {activeTab === 'purchases' && (
                <DataTable
                    caption="Daftar Purchase Order & Penerimaan Barang"
                    columns={purchaseColumns}
                    rows={purchases}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada Purchase Order"
                    emptyDescription="Klik '+ Pembelian / Terima PO' untuk mencatat pembelian dari supplier."
                />
            )}

            {activeTab === 'products' && (
                <DataTable
                    caption="Master Data Produk"
                    columns={productColumns}
                    rows={products}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada produk"
                    emptyDescription="Klik '+ Produk' untuk menambahkan master produk."
                />
            )}

            {activeTab === 'suppliers' && (
                <DataTable
                    caption="Master Data Supplier"
                    columns={supplierColumns}
                    rows={suppliers}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada supplier"
                    emptyDescription="Klik '+ Supplier' untuk menambahkan data pemasok."
                />
            )}

            {activeTab === 'movements' && (
                <DataTable
                    caption="Kartu Stok / Stock Movements"
                    columns={movementColumns}
                    rows={movements}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada pergerakan stok"
                    emptyDescription="Riwayat masuk/keluar stok akan muncul di sini."
                />
            )}

            {/* Modal Pembelian & Penerimaan PO */}
            <Modal
                open={openPurchase}
                onClose={() => setOpenPurchase(false)}
                title="Pembelian & Terima Stok (PO / LPB)"
                size="xl"
            >
                <form onSubmit={handlePurchaseSubmit} className="space-y-4">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <SelectSearch
                            label="Gudang Penerima"
                            value={poWarehouseId}
                            onChange={setPoWarehouseId}
                            options={warehouses.map((w) => ({ value: w.id, label: w.name }))}
                        />
                        <SelectSearch
                            label="Supplier"
                            value={poSupplierId}
                            onChange={setPoSupplierId}
                            options={suppliers.map((s) => ({ value: s.id, label: `${s.code} — ${s.name}` }))}
                        />
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">No. Surat Jalan</label>
                            <Input
                                value={deliveryNoteNo}
                                onChange={(e) => setDeliveryNoteNo(e.target.value)}
                                placeholder="SJ-..."
                            />
                        </div>
                    </div>

                    <div className="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3">
                        <div className="flex items-center justify-between">
                            <span className="text-xs font-semibold text-slate-700">Daftar Barang Diterima</span>
                            <Button
                                type="button"
                                size="sm"
                                variant="secondary"
                                onClick={() =>
                                    setPoLines((prev) => [
                                        ...prev,
                                        {
                                            product_id: products[0]?.id ?? '',
                                            qty: 1,
                                            unit_cost: products[0]?.purchasePrice ?? 0,
                                            batch_number: '',
                                            expired_date: '',
                                        },
                                    ])
                                }
                            >
                                + Tambah Baris
                            </Button>
                        </div>

                        {poLines.map((line, idx) => (
                            <div
                                key={idx}
                                className="grid grid-cols-1 gap-2 rounded-lg border border-slate-200 bg-white p-2.5 sm:grid-cols-12 sm:items-end"
                            >
                                <div className="sm:col-span-4">
                                    <SelectSearch
                                        label="Produk"
                                        value={line.product_id}
                                        onChange={(pid) => {
                                            const p = products.find((x) => x.id === pid);
                                            setPoLines((prev) =>
                                                prev.map((row, i) =>
                                                    i === idx
                                                        ? {
                                                              ...row,
                                                              product_id: pid,
                                                              unit_cost: p?.purchasePrice ?? row.unit_cost,
                                                          }
                                                        : row,
                                                ),
                                            );
                                        }}
                                        options={products.map((p) => ({ value: p.id, label: `${p.sku} — ${p.name}` }))}
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Qty</label>
                                    <input
                                        type="number"
                                        min={1}
                                        value={line.qty}
                                        onChange={(e) =>
                                            setPoLines((prev) =>
                                                prev.map((row, i) =>
                                                    i === idx
                                                        ? { ...row, qty: Math.max(1, Number(e.target.value) || 1) }
                                                        : row,
                                                ),
                                            )
                                        }
                                        className="h-9 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Harga Beli</label>
                                    <input
                                        inputMode="numeric"
                                        value={formatThousandsId(line.unit_cost)}
                                        onChange={(e) =>
                                            setPoLines((prev) =>
                                                prev.map((row, i) =>
                                                    i === idx
                                                        ? { ...row, unit_cost: parseDigitsId(e.target.value) }
                                                        : row,
                                                ),
                                            )
                                        }
                                        className="h-9 w-full rounded-lg border border-slate-300 px-2.5 text-right text-sm tabular-nums"
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs font-medium text-slate-700">No. Batch</label>
                                    <input
                                        value={line.batch_number}
                                        onChange={(e) =>
                                            setPoLines((prev) =>
                                                prev.map((row, i) =>
                                                    i === idx ? { ...row, batch_number: e.target.value } : row,
                                                ),
                                            )
                                        }
                                        placeholder="Opsional"
                                        className="h-9 w-full rounded-lg border border-slate-300 px-2.5 text-sm"
                                    />
                                </div>
                                <div className="sm:col-span-2 flex gap-1">
                                    <div className="flex-1">
                                        <label className="mb-1 block text-xs font-medium text-slate-700">Exp.</label>
                                        <input
                                            type="date"
                                            value={line.expired_date}
                                            onChange={(e) =>
                                                setPoLines((prev) =>
                                                    prev.map((row, i) =>
                                                        i === idx ? { ...row, expired_date: e.target.value } : row,
                                                    ),
                                                )
                                            }
                                            className="h-9 w-full rounded-lg border border-slate-300 px-2 text-xs"
                                        />
                                    </div>
                                    {poLines.length > 1 && (
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="danger"
                                            onClick={() => setPoLines((prev) => prev.filter((_, i) => i !== idx))}
                                        >
                                            ×
                                        </Button>
                                    )}
                                </div>
                            </div>
                        ))}
                    </div>

                    <div className="flex items-center justify-between border-t border-slate-200 pt-3">
                        <div className="text-sm font-semibold text-slate-800">
                            Total PO: <Money amount={poGrandTotal} />
                        </div>
                        <div className="flex gap-2">
                            <Button type="button" variant="secondary" onClick={() => setOpenPurchase(false)}>
                                Batal
                            </Button>
                            <Button type="submit" disabled={submittingPo}>
                                {submittingPo ? 'Menyimpan...' : 'Simpan & Terima Stok'}
                            </Button>
                        </div>
                    </div>
                </form>
            </Modal>

            {/* Modal Tambah Produk */}
            <Modal open={openProduct} onClose={() => setOpenProduct(false)} title="Tambah Master Produk" size="lg">
                <form onSubmit={handleProductSubmit} className="space-y-3.5">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                SKU / Kode Produk{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input
                                required
                                value={prodSku}
                                onChange={(e) => setProdSku(e.target.value)}
                                placeholder="Mis. SKN-001"
                            />
                        </div>
                        <SelectSearch
                            label="Kategori"
                            value={prodCatId}
                            onChange={setProdCatId}
                            options={[
                                { value: '', label: 'Umum' },
                                ...categories.map((c) => ({ value: c.id, label: c.name })),
                            ]}
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nama Produk{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            required
                            value={prodName}
                            onChange={(e) => setProdName(e.target.value)}
                            placeholder="Nama produk skincare / obat..."
                        />
                    </div>
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-4">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Satuan</label>
                            <Input
                                value={prodUnit}
                                onChange={(e) => setProdUnit(e.target.value)}
                                placeholder="pcs / tube"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Min. Stok</label>
                            <Input
                                type="number"
                                min={0}
                                value={prodMinStock}
                                onChange={(e) => setProdMinStock(Number(e.target.value) || 0)}
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Harga Beli (Rp)</label>
                            <Input
                                inputMode="numeric"
                                value={formatThousandsId(prodBuyPrice)}
                                onChange={(e) => setProdBuyPrice(parseDigitsId(e.target.value))}
                                className="text-right tabular-nums"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Harga Jual (Rp)</label>
                            <Input
                                inputMode="numeric"
                                value={formatThousandsId(prodSellPrice)}
                                onChange={(e) => setProdSellPrice(parseDigitsId(e.target.value))}
                                className="text-right tabular-nums"
                            />
                        </div>
                    </div>
                    <div className="flex flex-wrap gap-4 text-xs text-slate-700">
                        <label className="inline-flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={prodRequiresRx}
                                onChange={(e) => setProdRequiresRx(e.target.checked)}
                            />
                            Wajib Resep Dokter (Diblokir di Penjualan Langsung)
                        </label>
                        <label className="inline-flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={prodTrackExpiry}
                                onChange={(e) => setProdTrackExpiry(e.target.checked)}
                            />
                            Lacak Batch &amp; Expired Date
                        </label>
                    </div>
                    <div className="flex justify-end gap-2 pt-2">
                        <Button type="button" variant="secondary" onClick={() => setOpenProduct(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submittingProd}>
                            {submittingProd ? 'Menyimpan...' : 'Simpan Produk'}
                        </Button>
                    </div>
                </form>
            </Modal>

            {/* Modal Tambah Supplier */}
            <Modal open={openSupplier} onClose={() => setOpenSupplier(false)} title="Tambah Master Supplier" size="lg">
                <form onSubmit={handleSupplierSubmit} className="space-y-3.5">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Kode Supplier{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input
                                required
                                value={supCode}
                                onChange={(e) => setSupCode(e.target.value)}
                                placeholder="SUP-001"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Nama Supplier{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input
                                required
                                value={supName}
                                onChange={(e) => setSupName(e.target.value)}
                                placeholder="PT..."
                            />
                        </div>
                    </div>
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Nama PIC</label>
                            <Input value={supContact} onChange={(e) => setSupContact(e.target.value)} />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Telepon</label>
                            <Input value={supPhone} onChange={(e) => setSupPhone(e.target.value)} />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">TOP (Hari)</label>
                            <Input
                                type="number"
                                min={0}
                                value={supTerms}
                                onChange={(e) => setSupTerms(Number(e.target.value) || 0)}
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Email</label>
                        <Input type="email" value={supEmail} onChange={(e) => setSupEmail(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Alamat</label>
                        <Input value={supAddress} onChange={(e) => setSupAddress(e.target.value)} />
                    </div>
                    <div className="flex justify-end gap-2 pt-2">
                        <Button type="button" variant="secondary" onClick={() => setOpenSupplier(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submittingSup}>
                            {submittingSup ? 'Menyimpan...' : 'Simpan Supplier'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
