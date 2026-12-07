import { Head, Link } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Money } from '@/components/shared/money';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { formatNumber } from '@/lib/formatters';

interface ProductDetail {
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
    totalStock: number;
}

export default function ProductDetailView({ product }: { product: ProductDetail }) {
    return (
        <AppShell>
            <Head title={`${product.name} — Rahmie Clinic`} />
            <PageHeader
                title={product.name}
                description={`SKU: ${product.sku} · Kategori: ${product.categoryName}`}
                actions={
                    <div className="flex gap-2">
                        <Link href="/inventory/products">
                            <Button type="button" variant="secondary">
                                ← Daftar Produk
                            </Button>
                        </Link>
                        <Link href={`/inventory/products/${product.id}/edit`}>
                            <Button type="button">Edit Produk</Button>
                        </Link>
                    </div>
                }
            />
            <div className="grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-5 sm:grid-cols-3">
                <div>
                    <div className="text-xs text-slate-500">Satuan &amp; Tipe</div>
                    <div className="mt-1 flex items-center gap-2">
                        <span className="font-semibold">{product.unit}</span>
                        <StatusBadge
                            label={product.requiresPrescription ? 'Wajib Resep' : 'OTC / Skincare'}
                            tone={product.requiresPrescription ? 'warning' : 'info'}
                        />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Harga Beli / Harga Jual</div>
                    <div className="mt-1 font-semibold">
                        <Money amount={product.purchasePrice} /> / <Money amount={product.sellPrice} />
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Total Stok Seluruh Gudang</div>
                    <div className="mt-1 text-lg font-bold text-teal-700">
                        {formatNumber(product.totalStock)} {product.unit}{' '}
                        <span className="text-xs font-normal text-slate-500">(Min: {product.minStock})</span>
                    </div>
                </div>
            </div>
        </AppShell>
    );
}
