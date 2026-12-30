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
import {
    type NonRacikanDraft,
    type RacikanDraft,
    type PrescriptionEstimate,
    ResepSection,
} from './components/ResepSection';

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
    availableStock: number;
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
    can_edit_finalized?: boolean;
    edit_locked_reason?: string | null;
    treatments: TreatmentOption[];
    products: ProductOption[];
    billing?: {
        hasInvoice: boolean;
        invoiceTotal: number;
        billedTreatmentTotal: number;
        billedPrescriptionTotal: number;
        otherTotal: number;
        unbilledTreatmentTotal: number;
        unbilledTreatmentCount: number;
    };
    branch_name?: string;
    doctor_name?: string;
    allergies: AllergyItem[];
    existing_treatments: VisitTreatmentItem[];
    existing_prescriptions: VisitPrescriptionItem[];
    photos: ClinicalPhotoItem[];
    addenda: AddendumItem[];
    patient_history: PatientHistoryRecord[];
    patient_deposits?: {
        id: string;
        label: string;
        serviceType: string;
        balance: number;
        remainingQty: number;
        plannedForVisit?: boolean;
        plannedQty?: number | null;
    }[];
}

interface DraftTreatmentRow {
    treatmentId: string;
    qty: number;
    instructions: string;
}

const emptyVisitBilling = {
    hasInvoice: false,
    invoiceTotal: 0,
    billedTreatmentTotal: 0,
    billedPrescriptionTotal: 0,
    otherTotal: 0,
    unbilledTreatmentTotal: 0,
    unbilledTreatmentCount: 0,
};

const treatmentStatusLabels: Record<string, string> = {
    draft: 'Draft',
    ordered: 'Dipesan',
    pending: 'Menunggu',
    in_progress: 'Sedang dikerjakan',
    completed: 'Selesai',
    cancelled: 'Dibatalkan',
};

function draftTreatmentRows(items: VisitTreatmentItem[]): DraftTreatmentRow[] {
    return items.map(({ treatmentId, qty, instructions }) => ({
        treatmentId,
        qty,
        instructions: instructions ?? '',
    }));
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
    can_edit_finalized = false,
    edit_locked_reason = null,
    treatments,
    products,
    billing: billingSnapshot,
    branch_name = 'Rahmie Clinic',
    doctor_name = 'Dokter',
    allergies,
    existing_treatments,
    existing_prescriptions,
    photos,
    addenda,
    patient_history,
    patient_deposits = [],
}: ExamineProps) {
    const billing = billingSnapshot ?? emptyVisitBilling;
    const isPrescriptionDispensed = existing_prescriptions.some(
        (p) => p.prescriptionStatus === 'dispensed' || p.prescriptionStatus === 'handed_over',
    );
    const isFinalized = record?.status === 'finalized';
    const isLocked = isFinalized
        ? !can_edit_finalized
        : visit.status === 'completed' || visit.status === 'cancelled' || isPrescriptionDispensed;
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

    const [treatmentRows, setTreatmentRows] = useState(() => draftTreatmentRows(existing_treatments));
    const [confirmFinalizeOpen, setConfirmFinalizeOpen] = useState(false);
    const [showValidationErrors, setShowValidationErrors] = useState(false);
    const [allergyFormOpen, setAllergyFormOpen] = useState(false);
    const [allergyName, setAllergyName] = useState('');
    const [allergySeverity, setAllergySeverity] = useState<'mild' | 'moderate' | 'severe'>('moderate');
    const [allergyReaction, setAllergyReaction] = useState('');
    const [allergySaving, setAllergySaving] = useState(false);

    const [nonRacikanRows, setNonRacikanRows] = useState<NonRacikanDraft[]>(() =>
        existing_prescriptions
            .filter((p) => !p.isCompounded)
            .map((p) => ({
                productId: p.productId ?? '',
                productName: p.productName,
                dosageForm: p.dosageForm ?? 'Tablet',
                dosePerUnit: p.dosePerUnit ?? '1',
                frequency: p.frequency ?? '3 x sehari',
                route: p.route ?? 'Topikal',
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
    const productPrices = useMemo(
        () => new Map(products.map((product) => [product.id, product.sellingPrice])),
        [products],
    );
    const draftTreatmentTotal = treatmentRows.reduce((sum, row) => {
        const treatment = treatmentMap.get(row.treatmentId);
        return sum + (treatment ? Number(treatment.base_price) * row.qty : 0);
    }, 0);
    const nonRacikanEstimates: PrescriptionEstimate[] = nonRacikanRows.map((row) => {
        if (!row.productName.trim()) return { amount: 0, complete: true };
        const price = productPrices.get(row.productId);
        return { amount: (price ?? 0) * row.qty, complete: price !== undefined };
    });
    const racikanEstimates: PrescriptionEstimate[] = racikanRows.map((row) => {
        if (!row.name.trim()) return { amount: 0, complete: true };
        const ingredients = row.ingredients.filter((ingredient) => ingredient.name.trim());
        let complete = ingredients.length > 0;
        const amount = ingredients.reduce((sum, ingredient) => {
            const price = productPrices.get(ingredient.productId);
            if (price === undefined) complete = false;
            const parsedQty = Number(ingredient.qty);
            const qty = Number.isFinite(parsedQty) ? Math.max(1, parsedQty) : 1;
            return sum + (price ?? 0) * qty;
        }, 0);
        return { amount: Math.round(amount * 100) / 100, complete };
    });
    const prescriptionEstimates = [...nonRacikanEstimates, ...racikanEstimates];
    const draftPrescriptionTotal = prescriptionEstimates.reduce((sum, estimate) => sum + estimate.amount, 0);
    const draftPricesIncomplete =
        treatmentRows.some((row) => !treatmentMap.has(row.treatmentId)) ||
        prescriptionEstimates.some((estimate) => !estimate.complete);
    const treatmentTotal = isLocked
        ? billing.billedTreatmentTotal + billing.unbilledTreatmentTotal
        : draftTreatmentTotal;
    const prescriptionTotal = isLocked ? billing.billedPrescriptionTotal : draftPrescriptionTotal;
    const grandTotal = isLocked
        ? billing.invoiceTotal + billing.unbilledTreatmentTotal
        : treatmentTotal + prescriptionTotal + billing.otherTotal;
    const hasPendingTreatments = isLocked && billing.unbilledTreatmentCount > 0;
    const isEstimate = !isLocked || hasPendingTreatments;

    const depositCoverageItems = useMemo(() => {
        return patient_deposits
            .filter((dep) => dep.plannedForVisit)
            .map((dep) => {
                const key = dep.label.trim().toLowerCase();
                if (dep.serviceType === 'treatment') {
                    const tr = treatments.find((t) => t.name.trim().toLowerCase() === key);
                    if (!tr) return null;
                    const matchedQty = isLocked
                        ? existing_treatments
                              .filter((item) => item.treatmentName.trim().toLowerCase() === key)
                              .reduce((sum, item) => sum + item.qty, 0)
                        : treatmentRows
                              .filter((row) => row.treatmentId === tr.id)
                              .reduce((sum, row) => sum + Math.max(0, Number(row.qty) || 0), 0);
                    if (matchedQty <= 0) return null;
                    const unitPrice = Number(tr.base_price) || 0;
                    const coveredQty = dep.remainingQty > 0 ? Math.min(dep.remainingQty, matchedQty) : matchedQty;
                    const extraQty = Math.max(0, matchedQty - coveredQty);
                    const coveredAmount = Math.min(dep.balance, coveredQty * unitPrice);
                    const extraAmount = Math.max(0, matchedQty * unitPrice - coveredAmount);
                    return {
                        id: dep.id,
                        label: dep.label,
                        matchedQty,
                        coveredQty,
                        extraQty,
                        coveredAmount,
                        extraAmount,
                    };
                }
                const prod = products.find((p) => p.name.trim().toLowerCase() === key);
                if (!prod) return null;
                const matchedQty = isLocked
                    ? existing_prescriptions
                          .filter((item) => !item.isCompounded && item.productName.trim().toLowerCase() === key)
                          .reduce((sum, item) => sum + item.qty, 0)
                    : nonRacikanRows
                          .filter((row) => row.productId === prod.id)
                          .reduce((sum, row) => sum + Math.max(0, Number(row.qty) || 0), 0);
                if (matchedQty <= 0) return null;
                const unitPrice = prod.sellingPrice || 0;
                const coveredQty = dep.remainingQty > 0 ? Math.min(dep.remainingQty, matchedQty) : matchedQty;
                const extraQty = Math.max(0, matchedQty - coveredQty);
                const coveredAmount = Math.min(dep.balance, coveredQty * unitPrice);
                const extraAmount = Math.max(0, matchedQty * unitPrice - coveredAmount);
                return { id: dep.id, label: dep.label, matchedQty, coveredQty, extraQty, coveredAmount, extraAmount };
            })
            .filter((item): item is NonNullable<typeof item> => item !== null);
    }, [
        patient_deposits,
        treatments,
        products,
        treatmentRows,
        nonRacikanRows,
        existing_treatments,
        existing_prescriptions,
        isLocked,
    ]);

    const estimatedDepositCovered = Math.min(
        grandTotal,
        depositCoverageItems.reduce((sum, item) => sum + item.coveredAmount, 0),
    );
    const estimatedRemainingAfterDeposit = Math.max(0, grandTotal - estimatedDepositCovered);

    const beforePhotos = useMemo(() => photos.filter((p) => p.photoType === 'before'), [photos]);
    const afterPhotos = useMemo(() => photos.filter((p) => p.photoType === 'after'), [photos]);
    const progressPhotos = useMemo(() => photos.filter((p) => p.photoType === 'progress'), [photos]);

    const vitalErrors = useMemo(() => {
        const errs: Record<string, string> = {};
        const bp = data.blood_pressure.trim();
        if (bp) {
            const parts = bp.split('/');
            const sys = parts.length === 2 ? Number(parts[0].trim()) : NaN;
            const dia = parts.length === 2 ? Number(parts[1].trim()) : NaN;
            if (
                !Number.isInteger(sys) ||
                !Number.isInteger(dia) ||
                sys < 50 ||
                sys > 260 ||
                dia < 30 ||
                dia > 160 ||
                sys <= dia
            ) {
                errs.blood_pressure = 'Format sistolik/diastolik tidak valid (mis. 120/80).';
            }
        }
        const hr = data.heart_rate.trim();
        if (hr) {
            const n = Number(hr);
            if (!Number.isInteger(n) || n < 30 || n > 220) {
                errs.heart_rate = 'Nadi harus 30–220 bpm.';
            }
        }
        const temp = data.temperature_c.trim();
        if (temp) {
            const n = Number(temp);
            if (!Number.isFinite(n) || n < 32 || n > 43) {
                errs.temperature_c = 'Suhu harus 32.0–43.0 °C.';
            }
        }
        const wt = data.weight_kg.trim();
        if (wt) {
            const n = Number(wt);
            if (!Number.isFinite(n) || n < 1 || n > 350) {
                errs.weight_kg = 'Berat badan harus 1–350 kg.';
            }
        }
        const ht = data.height_cm.trim();
        if (ht) {
            const n = Number(ht);
            if (!Number.isFinite(n) || n < 30 || n > 250) {
                errs.height_cm = 'Tinggi badan harus 30–250 cm.';
            }
        }
        if (data.follow_up_date.trim()) {
            const todayWib = new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Jakarta' }).format(new Date());
            if (data.follow_up_date.trim() < todayWib) {
                errs.follow_up_date = 'Tanggal kontrol ulang tidak boleh di masa lalu.';
            }
        }
        return errs;
    }, [data.blood_pressure, data.heart_rate, data.temperature_c, data.weight_kg, data.height_cm, data.follow_up_date]);

    const finalizeSoapErrors = useMemo(() => {
        const errs: Record<string, string> = {};
        if (!data.chief_complaint.trim() && !data.subjective.trim()) {
            errs.chief_complaint = 'Wajib diisi untuk finalisasi (Keluhan Utama atau Anamnesis).';
        }
        if (!data.objective.trim()) {
            errs.objective = 'Wajib diisi untuk finalisasi (Pemeriksaan Fisik / Objektif).';
        }
        if (!data.assessment_diagnosis.trim() && !data.icd10_code.trim()) {
            errs.assessment_diagnosis = 'Wajib diisi untuk finalisasi (Diagnosa Utama atau Kode ICD-10).';
        }
        if (!data.plan.trim()) {
            errs.plan = 'Wajib diisi untuk finalisasi (Rencana Terapi & Edukasi).';
        }
        return errs;
    }, [data.chief_complaint, data.subjective, data.objective, data.assessment_diagnosis, data.icd10_code, data.plan]);

    const finalizeRxErrors = useMemo(() => {
        const msgs: string[] = [];
        nonRacikanRows.forEach((r, idx) => {
            if (!r.productName.trim() || r.qty <= 0) return;
            if (
                !r.dosageInstruction.trim() ||
                !r.frequency.trim() ||
                !r.route.trim() ||
                !(Number(r.durationDays) > 0)
            ) {
                msgs.push(
                    `Resep #${idx + 1} (${r.productName}): lengkapi aturan pakai, frekuensi, rute, dan durasi (> 0 hari).`,
                );
            }
        });
        racikanRows.forEach((r, idx) => {
            if (!r.name.trim() || r.qty <= 0) return;
            const validIngs = r.ingredients.filter((ing) => ing.name.trim());
            if (!r.dosageInstruction.trim() || validIngs.length === 0) {
                msgs.push(`Racikan #${idx + 1} (${r.name}): lengkapi aturan pakai dan minimal 1 bahan.`);
            }
        });
        return msgs;
    }, [nonRacikanRows, racikanRows]);

    const isVisitUncalled = visit.status === 'waiting' || visit.status === 'registered';

    const submitExamination = (finalize: boolean) => {
        if (isVisitUncalled) {
            toast.error(
                'Pasien belum dipanggil',
                'Panggil pasien dari antrean terlebih dahulu sebelum memeriksa atau memfinalisasi.',
            );
            return;
        }
        if (treatmentRows.some((row) => !row.treatmentId || !Number.isInteger(row.qty) || row.qty < 1)) {
            setActiveTab('treatments');
            toast.error('Tindakan belum lengkap', 'Pilih tindakan dan isi jumlah minimal satu untuk setiap baris.');
            return;
        }

        const requestedByProduct = new Map<string, number>();
        for (const row of nonRacikanRows) {
            if (row.productId && row.productName.trim() && row.qty > 0) {
                requestedByProduct.set(row.productId, (requestedByProduct.get(row.productId) ?? 0) + row.qty);
            }
        }
        for (const row of racikanRows) {
            if (row.name.trim() && row.qty > 0) {
                for (const ing of row.ingredients) {
                    if (ing.productId && ing.name.trim()) {
                        const q = Math.max(1, Math.ceil(Number(ing.qty || '1') || 1));
                        requestedByProduct.set(ing.productId, (requestedByProduct.get(ing.productId) ?? 0) + q);
                    }
                }
            }
        }
        for (const [pid, wanted] of requestedByProduct.entries()) {
            const prod = products.find((p) => p.id === pid);
            if (prod && wanted > prod.availableStock) {
                setActiveTab('prescriptions');
                toast.error(
                    'Stok resep tidak mencukupi',
                    `Stok ${prod.name} hanya tersedia ${prod.availableStock} (diminta ${wanted}).`,
                );
                return;
            }
        }

        router.post(
            `/clinical/visits/${visit.id}`,
            {
                ...data,
                heart_rate: data.heart_rate ? Number(data.heart_rate) : null,
                prescription_notes: prescriptionNotes || null,
                finalize,
                treatments: treatmentRows.map((row) => ({
                    treatment_id: row.treatmentId,
                    qty: row.qty,
                    instructions: row.instructions || null,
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
                onSuccess: (page) => {
                    const savedTreatments = page.props.existing_treatments as VisitTreatmentItem[] | undefined;
                    if (savedTreatments) setTreatmentRows(draftTreatmentRows(savedTreatments));
                    setDraftPhotos([]);
                    toast.success(
                        finalize ? 'Rekam medis difinalisasi' : 'Draft rekam medis tersimpan',
                        finalize
                            ? 'Pemeriksaan selesai dan status kunjungan diperbarui.'
                            : 'Anda masih dapat melengkapi data sebelum finalisasi.',
                    );
                },
                onError: (errors) => {
                    const firstErr = Object.values(errors)[0];
                    toast.error(
                        'Gagal menyimpan rekam medis',
                        firstErr || 'Periksa kembali isian formulir lalu coba lagi.',
                    );
                },
            },
        );
    };

    const handleFormSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (Object.keys(vitalErrors).length > 0) {
            setShowValidationErrors(true);
            setActiveTab('soap');
            toast.error('Periksa tanda vital / kontrol ulang', Object.values(vitalErrors)[0]);
            return;
        }
        submitExamination(false);
    };

    const handleFinalizeClick = () => {
        const missingSoap = Object.values(finalizeSoapErrors);
        const vitalMsgs = Object.values(vitalErrors);
        if (missingSoap.length > 0 || vitalMsgs.length > 0) {
            setShowValidationErrors(true);
            setActiveTab('soap');
            toast.error(
                'Belum dapat difinalisasi',
                missingSoap[0] ?? vitalMsgs[0] ?? 'Lengkapi isian wajib SOAP terlebih dahulu.',
            );
            return;
        }
        if (finalizeRxErrors.length > 0) {
            setShowValidationErrors(true);
            setActiveTab('prescriptions');
            toast.error('Resep obat belum lengkap', finalizeRxErrors[0]);
            return;
        }
        if (isFinalized) {
            submitExamination(true);
            return;
        }
        setConfirmFinalizeOpen(true);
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

    const treatmentCount = isLocked ? existing_treatments.length : treatmentRows.length;
    const tabs = [
        { id: 'soap', label: 'SOAP, Vital & Diagnosa' },
        { id: 'treatments', label: `Tindakan (${treatmentCount})` },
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
                            label={
                                isFinalized
                                    ? isLocked
                                        ? 'Final (Terkunci)'
                                        : 'Final (Bisa Diubah Sebelum Bayar)'
                                    : record
                                      ? 'Draft'
                                      : 'Pemeriksaan Baru'
                            }
                            tone={isFinalized ? (isLocked ? 'success' : 'info') : 'warning'}
                        />
                    </div>
                }
            />

            {patient_deposits.length > 0 && (
                <section
                    className="mb-4 rounded-xl border border-teal-200 bg-teal-50/70 px-4 py-3"
                    aria-label="Deposit aktif pasien"
                >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="text-xs font-semibold text-teal-900">
                            Deposit Aktif Pasien ({patient_deposits.length})
                        </div>
                        <span className="text-[11px] text-teal-800">
                            Resep obat &amp; tindakan di luar paket deposit tetap ditagihkan terpisah di kasir.
                        </span>
                    </div>
                    <div className="mt-2 flex flex-wrap gap-2">
                        {patient_deposits.map((dep) => {
                            const key = dep.label.trim().toLowerCase();
                            const matchedTreatment =
                                dep.serviceType === 'treatment'
                                    ? treatments.find((t) => t.name.trim().toLowerCase() === key)
                                    : undefined;
                            const alreadyInTreatment = matchedTreatment
                                ? treatmentRows.some((row) => row.treatmentId === matchedTreatment.id)
                                : false;
                            const matchedProduct =
                                dep.serviceType === 'product'
                                    ? products.find((p) => p.name.trim().toLowerCase() === key)
                                    : undefined;
                            const alreadyInRx = matchedProduct
                                ? nonRacikanRows.some((row) => row.productId === matchedProduct.id)
                                : false;
                            const liveMatchedQty = matchedTreatment
                                ? treatmentRows
                                      .filter((row) => row.treatmentId === matchedTreatment.id)
                                      .reduce((sum, row) => sum + Math.max(0, Number(row.qty) || 0), 0)
                                : matchedProduct
                                  ? nonRacikanRows
                                        .filter((row) => row.productId === matchedProduct.id)
                                        .reduce((sum, row) => sum + Math.max(0, Number(row.qty) || 0), 0)
                                  : 0;
                            const displayPlannedQty = liveMatchedQty > 0 ? liveMatchedQty : dep.plannedQty;

                            return (
                                <span
                                    key={dep.id}
                                    className={`inline-flex flex-wrap items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs ${
                                        dep.plannedForVisit
                                            ? 'border-teal-500 bg-white text-teal-950 ring-1 ring-teal-500/30'
                                            : 'border-teal-200 bg-white text-teal-900'
                                    }`}
                                >
                                    {dep.plannedForVisit && (
                                        <span className="rounded bg-teal-600 px-1.5 py-0.5 text-[10px] font-semibold text-white">
                                            Dipilih di Resepsionis
                                            {displayPlannedQty && displayPlannedQty > 0
                                                ? ` (${displayPlannedQty}×)`
                                                : ''}
                                        </span>
                                    )}
                                    <span className="font-semibold">{dep.label}</span>
                                    {dep.remainingQty > 0 && (
                                        <span className="rounded bg-teal-100 px-1.5 py-0.5 text-[11px] font-medium text-teal-800">
                                            Sisa {dep.remainingQty} sesi
                                        </span>
                                    )}
                                    <span className="font-mono text-[11px] text-slate-600">
                                        {formatRupiah(dep.balance)}
                                    </span>
                                    {!isLocked && matchedTreatment && !alreadyInTreatment && (
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setTreatmentRows((prev) => [
                                                    ...prev,
                                                    {
                                                        treatmentId: matchedTreatment.id,
                                                        qty: dep.plannedQty && dep.plannedQty > 0 ? dep.plannedQty : 1,
                                                        instructions: 'Pakai Deposit',
                                                    },
                                                ]);
                                                setActiveTab('treatments');
                                                toast.success(
                                                    'Tindakan deposit ditambahkan',
                                                    `${matchedTreatment.name} masuk ke tab Tindakan.`,
                                                );
                                            }}
                                            className="rounded bg-teal-700 px-2 py-0.5 text-[11px] font-medium text-white hover:bg-teal-800"
                                        >
                                            + Masukkan ke Tindakan
                                        </button>
                                    )}
                                    {!isLocked && matchedProduct && !alreadyInRx && (
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setNonRacikanRows((prev) => [
                                                    ...prev,
                                                    {
                                                        productId: matchedProduct.id,
                                                        productName: matchedProduct.name,
                                                        dosageForm: 'Pcs',
                                                        dosePerUnit: '1',
                                                        frequency: 'Sesuai anjuran',
                                                        route: 'Topikal',
                                                        durationDays: '1',
                                                        qty: dep.plannedQty && dep.plannedQty > 0 ? dep.plannedQty : 1,
                                                        dosageInstruction: 'Pakai Deposit',
                                                    },
                                                ]);
                                                setActiveTab('prescriptions');
                                                toast.success(
                                                    'Produk deposit ditambahkan',
                                                    `${matchedProduct.name} masuk ke tab Resep.`,
                                                );
                                            }}
                                            className="rounded bg-teal-700 px-2 py-0.5 text-[11px] font-medium text-white hover:bg-teal-800"
                                        >
                                            + Masukkan ke Resep
                                        </button>
                                    )}
                                </span>
                            );
                        })}
                    </div>
                </section>
            )}

            {(!isLocked || billingSnapshot) && (
                <section
                    className="mb-4 rounded-xl border border-slate-200 bg-white p-4"
                    aria-label="Ringkasan biaya kunjungan"
                >
                    <dl
                        aria-live="polite"
                        className="grid grid-cols-2 gap-x-4 gap-y-3 text-sm tabular-nums lg:grid-cols-4 lg:items-center"
                    >
                        <div>
                            <dt className="text-xs text-slate-600">Tindakan</dt>
                            <dd className="mt-1 font-semibold">{formatRupiah(treatmentTotal)}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-600">Resep dan obat</dt>
                            <dd className="mt-1 font-semibold">{formatRupiah(prescriptionTotal)}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-slate-600">Biaya lain dan penyesuaian</dt>
                            <dd className="mt-1 font-semibold">{formatRupiah(billing.otherTotal)}</dd>
                        </div>
                        <div className="rounded-lg bg-[var(--color-primary-soft)] px-3 py-2 text-[var(--color-primary-active)]">
                            <dt className="text-xs font-medium">
                                {isEstimate ? 'Estimasi grand total' : 'Grand total'}
                            </dt>
                            <dd className="mt-0.5 text-lg font-bold">{formatRupiah(grandTotal)}</dd>
                        </div>
                    </dl>
                    {estimatedDepositCovered > 0 && (
                        <div className="mt-3 rounded-lg border border-teal-200 bg-teal-50/70 px-3 py-2.5 text-xs text-teal-950">
                            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                                <div>
                                    <span className="text-teal-800">Ditanggung Deposit (Estimasi): </span>
                                    <strong className="font-semibold text-teal-900">
                                        −{formatRupiah(estimatedDepositCovered)}
                                    </strong>
                                </div>
                                <div className="sm:text-right">
                                    <span className="text-teal-800">Estimasi Sisa Bayar di Kasir: </span>
                                    <strong className="text-sm font-bold text-slate-900">
                                        {formatRupiah(estimatedRemainingAfterDeposit)}
                                    </strong>
                                </div>
                            </div>
                            <div className="mt-1.5 flex flex-wrap gap-x-4 gap-y-1 text-[11px] text-teal-900">
                                {depositCoverageItems.map((item) => (
                                    <span key={item.id}>
                                        <strong>{item.label}:</strong> {item.coveredQty}× pakai deposit (
                                        {formatRupiah(item.coveredAmount)})
                                        {item.extraQty > 0 && (
                                            <span className="font-medium text-amber-800">
                                                {' '}
                                                · {item.extraQty}× melebihi sisa deposit → harga normal (+
                                                {formatRupiah(item.extraAmount)})
                                            </span>
                                        )}
                                    </span>
                                ))}
                            </div>
                        </div>
                    )}
                    {!isLocked && (
                        <p className="mt-3 text-xs text-slate-600">
                            {draftPricesIncomplete
                                ? 'Estimasi mencakup item yang sudah memiliki harga katalog.'
                                : 'Estimasi mengikuti harga katalog sebelum diskon dan penyesuaian kasir.'}
                        </p>
                    )}
                    {hasPendingTreatments && (
                        <p className="mt-3 text-xs text-slate-600">
                            Tagihan saat ini {formatRupiah(billing.invoiceTotal)}. Tindakan belum ditagihkan{' '}
                            {formatRupiah(billing.unbilledTreatmentTotal)}.
                        </p>
                    )}
                    {isLocked && !isEstimate && !billing.hasInvoice && (
                        <p className="mt-3 text-xs text-slate-600">Belum ada tagihan aktif untuk kunjungan ini.</p>
                    )}
                </section>
            )}

            <div
                className={`mb-4 rounded-xl border px-4 py-3 text-xs ${
                    allergies.length > 0
                        ? 'border-rose-200 bg-rose-50 text-rose-900'
                        : 'border-amber-200 bg-amber-50 text-amber-900'
                }`}
            >
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="font-semibold">
                        {allergies.length > 0
                            ? `Peringatan Alergi Pasien (${allergies.length}):`
                            : 'Kajian Alergi Pasien: Belum tercatat (verifikasi sebelum meresepkan obat)'}
                    </div>
                    {!isLocked && (
                        <Button type="button" size="sm" variant="outline" onClick={() => setAllergyFormOpen((v) => !v)}>
                            {allergyFormOpen ? 'Tutup Form Alergi' : '+ Catat Alergi'}
                        </Button>
                    )}
                </div>

                {allergies.length > 0 && (
                    <div className="mt-2 flex flex-wrap gap-2">
                        {allergies.map((a) => (
                            <span
                                key={a.id}
                                className="inline-flex items-center gap-1.5 rounded-full border border-rose-300 bg-white px-2.5 py-0.5 font-medium text-rose-800"
                            >
                                <span>
                                    {a.allergen} (
                                    {a.severity === 'severe' ? 'Berat' : a.severity === 'mild' ? 'Ringan' : 'Sedang'})
                                    {a.reaction ? ` — ${a.reaction}` : ''}
                                </span>
                                {!isLocked && (
                                    <button
                                        type="button"
                                        aria-label={`Hapus alergi ${a.allergen}`}
                                        className="ml-0.5 rounded-full px-1 text-rose-600 hover:bg-rose-100"
                                        onClick={() => {
                                            router.post(
                                                `/clinical/visits/${visit.id}/allergies/delete`,
                                                { allergy_id: a.id },
                                                {
                                                    preserveScroll: true,
                                                    onSuccess: () => toast.success('Catatan alergi dihapus.'),
                                                },
                                            );
                                        }}
                                    >
                                        ×
                                    </button>
                                )}
                            </span>
                        ))}
                    </div>
                )}

                {allergyFormOpen && !isLocked && (
                    <div className="mt-3 grid grid-cols-1 gap-2 rounded-lg border border-slate-200 bg-white p-3 sm:grid-cols-12 sm:items-end">
                        <div className="sm:col-span-4">
                            <label htmlFor="allergy-name" className="mb-1 block font-medium text-slate-700">
                                Nama Alergen / Obat{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <input
                                id="allergy-name"
                                type="text"
                                value={allergyName}
                                onChange={(e) => setAllergyName(e.target.value)}
                                placeholder="Mis. Penisilin, Hidrokuinon, Seafood"
                                className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs text-slate-900"
                            />
                        </div>
                        <div className="sm:col-span-3">
                            <label htmlFor="allergy-severity" className="mb-1 block font-medium text-slate-700">
                                Tingkat Keparahan
                            </label>
                            <select
                                id="allergy-severity"
                                value={allergySeverity}
                                onChange={(e) => setAllergySeverity(e.target.value as 'mild' | 'moderate' | 'severe')}
                                className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs text-slate-900"
                            >
                                <option value="mild">Ringan (Mild)</option>
                                <option value="moderate">Sedang (Moderate)</option>
                                <option value="severe">Berat (Severe)</option>
                            </select>
                        </div>
                        <div className="sm:col-span-3">
                            <label htmlFor="allergy-reaction" className="mb-1 block font-medium text-slate-700">
                                Reaksi / Catatan
                            </label>
                            <input
                                id="allergy-reaction"
                                type="text"
                                value={allergyReaction}
                                onChange={(e) => setAllergyReaction(e.target.value)}
                                placeholder="Mis. Ruam gatal, bengkak"
                                className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs text-slate-900"
                            />
                        </div>
                        <div className="sm:col-span-2">
                            <Button
                                type="button"
                                size="sm"
                                className="w-full"
                                disabled={allergySaving}
                                onClick={() => {
                                    if (!allergyName.trim()) {
                                        toast.error('Nama alergen wajib diisi.');
                                        return;
                                    }
                                    setAllergySaving(true);
                                    router.post(
                                        `/clinical/visits/${visit.id}/allergies`,
                                        {
                                            allergen: allergyName.trim(),
                                            severity: allergySeverity,
                                            reaction: allergyReaction.trim() || null,
                                        },
                                        {
                                            preserveScroll: true,
                                            onSuccess: () => {
                                                toast.success('Alergi pasien dicatat.');
                                                setAllergyName('');
                                                setAllergyReaction('');
                                                setAllergyFormOpen(false);
                                            },
                                            onFinish: () => setAllergySaving(false),
                                        },
                                    );
                                }}
                            >
                                Simpan Alergi
                            </Button>
                        </div>
                    </div>
                )}
            </div>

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
                                <FormField
                                    id="chief_complaint"
                                    label="Keluhan Utama"
                                    required
                                    error={showValidationErrors ? finalizeSoapErrors.chief_complaint : undefined}
                                >
                                    <input
                                        id="chief_complaint"
                                        type="text"
                                        disabled={isLocked}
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
                                        disabled={isLocked}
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
                                            disabled={isLocked}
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
                                <FormField
                                    id="blood_pressure"
                                    label="Tekanan Darah"
                                    error={showValidationErrors ? vitalErrors.blood_pressure : undefined}
                                >
                                    <input
                                        id="blood_pressure"
                                        type="text"
                                        disabled={isLocked}
                                        value={data.blood_pressure}
                                        onChange={(e) => setData('blood_pressure', e.target.value)}
                                        placeholder="120/80"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField
                                    id="heart_rate"
                                    label="Nadi (bpm)"
                                    error={showValidationErrors ? vitalErrors.heart_rate : undefined}
                                >
                                    <input
                                        id="heart_rate"
                                        type="number"
                                        disabled={isLocked}
                                        value={data.heart_rate}
                                        onChange={(e) => setData('heart_rate', e.target.value)}
                                        placeholder="80"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField
                                    id="temperature_c"
                                    label="Suhu (°C)"
                                    error={showValidationErrors ? vitalErrors.temperature_c : undefined}
                                >
                                    <input
                                        id="temperature_c"
                                        type="text"
                                        disabled={isLocked}
                                        value={data.temperature_c}
                                        onChange={(e) => setData('temperature_c', e.target.value)}
                                        placeholder="36.5"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField
                                    id="weight_kg"
                                    label="Berat Badan (kg)"
                                    error={showValidationErrors ? vitalErrors.weight_kg : undefined}
                                >
                                    <input
                                        id="weight_kg"
                                        type="text"
                                        disabled={isLocked}
                                        value={data.weight_kg}
                                        onChange={(e) => setData('weight_kg', e.target.value)}
                                        placeholder="55"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField
                                    id="height_cm"
                                    label="Tinggi Badan (cm)"
                                    error={showValidationErrors ? vitalErrors.height_cm : undefined}
                                >
                                    <input
                                        id="height_cm"
                                        type="text"
                                        disabled={isLocked}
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
                                    disabled={isLocked}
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
                                    disabled={isLocked}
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
                                        disabled={isLocked}
                                        value={data.skin_problems}
                                        onChange={(e) => setData('skin_problems', e.target.value)}
                                        placeholder="Komedo, papul, pustul, hiperpigmentasi..."
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <div className="md:col-span-3">
                                    <FormField
                                        id="objective"
                                        label="Pemeriksaan Fisik &amp; Status Lokalis (SOAP - O)"
                                        required
                                        error={showValidationErrors ? finalizeSoapErrors.objective : undefined}
                                    >
                                        <textarea
                                            id="objective"
                                            rows={3}
                                            disabled={isLocked}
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
                                        disabled={isLocked}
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
                                        disabled={isLocked}
                                        value={data.differential_diagnosis}
                                        onChange={(e) => setData('differential_diagnosis', e.target.value)}
                                        placeholder="Opsional"
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <div className="md:col-span-2">
                                    <FormField
                                        id="assessment_diagnosis"
                                        label="Diagnosa Utama (Assessment)"
                                        required
                                        error={
                                            showValidationErrors ? finalizeSoapErrors.assessment_diagnosis : undefined
                                        }
                                    >
                                        <textarea
                                            id="assessment_diagnosis"
                                            rows={2}
                                            disabled={isLocked}
                                            value={data.assessment_diagnosis}
                                            onChange={(e) => setData('assessment_diagnosis', e.target.value)}
                                            placeholder="Diagnosa klinis pasien..."
                                            className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                        />
                                    </FormField>
                                </div>
                                <FormField
                                    id="plan"
                                    label="Rencana Terapi &amp; Edukasi (Plan)"
                                    required
                                    error={showValidationErrors ? finalizeSoapErrors.plan : undefined}
                                >
                                    <textarea
                                        id="plan"
                                        rows={3}
                                        disabled={isLocked}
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
                                        disabled={isLocked}
                                        value={data.contraindications}
                                        onChange={(e) => setData('contraindications', e.target.value)}
                                        placeholder="Hal yang harus dihindari saat tindakan / pasca tindakan"
                                        className="w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] p-3 text-sm"
                                    />
                                </FormField>
                                <FormField
                                    id="follow_up_date"
                                    label="Jadwal Kontrol Ulang"
                                    error={showValidationErrors ? vitalErrors.follow_up_date : undefined}
                                >
                                    <input
                                        id="follow_up_date"
                                        type="date"
                                        disabled={isLocked}
                                        value={data.follow_up_date}
                                        onChange={(e) => setData('follow_up_date', e.target.value)}
                                        className="min-h-10 w-full rounded-[var(--radius-control)] border border-[var(--color-control-border)] px-3 text-sm"
                                    />
                                </FormField>
                                <FormField id="clinical_notes" label="Catatan Tambahan Dokter">
                                    <input
                                        id="clinical_notes"
                                        type="text"
                                        disabled={isLocked}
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
                            <CardTitle>Daftar Tindakan Medis</CardTitle>
                            {!isLocked && (
                                <Button
                                    type="button"
                                    size="sm"
                                    variant="secondary"
                                    disabled={treatments.length === 0}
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

                        {treatmentCount === 0 ? (
                            <p className="py-6 text-center text-sm text-slate-600">
                                {isLocked
                                    ? 'Tidak ada tindakan pada kunjungan ini.'
                                    : 'Belum ada tindakan. Pilih Tambah Tindakan untuk mengisi.'}
                            </p>
                        ) : isLocked ? (
                            <ul className="divide-y divide-slate-200">
                                {existing_treatments.map((item) => (
                                    <li key={item.id} className="flex flex-wrap justify-between gap-3 py-3">
                                        <div className="min-w-0 flex-1 wrap-anywhere">
                                            <p className="font-semibold text-slate-900">{item.treatmentName}</p>
                                            <p className="mt-1 text-xs text-slate-600">
                                                {item.qty} × {formatRupiah(item.unitPrice)}
                                            </p>
                                            {item.instructions && (
                                                <p className="mt-1 text-sm whitespace-pre-wrap text-slate-600">
                                                    {item.instructions}
                                                </p>
                                            )}
                                        </div>
                                        <div className="grid justify-items-end gap-1">
                                            <StatusBadge label={treatmentStatusLabels[item.status] ?? item.status} />
                                            <span className="text-sm font-semibold tabular-nums">
                                                {formatRupiah(item.subtotal)}
                                            </span>
                                        </div>
                                    </li>
                                ))}
                            </ul>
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
                        isFinalized={isLocked}
                        products={products}
                        patientName={visit.patient?.name ?? 'Pasien'}
                        patientCode={visit.patient?.patient_code ?? '—'}
                        patientGender={visit.patient?.gender}
                        visitNumber={visit.visit_number}
                        weightKg={data.weight_kg}
                        doctorName={doctor_name}
                        branchName={branch_name}
                        allergiesCount={allergies.length}
                        prescriptionTotal={isLocked && !billingSnapshot ? null : prescriptionTotal}
                        nonRacikanEstimates={nonRacikanEstimates}
                        racikanEstimates={racikanEstimates}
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
                                {[
                                    { label: 'Before', group: beforePhotos },
                                    { label: 'After', group: afterPhotos },
                                    ...(progressPhotos.length > 0
                                        ? [{ label: 'Progress', group: progressPhotos }]
                                        : []),
                                ].map(({ label, group }) => (
                                    <div key={label} className="rounded-xl border border-slate-200 p-3">
                                        <div className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
                                            Foto {label} ({group.length})
                                        </div>
                                        {group.length === 0 ? (
                                            <div className="flex h-48 items-center justify-center rounded-lg bg-slate-50 text-xs text-slate-400">
                                                Belum ada foto {label}
                                            </div>
                                        ) : (
                                            <div className="grid grid-cols-2 gap-2.5">
                                                {group.map((ph) => (
                                                    <div
                                                        key={ph.id}
                                                        className="overflow-hidden rounded-lg border border-slate-200"
                                                    >
                                                        <button
                                                            type="button"
                                                            onClick={() => {
                                                                const idx = photos.findIndex(
                                                                    (item) => item.id === ph.id,
                                                                );
                                                                setViewerState({ photos, index: idx >= 0 ? idx : 0 });
                                                            }}
                                                            className="group relative block w-full overflow-hidden"
                                                        >
                                                            <img
                                                                src={ph.imageUrl}
                                                                alt={ph.caption || `Foto ${label}`}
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
                                                            {!isLocked && (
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
                                ))}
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
                                        disabled={isLocked}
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
                                        disabled={isLocked}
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
                                        disabled={isLocked}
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
                                            disabled={isLocked}
                                            onChange={(e) => handleFileSelect(e, record ? 'quick' : 'draft')}
                                            className="block min-w-0 flex-1 text-xs text-slate-600 file:mr-2 file:rounded-lg file:border-0 file:bg-teal-50 file:px-3 file:py-2 file:text-xs file:font-semibold file:text-teal-700 hover:file:bg-teal-100 disabled:cursor-not-allowed disabled:opacity-60"
                                        />
                                        <Button
                                            type="button"
                                            size="sm"
                                            variant="secondary"
                                            disabled={isLocked}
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
                                                    label={h.status === 'finalized' ? 'Final' : 'Draft'}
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

                {isLocked && edit_locked_reason && (
                    <div className="rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-xs text-amber-800">
                        {edit_locked_reason}
                    </div>
                )}
                {!isLocked && activeTab !== 'history' && (
                    <div className="space-y-3 rounded-xl border border-slate-200 bg-white px-4 py-3">
                        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-600">
                            {isFinalized ? (
                                <span className="text-teal-800">
                                    Rekam medis sudah difinalisasi, namun masih dapat diperbarui selama tagihan belum
                                    dibayar dan tindakan/resep belum diproses.
                                </span>
                            ) : (
                                <span>
                                    Kolom bertanda <span className="font-semibold text-rose-600">*</span> wajib
                                    dilengkapi sebelum <strong>Finalisasi Rekam Medis</strong> (bisa disimpan sementara
                                    via <strong>Simpan Draft</strong>).
                                </span>
                            )}
                        </div>
                        {showValidationErrors &&
                            (Object.keys(finalizeSoapErrors).length > 0 ||
                                Object.keys(vitalErrors).length > 0 ||
                                finalizeRxErrors.length > 0) && (
                                <div className="rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-800">
                                    <div className="font-semibold">Bagian yang perlu dilengkapi / diperbaiki:</div>
                                    <ul className="mt-1 list-disc pl-4">
                                        {Object.values(finalizeSoapErrors).map((msg, i) => (
                                            <li key={`s-${i}`}>{msg}</li>
                                        ))}
                                        {Object.values(vitalErrors).map((msg, i) => (
                                            <li key={`v-${i}`}>{msg}</li>
                                        ))}
                                        {finalizeRxErrors.map((msg, i) => (
                                            <li key={`r-${i}`}>{msg}</li>
                                        ))}
                                    </ul>
                                </div>
                            )}
                        {isVisitUncalled && (
                            <div className="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-800">
                                Pasien belum dipanggil. Klik tombol <strong>Panggil</strong> di halaman Antrean Dokter
                                terlebih dahulu sebelum menyimpan atau memfinalisasi pemeriksaan.
                            </div>
                        )}
                        <div className="flex flex-wrap items-center justify-end gap-2.5">
                            {!isFinalized && (
                                <Button type="submit" variant="outline" disabled={processing || isVisitUncalled}>
                                    Simpan Draft
                                </Button>
                            )}
                            <Button
                                type="button"
                                variant="primary"
                                disabled={processing || isVisitUncalled}
                                onClick={handleFinalizeClick}
                            >
                                {isFinalized ? 'Update Rekam Medis' : 'Finalisasi Rekam Medis'}
                            </Button>
                        </div>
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

            {confirmFinalizeOpen && (
                <div
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="confirm-finalize-title"
                    className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4"
                >
                    <div className="w-full max-w-lg rounded-2xl border border-slate-200 bg-white p-5 shadow-xl">
                        <h3 id="confirm-finalize-title" className="text-base font-semibold text-slate-900">
                            Konfirmasi Finalisasi Rekam Medis
                        </h3>
                        <p className="mt-1.5 text-sm text-slate-600">
                            Setelah difinalisasi, rekam medis akan <strong>dikunci</strong>, resep dikirim ke apotek,
                            dan tagihan kunjungan diterbitkan. Perubahan setelah finalisasi hanya dapat dilakukan
                            melalui Addendum.
                        </p>
                        <div className="mt-3 space-y-1.5 rounded-xl border border-slate-200 bg-slate-50 p-3 text-xs text-slate-700">
                            <div>
                                <span className="font-medium">Keluhan Utama:</span>{' '}
                                {data.chief_complaint.trim() || data.subjective.trim() || 'Belum diisi'}
                            </div>
                            <div>
                                <span className="font-medium">Diagnosa / ICD-10:</span>{' '}
                                {data.assessment_diagnosis.trim() || data.icd10_code.trim() || 'Belum diisi'}
                            </div>
                            <div>
                                <span className="font-medium">Tindakan:</span> {treatmentRows.length} item ·{' '}
                                <span className="font-medium">Resep Obat:</span>{' '}
                                {nonRacikanRows.length + racikanRows.length} item
                            </div>
                        </div>
                        <div className="mt-4 flex justify-end gap-2">
                            <Button
                                type="button"
                                variant="outline"
                                disabled={processing}
                                onClick={() => setConfirmFinalizeOpen(false)}
                            >
                                Batal
                            </Button>
                            <Button
                                type="button"
                                variant="primary"
                                disabled={processing}
                                onClick={() => {
                                    setConfirmFinalizeOpen(false);
                                    submitExamination(true);
                                }}
                            >
                                Ya, Finalisasi &amp; Kunci
                            </Button>
                        </div>
                    </div>
                </div>
            )}
        </AppShell>
    );
}
