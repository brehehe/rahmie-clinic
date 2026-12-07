import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { Card, CardHeader, CardTitle } from '@/components/cards/card';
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
import { formatNumber } from '@/lib/formatters';
import type { SharedProps } from '@/types';

interface VisitRow {
    id: string;
    visitNumber: string;
    queueNumber: number;
    purpose: string;
    poliName: string;
    source: string;
    status: string;
    calledAt: string | null;
    checkedInAt: string;
    doctorName: string | null;
    patient: { id: string; name: string; patientCode: string } | null;
}

interface PatientOption {
    id: string;
    patient_code: string;
    name: string;
}

interface ActiveDoctorItem {
    id: string;
    name: string;
    poliName: string;
    scheduleType: string;
    timeRange: string;
}

interface DoctorOption {
    id: string;
    name: string;
}

interface RegistrationsProps {
    visits: VisitRow[];
    patients: PatientOption[];
    activeDoctors: ActiveDoctorItem[];
    allDoctors: DoctorOption[];
    queueSummary: {
        waiting: number;
        inExamination: number;
        completed: number;
        activeDoctors: number;
    };
    branchName: string;
    filters: { search: string | null; status: string | null };
}

const POLI_OPTIONS: SelectSearchOption[] = [
    { value: 'Poli Dokter Kecantikan', label: 'Poli Dokter Kecantikan' },
    { value: 'Ruang Perawatan / Facial', label: 'Ruang Perawatan / Facial' },
    { value: 'Poli Umum', label: 'Poli Umum' },
    { value: 'Poli Gigi', label: 'Poli Gigi' },
    { value: 'Apotek', label: 'Apotek' },
];

const PURPOSE_OPTIONS: SelectSearchOption[] = [
    { value: 'doctor', label: 'Konsultasi Dokter' },
    { value: 'treatment', label: 'Treatment / Facial' },
    { value: 'pharmacy', label: 'Pembelian Produk Apotek' },
    { value: 'general', label: 'Layanan Umum' },
];

const VISIT_SOURCE_OPTIONS: SelectSearchOption[] = [
    { value: 'offline', label: 'Walk-in (Datang Langsung)' },
    { value: 'online', label: 'Booking Online' },
    { value: 'booking', label: 'Booking Terjadwal' },
];

const QUEUE_STATUS_FILTER: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'waiting', label: 'Menunggu (Waiting)' },
    { value: 'in_examination', label: 'Sedang Diperiksa' },
    { value: 'examined', label: 'Selesai Periksa' },
    { value: 'completed', label: 'Selesai (Completed)' },
];

function statusTone(status: string): 'info' | 'warning' | 'success' | 'danger' | 'neutral' {
    if (status === 'in_examination' || status === 'in_treatment') return 'warning';
    if (status === 'completed' || status === 'examined') return 'success';
    if (status === 'cancelled') return 'danger';
    return 'info';
}

export default function RegistrationsIndex({
    visits,
    patients,
    activeDoctors,
    allDoctors,
    queueSummary,
    branchName,
    filters,
}: RegistrationsProps) {
    const { auth } = usePage<SharedProps>().props;
    const permissions = auth?.permissions ?? [];

    const [openModal, setOpenModal] = useState<'visit' | 'duty' | null>(null);
    const [callingId, setCallingId] = useState<string | null>(null);
    const [search, setSearch] = useState(filters.search ?? '');
    const [statusFilter, setStatusFilter] = useState(filters.status ?? 'all');

    const visitForm = useForm({
        patient_id: '',
        new_patient_name: '',
        new_patient_phone: '',
        new_patient_gender: 'Perempuan',
        purpose: 'doctor',
        poli_name: 'Poli Dokter Kecantikan',
        consultant_id: activeDoctors[0]?.id ?? '',
        source: 'offline',
    });

    const dutyForm = useForm({
        doctor_id: allDoctors[0]?.id ?? '',
        poli_name: 'Poli Dokter Kecantikan',
    });

    const patientOptions: SelectSearchOption[] = useMemo(
        () => patients.map((p) => ({ value: p.id, label: `${p.patient_code} — ${p.name}` })),
        [patients],
    );

    const activeDoctorOptions: SelectSearchOption[] = useMemo(() => {
        if (activeDoctors.length > 0) {
            return activeDoctors.map((d) => ({
                value: d.id,
                label: d.name,
                description: `${d.poliName} · ${d.scheduleType}`,
            }));
        }
        return allDoctors.map((d) => ({
            value: d.id,
            label: d.name,
            description: 'Semua Poli · On-Demand',
        }));
    }, [activeDoctors, allDoctors]);

    const allDoctorOptions: SelectSearchOption[] = useMemo(
        () => allDoctors.map((d) => ({ value: d.id, label: d.name })),
        [allDoctors],
    );

    const applyFilter = (nextSearch: string, nextStatus: string) => {
        router.get(
            '/registrations',
            { search: nextSearch || undefined, status: nextStatus === 'all' ? undefined : nextStatus },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, statusFilter);
    };

    const handleVisitSubmit = (e: FormEvent) => {
        e.preventDefault();
        visitForm.post('/registrations', {
            onSuccess: () => {
                visitForm.reset();
                setOpenModal(null);
                toast.success('Kunjungan terdaftar', 'Pasien berhasil masuk ke antrean poli.');
            },
            onError: () => {
                toast.error('Gagal mendaftarkan kunjungan', 'Periksa kembali data pasien yang diinput.');
            },
        });
    };

    const handleDutySubmit = (e: FormEvent) => {
        e.preventDefault();
        dutyForm.post('/registrations/duty-sessions', {
            onSuccess: () => {
                setOpenModal(null);
                toast.success('Dokter jaga diaktifkan', 'Sesi praktik ad-hoc hari ini sudah tersedia.');
            },
            onError: () => {
                toast.error('Gagal mengaktifkan dokter jaga', 'Silakan coba beberapa saat lagi.');
            },
        });
    };

    const handleCallPatient = (visit: VisitRow) => {
        setCallingId(visit.id);
        router.post(
            `/registrations/${visit.id}/call`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.info(
                        `Memanggil Antrean #${visit.queueNumber}`,
                        `${visit.patient?.name ?? 'Pasien'} diarahkan ke ${visit.poliName}.`,
                    );
                },
                onError: () => {
                    toast.error('Gagal memanggil pasien');
                },
                onFinish: () => setCallingId(null),
            },
        );
    };

    const columns: ColumnDef<VisitRow>[] = [
        {
            key: 'queueNumber',
            header: 'Antrean',
            render: (r) => <span className="font-bold text-[var(--color-primary)] tabular-nums">#{r.queueNumber}</span>,
        },
        {
            key: 'visitNumber',
            header: 'No. Kunjungan',
            render: (r) => <span className="font-mono text-xs">{r.visitNumber}</span>,
        },
        {
            key: 'patient',
            header: 'Pasien',
            render: (r) => (r.patient ? `${r.patient.name} (${r.patient.patientCode})` : '—'),
        },
        {
            key: 'poliName',
            header: 'Poli & Dokter',
            render: (r) => (
                <div className="text-xs">
                    <p className="font-medium text-[var(--color-text)]">{r.poliName}</p>
                    <p className="text-[var(--color-text-muted)]">{r.doctorName ?? 'Belum dipilih'}</p>
                </div>
            ),
        },
        { key: 'source', header: 'Sumber', render: (r) => <span className="capitalize">{r.source}</span> },
        {
            key: 'status',
            header: 'Status',
            render: (r) => <StatusBadge label={r.status} tone={statusTone(r.status)} />,
        },
        {
            key: 'actions',
            header: 'Aksi',
            render: (r) => (
                <div className="flex flex-wrap items-center gap-1.5">
                    {(r.status === 'waiting' || r.status === 'registered') && (
                        <Button
                            type="button"
                            size="sm"
                            loading={callingId === r.id}
                            onClick={() => handleCallPatient(r)}
                        >
                            Panggil Pasien
                        </Button>
                    )}
                    {r.status === 'in_examination' && permissions.includes('medical_records.view') && (
                        <Link
                            href={`/clinical/visits/${r.id}`}
                            className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-[var(--color-primary)] px-2.5 text-xs font-semibold text-[var(--color-primary)] hover:bg-[var(--color-primary-soft)]"
                        >
                            Periksa →
                        </Link>
                    )}
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="Pendaftaran & Antrean — Rahmie Clinic" />

            <PageHeader
                title="Pendaftaran & Antrean"
                description={`Registrasi pasien, jadwal dokter fleksibel, pemanggilan antrean, dan Monitor TV — ${branchName}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2 xl:flex-nowrap">
                        <PermissionGate permission="visits.create">
                            <Button
                                variant="secondary"
                                className="whitespace-nowrap"
                                onClick={() => setOpenModal('duty')}
                            >
                                <Icon name="stethoscope" size={16} />
                                <span>Dokter Jaga</span>
                            </Button>
                            <Button className="whitespace-nowrap" onClick={() => setOpenModal('visit')}>
                                <Icon name="plus" size={18} />
                                <span>Daftar Kunjungan</span>
                            </Button>
                        </PermissionGate>
                    </div>
                }
            />

            <section className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <StatCard
                    label="Pasien Menunggu"
                    value={formatNumber(queueSummary.waiting)}
                    periodLabel="Antrean aktif hari ini"
                    icon="users"
                    tone="info"
                />
                <StatCard
                    label="Sedang Diperiksa"
                    value={formatNumber(queueSummary.inExamination)}
                    periodLabel="Dipanggil / di ruang poli"
                    icon="stethoscope"
                    tone="warning"
                />
                <StatCard
                    label="Selesai Layanan"
                    value={formatNumber(queueSummary.completed)}
                    periodLabel="Hari ini"
                    icon="check-circle"
                    tone="primary"
                />
                <StatCard
                    label="Dokter Aktif"
                    value={formatNumber(queueSummary.activeDoctors)}
                    periodLabel="Rutin + Ad-Hoc cabang ini"
                    icon="calendar"
                    tone="treatment"
                />
            </section>

            {activeDoctors.length > 0 && (
                <Card className="mb-5">
                    <CardHeader>
                        <CardTitle>Dokter Aktif Cabang Ini Hari Ini</CardTitle>
                    </CardHeader>
                    <div className="flex flex-wrap gap-2">
                        {activeDoctors.map((doc) => (
                            <div
                                key={`${doc.id}-${doc.poliName}`}
                                className="flex items-center gap-2 rounded-lg border border-[var(--color-border)] bg-[var(--color-surface-muted)]/60 px-3 py-2 text-xs"
                            >
                                <Icon name="stethoscope" size={14} className="text-[var(--color-primary)]" />
                                <span className="font-semibold text-[var(--color-text)]">{doc.name}</span>
                                <span className="text-[var(--color-text-muted)]">· {doc.poliName}</span>
                                <span className="rounded bg-[var(--color-primary-soft)] px-1.5 py-0.5 text-[10px] font-semibold uppercase text-[var(--color-primary)]">
                                    {doc.scheduleType === 'ad_hoc' ? 'Ad-Hoc' : doc.timeRange}
                                </span>
                            </div>
                        ))}
                    </div>
                </Card>
            )}

            {/* Filter Bar Khusus Antrean Pendaftaran */}
            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Antrean / Pasien"
                    value={search}
                    onChange={setSearch}
                    placeholder="Ketik nomor kunjungan, nama, atau ID PL..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_queue_status"
                    label="Status Antrean"
                    value={statusFilter}
                    onChange={(v) => {
                        setStatusFilter(v);
                        applyFilter(search, v);
                    }}
                    options={QUEUE_STATUS_FILTER}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<VisitRow>
                caption="Daftar kunjungan dan antrean poli"
                columns={columns}
                rows={visits}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada pendaftaran kunjungan"
                emptyDescription="Klik 'Daftar Kunjungan' untuk mendaftarkan pasien pertama hari ini."
            />

            {/* Modal: Tambah Dokter Jaga Ad-Hoc */}
            <Modal
                open={openModal === 'duty'}
                onClose={() => setOpenModal(null)}
                title="Tambah Dokter Jaga Hari Ini (Ad-Hoc)"
                description="Aktifkan dokter lintas cabang untuk hari ini tanpa mengubah Master Jadwal Dokter mingguan."
                size="md"
            >
                <form onSubmit={handleDutySubmit} className="grid grid-cols-1 gap-4">
                    <SelectSearch
                        id="duty_doctor_id"
                        label="Pilih Dokter"
                        value={dutyForm.data.doctor_id}
                        onChange={(v) => dutyForm.setData('doctor_id', v)}
                        options={allDoctorOptions}
                        required
                        error={dutyForm.errors.doctor_id}
                        searchPlaceholder="Cari nama dokter..."
                    />
                    <SelectSearch
                        id="duty_poli_name"
                        label="Poli / Ruangan Praktik"
                        value={dutyForm.data.poli_name}
                        onChange={(v) => dutyForm.setData('poli_name', v)}
                        options={POLI_OPTIONS}
                        required
                        error={dutyForm.errors.poli_name}
                    />
                    <FormActions
                        submitLabel="Aktifkan Sesi Hari Ini"
                        submitting={dutyForm.processing}
                        onCancel={() => setOpenModal(null)}
                    />
                </form>
            </Modal>

            {/* Modal: Registrasi Kunjungan Pasien */}
            <Modal
                open={openModal === 'visit'}
                onClose={() => setOpenModal(null)}
                title="Registrasi Kunjungan Pasien"
                description="Daftarkan pasien langsung ke antrean poli cabang aktif."
                size="lg"
            >
                <form onSubmit={handleVisitSubmit} className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    <SelectSearch
                        id="visit_patient_id"
                        label="Pilih Pasien Terdaftar (Opsional)"
                        value={visitForm.data.patient_id}
                        onChange={(v) => visitForm.setData('patient_id', v)}
                        options={patientOptions}
                        emptyOptionLabel="— Pasien Baru —"
                        error={visitForm.errors.patient_id}
                        searchPlaceholder="Cari nama atau kode PL..."
                        createHref="/patients"
                        createLabel="Tambah Pasien Baru"
                    />

                    <SelectSearch
                        id="visit_poli_name"
                        label="Poli / Ruangan"
                        value={visitForm.data.poli_name}
                        onChange={(v) => visitForm.setData('poli_name', v)}
                        options={POLI_OPTIONS}
                        required
                        error={visitForm.errors.poli_name}
                    />

                    {!visitForm.data.patient_id && (
                        <>
                            <TextField
                                name="new_patient_name"
                                label="Nama Pasien Baru"
                                value={visitForm.data.new_patient_name}
                                onChange={(v) => visitForm.setData('new_patient_name', v)}
                                placeholder="Nama lengkap pasien"
                                required
                                error={visitForm.errors.new_patient_name}
                            />
                            <TextField
                                name="new_patient_phone"
                                label="No. HP Pasien"
                                type="tel"
                                value={visitForm.data.new_patient_phone}
                                onChange={(v) => visitForm.setData('new_patient_phone', v)}
                                placeholder="0812..."
                                error={visitForm.errors.new_patient_phone}
                            />
                        </>
                    )}

                    <SelectSearch
                        id="visit_consultant_id"
                        label="Dokter / Pelaksana Aktif"
                        value={visitForm.data.consultant_id}
                        onChange={(v) => visitForm.setData('consultant_id', v)}
                        options={activeDoctorOptions}
                        emptyOptionLabel="— Pilih Dokter —"
                        error={visitForm.errors.consultant_id}
                        searchPlaceholder="Cari dokter..."
                    />

                    <SelectSearch
                        id="visit_purpose"
                        label="Jenis Layanan"
                        value={visitForm.data.purpose}
                        onChange={(v) => visitForm.setData('purpose', v)}
                        options={PURPOSE_OPTIONS}
                        error={visitForm.errors.purpose}
                    />

                    <SelectSearch
                        id="visit_source"
                        label="Sumber Kunjungan"
                        value={visitForm.data.source}
                        onChange={(v) => visitForm.setData('source', v)}
                        options={VISIT_SOURCE_OPTIONS}
                        error={visitForm.errors.source}
                    />

                    <div className="md:col-span-2">
                        <FormActions
                            submitLabel="Daftarkan Kunjungan"
                            submitting={visitForm.processing}
                            onCancel={() => setOpenModal(null)}
                        />
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
