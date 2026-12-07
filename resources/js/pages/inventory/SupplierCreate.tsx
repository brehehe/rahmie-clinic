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
                onError: () => toast.error('Gagal menambahkan supplier. Pastikan kode unik.'),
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
                className="max-w-3xl space-y-4 rounded-xl border border-slate-200 bg-white p-5"
            >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Kode Supplier *</label>
                        <Input required value={code} onChange={(e) => setCode(e.target.value)} placeholder="SUP-001" />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Nama Supplier *</label>
                        <Input required value={name} onChange={(e) => setName(e.target.value)} placeholder="PT..." />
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
