import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Modal } from '@/components/ui/modal';
import { formatNumber } from '@/lib/formatters';

interface UserAccessRow {
    id: string;
    name: string;
    username: string;
    email: string;
    defaultBranchId: string | null;
    defaultBranchName: string;
    isActive: boolean;
    roleIds: string[];
    roleNames: string[];
    branchIds: string[];
    branchNames: string[];
}

interface RoleSummaryRow {
    id: string;
    code: string;
    name: string;
    description: string | null;
    permissionCount: number;
    userCount: number;
}

interface HrOption {
    id: string;
    name: string;
}

export default function HrRoles({
    users,
    roles,
    branches,
}: {
    users: UserAccessRow[];
    roles: RoleSummaryRow[];
    branches: HrOption[];
}) {
    const [editingUser, setEditingUser] = useState<UserAccessRow | null>(null);
    const [selectedRoleIds, setSelectedRoleIds] = useState<string[]>([]);
    const [selectedBranchIds, setSelectedBranchIds] = useState<string[]>([]);
    const [defaultBranchId, setDefaultBranchId] = useState<string>('');
    const [submitting, setSubmitting] = useState(false);

    const openEdit = (u: UserAccessRow) => {
        setEditingUser(u);
        setSelectedRoleIds(u.roleIds);
        setSelectedBranchIds(u.branchIds);
        setDefaultBranchId(u.defaultBranchId ?? u.branchIds[0] ?? '');
    };

    const toggleId = (list: string[], id: string, setter: (v: string[]) => void) => {
        setter(list.includes(id) ? list.filter((x) => x !== id) : [...list, id]);
    };

    const handleSave = (e: React.FormEvent) => {
        e.preventDefault();
        if (!editingUser) return;
        setSubmitting(true);
        router.post(
            `/hr/roles/users/${editingUser.id}`,
            {
                role_ids: selectedRoleIds,
                branch_ids: selectedBranchIds,
                default_branch_id: defaultBranchId || null,
            },
            {
                onSuccess: () => {
                    toast.success(`Akses ${editingUser.name} berhasil diperbarui.`);
                    setEditingUser(null);
                },
                onError: () => toast.error('Gagal memperbarui role & penempatan cabang.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const userColumns: ColumnDef<UserAccessRow>[] = [
        {
            key: 'name',
            header: 'Pengguna',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.name}</div>
                    <div className="font-mono text-xs text-slate-500">
                        @{r.username} · {r.email}
                    </div>
                </div>
            ),
        },
        {
            key: 'roleNames',
            header: 'Role Aktif',
            render: (r) => (
                <div className="flex flex-wrap gap-1">
                    {r.roleNames.length > 0 ? (
                        r.roleNames.map((rn) => <StatusBadge key={rn} label={rn} tone="info" />)
                    ) : (
                        <span className="text-xs text-slate-400">Belum ada</span>
                    )}
                </div>
            ),
        },
        {
            key: 'branchNames',
            header: 'Penempatan Cabang',
            render: (r) => (
                <div className="text-xs">
                    <div className="font-medium text-slate-800">Default: {r.defaultBranchName}</div>
                    <div className="text-slate-500">{r.branchNames.join(', ') || '—'}</div>
                </div>
            ),
        },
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
                <Button type="button" size="sm" variant="outline" onClick={() => openEdit(r)}>
                    Atur Role &amp; Cabang
                </Button>
            ),
        },
    ];

    const roleColumns: ColumnDef<RoleSummaryRow>[] = [
        { key: 'name', header: 'Nama Role', render: (r) => <span className="font-semibold">{r.name}</span> },
        { key: 'code', header: 'Kode', render: (r) => <span className="font-mono text-xs">{r.code}</span> },
        { key: 'description', header: 'Deskripsi', render: (r) => r.description ?? '—' },
        {
            key: 'permissionCount',
            header: 'Hak Akses',
            align: 'right',
            render: (r) => `${formatNumber(r.permissionCount)} izin`,
        },
        {
            key: 'userCount',
            header: 'Pengguna',
            align: 'right',
            render: (r) => `${formatNumber(r.userCount)} user`,
        },
    ];

    return (
        <AppShell>
            <Head title="Role & Penempatan Cabang — Rahmie Clinic" />
            <PageHeader
                title="Role & Penempatan Cabang"
                description="Kelola hak akses role dan penempatan cabang multi-outlet untuk setiap user aplikasi."
            />

            <div className="space-y-6">
                <DataTable
                    caption="Daftar User & Penempatan Cabang"
                    columns={userColumns}
                    rows={users}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada user"
                    emptyDescription="Tambahkan karyawan dengan akun login terlebih dahulu."
                />

                <DataTable
                    caption="Master Role Aplikasi"
                    columns={roleColumns}
                    rows={roles}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada role"
                    emptyDescription="Role sistem akan tampil di sini."
                />
            </div>

            <Modal
                open={Boolean(editingUser)}
                onClose={() => setEditingUser(null)}
                title={editingUser ? `Atur Role & Cabang — ${editingUser.name}` : 'Atur Akses'}
                size="lg"
            >
                <form onSubmit={handleSave} className="space-y-4">
                    <div>
                        <p className="mb-2 text-xs font-semibold text-slate-700">Pilih Role</p>
                        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                            {roles.map((r) => (
                                <label
                                    key={r.id}
                                    className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 text-sm hover:bg-slate-50"
                                >
                                    <input
                                        type="checkbox"
                                        checked={selectedRoleIds.includes(r.id)}
                                        onChange={() => toggleId(selectedRoleIds, r.id, setSelectedRoleIds)}
                                        className="h-4 w-4 rounded border-slate-300"
                                    />
                                    <span>{r.name}</span>
                                </label>
                            ))}
                        </div>
                    </div>

                    <div>
                        <p className="mb-2 text-xs font-semibold text-slate-700">Penempatan Cabang yang Diizinkan</p>
                        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                            {branches.map((b) => (
                                <label
                                    key={b.id}
                                    className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 text-sm hover:bg-slate-50"
                                >
                                    <input
                                        type="checkbox"
                                        checked={selectedBranchIds.includes(b.id)}
                                        onChange={() => toggleId(selectedBranchIds, b.id, setSelectedBranchIds)}
                                        className="h-4 w-4 rounded border-slate-300"
                                    />
                                    <span>{b.name}</span>
                                </label>
                            ))}
                        </div>
                    </div>

                    <SelectSearch
                        label="Cabang Default"
                        value={defaultBranchId}
                        onChange={setDefaultBranchId}
                        options={branches
                            .filter((b) => selectedBranchIds.includes(b.id))
                            .map((b) => ({ value: b.id, label: b.name }))}
                        emptyOptionLabel="— Pilih Cabang Default —"
                    />

                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setEditingUser(null)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Akses'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
