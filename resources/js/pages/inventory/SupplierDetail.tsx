import { Head, Link } from '@inertiajs/react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';

interface SupplierDetail {
    id: string;
    code: string;
    name: string;
    contactName: string | null;
    phone: string | null;
    email: string | null;
    address: string | null;
    paymentTermsDays: number;
    poCount: number;
}

export default function SupplierDetailView({ supplier }: { supplier: SupplierDetail }) {
    return (
        <AppShell>
            <Head title={`${supplier.name} — Rahmie Clinic`} />
            <PageHeader
                title={supplier.name}
                description={`Kode: ${supplier.code} · TOP ${supplier.paymentTermsDays} hari`}
                actions={
                    <div className="flex gap-2">
                        <Link href="/inventory/suppliers">
                            <Button type="button" variant="secondary">
                                ← Daftar Supplier
                            </Button>
                        </Link>
                        <Link href={`/inventory/suppliers/${supplier.id}/edit`}>
                            <Button type="button">Edit Supplier</Button>
                        </Link>
                    </div>
                }
            />
            <div className="grid grid-cols-1 gap-4 rounded-xl border border-slate-200 bg-white p-5 sm:grid-cols-3">
                <div>
                    <div className="text-xs text-slate-500">PIC / Telepon</div>
                    <div className="mt-1 text-sm font-semibold">
                        {supplier.contactName ?? '—'} · {supplier.phone ?? '—'}
                    </div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Email &amp; Alamat</div>
                    <div className="mt-1 text-sm">{supplier.email ?? '—'}</div>
                    <div className="text-xs text-slate-500">{supplier.address ?? '—'}</div>
                </div>
                <div>
                    <div className="text-xs text-slate-500">Total Purchase Order</div>
                    <div className="mt-1 text-lg font-bold text-teal-700">{supplier.poCount} PO</div>
                </div>
            </div>
        </AppShell>
    );
}
