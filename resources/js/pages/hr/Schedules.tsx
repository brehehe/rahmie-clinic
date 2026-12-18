import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';

interface ScheduleRow {
    id: string;
    branchId: string;
    branchName: string;
    doctorId: string;
    doctorName: string;
    poliName: string;
    dayOfWeek: number;
    startTime: string;
    endTime: string;
    isActive: boolean;
}

interface DutySessionRow {
    id: string;
    branchName: string;
    doctorName: string;
    poliName: string;
    dutyDate: string;
    sessionType: string;
    status: string;
}

interface HrOption {
    id: string;
    name: string;
}

const DAY_NAMES: Record<number, string> = {
    1: 'Senin',
    2: 'Selasa',
    3: 'Rabu',
    4: 'Kamis',
    5: 'Jumat',
    6: 'Sabtu',
    7: 'Minggu',
};

export default function HrSchedules({
    schedules,
    dutySessions,
    branches,
    doctors,
    filters,
}: {
    schedules: ScheduleRow[];
    dutySessions: DutySessionRow[];
    branches: HrOption[];
    doctors: HrOption[];
    filters: { branch_id?: string | null };
}) {
    const [branchFilter, setBranchFilter] = useState(filters.branch_id ?? '');
    const [openCreate, setOpenCreate] = useState(false);
    const [branchId, setBranchId] = useState(branches[0]?.id ?? '');
    const [doctorId, setDoctorId] = useState(doctors[0]?.id ?? '');
    const [poliName, setPoliName] = useState('Poli Estetika');
    const [dayOfWeek, setDayOfWeek] = useState(1);
    const [startTime, setStartTime] = useState('09:00');
    const [endTime, setEndTime] = useState('17:00');
    const [submitting, setSubmitting] = useState(false);

    const handleCreate = (e: React.FormEvent) => {
        e.preventDefault();
        if (!branchId || !doctorId || !poliName.trim()) {
            toast.error('Pilih cabang, dokter, dan nama poli.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/hr/schedules',
            {
                branch_id: branchId,
                doctor_id: doctorId,
                poli_name: poliName.trim(),
                day_of_week: dayOfWeek,
                start_time: startTime,
                end_time: endTime,
            },
            {
                onSuccess: () => {
                    toast.success('Jadwal rutin dokter berhasil ditambahkan.');
                    setOpenCreate(false);
                },
                onError: () => toast.error('Gagal menyimpan jadwal dokter.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const scheduleColumns: ColumnDef<ScheduleRow>[] = [
        {
            key: 'dayOfWeek',
            header: 'Hari',
            render: (r) => <span className="font-semibold">{DAY_NAMES[r.dayOfWeek] ?? `Hari ${r.dayOfWeek}`}</span>,
        },
        {
            key: 'startTime',
            header: 'Jam Praktik',
            render: (r) => (
                <span className="font-mono text-xs">
                    {r.startTime} — {r.endTime}
                </span>
            ),
        },
        { key: 'doctorName', header: 'Dokter', render: (r) => <span className="font-medium">{r.doctorName}</span> },
        { key: 'poliName', header: 'Poli / Ruangan', render: (r) => r.poliName },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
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
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() => router.post(`/hr/schedules/${r.id}/toggle`, {}, { preserveScroll: true })}
                    >
                        {r.isActive ? 'Nonaktifkan' : 'Aktifkan'}
                    </Button>
                    <Button
                        type="button"
                        size="sm"
                        variant="danger"
                        onClick={() => router.post(`/hr/schedules/${r.id}/delete`, {}, { preserveScroll: true })}
                    >
                        Hapus
                    </Button>
                </div>
            ),
        },
    ];

    const dutyColumns: ColumnDef<DutySessionRow>[] = [
        { key: 'dutyDate', header: 'Tanggal', render: (r) => <span className="font-mono text-xs">{r.dutyDate}</span> },
        { key: 'doctorName', header: 'Dokter', render: (r) => <span className="font-medium">{r.doctorName}</span> },
        { key: 'poliName', header: 'Poli / Ruangan', render: (r) => r.poliName },
        { key: 'branchName', header: 'Cabang', render: (r) => r.branchName },
        { key: 'sessionType', header: 'Tipe Sesi', render: (r) => <StatusBadge label={r.sessionType} tone="info" /> },
        { key: 'status', header: 'Status', render: (r) => <StatusBadge label={r.status} tone="success" /> },
    ];

    return (
        <AppShell>
            <Head title="Jadwal Dokter (Rutin & Ad-Hoc) — Rahmie Clinic" />
            <PageHeader
                title="Jadwal Dokter (Rutin & Ad-Hoc)"
                description="Kelola jadwal praktik rutin mingguan dokter per cabang serta sesi tugas ad-hoc."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Tambah Jadwal Rutin
                    </Button>
                }
            />

            <div className="mb-4 flex items-center gap-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <div className="w-60">
                    <SelectSearch
                        label=""
                        value={branchFilter}
                        onChange={(v) => {
                            setBranchFilter(v);
                            router.get(
                                '/hr/schedules',
                                { branch_id: v || undefined },
                                { preserveState: true, replace: true },
                            );
                        }}
                        options={[
                            { value: '', label: 'Semua Cabang' },
                            ...branches.map((b) => ({ value: b.id, label: b.name })),
                        ]}
                    />
                </div>
            </div>

            <div className="space-y-6">
                <DataTable
                    caption="Jadwal Rutin Mingguan Dokter"
                    columns={scheduleColumns}
                    rows={schedules}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada jadwal rutin"
                    emptyDescription="Klik '+ Tambah Jadwal Rutin' untuk mengatur jadwal praktik dokter."
                />

                <DataTable
                    caption="Riwayat Sesi Tugas Ad-Hoc Dokter"
                    columns={dutyColumns}
                    rows={dutySessions}
                    getRowId={(r) => r.id}
                    emptyTitle="Belum ada sesi ad-hoc"
                    emptyDescription="Sesi jaga tambahan dokter akan tampil di sini."
                />
            </div>

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Tambah Jadwal Rutin Dokter" size="md">
                <form onSubmit={handleCreate} className="space-y-3.5">
                    <SelectSearch
                        label="Cabang"
                        value={branchId}
                        onChange={setBranchId}
                        options={branches.map((b) => ({ value: b.id, label: b.name }))}
                    />
                    <SelectSearch
                        label="Dokter"
                        value={doctorId}
                        onChange={setDoctorId}
                        options={doctors.map((d) => ({ value: d.id, label: d.name }))}
                    />
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Poli / Ruangan{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input required value={poliName} onChange={(e) => setPoliName(e.target.value)} />
                    </div>
                    <div className="grid grid-cols-3 gap-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Hari</label>
                            <select
                                value={dayOfWeek}
                                onChange={(e) => setDayOfWeek(Number(e.target.value))}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-2.5 text-sm"
                            >
                                {Object.entries(DAY_NAMES).map(([k, v]) => (
                                    <option key={k} value={k}>
                                        {v}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Jam Mulai</label>
                            <Input
                                type="time"
                                required
                                value={startTime}
                                onChange={(e) => setStartTime(e.target.value)}
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Jam Selesai</label>
                            <Input type="time" required value={endTime} onChange={(e) => setEndTime(e.target.value)} />
                        </div>
                    </div>
                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Jadwal'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
