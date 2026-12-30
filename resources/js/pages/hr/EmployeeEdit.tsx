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

interface EmployeeTreatmentCommissionRow {
    treatmentId: string;
    treatmentCode: string;
    treatmentName: string;
    commissionRate: number;
    recommendationRate: number | null;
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
    branchIds: string[];
    consultationCommissionRate: number | null;
    treatmentCommissionRate: number | null;
    recommendationCommissionRate: number | null;
    treatmentCommissions: EmployeeTreatmentCommissionRow[];
}

export default function EmployeeEdit({
    employee,
    branches,
    departments,
    positions,
    treatments = [],
}: {
    employee: EmployeeDetail;
    branches: HrOption[];
    departments: HrOption[];
    positions: HrOption[];
    treatments?: HrOption[];
}) {
    const [name, setName] = useState(employee.name);
    const [phone, setPhone] = useState(employee.phone ?? '');
    const [email, setEmail] = useState(employee.email ?? '');
    const [branchId, setBranchId] = useState(employee.branchId);
    const [multiBranch, setMultiBranch] = useState((employee.branchIds?.length ?? 0) > 1);
    const [branchIds, setBranchIds] = useState<string[]>(
        employee.branchIds && employee.branchIds.length > 0 ? employee.branchIds : [employee.branchId],
    );
    const [departmentId, setDepartmentId] = useState(employee.departmentId ?? '');
    const [positionId, setPositionId] = useState(employee.positionId ?? '');
    const [isActive, setIsActive] = useState(employee.isActive);
    const [consultationRate, setConsultationRate] = useState(
        employee.consultationCommissionRate !== null ? String(employee.consultationCommissionRate) : '',
    );
    const [treatmentRate, setTreatmentRate] = useState(
        employee.treatmentCommissionRate !== null ? String(employee.treatmentCommissionRate) : '',
    );
    const [recommendationRate, setRecommendationRate] = useState(
        employee.recommendationCommissionRate !== null ? String(employee.recommendationCommissionRate) : '',
    );
    const [treatmentOverrides, setTreatmentOverrides] = useState<TreatmentCommissionOverrideDraft[]>(() =>
        (employee.treatmentCommissions ?? []).map((c) => ({
            treatment_id: c.treatmentId,
            commission_rate: String(c.commissionRate),
            recommendation_rate: c.recommendationRate !== null ? String(c.recommendationRate) : '',
        })),
    );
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
                branch_ids: employee.userId ? effectiveBranchIds : [],
                department_id: departmentId || null,
                position_id: positionId || null,
                is_active: isActive,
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
                className="w-full max-w-full space-y-5 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div className="sm:col-span-2">
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nama Lengkap{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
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

                {employee.userId && branches.length > 1 && (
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
