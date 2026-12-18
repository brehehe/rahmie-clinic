import { useMemo, useState } from 'react';
import { Card, CardHeader, CardTitle } from '@/components/cards/card';
import { SelectSearch } from '@/components/forms/select-search';
import { StatusBadge } from '@/components/shared/status-badge';
import { Button } from '@/components/ui/button';
import { formatRupiah } from '@/lib/formatters';
import { COMPOUND_FORMS } from '@/lib/prescriptions';

export interface PrescriptionEstimate {
    amount: number;
    complete: boolean;
}

function PrescriptionLineEstimate({ estimate }: { estimate: PrescriptionEstimate }) {
    return (
        <p className="mt-2 text-right text-slate-600 tabular-nums">
            {estimate.complete || estimate.amount > 0 ? (
                <>
                    Estimasi <strong className="text-slate-900">{formatRupiah(estimate.amount)}</strong>
                </>
            ) : (
                'Harga katalog belum tersedia'
            )}
            {!estimate.complete && estimate.amount > 0 && ' · Sebagian bahan belum memiliki harga'}
        </p>
    );
}

export interface ProductOption {
    id: string;
    sku: string;
    name: string;
    unit: string;
    sellingPrice: number;
    availableStock: number;
}

export interface PrescriptionIngredientDraft {
    productId: string;
    name: string;
    strength: string;
    qty: string;
}

export interface NonRacikanDraft {
    productId: string;
    productName: string;
    dosageForm: string;
    dosePerUnit: string;
    frequency: string;
    route: string;
    durationDays: string;
    qty: number;
    dosageInstruction: string;
}

export interface RacikanDraft {
    racikanGroup: string;
    name: string;
    dosageForm: string;
    qty: number;
    dosageInstruction: string;
    notes: string;
    ingredients: PrescriptionIngredientDraft[];
}

const FREQUENCIES = ['1 x sehari', '2 x sehari', '3 x sehari', '4 x sehari', 'Bila perlu (PRN)'] as const;
const ROUTES = ['Oral', 'Topikal / Oles', 'Injeksi', 'Tetes', 'Inhalasi'] as const;

export function ResepSection({
    isFinalized,
    products,
    patientName,
    patientCode,
    patientGender,
    visitNumber,
    weightKg,
    doctorName,
    branchName,
    allergiesCount,
    prescriptionTotal,
    nonRacikanEstimates,
    racikanEstimates,
    nonRacikan,
    setNonRacikan,
    racikan,
    setRacikan,
    prescriptionNotes,
    setPrescriptionNotes,
}: {
    isFinalized: boolean;
    products: ProductOption[];
    patientName: string;
    patientCode: string;
    patientGender?: string | null;
    visitNumber: string;
    weightKg?: string;
    doctorName: string;
    branchName: string;
    allergiesCount: number;
    prescriptionTotal: number | null;
    nonRacikanEstimates: PrescriptionEstimate[];
    racikanEstimates: PrescriptionEstimate[];
    nonRacikan: NonRacikanDraft[];
    setNonRacikan: (next: NonRacikanDraft[]) => void;
    racikan: RacikanDraft[];
    setRacikan: (next: RacikanDraft[]) => void;
    prescriptionNotes: string;
    setPrescriptionNotes: (next: string) => void;
}) {
    const [catalogSearch, setCatalogSearch] = useState('');
    const [previewOpen, setPreviewOpen] = useState(false);
    const gender = patientGender?.trim().toLowerCase() ?? '';
    const genderCode = ['l', 'male', 'laki-laki'].includes(gender)
        ? 'L'
        : ['p', 'female', 'perempuan'].includes(gender)
          ? 'P'
          : null;

    const filteredProducts = useMemo(() => {
        const q = catalogSearch.trim().toLowerCase();
        if (!q) return products;
        return products.filter((p) => p.name.toLowerCase().includes(q) || p.sku.toLowerCase().includes(q));
    }, [products, catalogSearch]);

    function productAvailability(productId: string) {
        const product = products.find((entry) => entry.id === productId);
        return product
            ? `${formatRupiah(product.sellingPrice)} / ${product.unit} · Stok ${product.availableStock}`
            : null;
    }

    const totalItems = nonRacikan.length + racikan.length;
    const jenisResep =
        nonRacikan.length > 0 && racikan.length > 0
            ? 'Nonracikan + Racikan'
            : racikan.length > 0
              ? 'Obat Racikan'
              : nonRacikan.length > 0
                ? 'Obat Nonracikan'
                : 'Belum ada item';

    const isComplete =
        totalItems > 0 &&
        nonRacikan.every((n) => n.productName.trim() && n.qty > 0 && n.dosageInstruction.trim()) &&
        racikan.every(
            (r) => r.name.trim() && r.qty > 0 && r.dosageInstruction.trim() && r.ingredients.some((i) => i.name.trim()),
        );

    const addNonRacikan = (preset?: ProductOption) => {
        setNonRacikan([
            ...nonRacikan,
            {
                productId: preset?.id ?? '',
                productName: preset?.name ?? '',
                dosageForm: preset?.unit ?? 'Tablet',
                dosePerUnit: '1',
                frequency: '3 x sehari',
                route: 'Topikal',
                durationDays: '5',
                qty: 10,
                dosageInstruction: '3x1 sesudah makan',
            },
        ]);
    };

    const addRacikan = () => {
        const nextNum = racikan.length + 1;
        setRacikan([
            ...racikan,
            {
                racikanGroup: `R${nextNum}`,
                name: '',
                dosageForm: 'Pulvis / Puyer',
                qty: 10,
                dosageInstruction: '3x1 bungkus sesudah makan',
                notes: '',
                ingredients: [{ productId: '', name: '', strength: '', qty: '10' }],
            },
        ]);
    };

    return (
        <div className="@container space-y-4">
            <dl className="grid grid-cols-2 gap-x-4 gap-y-3 rounded-xl border border-slate-200 bg-white p-3.5 text-xs @min-[34rem]:grid-cols-3 @min-[55rem]:grid-cols-6">
                <div className="min-w-0">
                    <dt className="text-slate-600">Pasien</dt>
                    <dd className="mt-0.5 grid gap-0.5 wrap-anywhere">
                        <span className="font-semibold text-slate-900">{patientName}</span>
                        <span className="text-[11px] text-slate-600">
                            {patientCode}
                            {genderCode ? ` · ${genderCode}` : ''}
                        </span>
                    </dd>
                </div>
                <div>
                    <dt className="text-slate-600">Berat badan</dt>
                    <dd className="mt-0.5 font-semibold text-slate-900">{weightKg ? `${weightKg} kg` : '—'}</dd>
                </div>
                <div className="min-w-0">
                    <dt className="text-slate-600">Status alergi</dt>
                    <dd className="mt-1">
                        <StatusBadge
                            label={
                                allergiesCount > 0 ? `${allergiesCount} alergi tercatat` : 'Belum tercatat (verifikasi)'
                            }
                            tone={allergiesCount > 0 ? 'danger' : 'warning'}
                        />
                    </dd>
                </div>
                <div className="min-w-0">
                    <dt className="text-slate-600">Dokter penulis</dt>
                    <dd className="mt-0.5 grid gap-0.5 wrap-anywhere">
                        <span className="font-semibold text-slate-900">{doctorName}</span>
                        <span className="text-slate-600">
                            <span className="sr-only">Lokasi </span>
                            {branchName}
                        </span>
                    </dd>
                </div>
                <div className="col-span-2 min-w-0">
                    <dt className="text-slate-600">No. kunjungan</dt>
                    <dd className="mt-0.5 font-mono font-semibold wrap-anywhere text-slate-900">{visitNumber}</dd>
                </div>
            </dl>

            <div className="grid grid-cols-1 gap-5 @min-[48rem]:grid-cols-12">
                <div className="min-w-0 space-y-5 @min-[48rem]:col-span-8">
                    <Card>
                        <CardHeader>
                            <div>
                                <div className="flex items-center gap-2">
                                    <CardTitle>Resep Obat (E-Prescription)</CardTitle>
                                    <StatusBadge
                                        label={isFinalized ? 'Terkirim ke Apotek' : 'Draft'}
                                        tone={isFinalized ? 'success' : 'info'}
                                    />
                                </div>
                                <p className="mt-0.5 text-xs text-slate-500">
                                    Satu resep dapat berisi obat nonracikan (obat jadi) dan obat racikan (R1, R2, dst.
                                    dengan komposisi beberapa bahan obat).
                                </p>
                            </div>
                        </CardHeader>

                        {!isFinalized && (
                            <div className="mb-4 flex flex-wrap items-center gap-2">
                                <input
                                    type="text"
                                    value={catalogSearch}
                                    onChange={(e) => setCatalogSearch(e.target.value)}
                                    placeholder="Cari katalog obat (nama atau SKU)..."
                                    className="min-h-10 min-w-52 flex-1 rounded-lg border border-slate-200 bg-white px-3 text-xs"
                                />
                                <Button type="button" size="sm" variant="primary" onClick={() => addNonRacikan()}>
                                    + Tambah Obat (Nonracikan)
                                </Button>
                                <Button type="button" size="sm" variant="outline" onClick={addRacikan}>
                                    + Tambah Obat Racikan (R{racikan.length + 1})
                                </Button>
                            </div>
                        )}

                        {/* Section 1: Non-Racikan */}
                        <div className="mb-5">
                            <div className="mb-2 flex items-center justify-between">
                                <h3 className="text-xs font-semibold uppercase tracking-wide text-teal-800">
                                    Daftar Obat Nonracikan ({nonRacikan.length} Obat)
                                </h3>
                            </div>

                            {nonRacikan.length === 0 ? (
                                <div className="rounded-xl border border-dashed border-slate-200 bg-slate-50/60 py-5 text-center text-xs text-slate-400">
                                    Belum ada obat nonracikan. Klik &quot;+ Tambah Obat (Nonracikan)&quot; untuk
                                    menambahkan.
                                </div>
                            ) : (
                                <div className="space-y-2.5">
                                    {nonRacikan.map((row, idx) => (
                                        <div
                                            key={idx}
                                            className="rounded-xl border border-slate-200 bg-slate-50/50 p-3 text-xs"
                                        >
                                            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-12 lg:items-end">
                                                <div className="sm:col-span-2 lg:col-span-4">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        {idx + 1}. Pilih Katalog / Nama Obat
                                                    </label>
                                                    <SelectSearch
                                                        hideLabel
                                                        compact
                                                        dropdownMinWidth={260}
                                                        disabled={isFinalized}
                                                        value={row.productId}
                                                        onChange={(pid) => {
                                                            const prod = products.find((p) => p.id === pid);
                                                            const next = [...nonRacikan];
                                                            next[idx] = {
                                                                ...row,
                                                                productId: pid,
                                                                productName: prod ? prod.name : row.productName,
                                                                dosageForm: prod ? prod.unit : row.dosageForm,
                                                            };
                                                            setNonRacikan(next);
                                                        }}
                                                        emptyOptionLabel="— Ketik Manual / Bebas —"
                                                        searchPlaceholder="Cari obat / SKU..."
                                                        options={filteredProducts.map((p) => ({
                                                            value: p.id,
                                                            label: p.name,
                                                            description: `${p.sku} · ${formatRupiah(p.sellingPrice)} · Stok ${p.availableStock} ${p.unit}`,
                                                        }))}
                                                    />
                                                    {row.productId && (
                                                        <p className="mt-1 text-xs text-slate-600">
                                                            {productAvailability(row.productId)}
                                                        </p>
                                                    )}
                                                    {(() => {
                                                        const prod = products.find((p) => p.id === row.productId);
                                                        if (!prod || row.qty <= prod.availableStock) {
                                                            return null;
                                                        }
                                                        return (
                                                            <p className="mt-1 rounded bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-800">
                                                                Peringatan stok: jumlah resep ({row.qty}) melebihi stok
                                                                tersedia ({prod.availableStock}).
                                                            </p>
                                                        );
                                                    })()}
                                                </div>
                                                <div className="lg:col-span-2">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Nama Obat
                                                    </label>
                                                    <input
                                                        type="text"
                                                        disabled={isFinalized}
                                                        value={row.productName}
                                                        onChange={(e) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = { ...row, productName: e.target.value };
                                                            setNonRacikan(next);
                                                        }}
                                                        placeholder="Nama obat / krim..."
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs"
                                                    />
                                                </div>
                                                <div className="lg:col-span-2">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Dosis / Kali
                                                    </label>
                                                    <input
                                                        type="text"
                                                        disabled={isFinalized}
                                                        value={row.dosePerUnit}
                                                        onChange={(e) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = { ...row, dosePerUnit: e.target.value };
                                                            setNonRacikan(next);
                                                        }}
                                                        placeholder="1 tablet"
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2 text-xs"
                                                    />
                                                </div>
                                                <div className="lg:col-span-2">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Frekuensi
                                                    </label>
                                                    <SelectSearch
                                                        hideLabel
                                                        compact
                                                        dropdownMinWidth={180}
                                                        disabled={isFinalized}
                                                        value={row.frequency}
                                                        onChange={(val) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = { ...row, frequency: val };
                                                            setNonRacikan(next);
                                                        }}
                                                        options={FREQUENCIES.map((f) => ({ value: f, label: f }))}
                                                    />
                                                </div>
                                                <div className="flex justify-end sm:col-span-2 lg:col-span-2">
                                                    {!isFinalized && (
                                                        <Button
                                                            type="button"
                                                            size="sm"
                                                            variant="outline"
                                                            onClick={() =>
                                                                setNonRacikan(nonRacikan.filter((_, i) => i !== idx))
                                                            }
                                                        >
                                                            Hapus
                                                        </Button>
                                                    )}
                                                </div>
                                            </div>

                                            <div className="mt-2 grid grid-cols-2 gap-2.5 md:grid-cols-12">
                                                <div className="md:col-span-3">
                                                    <label className="mb-1 block text-[11px] text-slate-500">
                                                        Rute
                                                    </label>
                                                    <SelectSearch
                                                        hideLabel
                                                        compact
                                                        dropdownMinWidth={160}
                                                        disabled={isFinalized}
                                                        value={row.route}
                                                        onChange={(val) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = { ...row, route: val };
                                                            setNonRacikan(next);
                                                        }}
                                                        options={ROUTES.map((rt) => ({ value: rt, label: rt }))}
                                                    />
                                                </div>
                                                <div className="md:col-span-2">
                                                    <label className="mb-1 block text-[11px] text-slate-500">
                                                        Durasi (Hari)
                                                    </label>
                                                    <input
                                                        type="number"
                                                        min={1}
                                                        disabled={isFinalized}
                                                        value={row.durationDays}
                                                        onChange={(e) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = { ...row, durationDays: e.target.value };
                                                            setNonRacikan(next);
                                                        }}
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2 text-xs"
                                                    />
                                                </div>
                                                <div className="md:col-span-2">
                                                    <label className="mb-1 block text-[11px] text-slate-500">
                                                        Jumlah (Qty)
                                                    </label>
                                                    <input
                                                        type="number"
                                                        min={1}
                                                        disabled={isFinalized}
                                                        value={row.qty}
                                                        onChange={(e) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = {
                                                                ...row,
                                                                qty: Math.max(1, Number(e.target.value) || 1),
                                                            };
                                                            setNonRacikan(next);
                                                        }}
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2 text-xs"
                                                    />
                                                </div>
                                                <div className="col-span-2 md:col-span-5">
                                                    <label className="mb-1 block text-[11px] text-slate-500">
                                                        Aturan Pakai (Signa)
                                                    </label>
                                                    <input
                                                        type="text"
                                                        disabled={isFinalized}
                                                        value={row.dosageInstruction}
                                                        onChange={(e) => {
                                                            const next = [...nonRacikan];
                                                            next[idx] = { ...row, dosageInstruction: e.target.value };
                                                            setNonRacikan(next);
                                                        }}
                                                        placeholder="3x1 sesudah makan"
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs"
                                                    />
                                                </div>
                                            </div>
                                            {!isFinalized && row.productName.trim() && (
                                                <PrescriptionLineEstimate estimate={nonRacikanEstimates[idx]} />
                                            )}
                                        </div>
                                    ))}
                                </div>
                            )}
                        </div>

                        {/* Section 2: Obat Racikan (R1, R2...) */}
                        <div className="mb-5">
                            <div className="mb-2 flex items-center justify-between">
                                <h3 className="text-xs font-semibold uppercase tracking-wide text-teal-800">
                                    Obat Racikan — R1, R2, dst. ({racikan.length} Racikan)
                                </h3>
                            </div>

                            {racikan.length === 0 ? (
                                <div className="rounded-xl border border-dashed border-slate-200 bg-slate-50/60 py-5 text-center text-xs text-slate-400">
                                    Belum ada obat racikan. Klik &quot;+ Tambah Obat Racikan&quot; jika perlu racikan
                                    multi-bahan (puyer, krim racikan, kapsul).
                                </div>
                            ) : (
                                <div className="space-y-3">
                                    {racikan.map((rac, rIdx) => (
                                        <div
                                            key={rIdx}
                                            className="rounded-xl border border-teal-200 bg-teal-50/20 p-3.5 text-xs"
                                        >
                                            <div className="mb-3 flex flex-wrap items-center justify-between gap-2 border-b border-teal-100 pb-2">
                                                <div className="flex items-center gap-2">
                                                    <span className="rounded-md bg-teal-600 px-2 py-0.5 font-mono font-bold text-white">
                                                        {rac.racikanGroup || `R${rIdx + 1}`}
                                                    </span>
                                                    <span className="font-semibold text-slate-900">
                                                        {rac.name || 'Racikan Baru'}
                                                    </span>
                                                </div>
                                                {!isFinalized && (
                                                    <Button
                                                        type="button"
                                                        size="sm"
                                                        variant="outline"
                                                        onClick={() => setRacikan(racikan.filter((_, i) => i !== rIdx))}
                                                    >
                                                        Hapus Racikan
                                                    </Button>
                                                )}
                                            </div>

                                            <div className="grid grid-cols-1 gap-2.5 md:grid-cols-12">
                                                <div className="md:col-span-4">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Nama Racikan
                                                    </label>
                                                    <input
                                                        type="text"
                                                        disabled={isFinalized}
                                                        value={rac.name}
                                                        onChange={(e) => {
                                                            const next = [...racikan];
                                                            next[rIdx] = { ...rac, name: e.target.value };
                                                            setRacikan(next);
                                                        }}
                                                        placeholder="Mis. Krim Malam Acne / Puyer Batuk"
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs"
                                                    />
                                                </div>
                                                <div className="md:col-span-3">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Bentuk Akhir
                                                    </label>
                                                    <SelectSearch
                                                        hideLabel
                                                        compact
                                                        dropdownMinWidth={180}
                                                        disabled={isFinalized}
                                                        value={rac.dosageForm}
                                                        onChange={(val) => {
                                                            const next = [...racikan];
                                                            next[rIdx] = { ...rac, dosageForm: val };
                                                            setRacikan(next);
                                                        }}
                                                        options={COMPOUND_FORMS.map((f) => ({ value: f, label: f }))}
                                                    />
                                                </div>
                                                <div className="md:col-span-2">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Jml Bungkus/Pot
                                                    </label>
                                                    <input
                                                        type="number"
                                                        min={1}
                                                        disabled={isFinalized}
                                                        value={rac.qty}
                                                        onChange={(e) => {
                                                            const next = [...racikan];
                                                            next[rIdx] = {
                                                                ...rac,
                                                                qty: Math.max(1, Number(e.target.value) || 1),
                                                            };
                                                            setRacikan(next);
                                                        }}
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2 text-xs"
                                                    />
                                                </div>
                                                <div className="md:col-span-3">
                                                    <label className="mb-1 block font-medium text-slate-700">
                                                        Aturan Pakai (Signa)
                                                    </label>
                                                    <input
                                                        type="text"
                                                        disabled={isFinalized}
                                                        value={rac.dosageInstruction}
                                                        onChange={(e) => {
                                                            const next = [...racikan];
                                                            next[rIdx] = { ...rac, dosageInstruction: e.target.value };
                                                            setRacikan(next);
                                                        }}
                                                        placeholder="3x1 bungkus / 1x malam"
                                                        className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs"
                                                    />
                                                </div>
                                            </div>

                                            {/* Komposisi Bahan Obat inside R1 */}
                                            <div className="mt-3 rounded-lg border border-slate-200 bg-white p-2.5">
                                                <div className="mb-2 flex items-center justify-between">
                                                    <span className="font-semibold text-slate-700">
                                                        Komposisi Bahan Obat ({rac.ingredients.length} bahan)
                                                    </span>
                                                    {!isFinalized && (
                                                        <Button
                                                            type="button"
                                                            size="sm"
                                                            variant="secondary"
                                                            onClick={() => {
                                                                const next = [...racikan];
                                                                next[rIdx] = {
                                                                    ...rac,
                                                                    ingredients: [
                                                                        ...rac.ingredients,
                                                                        {
                                                                            productId: '',
                                                                            name: '',
                                                                            strength: '',
                                                                            qty: '1',
                                                                        },
                                                                    ],
                                                                };
                                                                setRacikan(next);
                                                            }}
                                                        >
                                                            + Tambah Bahan
                                                        </Button>
                                                    )}
                                                </div>
                                                <div className="space-y-2">
                                                    {rac.ingredients.map((ing, iIdx) => (
                                                        <div
                                                            key={iIdx}
                                                            className="grid grid-cols-1 gap-2 md:grid-cols-12 md:items-center"
                                                        >
                                                            <div className="md:col-span-4">
                                                                <SelectSearch
                                                                    hideLabel
                                                                    compact
                                                                    dropdownMinWidth={240}
                                                                    triggerClassName="min-h-8"
                                                                    disabled={isFinalized}
                                                                    value={ing.productId}
                                                                    onChange={(pid) => {
                                                                        const prod = products.find((p) => p.id === pid);
                                                                        const next = [...racikan];
                                                                        const nextIngs = [...rac.ingredients];
                                                                        nextIngs[iIdx] = {
                                                                            ...ing,
                                                                            productId: pid,
                                                                            name: prod ? prod.name : ing.name,
                                                                        };
                                                                        next[rIdx] = { ...rac, ingredients: nextIngs };
                                                                        setRacikan(next);
                                                                    }}
                                                                    emptyOptionLabel="— Pilih Katalog / Ketik —"
                                                                    searchPlaceholder="Cari bahan obat / SKU..."
                                                                    options={filteredProducts.map((p) => ({
                                                                        value: p.id,
                                                                        label: p.name,
                                                                        description: `${p.sku} · ${formatRupiah(p.sellingPrice)} · Stok ${p.availableStock} ${p.unit}`,
                                                                    }))}
                                                                />
                                                                {ing.productId && (
                                                                    <p className="mt-1 text-xs text-slate-600">
                                                                        {productAvailability(ing.productId)}
                                                                    </p>
                                                                )}
                                                            </div>
                                                            <div className="md:col-span-3">
                                                                <input
                                                                    type="text"
                                                                    disabled={isFinalized}
                                                                    value={ing.name}
                                                                    onChange={(e) => {
                                                                        const next = [...racikan];
                                                                        const nextIngs = [...rac.ingredients];
                                                                        nextIngs[iIdx] = {
                                                                            ...ing,
                                                                            name: e.target.value,
                                                                        };
                                                                        next[rIdx] = { ...rac, ingredients: nextIngs };
                                                                        setRacikan(next);
                                                                    }}
                                                                    placeholder="Nama bahan obat"
                                                                    className="min-h-8 w-full rounded border border-slate-200 px-2 text-xs"
                                                                />
                                                            </div>
                                                            <div className="md:col-span-2">
                                                                <input
                                                                    type="text"
                                                                    disabled={isFinalized}
                                                                    value={ing.strength}
                                                                    onChange={(e) => {
                                                                        const next = [...racikan];
                                                                        const nextIngs = [...rac.ingredients];
                                                                        nextIngs[iIdx] = {
                                                                            ...ing,
                                                                            strength: e.target.value,
                                                                        };
                                                                        next[rIdx] = { ...rac, ingredients: nextIngs };
                                                                        setRacikan(next);
                                                                    }}
                                                                    placeholder="Dosis (500 mg)"
                                                                    className="min-h-8 w-full rounded border border-slate-200 px-2 text-xs"
                                                                />
                                                            </div>
                                                            <div className="md:col-span-2">
                                                                <input
                                                                    type="text"
                                                                    disabled={isFinalized}
                                                                    value={ing.qty}
                                                                    onChange={(e) => {
                                                                        const next = [...racikan];
                                                                        const nextIngs = [...rac.ingredients];
                                                                        nextIngs[iIdx] = {
                                                                            ...ing,
                                                                            qty: e.target.value,
                                                                        };
                                                                        next[rIdx] = { ...rac, ingredients: nextIngs };
                                                                        setRacikan(next);
                                                                    }}
                                                                    placeholder="Jml (10 tab)"
                                                                    className="min-h-8 w-full rounded border border-slate-200 px-2 text-xs"
                                                                />
                                                            </div>
                                                            <div className="flex justify-end sm:col-span-2 lg:col-span-2">
                                                                {!isFinalized && rac.ingredients.length > 1 && (
                                                                    <button
                                                                        type="button"
                                                                        onClick={() => {
                                                                            const next = [...racikan];
                                                                            next[rIdx] = {
                                                                                ...rac,
                                                                                ingredients: rac.ingredients.filter(
                                                                                    (_, j) => j !== iIdx,
                                                                                ),
                                                                            };
                                                                            setRacikan(next);
                                                                        }}
                                                                        className="text-rose-600 hover:underline"
                                                                    >
                                                                        Hapus
                                                                    </button>
                                                                )}
                                                            </div>
                                                        </div>
                                                    ))}
                                                </div>
                                            </div>

                                            <div className="mt-2.5">
                                                <input
                                                    type="text"
                                                    disabled={isFinalized}
                                                    value={rac.notes}
                                                    onChange={(e) => {
                                                        const next = [...racikan];
                                                        next[rIdx] = { ...rac, notes: e.target.value };
                                                        setRacikan(next);
                                                    }}
                                                    placeholder="Instruksi racikan (mis. Habiskan sesuai anjuran dokter)"
                                                    className="min-h-9 w-full rounded-lg border border-slate-200 bg-white px-2.5 text-xs"
                                                />
                                            </div>
                                            {!isFinalized && rac.name.trim() && (
                                                <PrescriptionLineEstimate estimate={racikanEstimates[rIdx]} />
                                            )}
                                        </div>
                                    ))}
                                </div>
                            )}
                        </div>

                        {/* Section 3: Instruksi Tambahan */}
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Instruksi Tambahan Resep (Opsional)
                            </label>
                            <textarea
                                rows={2}
                                disabled={isFinalized}
                                value={prescriptionNotes}
                                onChange={(e) => setPrescriptionNotes(e.target.value)}
                                placeholder="Contoh: Minum obat sampai habis, perbanyak minum air putih, kontrol ulang 5 hari lagi."
                                className="w-full rounded-lg border border-slate-200 p-2.5 text-xs"
                            />
                        </div>
                    </Card>
                </div>

                {/* Right Column: Summary & Safety */}
                <div className="min-w-0 space-y-4 @min-[48rem]:col-span-4">
                    <Card>
                        <CardHeader>
                            <CardTitle>Ringkasan Resep</CardTitle>
                        </CardHeader>
                        <dl className="grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] items-center gap-x-3 gap-y-2 text-xs">
                            <dt className="text-slate-600">Status resep</dt>
                            <dd className="text-right">
                                <StatusBadge
                                    label={isFinalized ? 'Terkirim ke Apotek' : 'Draft'}
                                    tone={isFinalized ? 'success' : 'info'}
                                />
                            </dd>
                            <dt className="text-slate-600">Jumlah item</dt>
                            <dd className="text-right font-semibold text-slate-900 tabular-nums">{totalItems} item</dd>
                            <dt className="text-slate-600">Jenis resep</dt>
                            <dd className="text-right font-semibold wrap-anywhere text-slate-900">{jenisResep}</dd>
                            <dt className="text-slate-600">
                                {isFinalized ? 'Total resep dan obat' : 'Estimasi total resep'}
                            </dt>
                            <dd className="text-right font-semibold text-[var(--color-primary)] tabular-nums">
                                {formatRupiah(prescriptionTotal)}
                            </dd>
                        </dl>

                        <section
                            className="mt-3 space-y-2 border-t border-slate-100 pt-3 text-xs"
                            aria-label="Identitas resep"
                        >
                            <h3 className="font-semibold text-slate-700">Identitas Resep</h3>
                            <dl className="grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] gap-x-3 gap-y-1.5 text-slate-600">
                                <dt>Pasien</dt>
                                <dd className="text-right font-medium wrap-anywhere text-slate-900">{patientName}</dd>
                                <dt>No. RM</dt>
                                <dd className="text-right font-mono wrap-anywhere text-slate-900">{patientCode}</dd>
                                <dt>Dokter</dt>
                                <dd className="text-right font-medium wrap-anywhere text-slate-900">{doctorName}</dd>
                                <dt>Lokasi</dt>
                                <dd className="text-right font-medium wrap-anywhere text-slate-900">{branchName}</dd>
                            </dl>
                            <dl className="min-w-0 rounded-md bg-slate-50 px-2.5 py-2 text-slate-600">
                                <dt>No. kunjungan</dt>
                                <dd className="mt-1 font-mono wrap-anywhere text-slate-900">{visitNumber}</dd>
                            </dl>
                        </section>

                        <div className="mt-4">
                            <Button
                                type="button"
                                size="sm"
                                variant="outline"
                                className="w-full"
                                disabled={totalItems === 0}
                                onClick={() => setPreviewOpen(true)}
                            >
                                Pratinjau Resep (R/)
                            </Button>
                        </div>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>Keselamatan Resep (Permenkes 34/2021)</CardTitle>
                        </CardHeader>
                        <div className="space-y-2.5 text-xs">
                            <div className="flex items-center justify-between">
                                <span className="text-slate-600">Alergi pasien</span>
                                <StatusBadge
                                    label={allergiesCount > 0 ? 'Perlu perhatian' : 'Belum tercatat (verifikasi)'}
                                    tone={allergiesCount > 0 ? 'danger' : 'warning'}
                                />
                            </div>
                            <div className="flex items-center justify-between">
                                <span className="text-slate-600">Kelengkapan resep</span>
                                <StatusBadge
                                    label={isComplete ? 'Lengkap' : 'Perlu dilengkapi'}
                                    tone={isComplete ? 'success' : 'warning'}
                                />
                            </div>
                            <div className="flex items-center justify-between">
                                <span className="text-slate-600">Verifikasi Apoteker</span>
                                <StatusBadge label={isFinalized ? 'Menunggu Apotek' : 'Belum dikirim'} tone="info" />
                            </div>
                        </div>
                    </Card>
                </div>
            </div>

            {previewOpen && (
                <div
                    onClick={() => setPreviewOpen(false)}
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
                >
                    <div
                        onClick={(e) => e.stopPropagation()}
                        className="max-h-[85vh] w-full max-w-xl overflow-y-auto rounded-2xl bg-white p-5 shadow-2xl"
                    >
                        <div className="flex items-start justify-between border-b border-slate-200 pb-3">
                            <div>
                                <h3 className="text-base font-bold text-slate-900">Pratinjau Resep Dokter (E-Rx)</h3>
                                <p className="text-xs text-slate-500">
                                    {branchName} · {doctorName}
                                </p>
                            </div>
                            <Button type="button" size="sm" variant="outline" onClick={() => setPreviewOpen(false)}>
                                Tutup
                            </Button>
                        </div>
                        <div className="my-3 rounded-lg bg-slate-50 p-3 text-xs text-slate-700">
                            <div>
                                <strong>Pasien:</strong> {patientName} ({patientCode})
                            </div>
                            <div className="wrap-anywhere">
                                <strong>No. Kunjungan:</strong> {visitNumber}
                            </div>
                        </div>
                        <div className="space-y-3 text-xs">
                            {nonRacikan.map((n, i) => (
                                <div key={i} className="border-b border-slate-100 pb-2">
                                    <div className="font-semibold text-slate-900">
                                        R/ {n.productName} ({n.dosageForm}) No. {n.qty}
                                    </div>
                                    <div className="text-slate-600">
                                        S. {n.dosageInstruction} ({n.frequency} · {n.route})
                                    </div>
                                </div>
                            ))}
                            {racikan.map((r, i) => (
                                <div key={i} className="border-b border-slate-100 pb-2">
                                    <div className="font-semibold text-teal-800">
                                        {r.racikanGroup}/ {r.name} — m.f. {r.dosageForm} No. {r.qty}
                                    </div>
                                    <ul className="ml-4 mt-1 list-disc text-slate-600">
                                        {r.ingredients.map((ing, j) => (
                                            <li key={j}>
                                                {ing.name} {ing.strength} ({ing.qty})
                                            </li>
                                        ))}
                                    </ul>
                                    <div className="mt-1 text-slate-700">S. {r.dosageInstruction}</div>
                                </div>
                            ))}
                            {prescriptionNotes && (
                                <div className="rounded bg-amber-50 p-2.5 text-amber-900">
                                    <strong>Catatan:</strong> {prescriptionNotes}
                                </div>
                            )}
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}
