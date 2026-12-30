import { Head, Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { SelectSearchMultiple } from '@/components/forms/select-search-multiple';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { EmployeeCommissionFields, type TreatmentCommissionOverrideDraft } from './components/EmployeeCommissionFields';

interface HrOption {
    id: string;
    name: string;
    extra?: string | null;
}

export default function EmployeeCreate({
    branches,
    departments,
    positions,
    roles,
    treatments = [],
}: {
    branches: HrOption[];
    departments: HrOption[];
    positions: HrOption[];
    roles: HrOption[];
    treatments?: HrOption[];
}) {
    const [employeeCode, setEmployeeCode] = useState('');
    const [name, setName] = useState('');
    const [phone, setPhone] = useState('');
    const [email, setEmail] = useState('');
    const [branchId, setBranchId] = useState(branches[0]?.id ?? '');
    const [multiBranch, setMultiBranch] = useState(false);
    const [branchIds, setBranchIds] = useState<string[]>(branches[0]?.id ? [branches[0].id] : []);
    const [departmentId, setDepartmentId] = useState('');
    const [positionId, setPositionId] = useState('');
    const [createAccount, setCreateAccount] = useState(true);
    const [username, setUsername] = useState('');
    const [password, setPassword] = useState('password');
    const [roleId, setRoleId] = useState(roles[0]?.id ?? '');
    const [consultationRate, setConsultationRate] = useState('');
    const [treatmentRate, setTreatmentRate] = useState('');
    const [recommendationRate, setRecommendationRate] = useState('');
    const [treatmentOverrides, setTreatmentOverrides] = useState<TreatmentCommissionOverrideDraft[]>([]);
    const [submitting, setSubmitting] = useState(false);

    const selectedDepartmentName = useMemo(
        () => departments.find((d) => d.id === departmentId)?.name ?? '',
        [departments, departmentId],
    );
    const isClinicalMultiBranchDept = /^(dokter|perawatan|admin management)$/i.test(selectedDepartmentName);

    const filteredPositions = useMemo(() => {
        if (!departmentId) return positions;
        return positions.filter((p) => !p.extra || p.extra === departmentId);
    }, [positions, departmentId]);

    const effectiveBranchIds = useMemo(() => {
        if (!branchId) return branchIds;
        return Array.from(new Set([branchId, ...(multiBranch ? branchIds : [])]));
    }, [branchId, branchIds, multiBranch]);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!name.trim() || !branchId) {
            toast.error('Nama karyawan dan cabang utama wajib diisi.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/hr/employees',
            {
                employee_code: employeeCode.trim() || null,
                name: name.trim(),
                phone: phone.trim() || null,
                email: email.trim() || null,
                branch_id: branchId,
                branch_ids: effectiveBranchIds,
                department_id: departmentId || null,
                position_id: positionId || null,
                is_active: true,
                create_account: createAccount,
                username: username.trim() || null,
                password: password.trim() || null,
                role_id: roleId || null,
                consultation_commission_rate: consultationRate.trim() ? Number(consultationRate) : null,
                treatment_commission_rate: treatmentRate.trim() ? Number(treatmentRate) : null,
                recommendation_commission_rate: recommendationRate.trim() ? Number(recommendationRate) : null,
                treatment_commissions: treatmentOverrides
                    .filter((o) => o.treatment_id && o.commission_rate.trim() !== '')
                    .map((o) => ({
                        treatment_id: o.treatment_id,
                        commission_rate: Number(o.commission_rate),
                        recommendation_rate: o.recommendation_rate.trim() ? Number(o.recommendation_rate) : null,
                    })),
            },
            {
                onSuccess: () => toast.success('Data karyawan berhasil ditambahkan.'),
                onError: () => toast.error('Gagal menyimpan karyawan (periksa email/username unik).'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Tambah Karyawan — Rahmie Clinic" />
            <PageHeader
                title="Tambah Karyawan Baru"
                description="Daftarkan SDM baru beserta penempatan cabang, departemen, dan akun login opsional."
                actions={
                    <Link href="/hr/employees">
                        <Button type="button" variant="secondary">
                            ← Kembali
                        </Button>
                    </Link>
                }
            />

            <form
                onSubmit={handleSubmit}
                className="w-full max-w-full space-y-5 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nama Lengkap{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            required
                            value={name}
                            onChange={(e) => setName(e.target.value)}
                            placeholder="Contoh: dr. Siti Aminah"
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Kode Karyawan (Auto jika kosong)
                        </label>
                        <Input
                            value={employeeCode}
                            onChange={(e) => setEmployeeCode(e.target.value)}
                            placeholder="EMP-001"
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">No. HP / WhatsApp</label>
                        <Input value={phone} onChange={(e) => setPhone(e.target.value)} placeholder="0812..." />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Email</label>
                        <Input
                            type="email"
                            value={email}
                            onChange={(e) => setEmail(e.target.value)}
                            placeholder="nama@rahmie.clinic"
                        />
                    </div>
                </div>

                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <SelectSearch
                        label="Cabang Utama"
                        value={branchId}
                        onChange={(nextBranch) => {
                            setBranchId(nextBranch);
                            if (nextBranch && !branchIds.includes(nextBranch)) {
                                setBranchIds((prev) => Array.from(new Set([nextBranch, ...prev])));
                            }
                        }}
                        options={branches.map((b) => ({ value: b.id, label: b.name }))}
                    />
                    <SelectSearch
                        label="Departemen"
                        value={departmentId}
                        onChange={(v) => {
                            setDepartmentId(v);
                            setPositionId('');
                            const deptName = departments.find((d) => d.id === v)?.name ?? '';
                            if (/^(dokter|perawatan|admin management)$/i.test(deptName)) {
                                setMultiBranch(true);
                            }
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

                {createAccount && branches.length > 1 && (
                    <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50/70 p-4">
                        <label className="flex items-center gap-2 text-sm font-medium text-slate-800">
                            <input
                                type="checkbox"
                                checked={multiBranch}
                                onChange={(e) => setMultiBranch(e.target.checked)}
                                className="h-4 w-4 rounded border-slate-300"
                            />
                            <span>
                                Bertugas di beberapa cabang (Multi-Cabang)
                                {isClinicalMultiBranchDept ? ' — disarankan untuk Dokter / Tim Lintas Cabang' : ''}
                            </span>
                        </label>
                        {multiBranch && (
                            <SelectSearchMultiple
                                label="Daftar Cabang yang Dapat Diakses"
                                options={branches.map((b) => ({ value: b.id, label: b.name }))}
                                values={effectiveBranchIds}
                                onChange={(vals) =>
                                    setBranchIds(branchId ? Array.from(new Set([branchId, ...vals])) : vals)
                                }
                                lockedValues={branchId ? [branchId] : []}
                            />
                        )}
                    </div>
                )}

                <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-4">
                    <label className="flex items-center gap-2 text-sm font-semibold text-slate-800">
                        <input
                            type="checkbox"
                            checked={createAccount}
                            onChange={(e) => setCreateAccount(e.target.checked)}
                            className="h-4 w-4 rounded border-slate-300"
                        />
                        Buat Akun Login Aplikasi sekaligus
                    </label>

                    {createAccount && (
                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Username Login</label>
                                <Input
                                    value={username}
                                    onChange={(e) => setUsername(e.target.value)}
                                    placeholder="Auto dari kode jika kosong"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Password Awal</label>
                                <Input
                                    type="password"
                                    value={password}
                                    onChange={(e) => setPassword(e.target.value)}
                                    placeholder="Minimal 10 karakter"
                                />
                            </div>
                            {roles.length > 0 && (
                                <SelectSearch
                                    label="Role Akses"
                                    value={roleId}
                                    onChange={setRoleId}
                                    options={roles.map((r) => ({ value: r.id, label: r.name }))}
                                    emptyOptionLabel="— Pilih Role —"
                                />
                            )}
                        </div>
                    )}
                </div>

                <EmployeeCommissionFields
                    consultationRate={consultationRate}
                    onChangeConsultationRate={setConsultationRate}
                    treatmentRate={treatmentRate}
                    onChangeTreatmentRate={setTreatmentRate}
                    recommendationRate={recommendationRate}
                    onChangeRecommendationRate={setRecommendationRate}
                    overrides={treatmentOverrides}
                    onChangeOverrides={setTreatmentOverrides}
                    treatments={treatments}
                />

                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href="/hr/employees">
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Karyawan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
