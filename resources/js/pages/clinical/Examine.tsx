import { Head, Link, router, useForm } from '@inertiajs/react';
import { type ChangeEvent, type FormEvent, useMemo, useState } from 'react';
import { Card, CardHeader, CardTitle } from '@/components/cards/card';
import { toast } from '@/components/feedback/toast';
import { FormField } from '@/components/forms/form-field';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { formatDateId, formatRupiah } from '@/lib/formatters';
import { ClinicalCameraModal } from './components/ClinicalCameraModal';
import { ClinicalPhotoViewerModal, type ViewerPhoto } from './components/ClinicalPhotoViewerModal';
import { type NonRacikanDraft, type RacikanDraft, ResepSection } from './components/ResepSection';

interface TreatmentOption {
    id: string;
    name: string;
    base_price: string;
}

interface ProductOption {
    id: string;
    sku: string;
    name: string;
    unit: string;
    sellingPrice: number;
}

interface AllergyItem {
    id: string;
    allergen: string;
    severity: string;
    reaction: string | null;
}

interface VisitTreatmentItem {
    id: string;
    treatmentId: string;
    treatmentName: string;
    qty: number;
    unitPrice: number;
    subtotal: number;
    instructions: string | null;
    status: string;
}

interface VisitPrescriptionItem {
    id: string;
    productId: string | null;
    productName: string;
    qty: number;
    dosageInstruction: string;
    notes: string | null;
    prescriptionNumber: string;
    prescriptionStatus: string;
    prescriptionNotes?: string | null;
    isCompounded?: boolean;
    racikanGroup?: string | null;
    dosageForm?: string | null;
    dosePerUnit?: string | null;
    frequency?: string | null;
    route?: string | null;
    durationDays?: number | null;
    ingredients?: Array<{
        productId?: string | null;
        name: string;
        strength?: string | null;
        qty?: string | null;
    }>;
}

interface ClinicalPhotoItem {
    id: string;
    medicalRecordId: string;
    photoType: string;
    bodyArea: string | null;
    imageUrl: string;
    caption: string | null;
    takenAt: string;
}

interface AddendumItem {
    id: string;
    doctorName: string;
    reason: string;
    content: string;
    createdAt: string;
}

interface PatientHistoryRecord {
    id: string;
    visitId: string;
    visitNumber: string;
    branchName: string;
    doctorName: string;
    visitedAt: string;
    status: string;
    chiefComplaint: string | null;
    icd10Code: string | null;
    assessmentDiagnosis: string | null;
    skinType: string | null;
    fitzpatrickType: string | null;
    plan: string | null;
    treatments: string[];
    prescriptions: string[];
    photos: ClinicalPhotoItem[];
}

interface ExamineProps {
    visit: {
        id: string;
        visit_number: string;
        status?: string;
        purpose?: string | null;
        poli_name?: string | null;
        patient: {
            id: string;
            name: string;
            patient_code: string;
            gender?: string | null;
            birth_date?: string | null;
            phone?: string | null;
        } | null;
    };
    record: {
        id: string;
        chief_complaint?: string | null;
        medical_history?: string | null;
        subjective: string | null;
        blood_pressure?: string | null;
        heart_rate?: number | null;
        temperature_c?: string | null;
        weight_kg?: string | null;
        height_cm?: string | null;
        objective: string | null;
        fitzpatrick_type?: string | null;
        skin_type?: string | null;
        skin_problems?: string | null;
        skin_condition: string | null;
        icd10_code?: string | null;
        assessment_diagnosis: string | null;
        differential_diagnosis?: string | null;
        contraindications?: string | null;
        plan: string | null;
        follow_up_date?: string | null;
        clinical_notes?: string | null;
        status: string;
        finalized_at?: string | null;
    } | null;
    treatments: TreatmentOption[];
    products: ProductOption[];
    branch_name?: string;
    doctor_name?: string;
    allergies: AllergyItem[];
    existing_treatments: VisitTreatmentItem[];
    existing_prescriptions: VisitPrescriptionItem[];
    photos: ClinicalPhotoItem[];
    addenda: AddendumItem[];
    patient_history: PatientHistoryRecord[];
}

interface DraftTreatmentRow {
    treatmentId: string;
    qty: number;
    instructions: string;
}

interface DraftPhotoRow {
    photoType: 'before' | 'after' | 'progress';
    bodyArea: string;
    imageData: string;
    caption: string;
}

const ICD10_PRESETS = [
    'L70.0 - Acne vulgaris',
    'L81.1 - Chloasma / Melasma',
    'L81.0 - Postinflammatory hyperpigmentation',
    'L57.0 - Photoaging / Actinic keratosis',
    'L20.9 - Dermatitis atopik',
    'L30.9 - Dermatitis / Eksim',
    'L71.9 - Rosacea',
    'L90.5 - Scar / Jaringan parut kulit',
    'L64.9 - Alopecia / Kerontokan rambut',
    'Z41.1 - Prosedur estetika medis',
] as const;

const BODY_AREAS = [
    'Wajah Depan',
    'Pipi Kiri',
    'Pipi Kanan',
    'Dahi & T-Zone',
    'Dagu & Rahang',
    'Area Mata',
    'Leher & Dekolte',
    'Kulit Kepala',
    'Tubuh / Lainnya',
] as const;

async function compressImageToDataUrl(file: File): Promise<string> {
    return new Promise((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => {
            const img = new Image();
            img.onload = () => {
                const maxDim = 1400;
                const scale = Math.min(1, maxDim / Math.max(img.width, img.height));
                const w = Math.max(1, Math.round(img.width * scale));
                const h = Math.max(1, Math.round(img.height * scale));
                const canvas = document.createElement('canvas');
                canvas.width = w;
                canvas.height = h;
                const ctx = canvas.getContext('2d');
                if (!ctx) {
                    reject(new Error('Canvas unavailable'));
                    return;
                }
                ctx.drawImage(img, 0, 0, w, h);
                resolve(canvas.toDataURL('image/jpeg', 0.82));
            };
            img.onerror = () => reject(new Error('Gagal membaca gambar'));
            img.src = typeof reader.result === 'string' ? reader.result : '';
        };
        reader.onerror = () => reject(new Error('Gagal membaca file'));
        reader.readAsDataURL(file);
    });
}

export default function Examine({
    visit,
    record,
    treatments,
    products,
    branch_name = 'Rahmie Clinic',
    doctor_name = 'Dokter',
    allergies,
    existing_treatments,
    existing_prescriptions,
    photos,
    addenda,
    patient_history,
}: ExamineProps) {
    const isPrescriptionDispensed = existing_prescriptions.some(
        (p) => p.prescriptionStatus === 'dispensed' || p.prescriptionStatus === 'handed_over',
    );
    const isFinalized = record?.status === 'finalized' || visit.status === 'completed' || isPrescriptionDispensed;
    const [activeTab, setActiveTab] = useState<'soap' | 'treatments' | 'prescriptions' | 'photos' | 'history'>('soap');
    const [viewerState, setViewerState] = useState<{ photos: ViewerPhoto[]; index: number } | null>(null);
    const [cameraOpen, setCameraOpen] = useState(false);

    const { data, setData, processing } = useForm({
        chief_complaint: record?.chief_complaint ?? '',
        medical_history: record?.medical_history ?? '',
        subjective: record?.subjective ?? '',
        blood_pressure: record?.blood_pressure ?? '',
        heart_rate: record?.heart_rate ? String(record.heart_rate) : '',
        temperature_c: record?.temperature_c ?? '',
        weight_kg: record?.weight_kg ?? '',
        height_cm: record?.height_cm ?? '',
        objective: record?.objective ?? '',
        fitzpatrick_type: record?.fitzpatrick_type ?? '',
        skin_type: record?.skin_type ?? '',
        skin_problems: record?.skin_problems ?? '',
        skin_condition: record?.skin_condition ?? '',
        icd10_code: record?.icd10_code ?? '',
        assessment_diagnosis: record?.assessment_diagnosis ?? '',
        differential_diagnosis: record?.differential_diagnosis ?? '',
        contraindications: record?.contraindications ?? '',
        plan: record?.plan ?? '',
        follow_up_date: record?.follow_up_date ?? '',
        clinical_notes: record?.clinical_notes ?? '',
    });

    const [treatmentRows, setTreatmentRows] = useState<DraftTreatmentRow[]>(() =>
        existing_treatments.length > 0
            ? existing_treatments.map((t) => ({
                  treatmentId: t.treatmentId,
                  qty: t.qty,
                  instructions: t.instructions ?? '',
              }))
            : [],
    );

    const [nonRacikanRows, setNonRacikanRows] = useState<NonRacikanDraft[]>(() =>
        existing_prescriptions
            .filter((p) => !p.isCompounded)
            .map((p) => ({
                productId: p.productId ?? '',
                productName: p.productName,
                dosageForm: p.dosageForm ?? 'Tablet',
                dosePerUnit: p.dosePerUnit ?? '1',
                frequency: p.frequency ?? '3 x sehari',
                route: p.route ?? 'Oral',
                durationDays: p.durationDays ? String(p.durationDays) : '5',
                qty: p.qty,
                dosageInstruction: p.dosageInstruction,
            })),
    );

    const [racikanRows, setRacikanRows] = useState<RacikanDraft[]>(() =>
        existing_prescriptions
            .filter((p) => p.isCompounded)
            .map((p, idx) => ({
                racikanGroup: p.racikanGroup ?? `R${idx + 1}`,
                name: p.productName,
                dosageForm: p.dosageForm ?? 'Pulvis / Puyer',
                qty: p.qty,
                dosageInstruction: p.dosageInstruction,
                notes: p.notes ?? '',
                ingredients:
                    p.ingredients && p.ingredients.length > 0
                        ? p.ingredients.map((ing) => ({
                              productId: ing.productId ?? '',
                              name: ing.name,
                              strength: ing.strength ?? '',
                              qty: ing.qty ?? '1',
                          }))
                        : [{ productId: '', name: '', strength: '', qty: '1' }],
            })),
    );

    const [prescriptionNotes, setPrescriptionNotes] = useState(existing_prescriptions[0]?.prescriptionNotes ?? '');

    const [draftPhotos, setDraftPhotos] = useState<DraftPhotoRow[]>([]);
    const [quickPhotoType, setQuickPhotoType] = useState<'before' | 'after' | 'progress'>('after');
    const [quickPhotoArea, setQuickPhotoArea] = useState<string>('Wajah Depan');
    const [quickPhotoCaption, setQuickPhotoCaption] = useState('');
    const [quickPhotoData, setQuickPhotoData] = useState('');
    const [addendumReason, setAddendumReason] = useState('');
    const [addendumContent, setAddendumContent] = useState('');

    const treatmentMap = useMemo(() => new Map(treatments.map((t) => [t.id, t])), [treatments]);

    const treatmentTotal = useMemo(
        () =>
            treatmentRows.reduce((sum, row) => {
                const tr = treatmentMap.get(row.treatmentId);
                return sum + (tr ? Number(tr.base_price) * Math.max(1, row.qty) : 0);
            }, 0),
        [treatmentRows, treatmentMap],
    );

    const beforePhotos = useMemo(() => photos.filter((p) => p.photoType === 'before'), [photos]);
    const afterPhotos = useMemo(() => photos.filter((p) => p.photoType === 'after'), [photos]);

    const submitExamination = (finalize: boolean) => {
        router.post(
            `/clinical/visits/${visit.id}`,
            {
                ...data,
                heart_rate: data.heart_rate ? Number(data.heart_rate) : null,
                prescription_notes: prescriptionNotes || null,
                finalize,
                treatments: treatmentRows
                    .filter((r) => r.treatmentId && r.qty > 0)
                    .map((r) => ({
                        treatment_id: r.treatmentId,
                        qty: r.qty,
                        instructions: r.instructions || null,
                    })),
                prescriptions: [
                    ...nonRacikanRows
                        .filter((r) => r.productName.trim() && r.qty > 0)
                        .map((r) => ({
                            product_id: r.productId || null,
                            product_name: r.productName.trim(),
                            qty: r.qty,
                            dosage_instruction: r.dosageInstruction.trim() || 'Sesuai anjuran dokter',
                            notes: null,
                            is_compounded: false,
                            racikan_group: null,
                            dosage_form: r.dosageForm || null,
                            dose_per_unit: r.dosePerUnit || null,
                            frequency: r.frequency || null,
                            route: r.route || null,
                            duration_days: r.durationDays ? Number(r.durationDays) : null,
                            ingredients: [],
                        })),
                    ...racikanRows
                        .filter((r) => r.name.trim() && r.qty > 0)
                        .map((r, idx) => ({
                            product_id: null,
                            product_name: r.name.trim(),
                            qty: r.qty,
                            dosage_instruction: r.dosageInstruction.trim() || 'Sesuai anjuran dokter',
                            notes: r.notes || null,
                            is_compounded: true,
                            racikan_group: r.racikanGroup || `R${idx + 1}`,
                            dosage_form: r.dosageForm || null,
                            dose_per_unit: null,
                            frequency: null,
                            route: null,
                            duration_days: null,
                            ingredients: r.ingredients
                                .filter((ing) => ing.name.trim())
                                .map((ing) => ({
                                    product_id: ing.productId || null,
                                    name: ing.name.trim(),
                                    strength: ing.strength || null,
                                    qty: ing.qty || null,
                                })),
                        })),
                ],
                photos: draftPhotos.map((ph) => ({
                    photo_type: ph.photoType,
                    body_area: ph.bodyArea || null,
                    image_data: ph.imageData,
                    caption: ph.caption || null,
                })),
            },
            {
                onSuccess: () => {
                    setDraftPhotos([]);
                    toast.success(
                        finalize ? 'Rekam medis difinalisasi' : 'Draft rekam medis tersimpan',
                        finalize
                            ? 'Pemeriksaan selesai dan status kunjungan diperbarui.'
                            : 'Anda masih dapat melengkapi data sebelum finalisasi.',
                    );
                },
                onError: () => {
                    toast.error('Gagal menyimpan rekam medis', 'Periksa kembali isian formulir lalu coba lagi.');
                },
            },
        );
    };

    const handleFormSubmit = (e: FormEvent) => {
        e.preventDefault();
        submitExamination(false);
    };

    const handleFileSelect = async (e: ChangeEvent<HTMLInputElement>, target: 'draft' | 'quick') => {
        const file = e.target.files?.[0];
        if (!file) return;
        try {
            const compressed = await compressImageToDataUrl(file);
            if (target === 'draft') {
                setDraftPhotos((prev) => [
                    ...prev,
                    {
                        photoType: quickPhotoType,
                        bodyArea: quickPhotoArea,
                        imageData: compressed,
                        caption: quickPhotoCaption,
                    },
                ]);
                setQuickPhotoCaption('');
                toast.success('Foto ditambahkan ke antrean simpan', 'Klik foto untuk zoom atau klik Simpan Draft.');
            } else {
                setQuickPhotoData(compressed);
                toast.info('Preview foto siap', 'Klik Simpan Foto Sekarang untuk mengunggah.');
            }
        } catch {
            toast.error('Gagal membaca gambar', 'Pastikan file berupa gambar JPG/PNG/WebP yang valid.');
        }
        e.target.value = '';
    };

    const handleQuickPhotoUpload = (e: FormEvent) => {
        e.preventDefault();
        if (!quickPhotoData) return;
        router.post(
            `/clinical/visits/${visit.id}/photos`,
            {
                photo_type: quickPhotoType,
                body_area: quickPhotoArea || null,
                image_data: quickPhotoData,
                caption: quickPhotoCaption || null,
            },
            {
                onSuccess: () => {
                    setQuickPhotoData('');
                    setQuickPhotoCaption('');
                    toast.success('Foto klinis tersimpan', 'Foto Before/After berhasil ditambahkan.');
                },
                onError: () => {
                    toast.error('Gagal mengunggah foto', 'Terjadi kesalahan saat menyimpan foto.');
                },
            },
        );
    };

    const handleDeleteSavedPhoto = (photoId: string) => {
        router.post(
            `/clinical/visits/${visit.id}/photos/delete`,
            { photo_id: photoId },
            {
                onSuccess: () => {
                    toast.success('Foto dihapus', 'Foto klinis berhasil dihapus dari rekam medis.');
                },
                onError: () => {
                    toast.error('Gagal menghapus foto', 'Silakan coba lagi.');
                },
            },
        );
    };

    const handleAddendumSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (!addendumReason.trim() || !addendumContent.trim()) return;
        router.post(
            `/clinical/visits/${visit.id}/addendum`,
            { reason: addendumReason, content: addendumContent },
            {
                onSuccess: () => {
                    setAddendumReason('');
                    setAddendumContent('');
                    toast.success('Addendum ditambahkan', 'Catatan susulan dokter berhasil disimpan.');
                },
                onError: () => {
                    toast.error('Gagal menambah addendum', 'Pastikan alasan dan isi catatan telah diisi.');
                },
            },
        );
    };

    const tabs = [
        { id: 'soap', label: 'SOAP, Vital & Diagnosa' },
        { id: 'treatments', label: `Tindakan (${treatmentRows.length})` },
        { id: 'prescriptions', label: `Resep Obat (${nonRacikanRows.length + racikanRows.length})` },
        { id: 'photos', label: `Foto Before & After (${photos.length + draftPhotos.length})` },
        { id: 'history', label: `History Pasien (${patient_history.length})` },
    ] as const;

    return (
        <AppShell>
            <Head title={`Rekam Medis ${visit.visit_number} — Rahmie Clinic`} />
            <PageHeader
                title={`Rekam Medis — ${visit.patient?.name ?? 'Pasien'}`}
                description={`No. Kunjungan: ${visit.visit_number} · No. RM: ${visit.patient?.patient_code ?? '—'}${visit.patient?.gender ? ` · ${visit.patient.gender === 'L' || visit.patient.gender === 'male' ? 'Laki-laki' : 'Perempuan'}` : ''}${visit.patient?.phone ? ` · ${visit.patient.phone}` : ''}`}
                actions={
                    <div className="flex items-center gap-2">
                        <Link
                            href="/clinical/queue"
                            className="inline-flex h-9 items-center rounded-lg border border-slate-200 bg-white px-3 text-xs font-medium text-slate-700 hover:bg-slate-50"
                        >
                            ← Antrean
                        </Link>
                        <StatusBadge
                            label={isFinalized ? 'Finalized' : record ? 'Draft' : 'Pemeriksaan Baru'}
                            tone={isFinalized ? 'success' : 'warning'}
                        />
                    </div>
                }
            />

            {allergies.length > 0 && (
                <div className="mb-4 rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs text-rose-900">
                    <div className="font-semibold">Peringatan Alergi Pasien:</div>
                    <div className="mt-1 flex flex-wrap gap-2">
                        {allergies.map((a) => (
                            <span
                                key={a.id}
                                className="rounded-full border border-rose-300 bg-white px-2.5 py-0.5 font-medium text-rose-800"
                            >
                                {a.allergen} ({a.severity}){a.reaction ? ` — ${a.reaction}` : ''}
                            </span>
                        ))}
                    </div>
                </div>
            )}

            <div className="mb-4 flex flex-wrap gap-1.5 rounded-xl border border-slate-200 bg-white p-1.5">
                {tabs.map((t) => (
                    <button
                        key={t.id}
                        type="button"
                        onClick={() => setActiveTab(t.id)}
                        className={`rounded-lg px-3.5 py-2 text-xs font-semibold transition ${
                            activeTab === t.id
                                ? 'bg-teal-600 text-white'
                                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
                        }`}
                    >
                        {t.label}
                    </button>
                ))}
            </div>

            <form onSubmit={handleFormSubmit} className="space-y-5">
                {activeTab === 'soap' && (
                    <div className="space-y-5">
                        <Card>
                            <CardHeader>
                                <CardTitle>1. Anamnesis &amp; Riwayat Medis (Subjective)</CardTitle>
                            </CardHeader>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <FormField id="chief_complaint" label="Keluhan Utama">
                                    <input
                                        id="chief_complaint"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.chief_complaint}
                                        onChange={(e) => setData('chief_complaint', e.target.value)}
                                        placeholder="Contoh: Jerawat meradang di pipi sejak 2 minggu"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField
                                    id="medical_history"
                                    label="Riwayat Penyakit / Obat Rutin / Hamil &amp; Menyusui"
                                >
                                    <input
                                        id="medical_history"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.medical_history}
                                        onChange={(e) => setData('medical_history', e.target.value)}
                                        placeholder="Contoh: Tidak hamil, riwayat kulit sensitif"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <div className="md:col-span-2">
                                    <FormField id="subjective" label="Anamnesis Lengkap (SOAP - S)">
                                        <textarea
                                            id="subjective"
                                            rows={3}
                                            disabled={isFinalized}
                                            value={data.subjective}
                                            onChange={(e) => setData('subjective', e.target.value)}
                                            placeholder="Uraikan onset, durasi, skincare yang dipakai, faktor pencetus..."
                                            className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                        />
                                    </FormField>
                                </div>
                            </div>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>2. Tanda Vital, Antropometri &amp; Asesmen Kulit (Objective)</CardTitle>
                            </CardHeader>
                            <div className="grid grid-cols-2 gap-3 sm:grid-cols-5">
                                <FormField id="blood_pressure" label="Tekanan Darah">
                                    <input
                                        id="blood_pressure"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.blood_pressure}
                                        onChange={(e) => setData('blood_pressure', e.target.value)}
                                        placeholder="120/80 mmHg"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="heart_rate" label="Nadi (bpm)">
                                    <input
                                        id="heart_rate"
                                        type="number"
                                        disabled={isFinalized}
                                        value={data.heart_rate}
                                        onChange={(e) => setData('heart_rate', e.target.value)}
                                        placeholder="80"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="temperature_c" label="Suhu (°C)">
                                    <input
                                        id="temperature_c"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.temperature_c}
                                        onChange={(e) => setData('temperature_c', e.target.value)}
                                        placeholder="36.5"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="weight_kg" label="Berat Badan (kg)">
                                    <input
                                        id="weight_kg"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.weight_kg}
                                        onChange={(e) => setData('weight_kg', e.target.value)}
                                        placeholder="55"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="height_cm" label="Tinggi Badan (cm)">
                                    <input
                                        id="height_cm"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.height_cm}
                                        onChange={(e) => setData('height_cm', e.target.value)}
                                        placeholder="162"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                            </div>

                            <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-3">
                                <SelectSearch
                                    id="fitzpatrick_type"
                                    label="Tipe Kulit Fitzpatrick"
                                    disabled={isFinalized}
                                    value={data.fitzpatrick_type}
                                    onChange={(val) => setData('fitzpatrick_type', val)}
                                    emptyOptionLabel="— Pilih Tipe —"
                                    options={[
                                        { value: 'Type I', label: 'Type I (Sangat Terang)' },
                                        { value: 'Type II', label: 'Type II (Terang)' },
                                        { value: 'Type III', label: 'Type III (Sawo Matang Terang)' },
                                        { value: 'Type IV', label: 'Type IV (Sawo Matang)' },
                                        { value: 'Type V', label: 'Type V (Cokelat Gelap)' },
                                        { value: 'Type VI', label: 'Type VI (Sangat Gelap)' },
                                    ]}
                                />
                                <SelectSearch
                                    id="skin_type"
                                    label="Jenis Kulit"
                                    disabled={isFinalized}
                                    value={data.skin_type}
                                    onChange={(val) => setData('skin_type', val)}
                                    emptyOptionLabel="— Pilih Jenis —"
                                    options={[
                                        { value: 'Normal', label: 'Normal' },
                                        { value: 'Kering', label: 'Kering (Dry)' },
                                        { value: 'Berminyak', label: 'Berminyak (Oily)' },
                                        { value: 'Kombinasi', label: 'Kombinasi' },
                                        { value: 'Sensitif', label: 'Sensitif / Acne-Prone' },
                                    ]}
                                />
                                <FormField id="skin_problems" label="Lesi / Masalah Kulit">
                                    <input
                                        id="skin_problems"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.skin_problems}
                                        onChange={(e) => setData('skin_problems', e.target.value)}
                                        placeholder="Komedo, papul, pustul, hiperpigmentasi..."
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <div className="md:col-span-3">
                                    <FormField id="objective" label="Pemeriksaan Fisik &amp; Status Lokalis (SOAP - O)">
                                        <textarea
                                            id="objective"
                                            rows={3}
                                            disabled={isFinalized}
                                            value={data.objective}
                                            onChange={(e) => setData('objective', e.target.value)}
                                            placeholder="Deskripsi status lokalis, efloresensi kulit, kondisi wajah..."
                                            className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                        />
                                    </FormField>
                                </div>
                            </div>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>
                                    3. Diagnosa Medis (ICD-10) &amp; Tata Laksana (Assessment &amp; Plan)
                                </CardTitle>
                            </CardHeader>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <FormField id="icd10_code" label="Kode ICD-10 (Opsional / Preset)">
                                    <input
                                        id="icd10_code"
                                        list="icd10-presets"
                                        disabled={isFinalized}
                                        value={data.icd10_code}
                                        onChange={(e) => setData('icd10_code', e.target.value)}
                                        placeholder="Pilih atau ketik kode ICD-10 (mis. L70.0)"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                    <datalist id="icd10-presets">
                                        {ICD10_PRESETS.map((code) => (
                                            <option key={code} value={code} />
                                        ))}
                                    </datalist>
                                </FormField>
                                <FormField id="differential_diagnosis" label="Diagnosa Banding">
                                    <input
                                        id="differential_diagnosis"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.differential_diagnosis}
                                        onChange={(e) => setData('differential_diagnosis', e.target.value)}
                                        placeholder="Opsional"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <div className="md:col-span-2">
                                    <FormField id="assessment_diagnosis" label="Diagnosa Utama (Assessment)">
                                        <textarea
                                            id="assessment_diagnosis"
                                            rows={2}
                                            disabled={isFinalized}
                                            value={data.assessment_diagnosis}
                                            onChange={(e) => setData('assessment_diagnosis', e.target.value)}
                                            placeholder="Diagnosa klinis pasien..."
                                            className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                        />
                                    </FormField>
                                </div>
                                <FormField id="plan" label="Rencana Terapi &amp; Edukasi (Plan)">
                                    <textarea
                                        id="plan"
                                        rows={3}
                                        disabled={isFinalized}
                                        value={data.plan}
                                        onChange={(e) => setData('plan', e.target.value)}
                                        placeholder="Rencana tindakan, edukasi pasca perawatan, sunscreen, dll."
                                        className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="contraindications" label="Kontraindikasi / Perhatian Khusus">
                                    <textarea
                                        id="contraindications"
                                        rows={3}
                                        disabled={isFinalized}
                                        value={data.contraindications}
                                        onChange={(e) => setData('contraindications', e.target.value)}
                                        placeholder="Hal yang harus dihindari saat tindakan / pasca tindakan"
                                        className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="follow_up_date" label="Jadwal Kontrol Ulang">
                                    <input
                                        id="follow_up_date"
                                        type="date"
                                        disabled={isFinalized}
                                        value={data.follow_up_date}
                                        onChange={(e) => setData('follow_up_date', e.target.value)}
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="clinical_notes" label="Catatan Tambahan Dokter">
                                    <input
                                        id="clinical_notes"
                                        type="text"
                                        disabled={isFinalized}
                                        value={data.clinical_notes}
                                        onChange={(e) => setData('clinical_notes', e.target.value)}
                                        placeholder="Catatan internal klinis"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                            </div>
                        </Card>
                    </div>
                )}

                {activeTab === 'treatments' && (
                    <Card>
                        <CardHeader>
                            <CardTitle>Daftar Tindakan Medis (Terhubung ke Kasir &amp; Antrean Tindakan)</CardTitle>
                            {!isFinalized && (
                                <Button
                                    type="button"
                                    size="sm"
                                    variant="secondary"
                                    onClick={() =>
                                        setTreatmentRows((prev) => [
                                            ...prev,
                                            { treatmentId: treatments[0]?.id ?? '', qty: 1, instructions: '' },
                                        ])
                                    }
                                >
                                    + Tambah Tindakan
                                </Button>
                            )}
                        </CardHeader>

                        {treatmentRows.length === 0 ? (
                            <p className="py-6 text-center text-xs text-slate-400">
                                Belum ada tindakan dipilih. Klik &quot;+ Tambah Tindakan&quot; untuk menambahkan.
                            </p>
                        ) : (
                            <div className="space-y-3">
                                {treatmentRows.map((row, idx) => {
                                    const tr = treatmentMap.get(row.treatmentId);
                                    const subtotal = tr ? Number(tr.base_price) * Math.max(1, row.qty) : 0;
                                    return (
                                        <div
                                            key={idx}
                                            className="grid grid-cols-1 gap-2.5 rounded-xl border border-slate-200 bg-slate-50/50 p-3 md:grid-cols-12 md:items-end"
                                        >
                                            <div className="md:col-span-5">
                                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                                    Tindakan / Treatment
                                                </label>
                                                <SelectSearch
                                                    hideLabel
                                                    disabled={isFinalized}
                                                    value={row.treatmentId}
                                                    onChange={(val) => {
                                                        const next = [...treatmentRows];
                                                        next[idx] = { ...row, treatmentId: val };
                                                        setTreatmentRows(next);
                                                    }}
                                                    emptyOptionLabel="— Pilih Tindakan —"
                                                    searchPlaceholder="Cari tindakan..."
                                                    options={treatments.map((t) => ({
                                                        value: t.id,
                                                        label: `${t.name} (${formatRupiah(Number(t.base_price))})`,
                                                    }))}
                                                />
                                            </div>
                                            <div className="md:col-span-2">
                                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                                    Qty
                                                </label>
                                                <input
                                                    type="number"
                                                    min={1}
                                                    disabled={isFinalized}
                                                    value={row.qty}
                                                    onChange={(e) => {
                                                        const next = [...treatmentRows];
                                                        next[idx] = {
                                                            ...row,
                                                            qty: Math.max(1, Number(e.target.value) || 1),
                                                        };
                                                        setTreatmentRows(next);
                                                    }}
                                                    className="min-h-10 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-sm"
                                                />
                                            </div>
                                            <div className="md:col-span-3">
                                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                                    Instruksi / Area / Parameter
                                                </label>
                                                <input
                                                    type="text"
                                                    disabled={isFinalized}
                                                    value={row.instructions}
                                                    onChange={(e) => {
                                                        const next = [...treatmentRows];
                                                        next[idx] = { ...row, instructions: e.target.value };
                                                        setTreatmentRows(next);
                                                    }}
                                                    placeholder="Mis. Full face, energi rendah"
                                                    className="min-h-10 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-sm"
                                                />
                                            </div>
                                            <div className="flex items-center justify-between gap-2 md:col-span-2 md:justify-end">
                                                <span className="text-xs font-semibold text-slate-800">
                                                    {formatRupiah(subtotal)}
                                                </span>
                                                {!isFinalized && (
                                                    <Button
                                                        type="button"
                                                        size="sm"
                                                        variant="outline"
                                                        onClick={() =>
                                                            setTreatmentRows((prev) => prev.filter((_, i) => i !== idx))
                                                        }
                                                    >
                                                        Hapus
                                                    </Button>
                                                )}
                                            </div>
                                        </div>
                                    );
                                })}

                                <div className="flex justify-end border-t border-slate-100 pt-3 text-sm font-semibold text-slate-900">
                                    Estimasi Total Tindakan: {formatRupiah(treatmentTotal)}
                                </div>
                            </div>
                        )}
                    </Card>
                )}

                {activeTab === 'prescriptions' && (
                    <ResepSection
                        isFinalized={isFinalized}
                        products={products}
                        patientName={visit.patient?.name ?? 'Pasien'}
                        patientCode={visit.patient?.patient_code ?? '—'}
                        patientGender={visit.patient?.gender}
                        visitNumber={visit.visit_number}
                        weightKg={data.weight_kg}
                        doctorName={doctor_name}
                        branchName={branch_name}
                        allergiesCount={allergies.length}
                        nonRacikan={nonRacikanRows}
                        setNonRacikan={setNonRacikanRows}
                        racikan={racikanRows}
                        setRacikan={setRacikanRows}
                        prescriptionNotes={prescriptionNotes}
                        setPrescriptionNotes={setPrescriptionNotes}
                    />
                )}

                {activeTab === 'photos' && (
                    <div className="space-y-5">
                        <Card>
                            <CardHeader>
                                <CardTitle>Perbandingan Foto Before &amp; After</CardTitle>
                            </CardHeader>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <div className="rounded-xl border border-slate-200 p-3">
                                    <div className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
                                        Foto Before ({beforePhotos.length})
                                    </div>
                                    {beforePhotos.length === 0 ? (
                                        <div className="flex h-48 items-center justify-center rounded-lg bg-slate-50 text-xs text-slate-400">
                                            Belum ada foto Before
                                        </div>
                                    ) : (
                                        <div className="grid grid-cols-2 gap-2.5">
                                            {beforePhotos.map((ph) => (
                                                <div
                                                    key={ph.id}
                                                    className="overflow-hidden rounded-lg border border-slate-200"
                                                >
                                                    <button
                                                        type="button"
                                                        onClick={() => {
                                                            const idx = photos.findIndex((item) => item.id === ph.id);
                                                            setViewerState({ photos, index: idx >= 0 ? idx : 0 });
                                                        }}
                                                        className="group relative block w-full overflow-hidden"
                                                    >
                                                        <img
                                                            src={ph.imageUrl}
                                                            alt={ph.caption || 'Foto Before'}
                                                            className="h-40 w-full object-cover transition duration-300 group-hover:scale-105"
                                                        />
                                                        <span className="absolute right-2 top-2 rounded bg-black/60 px-1.5 py-0.5 text-[10px] font-medium text-white opacity-0 transition group-hover:opacity-100">
                                                            Zoom
                                                        </span>
                                                    </button>
                                                    <div className="flex items-center justify-between gap-1 bg-white px-2 py-1.5 text-[11px]">
                                                        <span className="truncate font-medium text-slate-700">
                                                            {ph.bodyArea || 'Wajah'}
                                                        </span>
                                                        {!isFinalized && (
                                                            <button
                                                                type="button"
                                                                onClick={() => handleDeleteSavedPhoto(ph.id)}
                                                                className="font-medium text-rose-600 hover:underline"
                                                            >
                                                                Hapus
                                                            </button>
                                                        )}
                                                    </div>
                                                </div>
                                            ))}
                                        </div>
                                    )}
                                </div>

                                <div className="rounded-xl border border-slate-200 p-3">
                                    <div className="mb-2 text-xs font-semibold uppercase tracking-wide text-teal-700">
                                        Foto After ({afterPhotos.length})
                                    </div>
                                    {afterPhotos.length === 0 ? (
                                        <div className="flex h-48 items-center justify-center rounded-lg bg-slate-50 text-xs text-slate-400">
                                            Belum ada foto After
                                        </div>
                                    ) : (
                                        <div className="grid grid-cols-2 gap-2.5">
                                            {afterPhotos.map((ph) => (
                                                <div
                                                    key={ph.id}
                                                    className="overflow-hidden rounded-lg border border-slate-200"
                                                >
                                                    <button
                                                        type="button"
                                                        onClick={() => {
                                                            const idx = photos.findIndex((item) => item.id === ph.id);
                                                            setViewerState({ photos, index: idx >= 0 ? idx : 0 });
                                                        }}
                                                        className="group relative block w-full overflow-hidden"
                                                    >
                                                        <img
                                                            src={ph.imageUrl}
                                                            alt={ph.caption || 'Foto After'}
                                                            className="h-40 w-full object-cover transition duration-300 group-hover:scale-105"
                                                        />
                                                        <span className="absolute right-2 top-2 rounded bg-black/60 px-1.5 py-0.5 text-[10px] font-medium text-white opacity-0 transition group-hover:opacity-100">
                                                            Zoom
                                                        </span>
                                                    </button>
                                                    <div className="flex items-center justify-between gap-1 bg-white px-2 py-1.5 text-[11px]">
                                                        <span className="truncate font-medium text-slate-700">
                                                            {ph.bodyArea || 'Wajah'}
                                                        </span>
                                                        {!isFinalized && (
                                                            <button
                                                                type="button"
                                                                onClick={() => handleDeleteSavedPhoto(ph.id)}
                                                                className="font-medium text-rose-600 hover:underline"
                                                            >
                                                                Hapus
                                                            </button>
                                                        )}
                                                    </div>
                                                </div>
                                            ))}
                                        </div>
                                    )}
                                </div>
                            </div>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Unggah Bukti Foto Tindakan (Before / After / Progress)</CardTitle>
                            </CardHeader>
                            <div className="grid grid-cols-1 gap-3 md:grid-cols-4">
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Jenis Foto</label>
                                    <SelectSearch
                                        hideLabel
                                        disabled={isFinalized}
                                        value={quickPhotoType}
                                        onChange={(val) => setQuickPhotoType(val as 'before' | 'after' | 'progress')}
                                        options={[
                                            { value: 'before', label: 'Before (Sebelum Tindakan)' },
                                            { value: 'after', label: 'After (Sesudah Tindakan)' },
                                            { value: 'progress', label: 'Progress / Kontrol' },
                                        ]}
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Area</label>
                                    <SelectSearch
                                        hideLabel
                                        disabled={isFinalized}
                                        value={quickPhotoArea}
                                        onChange={(val) => setQuickPhotoArea(val)}
                                        options={BODY_AREAS.map((area) => ({
                                            value: area,
                                            label: area,
                                        }))}
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-700">Keterangan</label>
                                    <input
                                        type="text"
                                        disabled={isFinalized}
                                        value={quickPhotoCaption}
                                        onChange={(e) => setQuickPhotoCaption(e.target.value)}
                                        placeholder="Opsional (mis. Hari ke-7)"
                                        className="min-h-10 w-full rounded-lg border border-slate-200 bg-white px-3 text-sm disabled:bg-slate-50 disabled:opacity-60"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-700">
                                        Upload / Kamera Langsung
                                    </label>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <input
                                            type="file"
                                            accept="image/*"
                                            disabled={isFinalized}
                                            onChange={(e) => handleFileSelect(e, record ? 'quick' : 'draft')}
                                            className="block min-w-0 flex-1 text-xs text-slate-600 file:mr-2 file:rounded-lg file:border-0 file:bg-teal-50 file:px-3 file:py-2 file:text-xs file:font-semibold file:text-teal-700 hover:file:bg-teal-100 disabled:cursor-not-allowed disabled:opacity-60"
                                        />
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="secondary"
                                            disabled={isFinalized}
                                            onClick={() => setCameraOpen(true)}
                                        >
                                            Kamera
                                        </Button>
                                    </div>
                                </div>
                            </div>

                            {record && quickPhotoData && (
                                <div className="mt-3 flex items-center gap-3 rounded-lg border border-teal-200 bg-teal-50/40 p-3">
                                    <button
                                        type="button"
                                        onClick={() =>
                                            setViewerState({
                                                photos: [
                                                    {
                                                        id: 'quick-preview',
                                                        photoType: quickPhotoType,
                                                        bodyArea: quickPhotoArea,
                                                        imageUrl: quickPhotoData,
                                                        caption: quickPhotoCaption || null,
                                                    },
                                                ],
                                                index: 0,
                                            })
                                        }
                                        className="group relative overflow-hidden rounded"
                                    >
                                        <img
                                            src={quickPhotoData}
                                            alt="Preview"
                                            className="h-16 w-16 rounded object-cover transition group-hover:scale-105"
                                        />
                                        <span className="absolute inset-0 flex items-center justify-center bg-black/40 text-[10px] font-semibold text-white opacity-0 transition group-hover:opacity-100">
                                            Zoom
                                        </span>
                                    </button>
                                    <div className="flex-1 text-xs text-slate-700">
                                        Siap diunggah sebagai <strong>{quickPhotoType.toUpperCase()}</strong> (
                                        {quickPhotoArea})
                                    </div>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="outline"
                                            onClick={() => {
                                                setQuickPhotoData('');
                                                toast.info(
                                                    'Preview foto dihapus',
                                                    'Foto belum diunggah telah dibatalkan.',
                                                );
                                            }}
                                        >
                                            Hapus
                                        </Button>
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="primary"
                                            onClick={handleQuickPhotoUpload}
                                        >
                                            Simpan Foto Sekarang
                                        </Button>
                                    </div>
                                </div>
                            )}

                            {draftPhotos.length > 0 && (
                                <div className="mt-4">
                                    <div className="mb-2 text-xs font-semibold text-slate-700">
                                        Foto Siap Disimpan ({draftPhotos.length}) — Klik foto untuk zoom &amp; periksa
                                        detail
                                    </div>
                                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
                                        {draftPhotos.map((ph, idx) => (
                                            <div
                                                key={idx}
                                                className="overflow-hidden rounded-lg border border-slate-200"
                                            >
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        setViewerState({
                                                            photos: draftPhotos.map((d, di) => ({
                                                                id: `draft-${di}`,
                                                                photoType: d.photoType,
                                                                bodyArea: d.bodyArea || null,
                                                                imageUrl: d.imageData,
                                                                caption: d.caption || null,
                                                            })),
                                                            index: idx,
                                                        })
                                                    }
                                                    className="group relative block w-full overflow-hidden"
                                                >
                                                    <img
                                                        src={ph.imageData}
                                                        alt="Draft"
                                                        className="h-32 w-full object-cover transition duration-300 group-hover:scale-105"
                                                    />
                                                    <span className="absolute right-2 top-2 rounded bg-black/60 px-1.5 py-0.5 text-[10px] font-medium text-white opacity-0 transition group-hover:opacity-100">
                                                        Zoom
                                                    </span>
                                                </button>
                                                <div className="flex items-center justify-between px-2 py-1 text-[11px]">
                                                    <span className="font-semibold uppercase text-teal-700">
                                                        {ph.photoType}
                                                    </span>
                                                    <button
                                                        type="button"
                                                        onClick={() => {
                                                            setDraftPhotos((prev) => prev.filter((_, i) => i !== idx));
                                                            toast.info(
                                                                'Foto dihapus',
                                                                'Foto dihapus dari antrean unggah.',
                                                            );
                                                        }}
                                                        className="font-medium text-rose-600 hover:underline"
                                                    >
                                                        Hapus
                                                    </button>
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                </div>
                            )}
                        </Card>
                    </div>
                )}

                {activeTab === 'history' && (
                    <Card>
                        <CardHeader>
                            <CardTitle>History Rekam Medis Pasien ({patient_history.length} Kunjungan)</CardTitle>
                        </CardHeader>
                        {patient_history.length === 0 ? (
                            <p className="py-8 text-center text-xs text-slate-400">
                                Belum ada riwayat rekam medis sebelumnya untuk pasien ini.
                            </p>
                        ) : (
                            <div className="space-y-4">
                                {patient_history.map((h) => (
                                    <div
                                        key={h.id}
                                        className="rounded-xl border border-slate-200 bg-slate-50/40 p-4 text-xs"
                                    >
                                        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200/80 pb-2.5">
                                            <div className="flex flex-wrap items-center gap-2">
                                                <span className="font-mono font-semibold text-slate-900">
                                                    {h.visitNumber}
                                                </span>
                                                <span className="text-slate-400">·</span>
                                                <span className="text-slate-600">{formatDateId(h.visitedAt)}</span>
                                                <span className="text-slate-400">·</span>
                                                <span className="font-medium text-slate-700">{h.doctorName}</span>
                                                <span className="text-slate-400">({h.branchName})</span>
                                            </div>
                                            <div className="flex items-center gap-2">
                                                <StatusBadge
                                                    label={h.status === 'finalized' ? 'Finalized' : 'Draft'}
                                                    tone={h.status === 'finalized' ? 'success' : 'warning'}
                                                />
                                                {h.visitId !== visit.id && (
                                                    <Link
                                                        href={`/clinical/visits/${h.visitId}`}
                                                        className="font-medium text-teal-700 hover:underline"
                                                    >
                                                        Buka →
                                                    </Link>
                                                )}
                                            </div>
                                        </div>

                                        <div className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2">
                                            <div>
                                                <div className="font-semibold text-slate-700">
                                                    Keluhan &amp; Diagnosa
                                                </div>
                                                <p className="mt-0.5 text-slate-600">
                                                    {h.chiefComplaint ? `Keluhan: ${h.chiefComplaint}. ` : ''}
                                                    {h.icd10Code ? `[${h.icd10Code}] ` : ''}
                                                    {h.assessmentDiagnosis || '—'}
                                                </p>
                                                {(h.skinType || h.fitzpatrickType) && (
                                                    <p className="mt-1 text-slate-500">
                                                        Kulit:{' '}
                                                        {[h.skinType, h.fitzpatrickType].filter(Boolean).join(' · ')}
                                                    </p>
                                                )}
                                            </div>
                                            <div>
                                                <div className="font-semibold text-slate-700">Tindakan &amp; Resep</div>
                                                <p className="mt-0.5 text-slate-600">
                                                    <strong>Tindakan:</strong>{' '}
                                                    {h.treatments.length > 0 ? h.treatments.join(', ') : 'Tidak ada'}
                                                </p>
                                                <p className="mt-0.5 text-slate-600">
                                                    <strong>Resep:</strong>{' '}
                                                    {h.prescriptions.length > 0
                                                        ? h.prescriptions.join('; ')
                                                        : 'Tidak ada'}
                                                </p>
                                            </div>
                                        </div>

                                        {h.photos.length > 0 && (
                                            <div className="mt-3 flex flex-wrap gap-2 border-t border-slate-200/70 pt-2.5">
                                                {h.photos.map((ph, idx) => (
                                                    <button
                                                        key={ph.id}
                                                        type="button"
                                                        onClick={() => setViewerState({ photos: h.photos, index: idx })}
                                                        className="group relative overflow-hidden rounded-lg border border-slate-200"
                                                    >
                                                        <img
                                                            src={ph.imageUrl}
                                                            alt={ph.photoType}
                                                            className="h-16 w-16 object-cover"
                                                        />
                                                        <span className="absolute bottom-0 left-0 right-0 bg-black/60 px-1 text-center text-[9px] font-semibold uppercase text-white">
                                                            {ph.photoType}
                                                        </span>
                                                    </button>
                                                ))}
                                            </div>
                                        )}
                                    </div>
                                ))}
                            </div>
                        )}
                    </Card>
                )}

                {!isFinalized && activeTab !== 'history' && (
                    <div className="flex flex-wrap items-center justify-end gap-2.5 rounded-xl border border-slate-200 bg-white px-4 py-3">
                        <Button type="submit" variant="outline" disabled={processing}>
                            Simpan Draft
                        </Button>
                        <Button
                            type="button"
                            variant="primary"
                            disabled={processing}
                            onClick={() => submitExamination(true)}
                        >
                            Finalisasi Rekam Medis
                        </Button>
                    </div>
                )}
            </form>

            {isFinalized && (
                <Card className="mt-5">
                    <CardHeader>
                        <CardTitle>Addendum Rekam Medis (Catatan Susulan Pasca Finalisasi)</CardTitle>
                    </CardHeader>
                    {addenda.length > 0 && (
                        <div className="mb-4 space-y-2.5">
                            {addenda.map((a) => (
                                <div key={a.id} className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs">
                                    <div className="flex items-center justify-between text-slate-500">
                                        <strong className="text-slate-800">{a.doctorName}</strong>
                                        <span>{formatDateId(a.createdAt)}</span>
                                    </div>
                                    <div className="mt-1 font-medium text-teal-800">Alasan: {a.reason}</div>
                                    <p className="mt-1 text-slate-700">{a.content}</p>
                                </div>
                            ))}
                        </div>
                    )}
                    <form onSubmit={handleAddendumSubmit} className="grid grid-cols-1 gap-3 md:grid-cols-3">
                        <input
                            type="text"
                            required
                            value={addendumReason}
                            onChange={(e) => setAddendumReason(e.target.value)}
                            placeholder="Alasan addendum (mis. Evaluasi kontrol hari ke-3)"
                            className="min-h-10 rounded-lg border border-slate-200 px-3 text-sm"
                        />
                        <input
                            type="text"
                            required
                            value={addendumContent}
                            onChange={(e) => setAddendumContent(e.target.value)}
                            placeholder="Isi catatan susulan dokter..."
                            className="min-h-10 rounded-lg border border-slate-200 px-3 text-sm"
                        />
                        <Button type="submit" variant="secondary">
                            + Tambah Addendum
                        </Button>
                    </form>
                </Card>
            )}

            <ClinicalCameraModal
                open={cameraOpen}
                onClose={() => setCameraOpen(false)}
                onCapture={(dataUrl) => {
                    if (record) {
                        setQuickPhotoData(dataUrl);
                        toast.success(
                            'Foto kamera diambil',
                            'Klik preview untuk zoom atau tekan Simpan Foto Sekarang.',
                        );
                    } else {
                        setDraftPhotos((prev) => [
                            ...prev,
                            {
                                photoType: quickPhotoType,
                                bodyArea: quickPhotoArea,
                                imageData: dataUrl,
                                caption: quickPhotoCaption,
                            },
                        ]);
                        setQuickPhotoCaption('');
                        toast.success('Foto kamera diambil', 'Klik foto untuk zoom atau Simpan Draft / Finalisasi.');
                    }
                }}
            />

            <ClinicalPhotoViewerModal
                photos={viewerState?.photos ?? []}
                initialIndex={viewerState ? viewerState.index : null}
                onClose={() => setViewerState(null)}
            />
        </AppShell>
    );
}
