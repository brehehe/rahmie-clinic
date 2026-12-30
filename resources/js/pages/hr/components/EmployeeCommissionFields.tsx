import { SelectSearch } from '@/components/forms/select-search';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

export interface TreatmentCommissionOverrideDraft {
    treatment_id: string;
    commission_rate: string;
    recommendation_rate: string;
}

interface TreatmentOption {
    id: string;
    name: string;
    extra?: string | null;
}

export function EmployeeCommissionFields({
    consultationRate,
    onChangeConsultationRate,
    treatmentRate,
    onChangeTreatmentRate,
    recommendationRate,
    onChangeRecommendationRate,
    overrides,
    onChangeOverrides,
    treatments,
}: {
    consultationRate: string;
    onChangeConsultationRate: (v: string) => void;
    treatmentRate: string;
    onChangeTreatmentRate: (v: string) => void;
    recommendationRate: string;
    onChangeRecommendationRate: (v: string) => void;
    overrides: TreatmentCommissionOverrideDraft[];
    onChangeOverrides: (next: TreatmentCommissionOverrideDraft[]) => void;
    treatments: TreatmentOption[];
}) {
    const treatmentOptions = treatments.map((t) => ({
        value: t.id,
        label: t.extra ? `${t.extra} — ${t.name}` : t.name,
    }));

    return (
        <div className="space-y-4 rounded-xl border border-slate-200 bg-slate-50/70 p-4">
            <div>
                <h3 className="text-sm font-semibold text-slate-900">Pengaturan Komisi Karyawan (Opsional)</h3>
                <p className="mt-0.5 text-xs text-slate-600">
                    Jika dikosongkan, komisi otomatis mengikuti tarif default di Master Tindakan. Semua komisi yang
                    terbentuk langsung masuk ke Laporan Perawatan &amp; Komisi SDM serta Laporan Penggajian.
                </p>
            </div>

            <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">Komisi Konsultasi (%)</label>
                    <Input
                        type="number"
                        step="0.01"
                        min="0"
                        max="100"
                        value={consultationRate}
                        onChange={(e) => onChangeConsultationRate(e.target.value)}
                        placeholder="Ikuti Master Tindakan"
                    />
                </div>
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">
                        Komisi Tindakan / Perawatan (%)
                    </label>
                    <Input
                        type="number"
                        step="0.01"
                        min="0"
                        max="100"
                        value={treatmentRate}
                        onChange={(e) => onChangeTreatmentRate(e.target.value)}
                        placeholder="Ikuti Master Tindakan"
                    />
                </div>
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">Komisi Rekomendasi (%)</label>
                    <Input
                        type="number"
                        step="0.01"
                        min="0"
                        max="100"
                        value={recommendationRate}
                        onChange={(e) => onChangeRecommendationRate(e.target.value)}
                        placeholder="Ikuti Master Tindakan"
                    />
                </div>
            </div>

            <div className="space-y-2 border-t border-slate-200 pt-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-slate-700">
                        Pengecualian Khusus per Tindakan (Opsional)
                    </span>
                    <Button
                        type="button"
                        size="sm"
                        variant="secondary"
                        disabled={treatments.length === 0}
                        onClick={() =>
                            onChangeOverrides([
                                ...overrides,
                                {
                                    treatment_id: treatments[0]?.id ?? '',
                                    commission_rate: '10',
                                    recommendation_rate: '',
                                },
                            ])
                        }
                    >
                        + Tambah Aturan Khusus
                    </Button>
                </div>

                {overrides.map((row, idx) => (
                    <div
                        key={idx}
                        className="grid grid-cols-1 gap-2 rounded-lg border border-slate-200 bg-white p-2.5 sm:grid-cols-[1fr_130px_130px_auto] sm:items-end"
                    >
                        <SelectSearch
                            id={`emp_comm_trt_${idx}`}
                            label="Tindakan"
                            value={row.treatment_id}
                            onChange={(val) =>
                                onChangeOverrides(
                                    overrides.map((item, i) => (i === idx ? { ...item, treatment_id: val } : item)),
                                )
                            }
                            options={treatmentOptions}
                            searchPlaceholder="Cari tindakan..."
                        />
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Komisi (%)</label>
                            <Input
                                type="number"
                                step="0.01"
                                min="0"
                                max="100"
                                value={row.commission_rate}
                                onChange={(e) =>
                                    onChangeOverrides(
                                        overrides.map((item, i) =>
                                            i === idx ? { ...item, commission_rate: e.target.value } : item,
                                        ),
                                    )
                                }
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Rekomendasi (%)</label>
                            <Input
                                type="number"
                                step="0.01"
                                min="0"
                                max="100"
                                value={row.recommendation_rate}
                                onChange={(e) =>
                                    onChangeOverrides(
                                        overrides.map((item, i) =>
                                            i === idx ? { ...item, recommendation_rate: e.target.value } : item,
                                        ),
                                    )
                                }
                                placeholder="Opsional"
                            />
                        </div>
                        <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={() => onChangeOverrides(overrides.filter((_, i) => i !== idx))}
                        >
                            Hapus
                        </Button>
                    </div>
                ))}
            </div>
        </div>
    );
}
