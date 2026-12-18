import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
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
import { formatDateId, formatNumber, formatRupiah } from '@/lib/formatters';
import type { SharedProps } from '@/types';

interface PatientRow {
    id: string;
    patientCode: string;
    name: string;
    birthDate: string | null;
    gender: string | null;
    maritalStatus: string | null;
    nik: string | null;
    address: string | null;
    guardianName: string | null;
    phone: string | null;
    email: string | null;
    memberPosition: string;
    referredByPatientId: string | null;
    referrerName: string | null;
    rewardBalance: number;
    totalVisits: number;
    lastVisitAt: string | null;
}

interface ConsultantOption {
    id: string;
    name: string;
}

interface PatientsPageProps {
    patients: PatientRow[];
    consultants?: ConsultantOption[];
    summary: {
        totalPatients: number;
        memberCount: number;
        totalRewardBalance: number;
        totalVisits: number;
    };
    filters: { search: string | null; position: string | null };
}

const GENDER_OPTIONS: SelectSearchOption[] = [
    { value: 'Perempuan', label: 'Perempuan' },
    { value: 'Laki-laki', label: 'Laki-laki' },
];

const MARITAL_OPTIONS: SelectSearchOption[] = [
    { value: 'Belum Menikah', label: 'Belum Menikah' },
    { value: 'Menikah', label: 'Menikah' },
    { value: 'Lainnya', label: 'Lainnya' },
];

const VISIT_PURPOSE_OPTIONS: SelectSearchOption[] = [
    { value: '', label: 'Pilih (Opsional — Hanya Simpan Pasien)' },
    { value: 'pharmacy', label: 'Apotek Cabang' },
    { value: 'doctor', label: 'Dokter' },
    { value: 'treatment', label: 'Perawatan' },
];

const MEMBER_POSITION_OPTIONS: SelectSearchOption[] = [
    { value: 'umum', label: 'Umum', description: 'Pasien reguler tanpa diskon posisi anggota' },
    { value: 'anggota', label: 'Anggota' },
    { value: 'keluarga', label: 'Keluarga' },
    { value: 'reseller', label: 'Reseller' },
];

const POSITION_FILTER_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Posisi' },
    { value: 'umum', label: 'Umum' },
    { value: 'anggota', label: 'Anggota' },
    { value: 'keluarga', label: 'Keluarga' },
    { value: 'reseller', label: 'Reseller' },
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

export default function PatientsIndex({ patients, consultants = [], summary, filters }: PatientsPageProps) {
    const { branches, permissions } = usePage<SharedProps>().props.auth;
    const clinicalHistory = permissions.includes('medical_records.view');
    const visitHistory = branches.length > 0 && permissions.includes('visits.view');
    const historyPath = clinicalHistory ? '/clinical/history' : '/patients/history';
    const [showCreateModal, setShowCreateModal] = useState(false);
    const [showReferrerPicker, setShowReferrerPicker] = useState(false);
    const [referrerSearch, setReferrerSearch] = useState('');
    const [editingMember, setEditingMember] = useState<PatientRow | null>(null);
    const [search, setSearch] = useState(filters.search ?? '');
    const [positionFilter, setPositionFilter] = useState(filters.position ?? 'all');

    const createForm = useForm({
        name: '',
        guardian_name: '',
        birth_date: '',
        gender: 'Perempuan',
        marital_status: 'Belum Menikah',
        nik: '',
        phone: '',
        email: '',
        address: '',
        member_position: 'umum',
        referred_by_patient_id: '',
        visit_purpose: '',
        consultant_id: '',
    });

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
            '/patients',
            { search: nextSearch || undefined, position: nextPos === 'all' ? undefined : nextPos },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, positionFilter);
    };

    const handleCreate = (e: FormEvent) => {
        e.preventDefault();
        const name = createForm.data.name.trim();
        const nik = createForm.data.nik.trim();
        const phone = createForm.data.phone.trim();
        const email = createForm.data.email.trim();
        const address = createForm.data.address.trim();

        if (name.length < 3) {
            toast.error('Data belum lengkap', 'Nama sesuai KTP minimal 3 karakter.');
            return;
        }
        if (!createForm.data.birth_date) {
            toast.error('Data belum lengkap', 'Tanggal lahir wajib diisi.');
            return;
        }
        if (!createForm.data.gender) {
            toast.error('Data belum lengkap', 'Jenis kelamin wajib dipilih.');
            return;
        }
        if (!/^\d{16}$/.test(nik)) {
            toast.error('NIK tidak valid', 'No. KTP (NIK) wajib tepat 16 digit angka.');
            return;
        }
        const phoneDigits = phone.replace(/\D/g, '');
        if (!/^[+\d\s()-]+$/.test(phone) || phoneDigits.length < 8 || phoneDigits.length > 15) {
            toast.error('Nomor telepon tidak valid', 'Telepon HP wajib 8–15 digit angka.');
            return;
        }
        if (email && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
            toast.error('Email tidak valid', 'Periksa format alamat email.');
            return;
        }
        if (address.length < 5) {
            toast.error('Data belum lengkap', 'Alamat lengkap wajib diisi (minimal 5 karakter).');
            return;
        }

        createForm.post('/patients', {
            onSuccess: () => {
                createForm.reset();
                setShowCreateModal(false);
                toast.success(
                    'Pasien tersimpan',
                    createForm.data.visit_purpose
                        ? 'Pasien sudah masuk antrean hari ini.'
                        : 'Data pasien baru berhasil ditambahkan.',
                );
            },
            onError: () => {
                toast.error('Gagal menyimpan pasien', 'Periksa kembali input nama atau data pasien.');
            },
        });
    };

    const openEditMembership = (patient: PatientRow) => {
        setEditingMember(patient);
        membershipForm.setData({
            member_position: patient.memberPosition || 'umum',
            referred_by_patient_id: patient.referredByPatientId ?? '',
        });
    };

    const handleMembershipSave = (e: FormEvent) => {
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

    const patientIdentity = (row: PatientRow) => (
        <div className="grid min-w-0 gap-1">
            <span className="font-semibold whitespace-normal wrap-anywhere">{row.name}</span>
            <span className="font-mono text-xs font-semibold whitespace-nowrap text-[var(--color-primary)]">
                <span className="sr-only">ID pasien </span>
                {row.patientCode}
            </span>
        </div>
    );

    const patientProfile = (row: PatientRow) => (
        <div className="grid gap-1 text-xs whitespace-normal wrap-anywhere">
            <span>{[row.birthDate && formatDateId(row.birthDate), row.gender].filter(Boolean).join(' · ') || '—'}</span>
            {row.guardianName && <span className="text-slate-600">Penjamin {row.guardianName}</span>}
        </div>
    );

    const patientContact = (row: PatientRow) => (
        <div className="grid gap-1">
            <span className="tabular-nums wrap-anywhere">{row.phone ?? '—'}</span>
            {row.address && (
                <span className="max-w-[32ch] text-xs whitespace-normal wrap-anywhere text-slate-600">
                    {row.address}
                </span>
            )}
        </div>
    );

    const membership = (row: PatientRow) => (
        <StatusBadge label={positionLabel(row.memberPosition)} tone={positionTone(row.memberPosition)} />
    );

    const patientVisits = (row: PatientRow) => (
        <div className="grid gap-1">
            <span className="tabular-nums whitespace-nowrap">{formatNumber(row.totalVisits)} kunjungan</span>
            {row.lastVisitAt && (
                <span className="text-xs whitespace-nowrap text-slate-600">{formatDateId(row.lastVisitAt)}</span>
            )}
        </div>
    );

    const patientActions = (row: PatientRow) => (
        <div className="flex flex-wrap items-center gap-1.5">
            {(clinicalHistory || visitHistory) && (
                <Link
                    href={`${historyPath}?patient=${encodeURIComponent(row.patientCode)}`}
                    className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-slate-200 bg-white px-2.5 text-xs font-medium whitespace-nowrap text-teal-700 hover:bg-teal-50"
                >
                    {clinicalHistory ? 'Riwayat pasien' : 'Riwayat kunjungan'}
                </Link>
            )}
            <PermissionGate permission="patients.create">
                <Button type="button" size="sm" variant="outline" onClick={() => openEditMembership(row)}>
                    Atur anggota
                </Button>
            </PermissionGate>
        </div>
    );

    const patientReward = (row: PatientRow) => (
        <span
            className={`whitespace-nowrap font-semibold tabular-nums ${
                row.rewardBalance > 0 ? 'text-teal-700' : 'text-[var(--color-text-muted)]'
            }`}
        >
            {formatRupiah(row.rewardBalance)}
        </span>
    );

    const columns: ColumnDef<PatientRow>[] = [
        { key: 'name', header: 'Pasien', render: patientIdentity },
        { key: 'contact', header: 'Kontak', render: patientContact },
        { key: 'profile', header: 'Profil', render: patientProfile },
        { key: 'memberPosition', header: 'Keanggotaan', render: membership },
        { key: 'rewardBalance', header: 'Saldo Reward', align: 'right', render: patientReward },
        { key: 'visits', header: 'Kunjungan', render: patientVisits },
        { key: 'actions', header: 'Aksi', render: patientActions },
    ];

    return (
        <AppShell>
            <Head title="Master Data Pasien — Rahmie Clinic" />

            <PageHeader
                title="Master Data Pasien"
                description="Database identitas pasien terintegrasi lintas cabang Rahmie Clinic."
                actions={
                    <div className="flex flex-wrap items-center gap-2">
                        <Link
                            href="/patients/rewards"
                            className="inline-flex min-h-10 items-center gap-1.5 whitespace-nowrap rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] px-3.5 text-sm font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)]"
                        >
                            <Icon name="wallet" size={16} className="text-[var(--color-primary)]" />
                            <span>Saldo Anggota / Reward</span>
                        </Link>
                        <PermissionGate permission="patients.create">
                            <Button className="whitespace-nowrap" onClick={() => setShowCreateModal(true)}>
                                <Icon name="plus" size={18} />
                                <span>Pasien Baru</span>
                            </Button>
                        </PermissionGate>
                    </div>
                }
            />

            <section className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard
                    label="Total Pasien"
                    value={formatNumber(summary.totalPatients)}
                    periodLabel="Terdaftar lintas cabang"
                    icon="users"
                    tone="info"
                />
                <StatCard
                    label="Anggota & Reseller"
                    value={formatNumber(summary.memberCount)}
                    periodLabel="Anggota, Keluarga, Reseller"
                    icon="tag"
                    tone="treatment"
                />
                <StatCard
                    label="Total Saldo Reward"
                    value={formatRupiah(summary.totalRewardBalance)}
                    periodLabel="Saldo anggota aktif"
                    icon="wallet"
                    tone="primary"
                />
                <StatCard
                    label="Total Kunjungan"
                    value={formatNumber(summary.totalVisits)}
                    periodLabel="Akumulasi histori"
                    icon="calendar"
                    tone="warning"
                />
            </section>

            {/* Filter Bar Khusus Master Pasien */}
            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_220px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Pasien"
                    value={search}
                    onChange={setSearch}
                    placeholder="Ketik ID Pasien (PL-...), nama, atau No. HP..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_position"
                    label="Filter Posisi Anggota"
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
                caption="Master data pasien Rahmie Clinic"
                columns={columns}
                rows={patients}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada data pasien"
                emptyDescription="Tambahkan pasien baru atau ubah filter pencarian."
                mobileRenderer={(row) => (
                    <div className="grid gap-3 text-sm">
                        <div className="flex items-start justify-between gap-3">
                            {patientIdentity(row)}
                            {membership(row)}
                        </div>
                        <dl className="grid grid-cols-2 gap-3">
                            <div className="min-w-0">
                                <dt className="mb-1 text-xs font-medium text-slate-600">Kontak</dt>
                                <dd>{patientContact(row)}</dd>
                            </div>
                            <div className="min-w-0">
                                <dt className="mb-1 text-xs font-medium text-slate-600">Profil</dt>
                                <dd>{patientProfile(row)}</dd>
                            </div>
                            <div>
                                <dt className="mb-1 text-xs font-medium text-slate-600">Kunjungan</dt>
                                <dd>{patientVisits(row)}</dd>
                            </div>
                        </dl>
                        {patientActions(row)}
                    </div>
                )}
            />

            {/* Modal: Pasien Baru (full) */}
            <Modal
                open={showCreateModal}
                onClose={() => setShowCreateModal(false)}
                title="Pasien Baru"
                description="ID Pasien (PL-xxxxxx) diterbitkan otomatis. Isi panel kanan jika pasien langsung mendaftar kunjungan hari ini."
                size="full"
            >
                <form onSubmit={handleCreate} className="space-y-4">
                    <div className="grid grid-cols-1 gap-5 lg:grid-cols-12">
                        {/* Kiri: Data Identitas Pasien */}
                        <div className="space-y-3 lg:col-span-8">
                            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                <TextField
                                    name="name"
                                    label="Nama Sesuai KTP"
                                    value={createForm.data.name}
                                    onChange={(v) => createForm.setData('name', v)}
                                    placeholder="Nama lengkap sesuai KTP"
                                    required
                                    error={createForm.errors.name}
                                />
                                <TextField
                                    name="guardian_name"
                                    label="Nama Penjamin"
                                    value={createForm.data.guardian_name}
                                    onChange={(v) => createForm.setData('guardian_name', v)}
                                    placeholder="Nama penjamin / keluarga"
                                />
                            </div>

                            <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-700">
                                        Tanggal Lahir <span className="text-rose-500">*</span>
                                    </label>
                                    <input
                                        type="date"
                                        required
                                        min="1900-01-01"
                                        max={new Date().toISOString().slice(0, 10)}
                                        value={createForm.data.birth_date}
                                        onChange={(e) => createForm.setData('birth_date', e.target.value)}
                                        className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm focus:border-teal-600 focus:outline-none"
                                    />
                                </div>
                                <SelectSearch
                                    id="create_gender"
                                    label="Jenis Kelamin"
                                    value={createForm.data.gender}
                                    onChange={(v) => createForm.setData('gender', v)}
                                    options={GENDER_OPTIONS}
                                    required
                                    error={createForm.errors.gender}
                                />
                                <SelectSearch
                                    id="create_marital_status"
                                    label="Status"
                                    value={createForm.data.marital_status}
                                    onChange={(v) => createForm.setData('marital_status', v)}
                                    options={MARITAL_OPTIONS}
                                />
                            </div>

                            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                <div className="min-w-0">
                                    <div className="mb-1 flex items-center justify-between">
                                        <label className="text-xs font-medium text-slate-700">Referensi Dari</label>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setReferrerSearch('');
                                                setShowReferrerPicker(true);
                                            }}
                                            className="inline-flex items-center gap-1 text-xs font-semibold text-teal-700 hover:underline"
                                        >
                                            <Icon name="search" size={12} />
                                            Cari
                                        </button>
                                    </div>
                                    <div className="flex min-w-0 items-center gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setReferrerSearch('');
                                                setShowReferrerPicker(true);
                                            }}
                                            className="flex h-10 min-w-0 flex-1 items-center justify-between rounded-lg border border-slate-300 bg-slate-50 px-3 text-left text-xs text-slate-700 hover:border-teal-500"
                                        >
                                            <span className="truncate">
                                                {(() => {
                                                    const ref = patients.find(
                                                        (p) => p.id === createForm.data.referred_by_patient_id,
                                                    );
                                                    if (!ref) return 'Klik untuk pilih dari tabel pasien...';
                                                    return `${ref.name} : ${ref.patientCode} : ${ref.birthDate ?? '-'} : ${positionLabel(ref.memberPosition)}`;
                                                })()}
                                            </span>
                                        </button>
                                        {createForm.data.referred_by_patient_id && (
                                            <Button
                                                type="button"
                                                size="sm"
                                                variant="secondary"
                                                onClick={() => createForm.setData('referred_by_patient_id', '')}
                                            >
                                                ×
                                            </Button>
                                        )}
                                    </div>
                                </div>
                                <TextField
                                    name="nik"
                                    label="No. KTP (NIK)"
                                    value={createForm.data.nik}
                                    onChange={(v) => createForm.setData('nik', v.replace(/\D/g, '').slice(0, 16))}
                                    placeholder="16 digit NIK"
                                    required
                                    error={createForm.errors.nik}
                                />
                            </div>

                            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                                <TextField
                                    name="phone"
                                    label="Telepon HP"
                                    type="tel"
                                    value={createForm.data.phone}
                                    onChange={(v) => createForm.setData('phone', v)}
                                    placeholder="0812..."
                                    required
                                    error={createForm.errors.phone}
                                />
                                <TextField
                                    name="email"
                                    label="Email"
                                    type="email"
                                    value={createForm.data.email}
                                    onChange={(v) => createForm.setData('email', v)}
                                    placeholder="email@contoh.com"
                                    error={createForm.errors.email}
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    Alamat <span className="text-rose-500">*</span>
                                </label>
                                <textarea
                                    rows={2}
                                    required
                                    value={createForm.data.address}
                                    onChange={(e) => createForm.setData('address', e.target.value)}
                                    placeholder="Alamat lengkap pasien (minimal 5 karakter)..."
                                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm focus:border-teal-600 focus:outline-none"
                                />
                            </div>

                            <SelectSearch
                                id="create_member_position"
                                label="Status Keanggotaan"
                                value={createForm.data.member_position}
                                onChange={(v) => createForm.setData('member_position', v)}
                                options={MEMBER_POSITION_OPTIONS}
                                required
                                error={createForm.errors.member_position}
                            />
                        </div>

                        {/* Kanan: Langsung Kunjungan Pertama */}
                        <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-3.5 lg:col-span-4">
                            <p className="text-sm text-slate-600">
                                Pilih tujuan untuk mendaftarkan pasien ke antrean hari ini.
                            </p>

                            <SelectSearch
                                id="create_visit_purpose"
                                label="Tujuan Pasien"
                                value={createForm.data.visit_purpose}
                                onChange={(v) => createForm.setData('visit_purpose', v)}
                                options={VISIT_PURPOSE_OPTIONS}
                            />

                            <SelectSearch
                                id="create_consultant"
                                label="Konsultan"
                                value={createForm.data.consultant_id}
                                onChange={(v) => createForm.setData('consultant_id', v)}
                                options={[
                                    { value: '', label: 'Pilih' },
                                    ...consultants.map((c) => ({ value: c.id, label: c.name })),
                                ]}
                            />
                        </div>
                    </div>

                    <FormActions
                        submitLabel="Simpan"
                        submitting={createForm.processing}
                        onCancel={() => setShowCreateModal(false)}
                    />
                </form>
            </Modal>

            {/* Modal: Atur Posisi Anggota & Perekomendasi */}
            <Modal
                open={Boolean(editingMember)}
                onClose={() => setEditingMember(null)}
                title={`Atur Keanggotaan — ${editingMember?.name ?? ''}`}
                description="Tetapkan Posisi Anggota (Umum, Anggota, Keluarga, Reseller) dan pasien perekomendasi."
                size="md"
            >
                {editingMember && (
                    <form onSubmit={handleMembershipSave} className="grid grid-cols-1 gap-4">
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

            {/* Modal: Pilih Referensi Pasien dari Tabel */}
            <Modal
                open={showReferrerPicker}
                onClose={() => setShowReferrerPicker(false)}
                title="Data Pasien Rahmie Clinic"
                description="Klik salah satu baris pasien untuk dipilih sebagai Referensi Dari."
                size="2xl"
            >
                <div className="space-y-3">
                    <TextField
                        name="referrer_search"
                        label="Cari Pasien"
                        value={referrerSearch}
                        onChange={setReferrerSearch}
                        placeholder="Search... (nama, ID pasien, telepon, alamat)"
                        leftIcon="search"
                    />
                    <div className="max-h-[55vh] overflow-auto rounded-lg border border-slate-200">
                        <table className="w-full border-collapse text-left text-xs">
                            <thead className="sticky top-0 bg-slate-800 text-white">
                                <tr>
                                    <th className="px-3 py-2 font-semibold">Nama Pasien</th>
                                    <th className="px-3 py-2 font-semibold">ID Pasien</th>
                                    <th className="px-3 py-2 font-semibold">Telepon HP</th>
                                    <th className="px-3 py-2 font-semibold">Tgl Lahir</th>
                                    <th className="px-3 py-2 font-semibold">Jenis Kelamin</th>
                                    <th className="px-3 py-2 font-semibold">Keanggotaan</th>
                                    <th className="px-3 py-2 font-semibold">Nama Penjamin</th>
                                    <th className="px-3 py-2 font-semibold">Alamat</th>
                                    <th className="px-3 py-2 font-semibold">Email</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 bg-white">
                                {patients
                                    .filter((p) => {
                                        const q = referrerSearch.trim().toLowerCase();
                                        if (!q) return true;
                                        return (
                                            p.name.toLowerCase().includes(q) ||
                                            p.patientCode.toLowerCase().includes(q) ||
                                            (p.phone ?? '').toLowerCase().includes(q) ||
                                            (p.address ?? '').toLowerCase().includes(q)
                                        );
                                    })
                                    .map((p) => (
                                        <tr
                                            key={p.id}
                                            onClick={() => {
                                                createForm.setData('referred_by_patient_id', p.id);
                                                setShowReferrerPicker(false);
                                            }}
                                            className="cursor-pointer hover:bg-teal-50"
                                        >
                                            <td className="px-3 py-2 font-semibold text-teal-700">{p.name}</td>
                                            <td className="px-3 py-2 font-mono">{p.patientCode}</td>
                                            <td className="px-3 py-2 tabular-nums">{p.phone ?? '—'}</td>
                                            <td className="px-3 py-2 tabular-nums">
                                                {p.birthDate ? formatDateId(p.birthDate) : '—'}
                                            </td>
                                            <td className="px-3 py-2">{p.gender ?? '—'}</td>
                                            <td className="px-3 py-2">{positionLabel(p.memberPosition)}</td>
                                            <td className="px-3 py-2">{p.guardianName ?? '—'}</td>
                                            <td className="px-3 py-2">{p.address ?? '—'}</td>
                                            <td className="px-3 py-2">{p.email ?? '—'}</td>
                                        </tr>
                                    ))}
                            </tbody>
                        </table>
                    </div>
                </div>
            </Modal>
        </AppShell>
    );
}
