import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { Card } from '@/components/cards/card';
import { StatCard } from '@/components/cards/stat-card';
import { EmptyState } from '@/components/feedback/empty-state';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatNumber } from '@/lib/formatters';

interface EmployeeRow {
    id: string;
    employeeCode: string;
    name: string;
    phone: string | null;
    email: string | null;
    branchId: string;
    branchName: string;
    departmentId: string | null;
    departmentName: string;
    positionName: string;
    userId: string | null;
    username: string | null;
    roleNames: string[];
    isActive: boolean;
}

interface HrOption {
    id: string;
    name: string;
}

interface Summary {
    totalCount: number;
    activeCount: number;
    withAccountCount: number;
    inactiveCount: number;
}

export default function HrEmployees({
    employees,
    summary,
    branches,
    departments,
    filters,
}: {
    employees: EmployeeRow[];
    summary: Summary;
    branches: HrOption[];
    departments: HrOption[];
    filters: {
        branch_id?: string | null;
        department_id?: string | null;
        status?: string | null;
        search?: string | null;
    };
}) {
    const [viewMode, setViewMode] = useState<'table' | 'card'>('table');
    const [search, setSearch] = useState(filters.search ?? '');
    const [branchId, setBranchId] = useState(filters.branch_id ?? '');
    const [departmentId, setDepartmentId] = useState(filters.department_id ?? '');
    const [status, setStatus] = useState(filters.status ?? 'all');

    const applyFilter = (nextBr: string, nextDept: string, nextStatus: string, nextSearch: string) => {
        router.get(
            '/hr/employees',
            {
                branch_id: nextBr || undefined,
                department_id: nextDept || undefined,
                status: nextStatus !== 'all' ? nextStatus : undefined,
                search: nextSearch.trim() || undefined,
            },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    };

    const handleToggle = (emp: EmployeeRow) => {
        router.post(
            `/hr/employees/${emp.id}/toggle`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => toast.success(`Status ${emp.name} diperbarui.`),
                onError: () => toast.error('Gagal memperbarui status karyawan.'),
            },
        );
    };

    const columns: ColumnDef<EmployeeRow>[] = [
        {
            key: 'employeeCode',
            header: 'Kode',
            render: (r) => (
                <Link
                    href={`/hr/employees/${r.id}`}
                    className="font-mono text-xs font-semibold text-teal-700 hover:underline"
                >
                    {r.employeeCode}
                </Link>
            ),
        },
        {
            key: 'name',
            header: 'Nama Karyawan',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.name}</div>
                    <div className="text-xs text-slate-500">{r.phone ?? r.email ?? '—'}</div>
                </div>
            ),
        },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        {
            key: 'departmentName',
            header: 'Departemen / Jabatan',
            render: (r) => (
                <div className="text-xs">
                    <div className="font-medium text-slate-800">{r.departmentName}</div>
                    <div className="text-slate-500">{r.positionName}</div>
                </div>
            ),
        },
        {
            key: 'username',
            header: 'Akun & Role',
            render: (r) =>
                r.username ? (
                    <div className="text-xs">
                        <div className="font-mono text-slate-700">@{r.username}</div>
                        <div className="text-teal-700">{r.roleNames.join(', ') || 'Tanpa role'}</div>
                    </div>
                ) : (
                    <span className="text-xs text-slate-400">Belum ada akun</span>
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
                <div className="flex justify-end gap-1.5">
                    <Link href={`/hr/employees/${r.id}`}>
                        <Button type="button" size="sm" variant="secondary">
                            Detail
                        </Button>
                    </Link>
                    <Link href={`/hr/employees/${r.id}/edit`}>
                        <Button type="button" size="sm" variant="outline">
                            Edit
                        </Button>
                    </Link>
                    <Button type="button" size="sm" variant="outline" onClick={() => handleToggle(r)}>
                        {r.isActive ? 'Nonaktifkan' : 'Aktifkan'}
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Data Karyawan & User — Rahmie Clinic" />
            <PageHeader
                title="Data Karyawan & User"
                description="Master data SDM, akun login aplikasi, penempatan cabang, dan departemen."
                actions={
                    <div className="flex flex-wrap gap-2">
                        <Button
                            variant={viewMode === 'table' ? 'primary' : 'outline'}
                            size="sm"
                            onClick={() => setViewMode('table')}
                        >
                            Daftar
                        </Button>
                        <Button
                            variant={viewMode === 'card' ? 'primary' : 'outline'}
                            size="sm"
                            onClick={() => setViewMode('card')}
                        >
                            Kartu
                        </Button>
                        <Link href="/hr/employees/create">
                            <Button type="button">
                                <Icon name="plus" size={16} />
                                Tambah Karyawan
                            </Button>
                        </Link>
                    </div>
                }
            />

            <div className="mb-5 grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard label="Total Karyawan" value={formatNumber(summary.totalCount)} icon="users" />
                <StatCard
                    label="Karyawan Aktif"
                    value={formatNumber(summary.activeCount)}
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Memiliki Akun Login"
                    value={formatNumber(summary.withAccountCount)}
                    icon="shield-check"
                    tone="info"
                />
                <StatCard label="Nonaktif" value={formatNumber(summary.inactiveCount)} icon="users" tone="warning" />
            </div>

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    applyFilter(branchId, departmentId, status, search);
                }}
                className="mb-4 flex flex-wrap items-center gap-2 rounded-xl border border-slate-200 bg-white p-3.5"
            >
                <div className="min-w-[200px] flex-1">
                    <Input
                        placeholder="Cari nama, kode karyawan, email, atau no. HP..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                </div>
                <div className="w-44">
                    <SelectSearch
                        label=""
                        value={branchId}
                        onChange={(v) => {
                            setBranchId(v);
                            applyFilter(v, departmentId, status, search);
                        }}
                        options={[
                            { value: '', label: 'Semua Cabang' },
                            ...branches.map((b) => ({ value: b.id, label: b.name })),
                        ]}
                    />
                </div>
                <div className="w-44">
                    <SelectSearch
                        label=""
                        value={departmentId}
                        onChange={(v) => {
                            setDepartmentId(v);
                            applyFilter(branchId, v, status, search);
                        }}
                        options={[
                            { value: '', label: 'Semua Departemen' },
                            ...departments.map((d) => ({ value: d.id, label: d.name })),
                        ]}
                    />
                </div>
                <div className="w-36">
                    <SelectSearch
                        label=""
                        value={status}
                        onChange={(v) => {
                            setStatus(v);
                            applyFilter(branchId, departmentId, v, search);
                        }}
                        options={[
                            { value: 'all', label: 'Semua Status' },
                            { value: 'active', label: 'Aktif' },
                            { value: 'inactive', label: 'Nonaktif' },
                        ]}
                    />
                </div>
                <Button type="submit" variant="secondary">
                    <Icon name="search" size={15} />
                    Cari
                </Button>
            </form>

            {viewMode === 'table' ? (
                <DataTable
                    caption="Daftar karyawan Rahmie Clinic"
                    columns={columns}
                    rows={employees}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada data karyawan"
                    emptyDescription="Klik '+ Tambah Karyawan' untuk menambahkan SDM baru."
                />
            ) : employees.length === 0 ? (
                <EmptyState
                    title="Belum ada data karyawan"
                    description="Klik '+ Tambah Karyawan' untuk menambahkan SDM baru."
                />
            ) : (
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                    {employees.map((emp) => (
                        <Card key={emp.id}>
                            <div className="flex items-start justify-between gap-2">
                                <div>
                                    <Link
                                        href={`/hr/employees/${emp.id}`}
                                        className="font-semibold text-[var(--color-text)] hover:underline"
                                    >
                                        {emp.name}
                                    </Link>
                                    <p className="font-mono text-xs text-[var(--color-primary)]">{emp.employeeCode}</p>
                                </div>
                                <StatusBadge
                                    label={emp.isActive ? 'Aktif' : 'Nonaktif'}
                                    tone={emp.isActive ? 'success' : 'neutral'}
                                />
                            </div>
                            <p className="mt-2 text-xs text-[var(--color-text-muted)]">
                                {emp.branchName} · {emp.departmentName}
                            </p>
                            {emp.username && (
                                <p className="mt-1 font-mono text-[11px] text-teal-700">
                                    @{emp.username} ({emp.roleNames.join(', ') || 'User'})
                                </p>
                            )}
                            <div className="mt-3 flex gap-1.5 border-t border-slate-100 pt-2.5">
                                <Link href={`/hr/employees/${emp.id}`} className="flex-1">
                                    <Button type="button" size="sm" variant="secondary" className="w-full">
                                        Detail
                                    </Button>
                                </Link>
                                <Link href={`/hr/employees/${emp.id}/edit`} className="flex-1">
                                    <Button type="button" size="sm" variant="outline" className="w-full">
                                        Edit
                                    </Button>
                                </Link>
                            </div>
                        </Card>
                    ))}
                </div>
            )}
        </AppShell>
    );
}
