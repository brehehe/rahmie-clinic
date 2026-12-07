import { Head, router } from '@inertiajs/react';
import { useMemo } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';

interface RoleSummaryRow {
    id: string;
    code: string;
    name: string;
}

interface PermissionRow {
    id: string;
    code: string;
    module: string;
    description: string | null;
}

interface RolePermissionPair {
    roleId: string;
    permissionId: string;
}

export default function BranchPermissions({
    roles,
    permissions,
    assigned,
}: {
    roles: RoleSummaryRow[];
    permissions: PermissionRow[];
    assigned: RolePermissionPair[];
}) {
    const assignedSet = useMemo(() => new Set(assigned.map((a) => `${a.roleId}:${a.permissionId}`)), [assigned]);

    const toggle = (roleId: string, permissionId: string) => {
        router.post(
            '/branches/permissions/toggle',
            { role_id: roleId, permission_id: permissionId },
            {
                preserveScroll: true,
                onSuccess: () => toast.success('Hak akses menu diperbarui.'),
                onError: () => toast.error('Gagal memperbarui hak akses.'),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Pengaturan Hak Akses Menu — Rahmie Clinic" />
            <PageHeader
                title="Pengaturan Hak Akses Menu"
                description="Matriks izin akses setiap Role terhadap modul dan menu aplikasi."
            />

            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
                <table className="min-w-full divide-y divide-slate-200 text-xs">
                    <thead className="bg-slate-50">
                        <tr>
                            <th className="px-4 py-3 text-left font-semibold text-slate-700">Modul</th>
                            <th className="px-4 py-3 text-left font-semibold text-slate-700">Kode Izin</th>
                            {roles.map((role) => (
                                <th key={role.id} className="px-3 py-3 text-center font-semibold text-slate-700">
                                    {role.name}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {permissions.map((perm) => (
                            <tr key={perm.id} className="hover:bg-slate-50">
                                <td className="px-4 py-2.5">
                                    <StatusBadge label={perm.module} tone="info" />
                                </td>
                                <td className="px-4 py-2.5">
                                    <div className="font-mono font-semibold text-slate-800">{perm.code}</div>
                                    {perm.description && <div className="text-slate-500">{perm.description}</div>}
                                </td>
                                {roles.map((role) => {
                                    const checked = assignedSet.has(`${role.id}:${perm.id}`);
                                    return (
                                        <td key={role.id} className="px-3 py-2.5 text-center">
                                            <input
                                                type="checkbox"
                                                checked={checked}
                                                onChange={() => toggle(role.id, perm.id)}
                                                className="h-4 w-4 cursor-pointer rounded border-slate-300 text-teal-600"
                                            />
                                        </td>
                                    );
                                })}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </AppShell>
    );
}
