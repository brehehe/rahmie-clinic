import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';

interface SupplierRow {
    id: string;
    code: string;
    name: string;
    contactName: string | null;
    phone: string | null;
    email: string | null;
    paymentTermsDays: number;
}

export default function InventorySuppliers({
    suppliers,
    filters,
}: {
    suppliers: SupplierRow[];
    filters: { search?: string | null };
}) {
    const [search, setSearch] = useState(filters.search ?? '');

    const columns: ColumnDef<SupplierRow>[] = [
        {
            key: 'code',
            header: 'Kode',
            render: (r) => (
                <Link
                    href={`/inventory/suppliers/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.code}
                </Link>
            ),
        },
        { key: 'name', header: 'Nama Supplier', render: (r) => <span className="font-medium">{r.name}</span> },
        { key: 'contactName', header: 'PIC / Kontak', render: (r) => r.contactName ?? '—' },
        { key: 'phone', header: 'Telepon', render: (r) => r.phone ?? '—' },
        { key: 'paymentTermsDays', header: 'TOP (Hari)', align: 'right', render: (r) => `${r.paymentTermsDays} hr` },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    <Link href={`/inventory/suppliers/${r.id}`}>
                        <Button type="button" size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    <Link href={`/inventory/suppliers/${r.id}/edit`}>
                        <Button type="button" size="sm" variant="outline">
                            Edit
                        </Button>
                    </Link>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Master Supplier — Rahmie Clinic" />
            <PageHeader
                title="Master Supplier & Pemasok"
                description="Kelola daftar supplier klinik, kontak PIC, dan termin pembayaran (TOP)."
                actions={
                    <Link href="/inventory/suppliers/create">
                        <Button type="button">
                            <Icon name="plus" size={16} />
                            Tambah Supplier
                        </Button>
                    </Link>
                }
            />
            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    router.get(
                        '/inventory/suppliers',
                        { search: search.trim() || undefined },
                        { preserveState: true, replace: true },
                    );
                }}
                className="mb-4 flex gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="flex-1">
                    <Input
                        placeholder="Cari kode atau nama supplier..."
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
                caption="Daftar supplier"
                columns={columns}
                rows={suppliers}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada supplier"
                emptyDescription="Klik '+ Tambah Supplier' untuk menambahkan pemasok."
            />
        </AppShell>
    );
}
