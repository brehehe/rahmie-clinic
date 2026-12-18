import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatNumber } from '@/lib/formatters';

interface BranchRow {
    id: string;
    code: string;
    name: string;
    phone: string | null;
    address: string | null;
    isActive: boolean;
    warehouseCount: number;
    employeeCount: number;
}

export default function BranchesIndex({ branches }: { branches: BranchRow[] }) {
    const [openCreate, setOpenCreate] = useState(false);
    const [code, setCode] = useState('');
    const [name, setName] = useState('');
    const [phone, setPhone] = useState('');
    const [address, setAddress] = useState('');
    const [submitting, setSubmitting] = useState(false);

    const handleCreate = (e: React.FormEvent) => {
        e.preventDefault();
        if (!code.trim() || !name.trim()) {
            toast.error('Kode dan nama cabang wajib diisi.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/branches',
            {
                code: code.trim(),
                name: name.trim(),
                phone: phone.trim() || null,
                address: address.trim() || null,
            },
            {
                onSuccess: () => {
                    toast.success('Cabang baru berhasil ditambahkan.');
                    setOpenCreate(false);
                    setCode('');
                    setName('');
                    setPhone('');
                    setAddress('');
                },
                onError: () => toast.error('Gagal menambahkan cabang.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<BranchRow>[] = [
        {
            key: 'code',
            header: 'Kode',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.code}</span>,
        },
        { key: 'name', header: 'Nama Cabang', render: (r) => <span className="font-medium">{r.name}</span> },
        { key: 'phone', header: 'Telepon', render: (r) => r.phone ?? '—' },
        { key: 'address', header: 'Alamat', render: (r) => r.address ?? '—' },
        { key: 'warehouseCount', header: 'Gudang', align: 'right', render: (r) => formatNumber(r.warehouseCount) },
        { key: 'employeeCount', header: 'Karyawan', align: 'right', render: (r) => formatNumber(r.employeeCount) },
        {
            key: 'isActive',
            header: 'Status',
            render: (r) => (
                <StatusBadge label={r.isActive ? 'Aktif' : 'Nonaktif'} tone={r.isActive ? 'success' : 'neutral'} />
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    onClick={() => router.post(`/branches/${r.id}/toggle`, {}, { preserveScroll: true })}
                >
                    {r.isActive ? 'Nonaktifkan' : 'Aktifkan'}
                </Button>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Master Cabang — Rahmie Clinic" />
            <PageHeader
                title="Master Cabang"
                description="Kelola cabang operasional klinik, kode cabang, kontak, dan status aktif outlet."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Tambah Cabang
                    </Button>
                }
            />

            <DataTable
                caption="Daftar Cabang Rahmie Clinic"
                columns={columns}
                rows={branches}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada cabang"
                emptyDescription="Klik '+ Tambah Cabang' untuk menambahkan cabang baru."
            />

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Tambah Cabang Baru" size="md">
                <form onSubmit={handleCreate} className="space-y-3.5">
                    <div className="grid grid-cols-3 gap-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Kode Cabang{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input required value={code} onChange={(e) => setCode(e.target.value)} placeholder="04" />
                        </div>
                        <div className="col-span-2">
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Nama Cabang{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input
                                required
                                value={name}
                                onChange={(e) => setName(e.target.value)}
                                placeholder="Cabang Surabaya"
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">No. Telepon</label>
                        <Input value={phone} onChange={(e) => setPhone(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Alamat Lengkap</label>
                        <textarea
                            rows={2}
                            value={address}
                            onChange={(e) => setAddress(e.target.value)}
                            className="w-full rounded-lg border border-slate-300 p-2.5 text-sm"
                        />
                    </div>
                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Cabang'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
