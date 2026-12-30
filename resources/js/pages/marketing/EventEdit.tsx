import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface PromotionRow {
    id: string;
    name: string;
    description: string | null;
    startAt: string;
    endAt: string;
    isActive: boolean;
}

export default function EventEdit({ promotion }: { promotion: PromotionRow }) {
    const [name, setName] = useState(promotion.name);
    const [description, setDescription] = useState(promotion.description ?? '');
    const [startAt, setStartAt] = useState(promotion.startAt.slice(0, 10));
    const [endAt, setEndAt] = useState(promotion.endAt.slice(0, 10));
    const [isActive, setIsActive] = useState(promotion.isActive);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!name.trim() || !startAt || !endAt) {
            toast.error('Nama event dan periode wajib diisi.');
            return;
        }
        setSubmitting(true);
        router.post(
            `/marketing/events/${promotion.id}/update`,
            {
                name: name.trim(),
                description: description.trim() || null,
                start_at: startAt,
                end_at: endAt,
                is_active: isActive,
            },
            {
                onSuccess: () => toast.success('Event promo berhasil diperbarui.'),
                onError: () => toast.error('Gagal memperbarui event promo.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`Edit ${promotion.name} — Rahmie Clinic`} />
            <PageHeader
                title={`Edit Event Promo — ${promotion.name}`}
                description="Perbarui nama, periode berlaku, atau status aktif event promo."
                actions={
                    <Link href={`/marketing/events/${promotion.id}`}>
                        <Button type="button" variant="secondary">
                            ← Batal
                        </Button>
                    </Link>
                }
            />

            <form
                onSubmit={handleSubmit}
                className="w-full max-w-full space-y-4 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">
                        Nama Event Promo{' '}
                        <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                            *
                        </span>
                    </label>
                    <Input required value={name} onChange={(e) => setName(e.target.value)} />
                </div>
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">Deskripsi (Opsional)</label>
                    <textarea
                        rows={3}
                        value={description}
                        onChange={(e) => setDescription(e.target.value)}
                        className="w-full rounded-lg border border-slate-300 p-3 text-sm"
                    />
                </div>
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Tanggal Mulai{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input type="date" required value={startAt} onChange={(e) => setStartAt(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Tanggal Berakhir{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input type="date" required value={endAt} onChange={(e) => setEndAt(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Status</label>
                        <select
                            value={isActive ? '1' : '0'}
                            onChange={(e) => setIsActive(e.target.value === '1')}
                            className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                        >
                            <option value="1">Aktif</option>
                            <option value="0">Nonaktif</option>
                        </select>
                    </div>
                </div>
                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href={`/marketing/events/${promotion.id}`}>
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Perubahan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
