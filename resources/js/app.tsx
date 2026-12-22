import '../css/app.css';
import type { ActiveVisit, HttpExceptionResponse } from '@inertiajs/core';
import { createInertiaApp, http, router } from '@inertiajs/react';
import { toast } from '@/components/feedback/toast';
import { formatValidationErrorSummary, translateValidationMessage } from '@/lib/validation-id';

function submissionError({ status, data }: Pick<HttpExceptionResponse, 'status' | 'data'>): string {
    if (status === 401 || status === 419) return 'Sesi berakhir. Silakan masuk kembali.';
    if (status === 403) return 'Anda tidak memiliki izin untuk melakukan tindakan ini.';
    if (status === 404) return 'Data yang dipilih tidak ditemukan. Periksa kembali pilihan Anda.';
    if (status === 429) return 'Terlalu banyak permintaan. Tunggu sebentar lalu coba lagi.';
    if (status === 409 || status === 422) {
        let parsed: unknown = data;
        if (typeof data === 'string') {
            try {
                parsed = JSON.parse(data);
            } catch {
                parsed = data;
            }
        }
        const obj = parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
        const props = obj && typeof obj.props === 'object' && obj.props ? (obj.props as Record<string, unknown>) : null;
        const errorObj =
            props && typeof props.error === 'object' && props.error ? (props.error as Record<string, unknown>) : null;
        const rawMsg =
            (typeof errorObj?.message === 'string' && errorObj.message) ||
            (typeof props?.message === 'string' && props.message) ||
            (typeof obj?.message === 'string' && obj.message) ||
            '';
        const fieldErrors =
            (props && typeof props.errors === 'object' && props.errors
                ? (props.errors as Record<string, string>)
                : null) ??
            (obj && typeof obj.errors === 'object' && obj.errors ? (obj.errors as Record<string, string>) : null);
        if (fieldErrors && Object.keys(fieldErrors).length > 0) {
            return formatValidationErrorSummary(fieldErrors);
        }
        if (rawMsg.trim() && !['Conflict', 'Unprocessable Entity', 'Unprocessable Content'].includes(rawMsg.trim())) {
            return translateValidationMessage(rawMsg.trim());
        }
        return status === 409
            ? 'Status data sudah berubah. Periksa kembali data terbaru.'
            : 'Periksa kembali isian formulir.';
    }
    return 'Server belum mengonfirmasi perubahan. Periksa data sebelum mencoba lagi.';
}

if (typeof document !== 'undefined') {
    // Treat a wrapped Error page as a failure before Inertia replaces the current form.
    http.onResponse((response) => {
        const isInertia = Boolean(response.headers['x-inertia'] ?? response.headers['X-Inertia']);
        if (!isInertia) return response;
        try {
            const page = typeof response.data === 'string' ? JSON.parse(response.data) : response.data;
            if (!page || page.component !== 'Error') return response;

            const status = page.props?.error?.status;
            return { ...response, status: Number.isInteger(status) && status >= 400 ? status : 500 };
        } catch {
            return response;
        }
    });

    router.on('start', (event) => {
        // Inertia 3 emits the active request here, though the event type only exposes PendingVisit.
        const visit = event.detail.visit as ActiveVisit;
        if (visit.method === 'get') return;

        const { onError, onHttpException, onNetworkError, onSuccess } = visit;
        visit.onError = (errors) => {
            const translated: Record<string, string> = {};
            for (const [key, val] of Object.entries(errors)) {
                translated[key] = typeof val === 'string' ? translateValidationMessage(val) : String(val);
            }
            return onError(translated);
        };
        visit.onHttpException = (response) => {
            if (onHttpException(response) !== false) {
                toast.error('Permintaan gagal', submissionError(response));
            }
            // An Inertia error page without props.errors would otherwise run onSuccess.
            return false;
        };
        visit.onNetworkError = (error) => {
            if (onNetworkError(error) !== false) {
                toast.error('Koneksi terputus', 'Periksa data sebelum mengirim ulang.');
            }
            return false;
        };
        visit.onSuccess = (page) => {
            if (page.component === 'Error') {
                const err = page.props?.error as { status?: number; message?: string } | undefined;
                const status = typeof err?.status === 'number' ? err.status : 500;
                toast.error('Permintaan gagal', submissionError({ status, data: { props: page.props } }));
                return;
            }
            if (page.component === 'auth/Login' && visit.url.pathname !== '/logout') {
                toast.error('Sesi berakhir. Silakan masuk kembali.');
                return;
            }
            return onSuccess(page);
        };
    });
}

if (typeof window !== 'undefined') {
    window.addEventListener('vite:preloadError', () => {
        window.location.reload();
    });
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#0F766E',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
