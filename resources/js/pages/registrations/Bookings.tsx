import { Head, Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';
import { StatCard } from '@/components/cards/stat-card';
import { toast } from '@/components/feedback/toast';
import { FormActions } from '@/components/forms/form-actions';
import { FormField } from '@/components/forms/form-field';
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
import { formatValidationErrorSummary } from '@/lib/validation-id';

interface BookingRow {
    id: string;
    patientId: string;
    patientName: string;
    patientCode: string;
    doctorName: string | null;
    purpose: string;
    source: string;
    scheduledAt: string;
    status: string;
    notes: string | null;
}

interface PatientOption {
    id: string;
    patient_code: string;
    name: string;
}

interface DoctorOption {
    id: string;
    name: string;
}

interface BookingsPageProps {
    bookings: BookingRow[];
    patients: PatientOption[];
    allDoctors: DoctorOption[];
    scheduledBookingsCount: number;
    branchName: string;
    filters: { search: string | null; status: string | null };
}

const PURPOSE_OPTIONS: SelectSearchOption[] = [
    { value: 'doctor', label: 'Konsultasi Dokter' },
    { value: 'treatment', label: 'Treatment / Facial' },
    { value: 'general', label: 'Layanan Umum' },
];

const BOOKING_SOURCE_OPTIONS: SelectSearchOption[] = [
    { value: 'online', label: 'WhatsApp / Online' },
    { value: 'offline', label: 'Resepsionis / Telepon' },
];

const STATUS_FILTER_OPTIONS: SelectSearchOption[] = [
    { value: 'all', label: 'Semua Status' },
    { value: 'scheduled', label: 'Terjadwal (Scheduled)' },
    { value: 'checked_in', label: 'Sudah Check-In' },
    { value: 'cancelled', label: 'Dibatalkan' },
];

function nowWibInput(): string {
    const parts = new Intl.DateTimeFormat('sv-SE', {
        timeZone: 'Asia/Jakarta',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        hour12: false,
    }).formatToParts(new Date());
    const get = (type: string) => parts.find((p) => p.type === type)?.value ?? '00';
    return `${get('year')}-${get('month')}-${get('day')}T${get('hour')}:${get('minute')}`;
}

function formatBookingWib(raw: string): string {
    const normalized = raw.includes('T') ? raw : raw.replace(' ', 'T');
    const parsed = new Date(normalized);
    if (Number.isNaN(parsed.getTime())) return raw.slice(0, 16).replace('T', ' ');
    return new Intl.DateTimeFormat('sv-SE', {
        timeZone: 'Asia/Jakarta',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        hour12: false,
    }).format(parsed);
}

export default function RegistrationsBookings({
    bookings,
    patients,
    allDoctors,
    scheduledBookingsCount,
    branchName,
    filters,
}: BookingsPageProps) {
    const [showCreateModal, setShowCreateModal] = useState(false);
    const [cancelTarget, setCancelTarget] = useState<BookingRow | null>(null);
    const [actionId, setActionId] = useState<string | null>(null);
    const [search, setSearch] = useState(filters.search ?? '');
    const [statusFilter, setStatusFilter] = useState(filters.status ?? 'all');

    const bookingForm = useForm({
        patient_id: '',
        new_patient_name: '',
        new_patient_phone: '',
        purpose: 'doctor',
        consultant_id: allDoctors[0]?.id ?? '',
        source: 'online',
        scheduled_at: nowWibInput(),
        notes: '',
    });

    const patientOptions: SelectSearchOption[] = useMemo(
        () => patients.map((p) => ({ value: p.id, label: `${p.patient_code} — ${p.name}` })),
        [patients],
    );

    const doctorOptions: SelectSearchOption[] = useMemo(
        () => allDoctors.map((d) => ({ value: d.id, label: d.name })),
        [allDoctors],
    );

    const applyFilter = (nextSearch: string, nextStatus: string) => {
        router.get(
            '/registrations/bookings',
            { search: nextSearch || undefined, status: nextStatus === 'all' ? undefined : nextStatus },
            { preserveState: true },
        );
    };

    const handleSearch = (e: FormEvent) => {
        e.preventDefault();
        applyFilter(search, statusFilter);
    };

    const handleBookingSubmit = (e: FormEvent) => {
        e.preventDefault();
        bookingForm.post('/registrations/bookings', {
            onSuccess: () => {
                bookingForm.reset();
                setShowCreateModal(false);
                toast.success('Booking tersimpan', 'Jadwal kedatangan pasien berhasil dicatat.');
            },
            onError: () => {
                toast.error('Gagal menyimpan booking', 'Periksa tanggal & data pasien.');
            },
        });
    };

    const handleCheckin = (booking: BookingRow) => {
        setActionId(booking.id);
        router.post(
            `/registrations/bookings/${booking.id}/check-in`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.success('Check-in berhasil', `${booking.patientName} masuk ke antrean poli.`);
                },
                onError: (errors) => {
                    toast.error('Gagal melakukan check-in booking', formatValidationErrorSummary(errors));
                },
                onFinish: () => setActionId(null),
            },
        );
    };

    const confirmCancel = () => {
        if (!cancelTarget) return;
        const target = cancelTarget;
        setActionId(target.id);
        router.post(
            `/registrations/bookings/${target.id}/cancel`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => {
                    setCancelTarget(null);
                    toast.warning('Booking dibatalkan', `Booking untuk ${target.patientName} telah dibatalkan.`);
                },
                onError: () => {
                    toast.error('Gagal membatalkan booking');
                },
                onFinish: () => setActionId(null),
            },
        );
    };

    const columns: ColumnDef<BookingRow>[] = [
        {
            key: 'scheduledAt',
            header: 'Jadwal',
            render: (b) => <span className="font-mono text-xs">{formatBookingWib(b.scheduledAt)}</span>,
        },
        {
            key: 'patientName',
            header: 'Pasien',
            render: (b) => `${b.patientName} (${b.patientCode})`,
        },
        {
            key: 'purpose',
            header: 'Tujuan & Dokter',
            render: (b) => (
                <div className="text-xs">
                    <p className="font-medium capitalize">{b.purpose}</p>
                    <p className="text-[var(--color-text-muted)]">{b.doctorName ?? 'Dokter Jaga'}</p>
                </div>
            ),
        },
        { key: 'source', header: 'Sumber', render: (b) => <span className="capitalize">{b.source}</span> },
        { key: 'notes', header: 'Catatan', render: (b) => b.notes ?? '—' },
        {
            key: 'status',
            header: 'Status',
            render: (b) => (
                <StatusBadge
                    label={b.status}
                    tone={b.status === 'checked_in' ? 'success' : b.status === 'cancelled' ? 'danger' : 'info'}
                />
            ),
        },
        {
            key: 'actions',
            header: 'Aksi',
            render: (b) =>
                b.status === 'scheduled' ? (
                    <div className="flex flex-wrap gap-1.5">
                        <Button type="button" size="sm" loading={actionId === b.id} onClick={() => handleCheckin(b)}>
                            Check-In → Antrean
                        </Button>
                        <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            disabled={actionId === b.id}
                            onClick={() => setCancelTarget(b)}
                        >
                            Batal
                        </Button>
                    </div>
                ) : (
                    <span className="text-xs text-[var(--color-text-muted)]">—</span>
                ),
        },
    ];

    return (
        <AppShell>
            <Head title="Daftar Booking Terjadwal — Rahmie Clinic" />

            <PageHeader
                title="Daftar Booking Terjadwal"
                description={`Kelola jadwal kedatangan pasien (WhatsApp, Online, Telepon) dan check-in ke antrean — ${branchName}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2 xl:flex-nowrap">
                        <Link
                            href="/registrations"
                            className="inline-flex min-h-11 items-center gap-2 whitespace-nowrap rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-surface)] px-3.5 text-sm font-medium text-[var(--color-text)] hover:bg-[var(--color-surface-muted)] md:min-h-10"
                        >
                            <Icon name="users" size={16} className="text-[var(--color-primary)]" />
                            <span>Lihat Antrean Poli</span>
                        </Link>
                        <PermissionGate permission="visits.create">
                            <Button className="whitespace-nowrap" onClick={() => setShowCreateModal(true)}>
                                <Icon name="plus" size={18} />
                                <span>Buat Booking</span>
                            </Button>
                        </PermissionGate>
                    </div>
                }
            />

            <section className="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-2">
                <StatCard
                    label="Booking Terjadwal (Aktif)"
                    value={formatNumber(scheduledBookingsCount)}
                    periodLabel="Menunggu kedatangan / check-in"
                    icon="calendar"
                    tone="info"
                />
                <StatCard
                    label="Total Riwayat Booking"
                    value={formatNumber(bookings.length)}
                    periodLabel="Sesuai filter cabang"
                    icon="check-circle"
                    tone="primary"
                />
            </section>

            {/* Filter Bar Khusus Booking */}
            <form
                onSubmit={handleSearch}
                className="mb-4 grid grid-cols-1 gap-3 rounded-[var(--radius-card)] border border-[var(--color-border)] bg-[var(--color-surface)] p-4 sm:grid-cols-[1fr_240px_auto] sm:items-end"
            >
                <TextField
                    name="search"
                    label="Cari Booking Pasien"
                    value={search}
                    onChange={setSearch}
                    placeholder="Cari nama atau ID Pasien (PL-...)..."
                    leftIcon="search"
                />
                <SelectSearch
                    id="filter_booking_status"
                    label="Status Booking"
                    value={statusFilter}
                    onChange={(v) => {
                        setStatusFilter(v);
                        applyFilter(search, v);
                    }}
                    options={STATUS_FILTER_OPTIONS}
                />
                <Button type="submit" variant="secondary" className="min-h-11 md:min-h-10">
                    <Icon name="search" size={16} />
                    <span>Terapkan</span>
                </Button>
            </form>

            <DataTable<BookingRow>
                caption="Daftar booking terjadwal pasien"
                columns={columns}
                rows={bookings}
                getRowId={(b) => b.id}
                emptyTitle="Belum ada booking terjadwal"
                emptyDescription="Klik 'Buat Booking' untuk menjadwalkan kedatangan pasien."
            />

            {/* Modal: Buat Booking Terjadwal */}
            <Modal
                open={showCreateModal}
                onClose={() => setShowCreateModal(false)}
                title="Buat Booking Terjadwal"
                description="Jadwalkan kedatangan pasien melalui WhatsApp, telepon, atau resepsionis."
                size="lg"
            >
                <form onSubmit={handleBookingSubmit} className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    <SelectSearch
                        id="booking_patient_id"
                        label="Pilih Pasien Terdaftar (Opsional)"
                        value={bookingForm.data.patient_id}
                        onChange={(v) => bookingForm.setData('patient_id', v)}
                        options={patientOptions}
                        emptyOptionLabel="— Pasien Baru —"
                        error={bookingForm.errors.patient_id}
                        searchPlaceholder="Cari nama atau kode PL..."
                        createHref="/patients"
                        createLabel="Tambah Pasien Baru"
                    />

                    <FormField
                        id="booking_scheduled_at"
                        label="Tanggal & Jam Booking"
                        required
                        error={bookingForm.errors.scheduled_at}
                    >
                        <input
                            id="booking_scheduled_at"
                            type="datetime-local"
                            value={bookingForm.data.scheduled_at}
                            onChange={(e) => bookingForm.setData('scheduled_at', e.target.value)}
                            required
                            className="min-h-11 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-[var(--color-surface)] px-3 text-sm md:min-h-10"
                        />
                    </FormField>

                    {!bookingForm.data.patient_id && (
                        <>
                            <TextField
                                name="booking_new_patient_name"
                                label="Nama Pasien Baru"
                                value={bookingForm.data.new_patient_name}
                                onChange={(v) => bookingForm.setData('new_patient_name', v)}
                                placeholder="Nama lengkap pasien"
                                required
                                error={bookingForm.errors.new_patient_name}
                            />
                            <TextField
                                name="booking_new_patient_phone"
                                label="No. HP Pasien"
                                type="tel"
                                value={bookingForm.data.new_patient_phone}
                                onChange={(v) => bookingForm.setData('new_patient_phone', v)}
                                placeholder="0812..."
                                error={bookingForm.errors.new_patient_phone}
                            />
                        </>
                    )}

                    <SelectSearch
                        id="booking_purpose"
                        label="Tujuan Layanan"
                        value={bookingForm.data.purpose}
                        onChange={(v) => bookingForm.setData('purpose', v)}
                        options={PURPOSE_OPTIONS}
                        error={bookingForm.errors.purpose}
                    />

                    <SelectSearch
                        id="booking_consultant_id"
                        label="Dokter / Pelaksana"
                        value={bookingForm.data.consultant_id}
                        onChange={(v) => bookingForm.setData('consultant_id', v)}
                        options={doctorOptions}
                        emptyOptionLabel="— Pilih Dokter —"
                        error={bookingForm.errors.consultant_id}
                        searchPlaceholder="Cari nama dokter..."
                    />

                    <TextField
                        name="booking_notes"
                        label="Catatan Booking (Opsional)"
                        value={bookingForm.data.notes}
                        onChange={(v) => bookingForm.setData('notes', v)}
                        placeholder="Mis. Request facial brightening jam 14.00"
                        error={bookingForm.errors.notes}
                    />

                    <SelectSearch
                        id="booking_source"
                        label="Sumber Booking"
                        value={bookingForm.data.source}
                        onChange={(v) => bookingForm.setData('source', v)}
                        options={BOOKING_SOURCE_OPTIONS}
                        error={bookingForm.errors.source}
                    />

                    <div className="md:col-span-2">
                        <FormActions
                            submitLabel="Simpan Booking"
                            submitting={bookingForm.processing}
                            onCancel={() => setShowCreateModal(false)}
                        />
                    </div>
                </form>
            </Modal>

            {/* Modal Konfirmasi Pembatalan Booking */}
            <Modal
                open={Boolean(cancelTarget)}
                onClose={() => setCancelTarget(null)}
                title="Batalkan Booking Pasien?"
                size="md"
            >
                {cancelTarget && (
                    <div className="space-y-4 text-sm">
                        <p className="text-[var(--color-text-muted)]">
                            Anda yakin ingin membatalkan booking untuk{' '}
                            <span className="font-semibold text-[var(--color-text)]">{cancelTarget.patientName}</span>{' '}
                            pada jadwal{' '}
                            <span className="font-mono text-xs">{formatBookingWib(cancelTarget.scheduledAt)}</span>?
                        </p>
                        <div className="flex justify-end gap-2">
                            <Button type="button" variant="outline" onClick={() => setCancelTarget(null)}>
                                Kembali
                            </Button>
                            <Button
                                type="button"
                                variant="danger"
                                loading={actionId === cancelTarget.id}
                                onClick={confirmCancel}
                            >
                                Ya, Batalkan Booking
                            </Button>
                        </div>
                    </div>
                )}
            </Modal>
        </AppShell>
    );
}
