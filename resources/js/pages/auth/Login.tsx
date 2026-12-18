import { Head, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import { ToastViewport } from '@/components/feedback/toast';
import { FormField } from '@/components/forms/form-field';
import { PasswordField } from '@/components/forms/password-field';
import { TextField } from '@/components/forms/text-field';
import { AuthLayout } from '@/components/layout/auth-layout';
import { Button } from '@/components/ui/button';
import { Icon } from '@/components/ui/icon';

interface LoginBranchOption {
    id: string;
    code: string;
    name: string;
}

interface LoginPageProps {
    branches: LoginBranchOption[];
}

export default function Login({ branches }: LoginPageProps) {
    const [showForgotHelp, setShowForgotHelp] = useState(false);

    const initialBranchId = (() => {
        if (branches.length === 1) return branches[0].id;
        if (typeof window !== 'undefined') {
            const saved = window.localStorage.getItem('rahmie_last_branch_id');
            if (saved && branches.some((b) => b.id === saved)) return saved;
        }
        return '';
    })();

    const { data, setData, post, processing, errors, setError, clearErrors } = useForm({
        identifier: '',
        password: '',
        branch_id: initialBranchId,
        remember: false,
    });

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        clearErrors();
        let hasClientError = false;
        if (!data.identifier.trim()) {
            setError('identifier', 'Email atau username wajib diisi.');
            hasClientError = true;
        }
        if (!data.password) {
            setError('password', 'Password wajib diisi.');
            hasClientError = true;
        }
        if (branches.length > 1 && !data.branch_id) {
            setError('branch_id', 'Pilih cabang terlebih dahulu.');
            hasClientError = true;
        }
        if (hasClientError) return;

        if (typeof window !== 'undefined' && data.branch_id) {
            window.localStorage.setItem('rahmie_last_branch_id', data.branch_id);
        }

        post('/login', {
            onError: () => setData('password', ''),
        });
    };

    return (
        <AuthLayout>
            <ToastViewport />
            <Head title="Masuk ke Dashboard — Rahmie Clinic" />

            {/* Card Header */}
            <div className="mb-5 flex flex-col items-center text-center">
                <div className="mb-2.5 flex h-11 w-11 items-center justify-center rounded-xl bg-[var(--color-primary-soft)] p-2">
                    <img
                        src="/asset/rahmie/icons/mark-black.svg"
                        alt="Rahmie Clinic"
                        className="h-full w-full object-contain"
                    />
                </div>
                <h2 className="text-xl font-bold text-[var(--color-text)] sm:text-2xl">Masuk ke Dashboard</h2>
                <p className="mt-1 text-sm text-[var(--color-text-muted)]">Silakan login untuk melanjutkan</p>
            </div>

            <form onSubmit={handleSubmit} className="flex flex-col gap-4" noValidate>
                <TextField
                    name="identifier"
                    label="Email / Username"
                    value={data.identifier}
                    onChange={(v) => setData('identifier', v)}
                    placeholder="Masukkan email atau username"
                    autoComplete="username"
                    leftIcon="mail"
                    autoFocus
                    required
                    error={errors.identifier}
                />

                <PasswordField
                    name="password"
                    label="Password"
                    value={data.password}
                    onChange={(v) => setData('password', v)}
                    placeholder="Masukkan password"
                    autoComplete="current-password"
                    leftIcon="lock"
                    required
                    error={errors.password}
                />

                {branches.length > 0 && (
                    <FormField id="branch_id" label="Pilih Cabang" required error={errors.branch_id}>
                        <div className="relative">
                            <Icon
                                name="map-pin"
                                size={16}
                                className="pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-[var(--color-text-muted)]"
                            />
                            <select
                                id="branch_id"
                                name="branch_id"
                                required
                                value={data.branch_id}
                                onChange={(e) => setData('branch_id', e.target.value)}
                                className="min-h-11 w-full appearance-none rounded-[var(--radius-control)] border border-[var(--color-control-border)] bg-[var(--color-surface)] py-2 pr-9 pl-10 text-base text-[var(--color-text)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-focus)] md:min-h-10 md:text-sm"
                            >
                                {branches.length > 1 && <option value="">-- Pilih Cabang --</option>}
                                {branches.map((branch) => (
                                    <option key={branch.id} value={branch.id}>
                                        Rahmie Clinic {branch.code} {branch.name}
                                    </option>
                                ))}
                            </select>
                            <Icon
                                name="chevron-down"
                                size={16}
                                className="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2 text-[var(--color-text-muted)]"
                            />
                        </div>
                    </FormField>
                )}

                <div className="flex items-center justify-between gap-2 pt-0.5">
                    <label className="inline-flex min-h-11 cursor-pointer items-center gap-2 text-sm text-[var(--color-text)] md:min-h-9">
                        <input
                            type="checkbox"
                            checked={data.remember}
                            onChange={(e) => setData('remember', e.target.checked)}
                            className="h-4 w-4 rounded border-[var(--color-control-border)] accent-[var(--color-primary)]"
                        />
                        <span>Ingat saya</span>
                    </label>

                    <button
                        type="button"
                        onClick={() => setShowForgotHelp((cur) => !cur)}
                        className="min-h-11 px-1 text-sm font-medium text-[var(--color-primary)] underline-offset-2 hover:underline md:min-h-9"
                    >
                        Lupa password?
                    </button>
                </div>

                <Button type="submit" size="lg" loading={processing} className="mt-1 w-full">
                    <span>Masuk</span>
                    <Icon name="arrow-right" size={18} />
                </Button>
            </form>

            {showForgotHelp && (
                <div
                    role="status"
                    className="mt-4 rounded-[var(--radius-control)] border border-[var(--color-border)] bg-[var(--color-primary-soft)]/70 p-3.5 text-xs leading-relaxed text-[var(--color-text)]"
                >
                    <div className="flex items-start justify-between gap-2">
                        <div className="flex items-start gap-2">
                            <Icon name="info" size={16} className="mt-0.5 shrink-0 text-[var(--color-primary)]" />
                            <div>
                                <p className="font-semibold text-[var(--color-primary)]">Reset Password Akun</p>
                                <p className="mt-0.5 text-[var(--color-text-muted)]">
                                    Demi keamanan data medis klinik, reset password dilakukan melalui Admin Cabang atau
                                    IT Admin Rahmie Clinic dengan verifikasi identitas karyawan.
                                </p>
                            </div>
                        </div>
                        <button
                            type="button"
                            onClick={() => setShowForgotHelp(false)}
                            aria-label="Tutup informasi bantuan"
                            className="rounded p-1 text-[var(--color-text-muted)] hover:bg-white/70 hover:text-[var(--color-text)]"
                        >
                            <Icon name="x" size={14} />
                        </button>
                    </div>
                </div>
            )}
        </AuthLayout>
    );
}
