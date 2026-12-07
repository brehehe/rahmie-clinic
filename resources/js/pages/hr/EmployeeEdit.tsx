import { Head, Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface HrOption {
    id: string;
    name: string;
    extra?: string | null;
}

interface EmployeeDetail {
    id: string;
    employeeCode: string;
    name: string;
    phone: string | null;
    email: string | null;
    branchId: string;
    departmentId: string | null;
    positionId: string | null;
    userId: string | null;
    isActive: boolean;
    roleIds: string[];
}

export default function EmployeeEdit({
    employee,
    branches,
    departments,
    positions,
    roles,
}: {
    employee: EmployeeDetail;
    branches: HrOption[];
    departments: HrOption[];
    positions: HrOption[];
    roles: HrOption[];
}) {
    const [name, setName] = useState(employee.name);
    const [phone, setPhone] = useState(employee.phone ?? '');
    const [email, setEmail] = useState(employee.email ?? '');
    const [branchId, setBranchId] = useState(employee.branchId);
    const [departmentId, setDepartmentId] = useState(employee.departmentId ?? '');
    const [positionId, setPositionId] = useState(employee.positionId ?? '');
    const [isActive, setIsActive] = useState(employee.isActive);
    const [roleId, setRoleId] = useState(employee.roleIds[0] ?? '');
    const [submitting, setSubmitting] = useState(false);

    const filteredPositions = useMemo(() => {
        if (!departmentId) return positions;
        return positions.filter((p) => !p.extra || p.extra === departmentId);
    }, [positions, departmentId]);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!name.trim() || !branchId) {
            toast.error('Nama dan cabang utama wajib diisi.');
            return;
        }
        setSubmitting(true);
        router.post(
            `/hr/employees/${employee.id}/update`,
            {
                name: name.trim(),
                phone: phone.trim() || null,
                email: email.trim() || null,
                branch_id: branchId,
                department_id: departmentId || null,
                position_id: positionId || null,
                is_active: isActive,
                role_id: employee.userId ? roleId || null : null,
            },
            {
                onSuccess: () => toast.success('Data karyawan berhasil diperbarui.'),
                onError: () => toast.error('Gagal memperbarui data karyawan.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`Edit ${employee.name} — Rahmie Clinic`} />
            <PageHeader
                title={`Edit Karyawan (${employee.employeeCode})`}
                description="Perbarui profil, penempatan cabang, departemen, jabatan, atau status aktif."
                actions={
                    <Link href={`/hr/employees/${employee.id}`}>
                        <Button type="button" variant="secondary">
                            ← Batal
                        </Button>
                    </Link>
                }
            />

            <form
                onSubmit={handleSubmit}
                className="max-w-3xl space-y-5 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div className="sm:col-span-2">
                        <label className="mb-1 block text-xs font-medium text-slate-700">Nama Lengkap *</label>
                        <Input required value={name} onChange={(e) => setName(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Status</label>
                        <select
                            value={isActive ? '1' : '0'}
                            onChange={(e) => setIsActive(e.target.value === '1')}
                            className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                        >
                            <option value="1">Aktif</option>
                            <option value="0">Nonaktif</option>
                        </select>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">No. HP / WhatsApp</label>
                        <Input value={phone} onChange={(e) => setPhone(e.target.value)} />
                    </div>
                    <div className="sm:col-span-2">
                        <label className="mb-1 block text-xs font-medium text-slate-700">Email</label>
                        <Input type="email" value={email} onChange={(e) => setEmail(e.target.value)} />
                    </div>
                </div>

                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <SelectSearch
                        label="Cabang Utama *"
                        value={branchId}
                        onChange={setBranchId}
                        options={branches.map((b) => ({ value: b.id, label: b.name }))}
                    />
                    <SelectSearch
                        label="Departemen"
                        value={departmentId}
                        onChange={(v) => {
                            setDepartmentId(v);
                            setPositionId('');
                        }}
                        options={departments.map((d) => ({ value: d.id, label: d.name }))}
                        emptyOptionLabel="— Pilih Departemen —"
                    />
                    <SelectSearch
                        label="Jabatan / Posisi"
                        value={positionId}
                        onChange={setPositionId}
                        options={filteredPositions.map((p) => ({ value: p.id, label: p.name }))}
                        emptyOptionLabel="— Pilih Jabatan —"
                    />
                </div>

                {employee.userId && (
                    <div className="rounded-xl border border-slate-200 bg-slate-50 p-4">
                        <SelectSearch
                            label="Role Akun Login"
                            value={roleId}
                            onChange={setRoleId}
                            options={roles.map((r) => ({ value: r.id, label: r.name }))}
                            emptyOptionLabel="— Pilih Role —"
                        />
                    </div>
                )}

                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href={`/hr/employees/${employee.id}`}>
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Perubahan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
