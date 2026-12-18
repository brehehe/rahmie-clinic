import { type ReactNode, useEffect, useState } from 'react';
import { Icon } from '@/components/ui/icon';

interface AuthLayoutProps {
    children: ReactNode;
}

const capabilities = [
    { icon: 'building' as const, label: 'Multi Cabang', tint: 'bg-[#E6F4F1] text-[#0F766E]' },
    { icon: 'users' as const, label: 'Data Pasien Terintegrasi', tint: 'bg-[#DBEAFE] text-[#1D4ED8]' },
    { icon: 'pill' as const, label: 'Apotek & POS', tint: 'bg-[#F3E8FF] text-[#6D28D9]' },
    { icon: 'bar-chart' as const, label: 'Laporan Real-time', tint: 'bg-[#DCFCE7] text-[#166534]' },
];

export function AuthLayout({ children }: AuthLayoutProps) {
    const [isDesktop, setIsDesktop] = useState(false);

    useEffect(() => {
        const mq = window.matchMedia('(min-width: 1024px)');
        const update = () => setIsDesktop(mq.matches);
        update();
        mq.addEventListener('change', update);
        return () => mq.removeEventListener('change', update);
    }, []);

    return (
        <div className="min-h-dvh bg-[#F3F9F8] lg:grid lg:h-dvh lg:grid-cols-[1.15fr_1fr] lg:overflow-hidden">
            {/* Desktop Brand & Clinic Visual Panel */}
            <aside className="relative hidden flex-col justify-between overflow-hidden bg-gradient-to-br from-[#08383E] via-[#0F5D63] to-[#137A75] text-white lg:flex">
                {/* Seamless Clinic Interior Background (mounted only on desktop >= 1024px) */}
                <div aria-hidden="true" className="pointer-events-none absolute inset-x-0 bottom-0 h-[62%]">
                    {isDesktop && (
                        <img
                            src="/images/clinic-interior.webp"
                            alt=""
                            loading="lazy"
                            decoding="async"
                            className="h-full w-full object-cover object-center opacity-85"
                        />
                    )}
                    <div className="absolute inset-0 bg-gradient-to-b from-[#0C4E54] via-[#0F5D63]/65 to-[#08383E]/35" />
                    <div className="absolute inset-x-0 bottom-0 h-24 bg-gradient-to-t from-[#08383E]/85 to-transparent" />
                </div>

                {/* Organic Curved Wave Divider on the Right Edge (top-right curve into right panel) */}
                <svg
                    aria-hidden="true"
                    viewBox="0 0 180 900"
                    preserveAspectRatio="none"
                    className="pointer-events-none absolute inset-y-0 right-0 z-10 h-full w-32 xl:w-40"
                >
                    {/* Soft translucent mint wave accent */}
                    <path
                        d="M15,0 C95,120 140,290 115,470 C90,650 135,790 165,900 L180,900 L180,0 Z"
                        fill="#7BD3C7"
                        fillOpacity="0.32"
                    />
                    {/* Main light panel curve */}
                    <path
                        d="M52,0 C122,130 156,305 130,485 C106,660 146,800 176,900 L180,900 L180,0 Z"
                        fill="#F3F9F8"
                    />
                </svg>

                <div className="relative z-20 flex flex-1 flex-col justify-between p-10 pr-24 xl:p-12 xl:pr-32">
                    {/* Top Brand & Headline */}
                    <div>
                        <div className="flex items-center gap-3.5">
                            <div className="flex h-11 w-11 items-center justify-center rounded-xl bg-white/15 p-2 ring-1 ring-white/25">
                                <img
                                    src="/asset/rahmie/icons/mark-white.svg"
                                    alt="Rahmie Clinic"
                                    className="h-full w-full object-contain"
                                />
                            </div>
                            <div>
                                <p className="text-lg font-bold leading-tight tracking-tight">Rahmie Clinic</p>
                                <p className="text-xs text-white/80">Klinik Kecantikan</p>
                            </div>
                        </div>

                        <div className="mt-10 max-w-xl xl:mt-14">
                            <h1 className="text-balance text-3xl font-bold leading-tight tracking-tight drop-shadow-xs xl:text-4xl">
                                Selamat datang di sistem manajemen klinik kecantikan
                            </h1>
                            <div className="mt-6 grid max-w-lg grid-cols-2 gap-3 xl:max-w-2xl xl:grid-cols-4">
                                {capabilities.map((item) => (
                                    <div
                                        key={item.label}
                                        className="flex items-center gap-2.5 rounded-xl bg-white/95 px-3 py-2.5 text-xs font-semibold text-[#0F172A] shadow-sm"
                                    >
                                        <span
                                            className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-lg ${item.tint}`}
                                        >
                                            <Icon name={item.icon} size={15} />
                                        </span>
                                        <span className="leading-snug">{item.label}</span>
                                    </div>
                                ))}
                            </div>
                        </div>
                    </div>

                    {/* Bottom Branch & Copyright Caption */}
                    <div className="flex items-center justify-between text-xs text-white/90">
                        <span className="font-medium drop-shadow-xs">Cerme · Duduk Sampeyan · Giri–Kebomas</span>
                        <span className="text-white/80 drop-shadow-xs">© 2026 Rahmie Clinic</span>
                    </div>
                </div>
            </aside>

            {/* Right Form Panel (Desktop) & Full Responsive Stack (Mobile) */}
            <main className="relative flex min-h-dvh flex-col items-center justify-center overflow-x-hidden bg-gradient-to-b from-[#E6F4F1] via-[#F3F9F8] to-[#F5F7FA] px-4 py-6 sm:px-6 lg:min-h-0 lg:bg-none lg:bg-[#F3F9F8] lg:px-8 lg:py-4">
                {/* Mobile Clinic Header with lightweight gradient (no heavy background image) */}
                <div className="relative mb-5 flex w-full max-w-[440px] flex-col items-center overflow-hidden rounded-2xl px-4 pt-4 pb-2 text-center lg:hidden">
                    <div
                        aria-hidden="true"
                        className="pointer-events-none absolute inset-0 bg-gradient-to-b from-[#E6F4F1]/60 via-[#F3F9F8]/80 to-[#F3F9F8]"
                    />
                    <div className="relative z-10 flex flex-col items-center">
                        <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-[var(--color-sidebar)] p-2 shadow-sm ring-2 ring-white">
                            <img
                                src="/asset/rahmie/icons/mark-white.svg"
                                alt="Rahmie Clinic"
                                className="h-full w-full object-contain"
                            />
                        </div>
                        <p className="mt-2.5 text-xl font-bold tracking-tight text-[var(--color-sidebar)]">
                            Rahmie Clinic
                        </p>
                        <p className="text-xs font-medium tracking-wide text-[var(--color-text-muted)]">
                            — Klinik Kecantikan —
                        </p>
                        <h1 className="mt-3 text-2xl font-bold text-[var(--color-sidebar)]">Selamat datang</h1>
                        <p className="mt-1 max-w-xs text-pretty text-xs leading-relaxed text-[var(--color-text-muted)]">
                            Kelola operasional klinik kecantikan Anda dengan mudah, cepat, dan terintegrasi.
                        </p>
                    </div>
                </div>

                {/* Auth Card */}
                <div className="relative z-10 w-full max-w-[440px] rounded-[var(--radius-dialog)] border border-[var(--color-border)] bg-[var(--color-surface)] p-5 shadow-[0_8px_30px_rgb(15_23_42/0.06)] sm:p-8">
                    {children}
                </div>

                <p className="mt-5 text-center text-xs text-[var(--color-text-muted)] lg:hidden">
                    © 2026 Rahmie Clinic
                </p>
            </main>
        </div>
    );
}
