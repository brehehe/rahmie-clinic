import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Icon } from '@/components/ui/icon';

interface QueueDisplayRow {
    id: string;
    queueNumber: number;
    maskedName: string;
    poliName: string;
    doctorName: string;
    status: string;
    calledAt: string | null;
}

interface QueueDisplayProps {
    branchName: string;
    nowCalling: QueueDisplayRow[];
    nextWaiting: QueueDisplayRow[];
}

export default function QueueDisplay({ branchName, nowCalling, nextWaiting }: QueueDisplayProps) {
    const [clock, setClock] = useState(() =>
        new Date().toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit', second: '2-digit' }),
    );

    useEffect(() => {
        const clockTimer = setInterval(() => {
            setClock(new Date().toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit', second: '2-digit' }));
        }, 1000);

        const pollTimer = setInterval(() => {
            router.reload({ only: ['nowCalling', 'nextWaiting'] });
        }, 5000);

        return () => {
            clearInterval(clockTimer);
            clearInterval(pollTimer);
        };
    }, []);

    const toggleFullscreen = () => {
        if (!document.fullscreenElement) {
            void document.documentElement.requestFullscreen?.();
        } else {
            void document.exitFullscreen?.();
        }
    };

    const primaryCall = nowCalling[0] ?? null;

    return (
        <div className="min-h-dvh bg-gradient-to-br from-[#072E33] via-[#0B4249] to-[#0F5D63] p-4 text-white sm:p-6 lg:p-8">
            <Head title={`Monitor Antrean TV — ${branchName}`} />

            {/* TV Top Bar */}
            <header className="mb-6 flex flex-wrap items-center justify-between gap-4 border-b border-white/15 pb-4">
                <div className="flex items-center gap-3.5">
                    <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-white/15 text-xl font-bold ring-1 ring-white/25">
                        R
                    </div>
                    <div>
                        <h1 className="text-xl font-bold tracking-tight sm:text-2xl">Monitor Antrean — {branchName}</h1>
                        <p className="text-xs text-white/75">Rahmie Clinic · Layanan Konsultasi &amp; Perawatan</p>
                    </div>
                </div>

                <div className="flex items-center gap-3">
                    <div className="rounded-xl bg-white/10 px-4 py-2 text-lg font-bold tracking-wider tabular-nums ring-1 ring-white/15">
                        {clock}
                    </div>
                    <button
                        type="button"
                        onClick={toggleFullscreen}
                        className="inline-flex min-h-10 items-center gap-2 rounded-xl bg-white/15 px-3.5 py-2 text-xs font-semibold hover:bg-white/25"
                    >
                        <span>Fullscreen</span>
                    </button>
                    <Link
                        href="/registrations"
                        className="inline-flex min-h-10 items-center gap-1.5 rounded-xl bg-white px-3.5 py-2 text-xs font-semibold text-[#0B4249] hover:bg-white/90"
                    >
                        <span>Kembali</span>
                    </Link>
                </div>
            </header>

            {/* Main Split Display */}
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-[1.35fr_1fr]">
                {/* Sedang Dipanggil */}
                <section className="flex flex-col justify-between rounded-2xl bg-white p-6 text-[#0F172A] shadow-xl sm:p-8">
                    <div>
                        <div className="inline-flex items-center gap-2 rounded-full bg-[#E6F4F1] px-3.5 py-1 text-xs font-bold uppercase tracking-wider text-[#0F766E]">
                            <Icon name="bell" size={14} />
                            <span>Sedang Dipanggil</span>
                        </div>

                        {primaryCall ? (
                            <div className="mt-6">
                                <p className="text-6xl font-extrabold tracking-tight text-[#0B4249] tabular-nums sm:text-8xl">
                                    #{String(primaryCall.queueNumber).padStart(3, '0')}
                                </p>
                                <p className="mt-4 text-2xl font-bold text-[#0F172A] sm:text-3xl">
                                    {primaryCall.maskedName}
                                </p>
                                <div className="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2">
                                    <div className="rounded-xl bg-[#F1F5F9] p-3.5">
                                        <p className="text-xs text-[#475569]">Poli / Ruangan</p>
                                        <p className="mt-0.5 text-base font-bold text-[#0F766E]">
                                            {primaryCall.poliName}
                                        </p>
                                    </div>
                                    <div className="rounded-xl bg-[#F1F5F9] p-3.5">
                                        <p className="text-xs text-[#475569]">Dokter / Pelaksana</p>
                                        <p className="mt-0.5 text-base font-bold text-[#0F172A]">
                                            {primaryCall.doctorName}
                                        </p>
                                    </div>
                                </div>
                            </div>
                        ) : (
                            <div className="py-16 text-center text-[#475569]">
                                <p className="text-xl font-semibold">Belum ada pasien yang sedang dipanggil</p>
                                <p className="mt-1 text-sm">
                                    Nomor antrean akan muncul otomatis saat dokter/resepsionis menekan tombol Panggil
                                    Pasien.
                                </p>
                            </div>
                        )}
                    </div>

                    {nowCalling.length > 1 && (
                        <div className="mt-6 border-t border-slate-200 pt-4">
                            <p className="mb-2 text-xs font-semibold uppercase tracking-wider text-[#475569]">
                                Poli Lain Sedang Berlangsung
                            </p>
                            <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
                                {nowCalling.slice(1).map((item) => (
                                    <div key={item.id} className="rounded-lg bg-[#E6F4F1] p-2.5 text-xs">
                                        <span className="font-bold text-[#0B4249] tabular-nums">
                                            #{String(item.queueNumber).padStart(3, '0')}
                                        </span>{' '}
                                        · <span className="font-semibold">{item.maskedName}</span>
                                        <p className="truncate text-[11px] text-[#475569]">{item.poliName}</p>
                                    </div>
                                ))}
                            </div>
                        </div>
                    )}
                </section>

                {/* Antrean Berikutnya */}
                <section className="rounded-2xl bg-white/10 p-6 ring-1 ring-white/15 backdrop-blur-xs">
                    <h2 className="mb-4 text-lg font-bold tracking-tight">Antrean Menunggu Berikutnya</h2>

                    {nextWaiting.length === 0 ? (
                        <p className="py-12 text-center text-sm text-white/75">Tidak ada antrean menunggu saat ini.</p>
                    ) : (
                        <ul className="space-y-2.5">
                            {nextWaiting.map((item) => (
                                <li
                                    key={item.id}
                                    className="flex items-center justify-between gap-3 rounded-xl bg-white/12 px-4 py-3 ring-1 ring-white/10"
                                >
                                    <div className="flex items-center gap-3.5">
                                        <span className="flex h-10 min-w-14 items-center justify-center rounded-lg bg-white text-base font-extrabold text-[#0B4249] tabular-nums">
                                            #{String(item.queueNumber).padStart(3, '0')}
                                        </span>
                                        <div>
                                            <p className="font-semibold">{item.maskedName}</p>
                                            <p className="text-xs text-white/75">
                                                {item.poliName} · {item.doctorName}
                                            </p>
                                        </div>
                                    </div>
                                    <span className="rounded-full bg-white/15 px-2.5 py-1 text-[11px] font-medium">
                                        Menunggu
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </div>
    );
}
