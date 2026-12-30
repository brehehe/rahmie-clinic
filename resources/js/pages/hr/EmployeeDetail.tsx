import { Head, Link, router } from '@inertiajs/react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { formatDateId } from '@/lib/formatters';

interface EmployeeDetail {
    id: string;
    employeeCode: string;
    name: string;
    phone: string | null;
    email: string | null;
    branchName: string;
    departmentName: string;
    positionName: string;
    userId: string | null;
    username: string | null;
    userEmail: string | null;
    isActive: boolean;
    createdAt: string;
    roleNames: string[];
    branchNames: string[];
    consultationCommissionRate: number | null;
    treatmentCommissionRate: number | null;
    recommendationCommissionRate: number | null;
    treatmentCommissions: Array<{
        treatmentId: string;
        treatmentCode: string;
        treatmentName: string;
        commissionRate: number;
        recommendationRate: number | null;
    }>;
}

export default function EmployeeDetailView({ employee }: { employee: EmployeeDetail }) {
    const handleToggle = () => {
        router.post(
            `/hr/employees/${employee.id}/toggle`,
            {},
            {
                onSuccess: () => toast.success(`Status ${employee.name} diperbarui.`),
                onError: () => toast.error('Gagal memperbarui status.'),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`${employee.name} — Rahmie Clinic`} />
            <PageHeader
                title={employee.name}
                description={`Kode: ${employee.employeeCode} · ${employee.branchName}`}
                actions={
                    <div className="flex flex-wrap gap-2">
                        <Link href="/hr/employees">
                            <Button type="button" variant="secondary">
                                ← Daftar Karyawan
                            </Button>
                        </Link>
                        <Button type="button" variant="outline" onClick={handleToggle}>
                            {employee.isActive ? 'Nonaktifkan' : 'Aktifkan'}
                        </Button>
                        <Link href={`/hr/employees/${employee.id}/edit`}>
                            <Button type="button">Edit Karyawan</Button>
                        </Link>
                    </div>
                }
            />

            <div className="grid grid-cols-1 gap-5 md:grid-cols-2">
                <div className="space-y-3 rounded-xl border border-slate-200 bg-white p-5">
                    <div className="flex items-center justify-between">
                        <h2 className="text-sm font-semibold text-slate-900">Profil Karyawan</h2>
                        <StatusBadge
                            label={employee.isActive ? 'Aktif' : 'Nonaktif'}
                            tone={employee.isActive ? 'success' : 'neutral'}
                        />
                    </div>
                    <dl className="grid grid-cols-2 gap-3 text-sm">
                        <div>
                            <dt className="text-xs text-slate-500">Kode Karyawan</dt>
                            <dd className="font-mono font-semibold text-teal-700">{employee.employeeCode}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Cabang Utama</dt>
                            <dd className="font-medium">{employee.branchName}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Departemen</dt>
                            <dd>{employee.departmentName}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Jabatan</dt>
                            <dd>{employee.positionName}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">No. HP</dt>
                            <dd>{employee.phone ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Email</dt>
                            <dd>{employee.email ?? '—'}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Terdaftar Sejak</dt>
                            <dd className="text-xs text-slate-600">{formatDateId(employee.createdAt)}</dd>
                        </div>
                    </dl>
                </div>

                <div className="space-y-3 rounded-xl border border-slate-200 bg-white p-5">
                    <div className="flex items-center justify-between">
                        <h2 className="text-sm font-semibold text-slate-900">Akun Login &amp; Hak Akses</h2>
                        <Link href="/hr/roles">
                            <Button type="button" size="sm" variant="outline">
                                Kelola Role &amp; Cabang
                            </Button>
                        </Link>
                    </div>
                    {employee.userId ? (
                        <dl className="space-y-3 text-sm">
                            <div>
                                <dt className="text-xs text-slate-500">Username</dt>
                                <dd className="font-mono font-semibold text-slate-900">@{employee.username}</dd>
                            </div>
                            <div>
                                <dt className="text-xs text-slate-500">Email Akun</dt>
                                <dd>{employee.userEmail ?? '—'}</dd>
                            </div>
                            <div>
                                <dt className="text-xs text-slate-500">Role</dt>
                                <dd className="mt-1 flex flex-wrap gap-1.5">
                                    {employee.roleNames.length > 0 ? (
                                        employee.roleNames.map((r) => <StatusBadge key={r} label={r} tone="info" />)
                                    ) : (
                                        <span className="text-xs text-slate-400">Belum ada role</span>
                                    )}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs text-slate-500">Akses Cabang</dt>
                                <dd className="mt-1 flex flex-wrap gap-1.5">
                                    {employee.branchNames.length > 0 ? (
                                        employee.branchNames.map((b) => (
                                            <StatusBadge key={b} label={b} tone="success" />
                                        ))
                                    ) : (
                                        <span className="text-xs text-slate-400">Belum ada akses cabang</span>
                                    )}
                                </dd>
                            </div>
                        </dl>
                    ) : (
                        <p className="text-sm text-slate-500">Karyawan ini belum terhubung ke akun login aplikasi.</p>
                    )}
                </div>

                <div className="space-y-3 rounded-xl border border-slate-200 bg-white p-5 md:col-span-2">
                    <h2 className="text-sm font-semibold text-slate-900">Pengaturan Komisi Karyawan</h2>
                    <dl className="grid grid-cols-1 gap-3 text-sm sm:grid-cols-3">
                        <div>
                            <dt className="text-xs text-slate-500">Komisi Konsultasi</dt>
                            <dd className="font-semibold text-slate-900">
                                {employee.consultationCommissionRate !== null
                                    ? `${employee.consultationCommissionRate}%`
                                    : 'Ikuti Master Tindakan'}
                            </dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Komisi Tindakan / Perawatan</dt>
                            <dd className="font-semibold text-slate-900">
                                {employee.treatmentCommissionRate !== null
                                    ? `${employee.treatmentCommissionRate}%`
                                    : 'Ikuti Master Tindakan'}
                            </dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-500">Komisi Rekomendasi</dt>
                            <dd className="font-semibold text-slate-900">
                                {employee.recommendationCommissionRate !== null
                                    ? `${employee.recommendationCommissionRate}%`
                                    : 'Ikuti Master Tindakan'}
                            </dd>
                        </div>
                    </dl>
                    {employee.treatmentCommissions && employee.treatmentCommissions.length > 0 && (
                        <div className="border-t border-slate-200 pt-3">
                            <div className="mb-2 text-xs font-semibold text-slate-700">Aturan Khusus per Tindakan</div>
                            <div className="flex flex-wrap gap-2">
                                {employee.treatmentCommissions.map((item) => (
                                    <StatusBadge
                                        key={item.treatmentId}
                                        label={`${item.treatmentCode} — ${item.treatmentName}: ${item.commissionRate}%${
                                            item.recommendationRate !== null
                                                ? ` (Rek: ${item.recommendationRate}%)`
                                                : ''
                                        }`}
                                        tone="info"
                                    />
                                ))}
                            </div>
                        </div>
                    )}
                </div>
            </div>
        </AppShell>
    );
}
