import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

export default function SupplierCreate() {
    const [code, setCode] = useState('');
    const [name, setName] = useState('');
    const [contactName, setContactName] = useState('');
    const [phone, setPhone] = useState('');
    const [email, setEmail] = useState('');
    const [address, setAddress] = useState('');
    const [terms, setTerms] = useState(14);
    const [submitting, setSubmitting] = useState(false);

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        if (!code.trim() || !name.trim()) {
            toast.error('Isi Kode dan Nama Supplier.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/inventory/suppliers',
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
                onSuccess: () => {
                    toast.success('Supplier berhasil ditambahkan.');
                    router.visit('/inventory/suppliers');
                },
                onError: (errors) =>
                    toast.error('Gagal menambahkan supplier.', errors.code ?? 'Periksa kembali isian formulir.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    return (
        <AppShell>
            <Head title="Tambah Supplier — Rahmie Clinic" />
            <PageHeader
                title="Tambah Supplier Baru"
                description="Daftarkan pemasok produk atau bahan habis pakai klinik."
                actions={
                    <Link href="/inventory/suppliers">
                        <Button type="button" variant="secondary">
                            ← Kembali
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
                        <label htmlFor="supplier-code" className="mb-1 block text-xs font-medium text-slate-700">
                            Kode Supplier{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            id="supplier-code"
                            required
                            value={code}
                            onChange={(e) => setCode(e.target.value)}
                            placeholder="SUP-001"
                        />
                    </div>
                    <div>
                        <label htmlFor="supplier-name" className="mb-1 block text-xs font-medium text-slate-700">
                            Nama Supplier{' '}
                            <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                *
                            </span>
                        </label>
                        <Input
                            id="supplier-name"
                            required
                            value={name}
                            onChange={(e) => setName(e.target.value)}
                            placeholder="PT..."
                        />
                    </div>
                </div>
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div>
                        <label htmlFor="supplier-contact" className="mb-1 block text-xs font-medium text-slate-700">
                            PIC / Kontak
                        </label>
                        <Input
                            id="supplier-contact"
                            value={contactName}
                            onChange={(e) => setContactName(e.target.value)}
                        />
                    </div>
                    <div>
                        <label htmlFor="supplier-phone" className="mb-1 block text-xs font-medium text-slate-700">
                            Telepon
                        </label>
                        <Input id="supplier-phone" value={phone} onChange={(e) => setPhone(e.target.value)} />
                    </div>
                    <div>
                        <label htmlFor="supplier-terms" className="mb-1 block text-xs font-medium text-slate-700">
                            TOP (Hari)
                        </label>
                        <Input
                            id="supplier-terms"
                            type="number"
                            min={0}
                            value={terms}
                            onChange={(e) => setTerms(Number(e.target.value) || 0)}
                        />
                    </div>
                </div>
                <div>
                    <label htmlFor="supplier-email" className="mb-1 block text-xs font-medium text-slate-700">
                        Email
                    </label>
                    <Input id="supplier-email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} />
                </div>
                <div>
                    <label htmlFor="supplier-address" className="mb-1 block text-xs font-medium text-slate-700">
                        Alamat
                    </label>
                    <Input id="supplier-address" value={address} onChange={(e) => setAddress(e.target.value)} />
                </div>
                <div className="flex justify-end gap-2 border-t border-slate-200 pt-4">
                    <Link href="/inventory/suppliers">
                        <Button type="button" variant="secondary">
                            Batal
                        </Button>
                    </Link>
                    <Button type="submit" disabled={submitting}>
                        {submitting ? 'Menyimpan...' : 'Simpan Supplier'}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
