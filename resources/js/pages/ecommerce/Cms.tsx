import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/feedback/toast';
import { SelectSearch } from '@/components/forms/select-search';
import { AppShell } from '@/components/layout/app-shell';
import { PageHeader } from '@/components/layout/page-header';
import { StatusBadge } from '@/components/shared/status-badge';
import { DataTable, type ColumnDef } from '@/components/tables/data-table';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { formatDateId } from '@/lib/formatters';

interface CmsContentRow {
    id: string;
    contentType: string;
    title: string;
    slug: string;
    summary: string | null;
    imageUrl: string | null;
    sortOrder: number;
    isPublished: boolean;
    updatedAt: string;
}

export default function EcommerceCms({
    contents,
    filters,
}: {
    contents: CmsContentRow[];
    filters: { content_type?: string | null };
}) {
    const [typeFilter, setTypeFilter] = useState(filters.content_type ?? 'all');
    const [openCreate, setOpenCreate] = useState(false);

    const [contentType, setContentType] = useState('banner');
    const [title, setTitle] = useState('');
    const [slug, setSlug] = useState('');
    const [summary, setSummary] = useState('');
    const [body, setBody] = useState('');
    const [imageUrl, setImageUrl] = useState('');
    const [sortOrder, setSortOrder] = useState(0);
    const [isPublished, setIsPublished] = useState(true);
    const [submitting, setSubmitting] = useState(false);

    const handleCreate = (e: React.FormEvent) => {
        e.preventDefault();
        if (!title.trim()) {
            toast.error('Judul konten wajib diisi.');
            return;
        }
        setSubmitting(true);
        router.post(
            '/ecommerce/cms',
            {
                content_type: contentType,
                title: title.trim(),
                slug: slug.trim() || null,
                summary: summary.trim() || null,
                body: body.trim() || null,
                image_url: imageUrl.trim() || null,
                sort_order: sortOrder,
                is_published: isPublished,
            },
            {
                onSuccess: () => {
                    toast.success('Konten CMS berhasil ditambahkan.');
                    setOpenCreate(false);
                    setTitle('');
                    setSlug('');
                    setSummary('');
                    setBody('');
                    setImageUrl('');
                },
                onError: () => toast.error('Gagal menyimpan konten CMS.'),
                onFinish: () => setSubmitting(false),
            },
        );
    };

    const columns: ColumnDef<CmsContentRow>[] = [
        {
            key: 'contentType',
            header: 'Tipe',
            render: (r) => (
                <StatusBadge
                    label={
                        r.contentType === 'artikel'
                            ? 'Artikel'
                            : r.contentType === 'promo_halaman'
                              ? 'Halaman Promo'
                              : 'Banner'
                    }
                    tone="info"
                />
            ),
        },
        {
            key: 'title',
            header: 'Judul & Slug',
            render: (r) => (
                <div>
                    <div className="font-medium text-slate-900">{r.title}</div>
                    <div className="font-mono text-xs text-slate-500">/{r.slug}</div>
                </div>
            ),
        },
        { key: 'sortOrder', header: 'Urutan', align: 'right', render: (r) => r.sortOrder },
        {
            key: 'isPublished',
            header: 'Publikasi',
            render: (r) => (
                <StatusBadge
                    label={r.isPublished ? 'Published' : 'Draft'}
                    tone={r.isPublished ? 'success' : 'neutral'}
                />
            ),
        },
        {
            key: 'updatedAt',
            header: 'Diperbarui',
            render: (r) => <span className="text-xs text-slate-500">{formatDateId(r.updatedAt)}</span>,
        },
        {
            key: 'actions',
            header: 'Aksi',
            align: 'right',
            render: (r) => (
                <div className="flex justify-end gap-1.5">
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() => router.post(`/ecommerce/cms/${r.id}/toggle`, {}, { preserveScroll: true })}
                    >
                        {r.isPublished ? 'Jadikan Draft' : 'Publish'}
                    </Button>
                    <Button
                        type="button"
                        size="sm"
                        variant="danger"
                        onClick={() => router.post(`/ecommerce/cms/${r.id}/delete`, {}, { preserveScroll: true })}
                    >
                        Hapus
                    </Button>
                </div>
            ),
        },
    ];

    return (
        <AppShell>
            <Head title="CMS Konten & Banner — Rahmie Clinic" />
            <PageHeader
                title="CMS Konten &amp; Banner"
                description="Kelola banner etalase, artikel edukasi skincare, dan halaman promo toko online."
                actions={
                    <Button type="button" onClick={() => setOpenCreate(true)}>
                        <Icon name="plus" size={16} />
                        Tambah Konten CMS
                    </Button>
                }
            />

            <div className="mb-4 flex items-center gap-3 rounded-xl border border-slate-200 bg-white p-3.5">
                <div className="w-56">
                    <SelectSearch
                        label=""
                        value={typeFilter}
                        onChange={(v) => {
                            setTypeFilter(v);
                            router.get(
                                '/ecommerce/cms',
                                { content_type: v !== 'all' ? v : undefined },
                                { preserveState: true, replace: true },
                            );
                        }}
                        options={[
                            { value: 'all', label: 'Semua Tipe Konten' },
                            { value: 'banner', label: 'Banner Etalase' },
                            { value: 'artikel', label: 'Artikel Edukasi' },
                            { value: 'promo_halaman', label: 'Halaman Promo' },
                        ]}
                    />
                </div>
            </div>

            <DataTable
                caption="Daftar Konten CMS & Banner"
                columns={columns}
                rows={contents}
                getRowId={(r) => r.id}
                emptyTitle="Belum ada konten CMS"
                emptyDescription="Klik '+ Tambah Konten CMS' untuk menambahkan banner atau artikel baru."
            />

            <Modal open={openCreate} onClose={() => setOpenCreate(false)} title="Tambah Konten CMS" size="lg">
                <form onSubmit={handleCreate} className="space-y-3.5">
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Tipe Konten</label>
                            <select
                                value={contentType}
                                onChange={(e) => setContentType(e.target.value)}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            >
                                <option value="banner">Banner Etalase</option>
                                <option value="artikel">Artikel Edukasi</option>
                                <option value="promo_halaman">Halaman Promo</option>
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Urutan Tampil</label>
                            <input
                                type="number"
                                value={sortOrder}
                                onChange={(e) => setSortOrder(Number(e.target.value) || 0)}
                                className="h-10 w-full rounded-lg border border-slate-300 px-3 text-sm"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">Status</label>
                            <select
                                value={isPublished ? '1' : '0'}
                                onChange={(e) => setIsPublished(e.target.value === '1')}
                                className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
                            >
                                <option value="1">Published</option>
                                <option value="0">Draft</option>
                            </select>
                        </div>
                    </div>
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Judul Konten{' '}
                                <span className="ml-0.5 text-[var(--color-danger)]" aria-hidden="true">
                                    *
                                </span>
                            </label>
                            <Input required value={title} onChange={(e) => setTitle(e.target.value)} />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-700">
                                Slug (Auto jika kosong)
                            </label>
                            <Input
                                value={slug}
                                onChange={(e) => setSlug(e.target.value)}
                                placeholder="promo-akhir-tahun"
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">URL Gambar (Opsional)</label>
                        <Input
                            value={imageUrl}
                            onChange={(e) => setImageUrl(e.target.value)}
                            placeholder="/images/banner-1.jpg"
                        />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Ringkasan (Opsional)</label>
                        <Input value={summary} onChange={(e) => setSummary(e.target.value)} />
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-700">Isi Konten (Opsional)</label>
                        <textarea
                            rows={3}
                            value={body}
                            onChange={(e) => setBody(e.target.value)}
                            className="w-full rounded-lg border border-slate-300 p-3 text-sm"
                        />
                    </div>
                    <div className="flex justify-end gap-2 border-t border-slate-200 pt-3">
                        <Button type="button" variant="secondary" onClick={() => setOpenCreate(false)}>
                            Batal
                        </Button>
                        <Button type="submit" disabled={submitting}>
                            {submitting ? 'Menyimpan...' : 'Simpan Konten'}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
