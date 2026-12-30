import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface SupplierDetail {
    id: string;
    code: string;
    name: string;
    contactName: string | null;
    phone: string | null;
    email: string | null;
    address: string | null;
    paymentTermsDays: number;
}

export default function SupplierEdit({ supplier }: { supplier: SupplierDetail }) {
    const [code, setCode] = useState(supplier.code);
    const [name, setName] = useState(supplier.name);
    const [contactName, setContactName] = useState(supplier.contactName ?? '');
    const [phone, setPhone] = useState(supplier.phone ?? '');
    const [email, setEmail] = useState(supplier.email ?? '');
    const [address, setAddress] = useState(supplier.address ?? '');
    const [terms, setTerms] = useState(supplier.paymentTermsDays);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        setSubmitting(true);
        router.post(
            `/inventory/suppliers/${supplier.id}/update`,
            {
                code: code.trim(),
                name: name.trim(),
                contact_name: contactName.trim() || null,
                phone: phone.trim() || null,
                email: email.trim() || null,
                address: address.trim() || null,
                payment_terms_days: terms,
            },
            {
                onSuccess: () => toast.success('Supplier berhasil diperbarui.'),
                onError: (errors) => toast.error('Gagal memperbarui supplier.', errors.code),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title={`Edit ${supplier.name} — Rahmie Clinic`} />
            <PageHeader
                title={`Edit Supplier — ${supplier.code}`}
                description="Perbarui kontak, alamat, dan termin pembayaran supplier."
                actions={
                    <Link href={`/inventory/suppliers/${supplier.id}`}>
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
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Kode Supplier{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input required value={code} onChange={(e) => setCode(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">
                            Nama Supplier{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input required value={name} onChange={(e) => setName(e.target.value)} />
                    </div>
                </div>
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">PIC / Kontak</label>
                        <Input value={contactName} onChange={(e) => setContactName(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Telepon</label>
                        <Input value={phone} onChange={(e) => setPhone(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">TOP (Hari)</label>
                        <Input
                            type="number"
                            min={0}
                            value={terms}
                            onChange={(e) => setTerms(Number(e.target.value) || 0)}
                        />
                    </div>
                </div>
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">Email</label>
                    <Input type="email" value={email} onChange={(e) => setEmail(e.target.value)} />
                </div>
                <div>
                    <label className="mb-1 block text-xs font-medium text-slate-700">Alamat</label>
                    <Input value={address} onChange={(e) => setAddress(e.target.value)} />
                </div>
                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Perubahan'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
