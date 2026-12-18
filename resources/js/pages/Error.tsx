import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const FRIENDLY_TITLES: Record<number, string> = {
    403: 'Akses Ditolak',
    404: 'Halaman Tidak Ditemukan',
    405: 'Metode Tidak Diizinkan',
    419: 'Sesi Berakhir',
    422: 'Data Tidak Valid',
    429: 'Terlalu Banyak Permintaan',
    500: 'Kesalahan Server',
};

export default function Error({ error }: Props) {
    const title = FRIENDLY_TITLES[error.status] ?? 'Terjadi Kesalahan';

    return (
        <>
            <Head title={`${error.status} ${title} — Rahmie Clinic`} />
            <div className="flex min-h-screen items-center justify-center bg-[var(--color-bg)] px-6 text-[var(--color-text)]">
                <main className="w-full max-w-md rounded-2xl border border-[var(--color-border)] bg-[var(--color-surface)] p-6 text-center shadow-sm">
                    <div className="mb-3 flex items-center justify-center gap-2">
                        <img
                            src="/asset/rahmie/icons/mark-black.svg"
                            alt="Rahmie Clinic"
                            className="h-6 w-6 object-contain"
                        />
                        <span className="text-sm font-bold text-[var(--color-text)]">Rahmie Clinic</span>
                    </div>
                    <div className="mx-auto mb-3 inline-flex h-12 w-12 items-center justify-center rounded-xl bg-rose-50 font-mono text-lg font-bold text-rose-700">
                        {error.status}
                    </div>
                    <h1 className="text-lg font-bold text-[var(--color-text)]">{title}</h1>
                    <p className="mt-1.5 text-sm text-[var(--color-text-muted)]">
                        {error.message === 'Conflict'
                            ? 'Status data sudah berubah (konflik). Muat ulang halaman dan periksa data terbaru.'
                            : error.message === 'Unprocessable Content' || error.message === 'Unprocessable Entity'
                              ? 'Periksa kembali isian formulir yang dikirim.'
                              : error.message || 'Permintaan tidak dapat diproses. Silakan coba lagi.'}
                    </p>
                    <div className="mt-5 flex justify-center gap-2">
                        <button
                            type="button"
                            onClick={() => window.history.back()}
                            className="inline-flex h-9 items-center rounded-lg border border-[var(--color-border)] bg-white px-3.5 text-xs font-medium text-[var(--color-text)] hover:bg-slate-50"
                        >
                            Kembali
                        </button>
                        <Link
                            href="/dashboard"
                            className="inline-flex h-9 items-center rounded-lg bg-[var(--color-primary)] px-3.5 text-xs font-semibold text-white hover:bg-[var(--color-primary-hover)]"
                        >
                            Ke Dashboard
                        </Link>
                    </div>
                </main>
            </div>
        </>
    );
}
