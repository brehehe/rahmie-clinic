import { useCallback, useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';

export function ClinicalCameraModal({
    open,
    onClose,
    onCapture,
}: {
    open: boolean;
    onClose: () => void;
    onCapture: (dataUrl: string) => void;
}) {
    const videoRef = useRef<HTMLVideoElement>(null);
    const streamRef = useRef<MediaStream | null>(null);
    const [facingMode, setFacingMode] = useState<'environment' | 'user'>('environment');
    const [error, setError] = useState<string | null>(null);
    const [ready, setReady] = useState(false);

    const stopStream = useCallback(() => {
        if (streamRef.current) {
            for (const track of streamRef.current.getTracks()) {
                track.stop();
            }
            streamRef.current = null;
        }
        setReady(false);
    }, []);

    useEffect(() => {
        if (!open) {
            stopStream();
            return;
        }

        let cancelled = false;
        setError(null);
        setReady(false);

        if (!navigator.mediaDevices?.getUserMedia) {
            setError('Browser atau perangkat ini tidak mendukung akses kamera langsung.');
            return;
        }

        navigator.mediaDevices
            .getUserMedia({
                video: { facingMode, width: { ideal: 1280 }, height: { ideal: 960 } },
                audio: false,
            })
            .then((stream) => {
                if (cancelled) {
                    for (const t of stream.getTracks()) t.stop();
                    return;
                }
                streamRef.current = stream;
                if (videoRef.current) {
                    videoRef.current.srcObject = stream;
                    videoRef.current.play().catch(() => {});
                }
                setReady(true);
            })
            .catch(() => {
                if (!cancelled) {
                    setError('Tidak dapat mengakses kamera. Pastikan izin kamera di browser sudah diizinkan.');
                }
            });

        return () => {
            cancelled = true;
            stopStream();
        };
    }, [open, facingMode, stopStream]);

    if (!open) return null;

    const handleTakePhoto = () => {
        const video = videoRef.current;
        if (!video || !video.videoWidth || !video.videoHeight) return;
        const maxDim = 1400;
        const scale = Math.min(1, maxDim / Math.max(video.videoWidth, video.videoHeight));
        const w = Math.max(1, Math.round(video.videoWidth * scale));
        const h = Math.max(1, Math.round(video.videoHeight * scale));
        const canvas = document.createElement('canvas');
        canvas.width = w;
        canvas.height = h;
        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        ctx.drawImage(video, 0, 0, w, h);
        const dataUrl = canvas.toDataURL('image/jpeg', 0.85);
        stopStream();
        onCapture(dataUrl);
        onClose();
    };

    return (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4">
            <div className="w-full max-w-xl overflow-hidden rounded-2xl bg-white shadow-2xl">
                <div className="flex items-center justify-between border-b border-slate-200 px-4 py-3">
                    <div>
                        <h3 className="text-sm font-semibold text-slate-900">Kamera Klinis Langsung</h3>
                        <p className="text-xs text-slate-500">
                            Arahkan kamera ke area perawatan pasien lalu ambil foto
                        </p>
                    </div>
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() => {
                            stopStream();
                            onClose();
                        }}
                    >
                        Tutup
                    </Button>
                </div>

                <div className="relative flex min-h-72 items-center justify-center bg-slate-950">
                    {error ? (
                        <div className="p-6 text-center text-xs text-rose-300">{error}</div>
                    ) : (
                        <video
                            ref={videoRef}
                            autoPlay
                            playsInline
                            muted
                            className="max-h-[60vh] w-full object-contain"
                        />
                    )}
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 bg-slate-50 px-4 py-3">
                    <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        onClick={() => setFacingMode((prev) => (prev === 'environment' ? 'user' : 'environment'))}
                    >
                        Ganti Kamera ({facingMode === 'environment' ? 'Belakang' : 'Depan'})
                    </Button>
                    <Button
                        type="button"
                        variant="primary"
                        disabled={!ready || Boolean(error)}
                        onClick={handleTakePhoto}
                    >
                        Ambil Foto
                    </Button>
                </div>
            </div>
        </div>
    );
}
