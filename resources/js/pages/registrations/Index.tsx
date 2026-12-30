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
import { formatNumber, formatRupiah } from '@/lib/formatters';
import { formatValidationErrorSummary } from '@/lib/validation-id';
import type { SharedProps } from '@/types';

interface VisitRow {
    id: string;
    visitNumber: string;
    queueCode: string;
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

interface PatientDepositOption {
    id: string;
    patientId: string;
    label: string;
    serviceType: string;
    balance: number;
    remainingQty: number;
}

interface RegistrationsProps {
    visits: VisitRow[];
    patients: PatientOption[];
    patientDeposits?: PatientDepositOption[];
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

const VISIT_STATUS_LABELS: Record<string, string> = {
    registered: 'Terdaftar',
    waiting: 'Menunggu',
    in_examination: 'Sedang diperiksa',
    examined: 'Selesai diperiksa',
    in_treatment: 'Dalam perawatan',
    completed: 'Selesai',
    cancelled: 'Dibatalkan',
};

const VISIT_SOURCE_LABELS: Record<string, string> = {
    offline: 'Datang langsung',
    online: 'Booking online',
    booking: 'Booking terjadwal',
};

const QUEUE_STATUS_FILTER: SelectSearchOption[] = [
    { value: 'all', label: 'Semua status' },
    ...Object.entries(VISIT_STATUS_LABELS).map(([value, label]) => ({ value, label })),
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
    patientDeposits = [],
    activeDoctors,
    allDoctors,
    queueSummary,
    branchName,
    filters,
}: RegistrationsProps) {
    const { auth } = usePage<SharedProps>().props;
    const permissions = auth?.permissions ?? [];

    const [openModal, setOpenModal] = useState<'visit' | 'duty' | null>(null);
    const [wizardStep, setWizardStep] = useState<1 | 2>(1);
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
        planned_deposits: [] as { deposit_id: string; qty: number }[],
        chief_complaint: '',
        medical_history: '',
        subjective: '',
        blood_pressure: '',
        heart_rate: '',
        temperature_c: '',
        weight_kg: '',
        height_cm: '',
        objective: '',
        icd10_code: '',
        assessment_diagnosis: '',
        plan: '',
        clinical_notes: '',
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

    const submitVisit = () => {
        visitForm.post('/registrations', {
            onSuccess: () => {
                visitForm.reset();
                setWizardStep(1);
                setOpenModal(null);
                toast.success('Kunjungan terdaftar', 'Pasien berhasil masuk ke antrean poli.');
            },
            onError: (errors) => {
                const step1Keys = [
                    'patient_id',
                    'new_patient_name',
                    'new_patient_phone',
                    'poli_name',
                    'consultant_id',
                    'purpose',
                    'source',
                ];
                const step2Keys = [
                    'chief_complaint',
                    'medical_history',
                    'subjective',
                    'blood_pressure',
                    'heart_rate',
                    'temperature_c',
                    'weight_kg',
                    'height_cm',
                    'objective',
                    'icd10_code',
                    'assessment_diagnosis',
                    'plan',
                    'clinical_notes',
                ];
                const errKeys = Object.keys(errors);
                if (errKeys.some((k) => step1Keys.includes(k))) {
                    setWizardStep(1);
                } else if (errKeys.some((k) => step2Keys.includes(k))) {
                    setWizardStep(2);
                }
                toast.error('Gagal mendaftarkan kunjungan', formatValidationErrorSummary(errors));
            },
        });
    };

    const handleVisitSubmit = (e: FormEvent) => {
        e.preventDefault();
        submitVisit();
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
                        `Memanggil antrean ${visit.queueCode}`,
                        `${visit.patient?.name ?? 'Pasien'} diarahkan ke ${visit.poliName}.`,
                    );
                },
                onError: () => {
                    toast.error('Gagal memanggil pasien');
                },
                onHttpException: () => {
                    toast.error('Panggilan gagal', 'Muat ulang daftar dan periksa status antrean.');
                    return false;
                },
                onFinish: () => setCallingId(null),
            },
        );
    };

    const depositsByPatient = useMemo(() => {
        const map = new Map<string, PatientDepositOption[]>();
        for (const dep of patientDeposits) {
            const list = map.get(dep.patientId) ?? [];
            list.push(dep);
            map.set(dep.patientId, list);
        }
        return map;
    }, [patientDeposits]);

    const selectedPatientDeposits = useMemo(
        () => (visitForm.data.patient_id ? (depositsByPatient.get(visitForm.data.patient_id) ?? []) : []),
        [depositsByPatient, visitForm.data.patient_id],
    );

    const queueCode = (row: VisitRow) => (
        <span className="font-mono font-bold wrap-anywhere text-[var(--color-primary)]">{row.queueCode}</span>
    );

    const patientDetails = ({ patient }: VisitRow) => {
        const deps = patient ? (depositsByPatient.get(patient.id) ?? []) : [];
        return patient ? (
            <div className="grid gap-1">
                <span className="font-semibold wrap-anywhere">{patient.name}</span>
                <span className="font-mono text-xs font-semibold whitespace-nowrap text-[var(--color-primary)]">
                    <span className="sr-only">ID pasien </span>
                    {patient.patientCode}
                </span>
                {deps.length > 0 && (
                    <span className="inline-flex w-fit items-center rounded bg-teal-50 px-1.5 py-0.5 text-[11px] font-medium text-teal-800">
                        Deposit:{' '}
                        {deps
                            .map((d) => (d.remainingQty > 0 ? `${d.label} (${d.remainingQty} sesi)` : d.label))
                            .join(', ')}
                    </span>
                )}
            </div>
        ) : (
            '—'
        );
    };

    const visitDetails = (row: VisitRow) => (
        <div className="grid gap-1">
            <span className="max-w-[34ch] font-mono text-xs wrap-anywhere">{row.visitNumber}</span>
            <span className="text-xs text-[var(--color-text-muted)]">
                {VISIT_SOURCE_LABELS[row.source] ?? (row.source || '—')}
            </span>
        </div>
    );

    const serviceDetails = (row: VisitRow) => (
        <div className="grid gap-1 wrap-anywhere">
            <span className="font-medium">{row.poliName}</span>
            <span className="text-xs text-[var(--color-text-muted)]">{row.doctorName ?? 'Dokter belum dipilih'}</span>
        </div>
    );

    const visitStatus = (row: VisitRow) => (
        <StatusBadge
            label={VISIT_STATUS_LABELS[row.status] ?? row.status.replaceAll('_', ' ')}
            tone={statusTone(row.status)}
        />
    );

    const visitActions = (row: VisitRow) => (
        <div className="flex flex-wrap items-center gap-1.5">
            {['waiting', 'registered', 'in_examination'].includes(row.status) && (
                <Button
                    type="button"
                    size="sm"
                    className="whitespace-nowrap"
                    loading={callingId === row.id}
                    disabled={callingId !== null}
                    onClick={() => handleCallPatient(row)}
                >
                    {row.status === 'in_examination' ? 'Panggil ulang' : 'Panggil pasien'}
                </Button>
            )}
            {row.status === 'in_examination' && permissions.includes('medical_records.view') && (
                <Link
                    href={`/clinical/visits/${row.id}`}
                    className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-[var(--color-primary)] px-2.5 text-xs font-semibold whitespace-nowrap text-[var(--color-primary)] hover:bg-[var(--color-primary-soft)]"
                >
                    Periksa →
                </Link>
            )}
        </div>
    );

    const columns: ColumnDef<VisitRow>[] = [
        { key: 'queueCode', header: 'Antrean', render: queueCode },
        { key: 'patient', header: 'Pasien', render: patientDetails },
        { key: 'visitNumber', header: 'Kunjungan', render: visitDetails },
        { key: 'poliName', header: 'Poli & Dokter', render: serviceDetails },
        { key: 'status', header: 'Status', render: visitStatus },
        { key: 'actions', header: 'Aksi', render: visitActions },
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
                mobileRenderer={(row) => (
                    <div className="grid gap-3 text-sm">
                        <div className="flex items-start justify-between gap-3">
                            <span className="text-base">
                                <span className="sr-only">Antrean </span>
                                {queueCode(row)}
                            </span>
                            {visitStatus(row)}
                        </div>
                        {patientDetails(row)}
                        <dl className="grid grid-cols-2 gap-3">
                            <div className="min-w-0">
                                <dt className="mb-1 text-xs font-medium text-[var(--color-text-muted)]">Kunjungan</dt>
                                <dd>{visitDetails(row)}</dd>
                            </div>
                            <div className="min-w-0">
                                <dt className="mb-1 text-xs font-medium text-[var(--color-text-muted)]">
                                    Poli &amp; dokter
                                </dt>
                                <dd>{serviceDetails(row)}</dd>
                            </div>
                        </dl>
                        {visitActions(row)}
                    </div>
                )}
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

            {/* Modal: Registrasi Kunjungan Pasien (Fullpage Wizard) */}
            <Modal
                open={openModal === 'visit'}
                onClose={() => {
                    setWizardStep(1);
                    setOpenModal(null);
                }}
                title="Registrasi Kunjungan Pasien"
                description="Daftarkan pasien langsung ke antrean poli cabang aktif dan isi SOAP/Vital awal bila diperlukan."
                size="full"
                footer={
                    wizardStep === 1 ? (
                        <div className="flex w-full flex-wrap items-center justify-between gap-3">
                            <Button
                                type="button"
                                variant="outline"
                                onClick={() => {
                                    setWizardStep(1);
                                    setOpenModal(null);
                                }}
                            >
                                Batal
                            </Button>
                            <div className="flex flex-wrap items-center gap-2.5">
                                <Button
                                    key="quick-submit-step-1"
                                    type="button"
                                    variant="secondary"
                                    disabled={visitForm.processing}
                                    onClick={submitVisit}
                                >
                                    {visitForm.processing ? 'Menyimpan...' : 'Langsung Daftarkan'}
                                </Button>
                                <Button
                                    key="next-to-step-2"
                                    type="button"
                                    variant="primary"
                                    onClick={() => {
                                        if (!visitForm.data.patient_id && !visitForm.data.new_patient_name.trim()) {
                                            toast.error(
                                                'Data pasien belum lengkap',
                                                'Pilih pasien terdaftar atau isi nama pasien baru.',
                                            );
                                            return;
                                        }
                                        setWizardStep(2);
                                    }}
                                >
                                    Lanjut: Isi SOAP &amp; Vital →
                                </Button>
                            </div>
                        </div>
                    ) : (
                        <div className="flex w-full flex-wrap items-center justify-between gap-3">
                            <Button
                                key="back-to-step-1"
                                type="button"
                                variant="outline"
                                onClick={() => setWizardStep(1)}
                            >
                                ← Kembali ke Langkah 1
                            </Button>
                            <div className="flex items-center gap-2.5">
                                <Button
                                    key="cancel-step-2"
                                    type="button"
                                    variant="outline"
                                    onClick={() => {
                                        setWizardStep(1);
                                        setOpenModal(null);
                                    }}
                                >
                                    Batal
                                </Button>
                                <Button
                                    key="submit-step-2"
                                    type="button"
                                    variant="primary"
                                    disabled={visitForm.processing}
                                    onClick={submitVisit}
                                >
                                    {visitForm.processing ? 'Menyimpan...' : 'Daftarkan Kunjungan'}
                                </Button>
                            </div>
                        </div>
                    )
                }
            >
                <div className="w-full max-w-full">
                    {/* Wizard Stepper */}
                    <div className="mb-6 grid w-full grid-cols-2 gap-3 rounded-xl border border-slate-200 bg-slate-50 p-2">
                        <button
                            type="button"
                            onClick={() => setWizardStep(1)}
                            className={`flex items-center gap-3 rounded-lg px-4 py-2.5 text-left transition ${
                                wizardStep === 1
                                    ? 'bg-white text-teal-900 shadow-sm ring-1 ring-teal-500/30'
                                    : 'text-slate-600 hover:bg-white/60'
                            }`}
                        >
                            <span
                                className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs font-bold ${
                                    wizardStep === 1 ? 'bg-teal-700 text-white' : 'bg-slate-200 text-slate-700'
                                }`}
                            >
                                1
                            </span>
                            <div className="min-w-0">
                                <div className="text-xs font-semibold">Langkah 1: Data Kunjungan &amp; Pasien</div>
                                <div className="truncate text-[11px] text-slate-500">
                                    Pilih pasien, poli, dokter &amp; sumber kedatangan
                                </div>
                            </div>
                        </button>
                        <button
                            type="button"
                            onClick={() => {
                                if (!visitForm.data.patient_id && !visitForm.data.new_patient_name.trim()) {
                                    toast.error(
                                        'Data pasien belum lengkap',
                                        'Pilih pasien terdaftar atau isi nama pasien baru.',
                                    );
                                    return;
                                }
                                setWizardStep(2);
                            }}
                            className={`flex items-center gap-3 rounded-lg px-4 py-2.5 text-left transition ${
                                wizardStep === 2
                                    ? 'bg-white text-teal-900 shadow-sm ring-1 ring-teal-500/30'
                                    : 'text-slate-600 hover:bg-white/60'
                            }`}
                        >
                            <span
                                className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs font-bold ${
                                    wizardStep === 2 ? 'bg-teal-700 text-white' : 'bg-slate-200 text-slate-700'
                                }`}
                            >
                                2
                            </span>
                            <div className="min-w-0">
                                <div className="text-xs font-semibold">
                                    Langkah 2: SOAP, Tanda Vital &amp; Diagnosa (Opsional)
                                </div>
                                <div className="truncate text-[11px] text-slate-500">
                                    Draft awal resepsionis, tetap dapat diubah dokter
                                </div>
                            </div>
                        </button>
                    </div>

                    <form
                        id="visit-registration-form"
                        onSubmit={handleVisitSubmit}
                        className="grid w-full max-w-full grid-cols-1 gap-4 md:grid-cols-2"
                    >
                        {Object.keys(visitForm.errors).length > 0 && (
                            <div className="md:col-span-2 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-800">
                                <div className="font-semibold">Mohon periksa isian berikut:</div>
                                <ul className="mt-1 list-disc pl-4">
                                    {Object.entries(visitForm.errors).map(([key, msg]) => (
                                        <li key={key}>{msg}</li>
                                    ))}
                                </ul>
                            </div>
                        )}
                        {wizardStep === 1 && (
                            <>
                                <SelectSearch
                                    id="visit_patient_id"
                                    label="Pilih Pasien Terdaftar (Opsional)"
                                    value={visitForm.data.patient_id}
                                    onChange={(v) => {
                                        visitForm.setData('patient_id', v);
                                        visitForm.setData('planned_deposits', []);
                                    }}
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

                                {selectedPatientDeposits.length > 0 && (
                                    <div className="md:col-span-2 rounded-lg border border-teal-200 bg-teal-50/70 px-3 py-2.5 text-xs text-teal-900">
                                        <div className="font-semibold">
                                            Pasien memiliki {selectedPatientDeposits.length} deposit aktif — pilih yang
                                            akan dipakai pada kunjungan ini (opsional):
                                        </div>
                                        <div className="mt-2 flex flex-wrap gap-2">
                                            {selectedPatientDeposits.map((dep) => {
                                                const selectedItem = visitForm.data.planned_deposits.find(
                                                    (item) => item.deposit_id === dep.id,
                                                );
                                                const checked = Boolean(selectedItem);
                                                return (
                                                    <div
                                                        key={dep.id}
                                                        className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-[11px] transition ${
                                                            checked
                                                                ? 'border-teal-600 bg-teal-600 text-white'
                                                                : 'border-teal-200 bg-white text-teal-900 hover:border-teal-400'
                                                        }`}
                                                    >
                                                        <label className="inline-flex cursor-pointer items-center gap-1.5">
                                                            <input
                                                                type="checkbox"
                                                                checked={checked}
                                                                onChange={(e) => {
                                                                    const next = e.target.checked
                                                                        ? [
                                                                              ...visitForm.data.planned_deposits,
                                                                              { deposit_id: dep.id, qty: 1 },
                                                                          ]
                                                                        : visitForm.data.planned_deposits.filter(
                                                                              (item) => item.deposit_id !== dep.id,
                                                                          );
                                                                    visitForm.setData('planned_deposits', next);
                                                                }}
                                                                className="sr-only"
                                                            />
                                                            <span className="font-semibold">{dep.label}</span>
                                                            {dep.remainingQty > 0 && (
                                                                <span
                                                                    className={`rounded px-1 font-medium ${
                                                                        checked
                                                                            ? 'bg-teal-700 text-white'
                                                                            : 'bg-teal-100 text-teal-800'
                                                                    }`}
                                                                >
                                                                    Sisa {dep.remainingQty} sesi
                                                                </span>
                                                            )}
                                                            <span
                                                                className={`font-mono ${checked ? 'text-teal-100' : 'text-slate-600'}`}
                                                            >
                                                                {formatRupiah(dep.balance)}
                                                            </span>
                                                        </label>
                                                        {checked && (
                                                            <label className="ml-1 inline-flex items-center gap-1 border-l border-teal-400/50 pl-1.5 text-[10px] font-medium text-teal-50">
                                                                Qty
                                                                <input
                                                                    type="number"
                                                                    min={1}
                                                                    max={
                                                                        dep.remainingQty > 0
                                                                            ? dep.remainingQty
                                                                            : undefined
                                                                    }
                                                                    value={selectedItem?.qty ?? 1}
                                                                    onChange={(e) => {
                                                                        const raw = Math.max(
                                                                            1,
                                                                            Number(e.target.value) || 1,
                                                                        );
                                                                        const clamped =
                                                                            dep.remainingQty > 0
                                                                                ? Math.min(dep.remainingQty, raw)
                                                                                : raw;
                                                                        visitForm.setData(
                                                                            'planned_deposits',
                                                                            visitForm.data.planned_deposits.map(
                                                                                (item) =>
                                                                                    item.deposit_id === dep.id
                                                                                        ? { ...item, qty: clamped }
                                                                                        : item,
                                                                            ),
                                                                        );
                                                                    }}
                                                                    className="h-5 w-12 rounded bg-white px-1 text-center text-[11px] font-semibold tabular-nums text-slate-900"
                                                                />
                                                            </label>
                                                        )}
                                                    </div>
                                                );
                                            })}
                                        </div>
                                    </div>
                                )}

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
                            </>
                        )}

                        {wizardStep === 2 && (
                            <>
                                <div className="md:col-span-2 rounded-xl border border-teal-200 bg-teal-50/70 px-4 py-2.5 text-xs text-teal-900">
                                    Isian di bawah ini bersifat <strong>opsional</strong> sebagai draft awal oleh
                                    resepsionis. Dokter tetap dapat melihat dan mengubah seluruh data SOAP, Tanda Vital,
                                    dan Diagnosa di halaman pemeriksaan.
                                </div>

                                <TextField
                                    name="chief_complaint"
                                    label="Keluhan Utama"
                                    value={visitForm.data.chief_complaint}
                                    onChange={(v) => visitForm.setData('chief_complaint', v)}
                                    placeholder="Contoh: Jerawat meradang di pipi sejak 2 minggu"
                                />
                                <TextField
                                    name="medical_history"
                                    label="Riwayat Penyakit / Alergi Awal"
                                    value={visitForm.data.medical_history}
                                    onChange={(v) => visitForm.setData('medical_history', v)}
                                    placeholder="Opsional"
                                />
                                <div className="md:col-span-2">
                                    <label
                                        htmlFor="reg_subjective"
                                        className="mb-1 block text-xs font-medium text-slate-700"
                                    >
                                        Anamnesis / Subjective (S)
                                    </label>
                                    <textarea
                                        id="reg_subjective"
                                        rows={3}
                                        value={visitForm.data.subjective}
                                        onChange={(e) => visitForm.setData('subjective', e.target.value)}
                                        placeholder="Riwayat keluhan, durasi, skincare yang sedang dipakai..."
                                        className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-white p-2.5 text-sm"
                                    />
                                </div>
                                <div className="md:col-span-2 grid grid-cols-2 gap-3 md:grid-cols-5">
                                    <TextField
                                        name="blood_pressure"
                                        label="Tekanan Darah"
                                        value={visitForm.data.blood_pressure}
                                        onChange={(v) => visitForm.setData('blood_pressure', v)}
                                        placeholder="120/80"
                                        error={visitForm.errors.blood_pressure}
                                    />
                                    <TextField
                                        name="heart_rate"
                                        label="Nadi (bpm)"
                                        value={visitForm.data.heart_rate}
                                        onChange={(v) => visitForm.setData('heart_rate', v)}
                                        placeholder="78"
                                        error={visitForm.errors.heart_rate}
                                    />
                                    <TextField
                                        name="temperature_c"
                                        label="Suhu (°C)"
                                        value={visitForm.data.temperature_c}
                                        onChange={(v) => visitForm.setData('temperature_c', v)}
                                        placeholder="36.5"
                                        error={visitForm.errors.temperature_c}
                                    />
                                    <TextField
                                        name="weight_kg"
                                        label="Berat (kg)"
                                        value={visitForm.data.weight_kg}
                                        onChange={(v) => visitForm.setData('weight_kg', v)}
                                        placeholder="55"
                                        error={visitForm.errors.weight_kg}
                                    />
                                    <TextField
                                        name="height_cm"
                                        label="Tinggi (cm)"
                                        value={visitForm.data.height_cm}
                                        onChange={(v) => visitForm.setData('height_cm', v)}
                                        placeholder="160"
                                        error={visitForm.errors.height_cm}
                                    />
                                </div>
                                <div className="md:col-span-2">
                                    <label
                                        htmlFor="reg_objective"
                                        className="mb-1 block text-xs font-medium text-slate-700"
                                    >
                                        Pemeriksaan Fisik / Objective (O)
                                    </label>
                                    <textarea
                                        id="reg_objective"
                                        rows={3}
                                        value={visitForm.data.objective}
                                        onChange={(e) => visitForm.setData('objective', e.target.value)}
                                        placeholder="Kondisi kulit / temuan objektif awal..."
                                        className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-white p-2.5 text-sm"
                                    />
                                </div>
                                <TextField
                                    name="icd10_code"
                                    label="Kode ICD-10 (Opsional)"
                                    value={visitForm.data.icd10_code}
                                    onChange={(v) => visitForm.setData('icd10_code', v)}
                                    placeholder="Mis. L70.0"
                                />
                                <TextField
                                    name="assessment_diagnosis"
                                    label="Diagnosa Awal (Assessment)"
                                    value={visitForm.data.assessment_diagnosis}
                                    onChange={(v) => visitForm.setData('assessment_diagnosis', v)}
                                    placeholder="Diagnosa awal..."
                                />
                                <TextField
                                    name="plan"
                                    label="Rencana Terapi / Plan"
                                    value={visitForm.data.plan}
                                    onChange={(v) => visitForm.setData('plan', v)}
                                    placeholder="Rencana tindakan / edukasi awal..."
                                />
                                <TextField
                                    name="clinical_notes"
                                    label="Catatan Tambahan"
                                    value={visitForm.data.clinical_notes}
                                    onChange={(v) => visitForm.setData('clinical_notes', v)}
                                    placeholder="Catatan internal..."
                                />
                            </>
                        )}
                    </form>
                </div>
            </Modal>
        </AppShell>
    );
}
