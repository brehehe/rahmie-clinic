import { useForm } from '@inertiajs/react';
import { useRef } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch, type SelectSearchOption } from '@/components/forms/select-search';
import { TextField } from '@/components/forms/text-field';
import { Money } from '@/components/shared/money';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { COMPOUND_FORMS } from '@/lib/prescriptions';
import type { PharmacyOrderItemDetail, PharmacyPrescriptionDetail } from './types';

interface Ingredient {
    product_id: string;
    strength: string;
    qty: number;
}

export function CompoundFulfillmentForm({
    orderId,
    item,
    prescription,
    options,
}: {
    orderId: string;
    item: PharmacyOrderItemDetail;
    prescription: PharmacyPrescriptionDetail;
    options: SelectSearchOption[];
}) {
    const initialDetails = {
        dosage_form: item.preparationDetails?.dosageForm ?? prescription.dosageForm ?? '',
        dosage_instruction: item.preparationDetails?.dosageInstruction ?? prescription.dosageInstruction,
        notes: item.preparationDetails ? (item.preparationDetails.notes ?? '') : (prescription.notes ?? ''),
    };
    const savedIngredients =
        item.ingredientPlan?.ingredients.map(({ productId, qty, strength }) => ({
            product_id: productId,
            strength: strength ?? '',
            qty,
        })) ?? null;
    const ingredientBasis = useRef({ qty: item.qty, ingredients: savedIngredients });
    const form = useForm({
        item_id: item.id,
        qty: item.qty,
        details: initialDetails,
        ingredients: savedIngredients,
    });
    const detailsChanged =
        form.data.details.dosage_form !== initialDetails.dosage_form ||
        form.data.details.dosage_instruction !== initialDetails.dosage_instruction ||
        form.data.details.notes !== initialDetails.notes;
    const ingredients = form.data.ingredients?.length
        ? form.data.ingredients
        : prescription.ingredients.map((ingredient) => ({
              product_id: ingredient.productId ?? '',
              strength: ingredient.strength ?? '',
              qty: Math.max(
                  1,
                  Math.ceil(((Number(ingredient.qty) || 1) * form.data.qty) / Math.max(1, prescription.qty)),
              ),
          }));
    const forms = Array.from(new Set([...COMPOUND_FORMS, initialDetails.dosage_form].filter(Boolean)));

    function setIngredients(lines: Ingredient[] | null) {
        ingredientBasis.current = { qty: Math.max(1, form.data.qty), ingredients: lines };
        form.setData('ingredients', lines);
    }

    return (
        <form
            className="space-y-4 rounded-xl border border-teal-200 bg-teal-50/30 p-5"
            onSubmit={(event) => {
                event.preventDefault();
                form.transform((data) => ({
                    ...data,
                    details: detailsChanged ? data.details : null,
                    ingredients:
                        data.qty === item.qty && JSON.stringify(data.ingredients) === JSON.stringify(savedIngredients)
                            ? null
                            : data.ingredients,
                }));
                form.post(`/pharmacy/orders/${orderId}/compound`, {
                    preserveScroll: true,
                    onSuccess: () => toast.success('Penyiapan racikan diperbarui'),
                    onHttpException: () => {
                        toast.error(
                            'Perubahan belum disimpan',
                            'Periksa jumlah racikan, bahan, dan status pembayaran.',
                        );
                        return false;
                    },
                });
            }}
        >
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-teal-100 pb-3">
                <h3 className="flex items-center gap-2 text-sm font-semibold">
                    {prescription.racikanGroup && (
                        <span className="rounded bg-teal-700 px-2 py-1 font-mono text-xs text-white">
                            {prescription.racikanGroup}
                        </span>
                    )}
                    {prescription.productName}
                </h3>
                <p className="text-sm text-slate-700">
                    <Money amount={item.unitPrice} /> / bungkus atau pot
                </p>
            </div>
            <div className="grid gap-3 md:grid-cols-12">
                <div className="md:col-span-4">
                    <SelectSearch
                        id={`form-${item.id}`}
                        label="Bentuk akhir"
                        value={form.data.details.dosage_form}
                        options={forms.map((form) => ({ value: form, label: form }))}
                        onChange={(dosage_form) => form.setData('details', { ...form.data.details, dosage_form })}
                    />
                </div>
                <label className="grid gap-1 text-sm font-medium md:col-span-3">
                    Jumlah disiapkan
                    <Input
                        type="number"
                        min={1}
                        step={1}
                        required
                        value={form.data.qty || ''}
                        onChange={(event) => {
                            const qty = Number(event.target.value);
                            const basis = ingredientBasis.current;
                            form.setData((data) => ({
                                ...data,
                                qty,
                                ingredients:
                                    basis.ingredients?.map((line) => ({
                                        ...line,
                                        qty: Math.max(1, Math.ceil((line.qty * qty) / Math.max(1, basis.qty))),
                                    })) ?? data.ingredients,
                            }));
                        }}
                    />
                    <span className="text-xs font-normal text-slate-600">
                        Jumlah pada resep dokter {prescription.qty}
                    </span>
                </label>
                <div className="md:col-span-5">
                    <TextField
                        name={`signa-${item.id}`}
                        label="Aturan pakai (signa)"
                        value={form.data.details.dosage_instruction}
                        onChange={(dosage_instruction) =>
                            form.setData('details', { ...form.data.details, dosage_instruction })
                        }
                    />
                </div>
            </div>
            <fieldset className="space-y-3 rounded-lg border border-slate-200 bg-white p-3">
                <legend className="px-1 text-sm font-semibold">Komposisi bahan obat ({ingredients.length})</legend>
                {ingredients.map((ingredient, index) => {
                    const selected = options.find(({ value }) => value === ingredient.product_id);
                    const original = prescription.ingredients[index];
                    return (
                        <div
                            key={index}
                            className="grid items-start gap-2 sm:grid-cols-[minmax(0,2fr)_minmax(0,1fr)_7rem_auto]"
                        >
                            <SelectSearch
                                id={`ingredient-${item.id}-${index}`}
                                label={`Bahan ${index + 1}`}
                                value={ingredient.product_id}
                                options={options}
                                placeholder={original?.name ?? 'Pilih bahan dari katalog'}
                                onChange={(product_id) =>
                                    setIngredients(
                                        ingredients.map((line, i) =>
                                            i === index ? { ...line, product_id, strength: '' } : line,
                                        ),
                                    )
                                }
                            />
                            <TextField
                                name={`strength-${item.id}-${index}`}
                                label="Kekuatan / dosis"
                                value={ingredient.strength}
                                onChange={(strength) =>
                                    setIngredients(
                                        ingredients.map((line, i) => (i === index ? { ...line, strength } : line)),
                                    )
                                }
                            />
                            <label className="grid gap-1 text-sm font-medium">
                                Jumlah bahan
                                <Input
                                    type="number"
                                    min={1}
                                    step={1}
                                    required
                                    value={ingredient.qty || ''}
                                    onChange={(event) =>
                                        setIngredients(
                                            ingredients.map((line, i) =>
                                                i === index ? { ...line, qty: Number(event.target.value) } : line,
                                            ),
                                        )
                                    }
                                />
                            </label>
                            {ingredients.length > 1 && (
                                <Button
                                    type="button"
                                    variant="outline"
                                    className="sm:mt-6"
                                    aria-label={`Hapus bahan ${index + 1}`}
                                    onClick={() => setIngredients(ingredients.filter((_, i) => i !== index))}
                                >
                                    Hapus
                                </Button>
                            )}
                            {selected?.description && (
                                <p className="text-xs text-slate-600 sm:col-span-full">{selected.description}</p>
                            )}
                        </div>
                    );
                })}
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={ingredients.length >= 30}
                    onClick={() => setIngredients([...ingredients, { product_id: '', strength: '', qty: 1 }])}
                >
                    Tambah bahan
                </Button>
            </fieldset>
            <TextField
                name={`notes-${item.id}`}
                label="Instruksi racikan"
                value={form.data.details.notes}
                onChange={(notes) => form.setData('details', { ...form.data.details, notes })}
            />
            <details className="text-sm text-slate-700">
                <summary className="cursor-pointer font-medium">Lihat resep dokter</summary>
                <div className="mt-2 space-y-1">
                    <p>
                        {[prescription.dosageForm, `${prescription.qty} bungkus/pot`, prescription.dosageInstruction]
                            .filter(Boolean)
                            .join(' · ')}
                    </p>
                    <ul className="list-disc pl-5">
                        {prescription.ingredients.map(({ name, strength, qty }, index) => (
                            <li key={index}>{[name, strength, qty && `${qty} unit`].filter(Boolean).join(' · ')}</li>
                        ))}
                    </ul>
                    {prescription.notes && <p>{prescription.notes}</p>}
                </div>
            </details>
            {Object.keys(form.errors).length > 0 && (
                <ul role="alert" className="space-y-1 text-sm text-red-700">
                    {Object.entries(form.errors).map(([field, message]) => (
                        <li key={field}>{message}</li>
                    ))}
                </ul>
            )}
            <div className="flex flex-wrap items-center justify-between gap-3 border-t border-teal-100 pt-3">
                <p className="text-sm text-slate-700">
                    Estimasi subtotal{' '}
                    <strong>
                        <Money amount={Math.max(0, form.data.qty) * item.unitPrice} />
                    </strong>
                </p>
                <div className="flex flex-wrap gap-2">
                    {Boolean(form.data.ingredients?.length) && (
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => setIngredients(savedIngredients ? [] : null)}
                        >
                            Kembali ke bahan resep
                        </Button>
                    )}
                    <Button
                        type="submit"
                        size="sm"
                        loading={form.processing}
                        disabled={
                            !form.isDirty ||
                            (Boolean(form.data.ingredients?.length) &&
                                ingredients.some((line) => !line.product_id || line.qty < 1))
                        }
                    >
                        Simpan penyiapan racikan
                    </Button>
                </div>
            </div>
        </form>
    );
}
