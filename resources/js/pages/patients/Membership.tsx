import { Head, router, useForm } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { PermissionGate } from '@/components/shared/permission-gate';
import { StatusBadge } from '@/components/shared/status-badge';
import { type ColumnDef, DataTable } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Modal } from '@/components/ui/modal';
import { formatNumber, formatRupiah } from '@/lib/formatters';

interface PatientRow {
    id: string;
    patientCode: string;
    name: string;
    memberPosition: string;
    referredByPatientId: string | null;
    referrerName: string | null;
    rewardBalance: number;
}

interface MembershipPageProps {
    patients: PatientRow[];
    summary: {
        totalPatients: number;
        memberCount: number;
        totalRewardBalance: number;
    };
    filters: { search: string | null; position: string | null };
}

const MEMBER_POSITION_OPTIONS: SelectSearchOption[] = [
    { value: 'umum', label: 'Umum', description: 'Pasien reguler tanpa diskon posisi anggota' },
    { value: 'anggota', label: 'Anggota', description: 'Potongan Rp 5.000 per produk' },
    { value: 'keluarga', label: 'Keluarga', description: 'Potongan Rp 15.000 per produk' },
    { value: 'reseller', label: 'Reseller', description: 'Diskon berjenjang (tiering) per total order' },
];

const POSITION_FILTER_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Pasien' },
    { value: 'members_only', label: 'Hanya Anggota / Reseller' },
    { value: 'anggota', label: 'Anggota' },
    { value: 'keluarga', label: 'Keluarga' },
    { value: 'reseller', label: 'Reseller' },
    { value: 'umum', label: 'Umum' },
];

function positionTone(pos: string): 'neutral' | 'info' | 'primary' | 'treatment' {
    if (pos === 'reseller') return 'treatment';
    if (pos === 'keluarga') return 'primary';
    if (pos === 'anggota') return 'info';
    return 'neutral';
}

function positionLabel(pos: string): string {
    if (pos === 'reseller') return 'Reseller';
    if (pos === 'keluarga') return 'Keluarga';
    if (pos === 'anggota') return 'Anggota';
    return 'Umum';
}

export default function PatientsMembership({ patients, summary, filters }: MembershipPageProps) {
    const [editingMember, setEditingMember] = useState<PatientRow | null>(null);
    const [search, setSearch] = useState(filters.search ?? '');
    const [positionFilter, setPositionFilter] = useState(filters.position ?? 'all');

    const membershipForm = useForm({
        member_position: 'umum',
        referred_by_patient_id: '',
    });

    const referrerOptions: SelectSearchOption[] = useMemo(
        () =>
            patients
                .filter((p) => !editingMember || p.id !== editingMember.id)
                .map((p) => ({
                    value: p.id,
                    label: `${p.patientCode} — ${p.name}`,
                    description: positionLabel(p.memberPosition),
                })),
        [patients, editingMember],
    );

    const applyFilter = (nextSearch: string, nextPos: string) => {
        router.get(
            '/patients/membership',
            { search: nextSearch || undefined, position: nextPos === 'all' ? undefined : nextPos },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, positionFilter);
    };

    const openEdit = (patient: PatientRow) => {
        setEditingMember(patient);
        membershipForm.setData({
            member_position: patient.memberPosition || 'umum',
            referred_by_patient_id: patient.referredByPatientId ?? '',
        });
    };

    const handleSave = (e: FormEvent) => {
        e.preventDefault();
        if (!editingMember) return;
        membershipForm.post(`/patients/${editingMember.id}/membership`, {
            onSuccess: () => {
                setEditingMember(null);
                toast.success('Posisi anggota diperbarui', 'Status keanggotaan dan perekomendasi berhasil disimpan.');
            },
            onError: () => {
                toast.error('Gagal memperbarui posisi anggota');
            },
        });
    };

    const columns: ColumnDef<PatientRow>[] = [
        {
            key: 'patientCode',
            header: 'ID Pasien',
            render: (row) => (
                <span className="font-mono text-xs font-semibold text-[var(--color-primary)]">{row.patientCode}</span>
            ),
        },
        { key: 'name', header: 'Nama Pasien', render: (row) => <span className="font-medium">{row.name}</span> },
        {
            key: 'memberPosition',
            header: 'Posisi Anggota',
            render: (row) => (
                <StatusBadge label={positionLabel(row.memberPosition)} tone={positionTone(row.memberPosition)} />
            ),
        },
        {
            key: 'referrerName',
            header: 'Direkomendasikan Oleh',
            render: (row) => row.referrerName ?? '—',
        },
        {
            key: 'rewardBalance',
            header: 'Saldo Reward',
            align: 'right',
            render: (row) => (
                <span className="font-semibold text-[var(--color-primary)] tabular-nums">
                    {formatRupiah(row.rewardBalance)}
                </span>
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            render: (row) => (
                <PermissionGate permission="patients.create">
                    <Button type="button" size="sm" variant="secondary" onClick={() => openEdit(row)}>
                        Ubah Posisi
                    </Button>
                </PermissionGate>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Posisi Anggota & Rekomendasi — Rahmie Clinic" />

            <PageHeader
                title="Posisi Anggota & Rekomendasi"
                description="Kelola status keanggotaan pasien (Anggota, Keluarga, Reseller, Umum) dan relasi perekomendasi."
            />

            <section className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
                <StatCard
                    label="Total Pasien"
                    value={formatNumber(summary.totalPatients)}
                    periodLabel="Seluruh pasien terdaftar"
                    icon="users"
                    tone="info"
                />
                <StatCard
                    label="Anggota & Reseller Aktif"
                    value={formatNumber(summary.memberCount)}
                    periodLabel="Anggota, Keluarga, Reseller"
                    icon="tag"
                    tone="treatment"
                />
                <StatCard
                    label="Total Saldo Reward"
                    value={formatRupiah(summary.totalRewardBalance)}
                    periodLabel="Akumulasi saldo aktif"
                    icon="wallet"
                    tone="primary"
                />
            </section>

            {/* Filter Bar Khusus Posisi Anggota */}
            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Anggota / Pasien"
                    value={search}
                    onChange={setSearch}
                    placeholder="Cari ID Pasien atau nama..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="membership_filter_pos"
                    label="Posisi Anggota"
                    value={positionFilter}
                    onChange={(v) => {
                        setPositionFilter(v);
                        applyFilter(search, v);
                    }}
                    options={POSITION_FILTER_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<PatientRow>
                caption="Daftar posisi anggota dan perekomendasi"
                columns={columns}
                rows={patients}
                getRowId={(r) => r.id}
                emptyTitle="Tidak ada data sesuai filter"
                emptyDescription="Ubah filter posisi anggota atau kata kunci pencarian."
            />

            <Modal
                open={Boolean(editingMember)}
                onClose={() => setEditingMember(null)}
                title={`Ubah Posisi Anggota — ${editingMember?.name ?? ''}`}
                description="Tetapkan posisi anggota dan pasien perekomendasi."
                size="md"
            >
                {editingMember && (
                    <form onSubmit={handleSave} className="grid grid-cols-1 gap-4">
                        <SelectSearch
                            id="edit_member_position"
                            label="Posisi Anggota"
                            value={membershipForm.data.member_position}
                            onChange={(v) => membershipForm.setData('member_position', v)}
                            options={MEMBER_POSITION_OPTIONS}
                            required
                            error={membershipForm.errors.member_position}
                        />
                        <SelectSearch
                            id="edit_referrer"
                            label="Direkomendasikan Oleh"
                            value={membershipForm.data.referred_by_patient_id}
                            onChange={(v) => membershipForm.setData('referred_by_patient_id', v)}
                            options={referrerOptions}
                            emptyOptionLabel="— Tidak Ada Perekomendasi —"
                            error={membershipForm.errors.referred_by_patient_id}
                            searchPlaceholder="Cari nama atau kode PL..."
                        />
                        <FormActions
                            submitLabel="Simpan Keanggotaan"
                            submitting={membershipForm.processing}
                            onCancel={() => setEditingMember(null)}
                        />
                    </form>
                )}
            </Modal>
        </AppShell>
    );
}
