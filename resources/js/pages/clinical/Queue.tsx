import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { formatDateId } from '@/lib/formatters';

type MainTab = 'queue' | 'history';
type HistoryCategory = 'records' | 'patients' | 'prescriptions' | 'followups';

interface QueueVisit {
    id: string;
    queue_code: string;
    visit_number: string;
    destination: string;
    status: string;
    patient: { name: string; patient_code: string } | null;
}

interface ClinicalHistoryItem {
    id: string;
    visitId: string;
    visitNumber: string;
    patientName: string;
    patientCode: string;
    doctorName: string;
    icd10Code: string | null;
    assessmentDiagnosis: string | null;
    status: string;
    photoCount: number;
    createdAt: string;
}

interface ClinicalPatientItem {
    id: string;
    patientCode: string;
    name: string;
    gender: string | null;
    phone: string | null;
    totalVisits: number;
    recordCount: number;
    latestVisitId: string | null;
    lastVisitAt: string | null;
}

interface ClinicalPrescriptionHistoryItem {
    id: string;
    visitId: string;
    prescriptionNumber: string;
    patientName: string;
    patientCode: string;
    doctorName: string;
    itemsSummary: string;
    status: string;
    submittedAt: string;
}

interface ClinicalFollowUpItem {
    id: string;
    visitId: string;
    patientName: string;
    patientCode: string;
    phone: string | null;
    doctorName: string;
    icd10Code: string | null;
    assessmentDiagnosis: string | null;
    followUpDate: string;
}

function normalizeMainTab(t?: string): MainTab {
    if (t === 'history' || t === 'patients' || t === 'prescriptions' || t === 'followups') {
        return 'history';
    }
    return 'queue';
}

function normalizeHistoryCategory(t?: string): HistoryCategory {
    if (t === 'patients' || t === 'prescriptions' || t === 'followups') {
        return t;
    }
    return 'records';
}

function toIsoDateOnly(value?: string | null): string {
    if (!value) return '';
    return value.slice(0, 10);
}

export default function ClinicalQueue({
    queue,
    history = [],
    patients = [],
    prescriptions = [],
    followups = [],
    tab = 'queue',
    search = '',
    patientFilter: initialPatientFilter = '',
}: {
    queue: QueueVisit[];
    history?: ClinicalHistoryItem[];
    patients?: ClinicalPatientItem[];
    prescriptions?: ClinicalPrescriptionHistoryItem[];
    followups?: ClinicalFollowUpItem[];
    tab?: string;
    search?: string;
    patientFilter?: string;
}) {
    const [activeTab, setActiveTab] = useState<MainTab>(normalizeMainTab(tab));
    const [historyCategory, setHistoryCategory] = useState<HistoryCategory>(normalizeHistoryCategory(tab));
    const [q, setQ] = useState(search);
    const [patientFilter, setPatientFilter] = useState(initialPatientFilter);
    const [doctorFilter, setDoctorFilter] = useState('');
    const [statusFilter, setStatusFilter] = useState('');
    const [dateFrom, setDateFrom] = useState('');
    const [dateTo, setDateTo] = useState('');
    const [callingVisit, setCallingVisit] = useState<string | null>(null);

    useEffect(() => {
        setActiveTab(normalizeMainTab(tab));
        if (tab === 'patients' || tab === 'prescriptions' || tab === 'followups' || tab === 'history') {
            setHistoryCategory(normalizeHistoryCategory(tab));
        }
    }, [tab]);

    useEffect(() => {
        setQ(search);
    }, [search]);

    useEffect(() => {
        if (initialPatientFilter !== undefined) {
            setPatientFilter(initialPatientFilter);
        }
    }, [initialPatientFilter]);

    const patientOptions = useMemo(() => {
        const seen = new Map<string, string>();
        for (const p of patients) {
            seen.set(p.patientCode, `${p.name} (${p.patientCode})`);
        }
        for (const h of history) {
            if (!seen.has(h.patientCode)) seen.set(h.patientCode, `${h.patientName} (${h.patientCode})`);
        }
        for (const rx of prescriptions) {
            if (!seen.has(rx.patientCode)) seen.set(rx.patientCode, `${rx.patientName} (${rx.patientCode})`);
        }
        for (const f of followups) {
            if (!seen.has(f.patientCode)) seen.set(f.patientCode, `${f.patientName} (${f.patientCode})`);
        }
        return Array.from(seen.entries())
            .map(([value, label]) => ({ value, label }))
            .sort((a, b) => a.label.localeCompare(b.label));
    }, [patients, history, prescriptions, followups]);

    const doctorOptions = useMemo(() => {
        const set = new Set<string>();
        for (const h of history) if (h.doctorName) set.add(h.doctorName);
        for (const rx of prescriptions) if (rx.doctorName) set.add(rx.doctorName);
        for (const f of followups) if (f.doctorName) set.add(f.doctorName);
        return Array.from(set)
            .sort((a, b) => a.localeCompare(b))
            .map((name) => ({ value: name, label: name }));
    }, [history, prescriptions, followups]);

    const matchesDateRange = (rawDate?: string | null) => {
        const d = toIsoDateOnly(rawDate);
        if (!d) return !dateFrom && !dateTo;
        if (dateFrom && d < dateFrom) return false;
        if (dateTo && d > dateTo) return false;
        return true;
    };

    const qLower = q.trim().toLowerCase();

    const filteredHistory = useMemo(() => {
        return history.filter((item) => {
            if (patientFilter && item.patientCode !== patientFilter) return false;
            if (doctorFilter && item.doctorName !== doctorFilter) return false;
            if (!matchesDateRange(item.createdAt)) return false;
            if (statusFilter === 'draft' && item.status !== 'draft') return false;
            if (statusFilter === 'finalized' && item.status !== 'finalized') return false;
            if (statusFilter === 'with_photos' && item.photoCount <= 0) return false;
            if (qLower) {
                const hay = [
                    item.patientName,
                    item.patientCode,
                    item.visitNumber,
                    item.doctorName,
                    item.icd10Code ?? '',
                    item.assessmentDiagnosis ?? '',
                ]
                    .join(' ')
                    .toLowerCase();
                if (!hay.includes(qLower)) return false;
            }
            return true;
        });
    }, [history, patientFilter, doctorFilter, statusFilter, dateFrom, dateTo, qLower]);

    const filteredPatients = useMemo(() => {
        return patients.filter((item) => {
            if (patientFilter && item.patientCode !== patientFilter) return false;
            if (!matchesDateRange(item.lastVisitAt)) return false;
            if (statusFilter === 'has_records' && item.recordCount <= 0) return false;
            if (statusFilter === 'no_records' && item.recordCount > 0) return false;
            if (qLower) {
                const hay = [item.name, item.patientCode, item.phone ?? ''].join(' ').toLowerCase();
                if (!hay.includes(qLower)) return false;
            }
            return true;
        });
    }, [patients, patientFilter, statusFilter, dateFrom, dateTo, qLower]);

    const filteredPrescriptions = useMemo(() => {
        return prescriptions.filter((item) => {
            if (patientFilter && item.patientCode !== patientFilter) return false;
            if (doctorFilter && item.doctorName !== doctorFilter) return false;
            if (!matchesDateRange(item.submittedAt)) return false;
            if (statusFilter && item.status !== statusFilter) return false;
            if (qLower) {
                const hay = [
                    item.prescriptionNumber,
                    item.patientName,
                    item.patientCode,
                    item.doctorName,
                    item.itemsSummary,
                ]
                    .join(' ')
                    .toLowerCase();
                if (!hay.includes(qLower)) return false;
            }
            return true;
        });
    }, [prescriptions, patientFilter, doctorFilter, statusFilter, dateFrom, dateTo, qLower]);

    const filteredFollowups = useMemo(() => {
        const today = new Date().toISOString().slice(0, 10);
        return followups.filter((item) => {
            if (patientFilter && item.patientCode !== patientFilter) return false;
            if (doctorFilter && item.doctorName !== doctorFilter) return false;
            if (!matchesDateRange(item.followUpDate)) return false;
            const d = toIsoDateOnly(item.followUpDate);
            if (statusFilter === 'today' && d !== today) return false;
            if (statusFilter === 'upcoming' && d <= today) return false;
            if (statusFilter === 'overdue' && d >= today) return false;
            if (qLower) {
                const hay = [
                    item.patientName,
                    item.patientCode,
                    item.phone ?? '',
                    item.doctorName,
                    item.icd10Code ?? '',
                    item.assessmentDiagnosis ?? '',
                ]
                    .join(' ')
                    .toLowerCase();
                if (!hay.includes(qLower)) return false;
            }
            return true;
        });
    }, [followups, patientFilter, doctorFilter, statusFilter, dateFrom, dateTo, qLower]);

    const statusOptions = useMemo(() => {
        if (historyCategory === 'records') {
            return [
                { value: 'finalized', label: 'Final' },
                { value: 'draft', label: 'Draft' },
                { value: 'with_photos', label: 'Ada Foto Before–After' },
            ];
        }
        if (historyCategory === 'patients') {
            return [
                { value: 'has_records', label: 'Sudah Ada Rekam Medis' },
                { value: 'no_records', label: 'Belum Ada Rekam Medis' },
            ];
        }
        if (historyCategory === 'prescriptions') {
            return [
                { value: 'submitted', label: 'Menunggu Verifikasi (Submitted)' },
                { value: 'verified', label: 'Terverifikasi (Verified)' },
                { value: 'dispensed', label: 'Sudah Diserahkan (Dispensed)' },
                { value: 'draft', label: 'Draft' },
                { value: 'cancelled', label: 'Dibatalkan' },
            ];
        }
        return [
            { value: 'today', label: 'Jadwal Hari Ini' },
            { value: 'upcoming', label: 'Jadwal Mendatang' },
            { value: 'overdue', label: 'Lewat Jadwal' },
        ];
    }, [historyCategory]);

    const hasActiveFilters = Boolean(q.trim() || patientFilter || doctorFilter || statusFilter || dateFrom || dateTo);

    const resetFilters = () => {
        setQ('');
        setPatientFilter('');
        setDoctorFilter('');
        setStatusFilter('');
        setDateFrom('');
        setDateTo('');
    };

    const queueColumns: ColumnDef<QueueVisit>[] = [
        {
            key: 'queue_code',
            header: 'Antrean',
            render: (r) => <span className="font-bold tabular-nums">{r.queue_code}</span>,
        },
        {
            key: 'visit_number',
            header: 'No. Kunjungan',
            render: (r) => <span className="font-mono text-xs">{r.visit_number}</span>,
        },
        {
            key: 'patient',
            header: 'Pasien',
            render: (r) =>
                r.patient ? (
                    <div>
                        <div className="font-medium text-slate-900">{r.patient.name}</div>
                        <div className="font-mono text-[11px] text-slate-500">{r.patient.patient_code}</div>
                    </div>
                ) : (
                    '—'
                ),
        },
        {
            key: 'poli',
            header: 'Poli / Tujuan',
            render: (r) => <span className="text-xs text-slate-600">{r.destination}</span>,
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status === 'in_examination' ? 'Dalam Pemeriksaan' : 'Menunggu'}
                    tone={r.status === 'in_examination' ? 'info' : 'warning'}
                />
            ),
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex flex-wrap justify-end gap-2">
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={callingVisit !== null}
                        onClick={() => {
                            setCallingVisit(r.id);
                            router.post(
                                `/registrations/${r.id}/call`,
                                {},
                                {
                                    preserveScroll: true,
                                    onSuccess: () => toast.success(`Memanggil antrean ${r.queue_code}`),
                                    onHttpException: () => {
                                        toast.error('Panggilan gagal', 'Muat ulang daftar dan periksa status antrean.');
                                        return false;
                                    },
                                    onFinish: () => setCallingVisit(null),
                                },
                            );
                        }}
                    >
                        {callingVisit === r.id
                            ? 'Memanggil…'
                            : r.status === 'in_examination'
                              ? 'Panggil ulang'
                              : 'Panggil'}
                    </Button>
                    {r.status === 'waiting' || r.status === 'registered' ? (
                        <Button
                            type="button"
                            size="sm"
                            disabled
                            title="Panggil pasien terlebih dahulu sebelum memeriksa"
                        >
                            Periksa
                        </Button>
                    ) : (
                        <Link
                            href={`/clinical/visits/${r.id}`}
                            className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] bg-[var(--color-primary)] px-3 text-xs font-medium text-white hover:bg-[var(--color-primary-hover)]"
                        >
                            Periksa
                        </Link>
                    )}
                </div>
            ),
        },
    ];

    const historyColumns: ColumnDef<ClinicalHistoryItem>[] = [
        {
            key: 'visitNumber',
            header: 'No. Kunjungan',
            render: (r) => <span className="font-mono text-xs">{r.visitNumber}</span>,
        },
        {
            key: 'patientName',
            header: 'Pasien',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.patientName}</div>
                    <div className="font-mono text-[11px] text-slate-500">{r.patientCode}</div>
                </div>
            ),
        },
        { key: 'doctorName', header: 'Dokter', render: (r) => r.doctorName },
        {
            key: 'diagnosis',
            header: 'Diagnosa / ICD-10',
            render: (r) => (
                <div className="max-w-xs text-xs">
                    {r.icd10Code && (
                        <span className="mr-1.5 rounded bg-teal-50 px-1.5 py-0.5 font-mono text-[11px] font-semibold text-teal-700">
                            {r.icd10Code}
                        </span>
                    )}
                    <span className="text-slate-700">{r.assessmentDiagnosis || '—'}</span>
                </div>
            ),
        },
        {
            key: 'photoCount',
            header: 'Before–After',
            render: (r) =>
                r.photoCount > 0 ? (
                    <span className="inline-flex items-center gap-1 rounded-full bg-emerald-50 px-2 py-0.5 text-xs font-medium text-emerald-700">
                        {r.photoCount} foto
                    </span>
                ) : (
                    <span className="text-xs text-slate-400">Belum ada</span>
                ),
        },
        {
            key: 'status',
            header: 'Status',
            render: (r) => (
                <StatusBadge
                    label={r.status === 'finalized' ? 'Final' : 'Draft'}
                    tone={r.status === 'finalized' ? 'success' : 'warning'}
                />
            ),
        },
        {
            key: 'createdAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.createdAt)}</span>,
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Link
                    href={`/clinical/visits/${r.visitId}`}
                    className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-slate-200 bg-white px-3 text-xs font-medium text-slate-700 hover:bg-slate-50"
                >
                    Lihat Detail
                </Link>
            ),
        },
    ];

    const patientColumns: ColumnDef<ClinicalPatientItem>[] = [
        {
            key: 'patientCode',
            header: 'No. RM',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.patientCode}</span>,
        },
        {
            key: 'name',
            header: 'Nama Pasien',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.name}</div>
                    <div className="text-[11px] text-slate-500">{r.phone || '—'}</div>
                </div>
            ),
        },
        {
            key: 'totalVisits',
            header: 'Kunjungan',
            render: (r) => <span className="text-xs font-medium text-slate-700">{r.totalVisits}x</span>,
        },
        {
            key: 'recordCount',
            header: 'Rekam Medis',
            render: (r) => (
                <span className="rounded-full bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-700">
                    {r.recordCount} catatan
                </span>
            ),
        },
        {
            key: 'lastVisitAt',
            header: 'Kunjungan Terakhir',
            render: (r) => (
                <span className="text-xs text-slate-500">{r.lastVisitAt ? formatDateId(r.lastVisitAt) : '—'}</span>
            ),
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    {r.latestVisitId && (
                        <Link
                            href={`/clinical/visits/${r.latestVisitId}`}
                            className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] bg-[var(--color-primary)] px-3 text-xs font-medium text-white hover:bg-[var(--color-primary-hover)]"
                        >
                            History Medis
                        </Link>
                    )}
                    <Link
                        href={`/patients/${r.id}`}
                        className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-slate-200 bg-white px-3 text-xs font-medium text-slate-700 hover:bg-slate-50"
                    >
                        Profil
                    </Link>
                </div>
            ),
        },
    ];

    const prescriptionColumns: ColumnDef<ClinicalPrescriptionHistoryItem>[] = [
        {
            key: 'prescriptionNumber',
            header: 'No. Resep',
            render: (r) => <span className="font-mono text-xs font-semibold">{r.prescriptionNumber}</span>,
        },
        {
            key: 'patientName',
            header: 'Pasien',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.patientName}</div>
                    <div className="font-mono text-[11px] text-slate-500">{r.patientCode}</div>
                </div>
            ),
        },
        { key: 'doctorName', header: 'Dokter', render: (r) => r.doctorName },
        {
            key: 'itemsSummary',
            header: 'Obat & Signa',
            render: (r) => <span className="line-clamp-2 max-w-md text-xs text-slate-700">{r.itemsSummary}</span>,
        },
        {
            key: 'status',
            header: 'Status Apotek',
            render: (r) => (
                <StatusBadge
                    label={r.status}
                    tone={r.status === 'dispensed' ? 'success' : r.status === 'cancelled' ? 'danger' : 'info'}
                />
            ),
        },
        {
            key: 'submittedAt',
            header: 'Tanggal',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.submittedAt)}</span>,
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Link
                    href={`/clinical/visits/${r.visitId}`}
                    className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-slate-200 bg-white px-3 text-xs font-medium text-slate-700 hover:bg-slate-50"
                >
                    Rekam Medis
                </Link>
            ),
        },
    ];

    const followupColumns: ColumnDef<ClinicalFollowUpItem>[] = [
        {
            key: 'followUpDate',
            header: 'Jadwal Kontrol',
            render: (r) => (
                <span className="rounded bg-amber-50 px-2 py-0.5 text-xs font-semibold text-amber-800">
                    {formatDateId(r.followUpDate)}
                </span>
            ),
        },
        {
            key: 'patientName',
            header: 'Pasien',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.patientName}</div>
                    <div className="font-mono text-[11px] text-slate-500">
                        {r.patientCode} {r.phone ? `· ${r.phone}` : ''}
                    </div>
                </div>
            ),
        },
        { key: 'doctorName', header: 'Dokter', render: (r) => r.doctorName },
        {
            key: 'diagnosis',
            header: 'Diagnosa Terakhir',
            render: (r) => (
                <span className="text-xs text-slate-700">
                    {r.icd10Code ? `[${r.icd10Code}] ` : ''}
                    {r.assessmentDiagnosis || '—'}
                </span>
            ),
        },
        {
            key: 'action',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <Link
                    href={`/clinical/visits/${r.visitId}`}
                    className="inline-flex min-h-9 items-center rounded-[var(--radius-control)] border border-slate-200 bg-white px-3 text-xs font-medium text-slate-700 hover:bg-slate-50"
                >
                    Lihat Rekam Medis
                </Link>
            ),
        },
    ];

    return (
        <AppShell>
            <Head
                title={
                    activeTab === 'queue'
                        ? 'Antrian Pemeriksaan Dokter — Rahmie Clinic'
                        : 'History Pasien & Rekam Medis — Rahmie Clinic'
                }
            />
            <PageHeader
                title={activeTab === 'queue' ? 'Antrian Pemeriksaan Dokter' : 'History Pasien'}
                description={
                    activeTab === 'queue'
                        ? 'Daftar pasien yang sedang menunggu atau menjalani pemeriksaan dokter di cabang aktif.'
                        : 'Pusat riwayat medis pasien terpadu: rekam medis, foto Before–After, history peresepan, dan jadwal kontrol ulang.'
                }
            />

            {activeTab === 'queue' && (
                <DataTable
                    caption="Antrian pasien dokter"
                    columns={queueColumns}
                    rows={queue}
                    getRowId={(r) => r.id}
                    emptyTitle="Antrian pemeriksaan kosong"
                    emptyDescription="Belum ada pasien menunggu pemeriksaan dokter di cabang ini."
                />
            )}

            {activeTab === 'history' && (
                <div className="space-y-4">
                    {/* Sub-kategori & Filter History Pasien */}
                    <div className="rounded-xl border border-slate-200 bg-white p-4 shadow-xs">
                        <div className="mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3">
                            <div className="flex flex-wrap gap-1.5">
                                {(
                                    [
                                        {
                                            key: 'records',
                                            label: `Rekam Medis & Foto (${filteredHistory.length})`,
                                        },
                                        {
                                            key: 'patients',
                                            label: `Daftar Pasien (${filteredPatients.length})`,
                                        },
                                        {
                                            key: 'prescriptions',
                                            label: `History Peresepan (${filteredPrescriptions.length})`,
                                        },
                                        {
                                            key: 'followups',
                                            label: `Jadwal Kontrol (${filteredFollowups.length})`,
                                        },
                                    ] as { key: HistoryCategory; label: string }[]
                                ).map((cat) => (
                                    <button
                                        key={cat.key}
                                        type="button"
                                        onClick={() => {
                                            setHistoryCategory(cat.key);
                                            setStatusFilter('');
                                        }}
                                        className={`rounded-lg px-3 py-1.5 text-xs font-semibold transition ${
                                            historyCategory === cat.key
                                                ? 'bg-teal-600 text-white shadow-xs'
                                                : 'bg-slate-50 text-slate-600 hover:bg-slate-100 hover:text-slate-900'
                                        }`}
                                    >
                                        {cat.label}
                                    </button>
                                ))}
                            </div>

                            {hasActiveFilters && (
                                <Button type="button" size="sm" variant="outline" onClick={resetFilters}>
                                    Reset Filter
                                </Button>
                            )}
                        </div>

                        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-12 lg:items-end">
                            <div className="lg:col-span-3">
                                <label className="mb-1 block text-xs font-medium text-slate-700">Cari Kata Kunci</label>
                                <form
                                    onSubmit={(e) => {
                                        e.preventDefault();
                                        router.get(
                                            '/clinical/history',
                                            {
                                                q: q.trim() || undefined,
                                                patient: patientFilter || undefined,
                                            },
                                            { preserveState: true, replace: true },
                                        );
                                    }}
                                    className="flex items-center gap-1.5"
                                >
                                    <Input
                                        type="text"
                                        value={q}
                                        onChange={(e) => setQ(e.target.value)}
                                        placeholder="Pasien, No. RM, ICD-10, obat..."
                                        className="min-h-9 text-xs"
                                    />
                                    <Button type="submit" variant="secondary" size="sm" title="Cari di server">
                                        <Icon name="search" size={14} />
                                    </Button>
                                </form>
                            </div>

                            <div className="lg:col-span-3">
                                <label className="mb-1 block text-xs font-medium text-slate-700">Filter Pasien</label>
                                <SelectSearch
                                    hideLabel
                                    compact
                                    value={patientFilter}
                                    onChange={setPatientFilter}
                                    emptyOptionLabel="Semua Pasien"
                                    searchPlaceholder="Cari nama / No. RM..."
                                    options={patientOptions}
                                />
                            </div>

                            {historyCategory !== 'patients' && (
                                <div className="lg:col-span-2">
                                    <label className="mb-1 block text-xs font-medium text-slate-700">
                                        Filter Dokter
                                    </label>
                                    <SelectSearch
                                        hideLabel
                                        compact
                                        value={doctorFilter}
                                        onChange={setDoctorFilter}
                                        emptyOptionLabel="Semua Dokter"
                                        searchPlaceholder="Cari dokter..."
                                        options={doctorOptions}
                                    />
                                </div>
                            )}

                            <div className={historyCategory === 'patients' ? 'lg:col-span-2' : 'lg:col-span-2'}>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Status / Jenis</label>
                                <SelectSearch
                                    hideLabel
                                    compact
                                    value={statusFilter}
                                    onChange={setStatusFilter}
                                    emptyOptionLabel="Semua Status"
                                    options={statusOptions}
                                />
                            </div>

                            <div className={historyCategory === 'patients' ? 'lg:col-span-2' : 'lg:col-span-1'}>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Dari Tgl</label>
                                <input
                                    type="date"
                                    value={dateFrom}
                                    onChange={(e) => setDateFrom(e.target.value)}
                                    className="min-h-9 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-white px-2 text-xs"
                                />
                            </div>

                            <div className={historyCategory === 'patients' ? 'lg:col-span-2' : 'lg:col-span-1'}>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Sampai Tgl</label>
                                <input
                                    type="date"
                                    value={dateTo}
                                    onChange={(e) => setDateTo(e.target.value)}
                                    className="min-h-9 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-white px-2 text-xs"
                                />
                            </div>
                        </div>
                    </div>

                    {historyCategory === 'records' && (
                        <DataTable
                            caption="Riwayat Rekam Medis & Foto Before-After"
                            columns={historyColumns}
                            rows={filteredHistory}
                            getRowId={(r) => r.id}
                            emptyTitle="Belum ada riwayat rekam medis"
                            emptyDescription="Sesuaikan filter atau periksa pasien dari Antrian Pemeriksaan."
                        />
                    )}

                    {historyCategory === 'patients' && (
                        <DataTable
                            caption="Daftar Pasien & History Rekam Medis"
                            columns={patientColumns}
                            rows={filteredPatients}
                            getRowId={(r) => r.id}
                            emptyTitle="Belum ada data pasien"
                            emptyDescription="Tidak ada pasien yang cocok dengan filter saat ini."
                        />
                    )}

                    {historyCategory === 'prescriptions' && (
                        <DataTable
                            caption="History Peresepan Dokter"
                            columns={prescriptionColumns}
                            rows={filteredPrescriptions}
                            getRowId={(r) => r.id}
                            emptyTitle="Belum ada history peresepan"
                            emptyDescription="Tidak ada resep yang cocok dengan filter saat ini."
                        />
                    )}

                    {historyCategory === 'followups' && (
                        <DataTable
                            caption="Jadwal Kontrol Ulang Pasien"
                            columns={followupColumns}
                            rows={filteredFollowups}
                            getRowId={(r) => r.id}
                            emptyTitle="Belum ada jadwal kontrol"
                            emptyDescription="Tidak ada jadwal kontrol ulang yang cocok dengan filter saat ini."
                        />
                    )}
                </div>
            )}
        </AppShell>
    );
}
