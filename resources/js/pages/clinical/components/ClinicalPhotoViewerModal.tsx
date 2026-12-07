import { type MouseEvent, type WheelEvent, useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';

export interface ViewerPhoto {
    id: string;
    photoType: string;
    bodyArea: string | null;
    imageUrl: string;
    caption: string | null;
}

export function ClinicalPhotoViewerModal({
    photos,
    initialIndex,
    onClose,
}: {
    photos: ViewerPhoto[];
    initialIndex: number | null;
    onClose: () => void;
}) {
    const [index, setIndex] = useState(initialIndex ?? 0);
    const [zoom, setZoom] = useState(1);
    const [mode, setMode] = useState<'auto' | 'drag'>('auto');
    const [hovering, setHovering] = useState(false);
    const [origin, setOrigin] = useState<{ x: number; y: number }>({ x: 50, y: 50 });
    const [pan, setPan] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
    const [dragging, setDragging] = useState(false);
    const dragStartRef = useRef<{ x: number; y: number; panX: number; panY: number }>({
        x: 0,
        y: 0,
        panX: 0,
        panY: 0,
    });
    const stageRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (initialIndex !== null) {
            setIndex(initialIndex);
            setZoom(1);
            setPan({ x: 0, y: 0 });
            setOrigin({ x: 50, y: 50 });
            setMode('auto');
        }
    }, [initialIndex]);

    useEffect(() => {
        if (initialIndex === null) return;
        const onKeyDown = (e: KeyboardEvent) => {
            if (e.key === 'Escape') onClose();
            if (e.key === 'ArrowRight' && photos.length > 1) {
                setIndex((i) => (i + 1) % photos.length);
                setPan({ x: 0, y: 0 });
            }
            if (e.key === 'ArrowLeft' && photos.length > 1) {
                setIndex((i) => (i - 1 + photos.length) % photos.length);
                setPan({ x: 0, y: 0 });
            }
        };
        document.addEventListener('keydown', onKeyDown);
        return () => document.removeEventListener('keydown', onKeyDown);
    }, [initialIndex, photos.length, onClose]);

    if (initialIndex === null || photos.length === 0) return null;
    const current = photos[index] ?? photos[0];
    if (!current) return null;

    const effectiveZoom = mode === 'auto' && hovering ? Math.max(zoom, 2.2) : zoom;

    const handleMouseMove = (e: MouseEvent<HTMLDivElement>) => {
        if (mode === 'auto' && stageRef.current) {
            const rect = stageRef.current.getBoundingClientRect();
            const x = Math.min(100, Math.max(0, ((e.clientX - rect.left) / rect.width) * 100));
            const y = Math.min(100, Math.max(0, ((e.clientY - rect.top) / rect.height) * 100));
            setOrigin({ x, y });
            return;
        }
        if (mode === 'drag' && dragging) {
            const dx = e.clientX - dragStartRef.current.x;
            const dy = e.clientY - dragStartRef.current.y;
            setPan({
                x: dragStartRef.current.panX + dx,
                y: dragStartRef.current.panY + dy,
            });
        }
    };

    const handleMouseDown = (e: MouseEvent<HTMLDivElement>) => {
        if (mode !== 'drag') return;
        e.preventDefault();
        setDragging(true);
        dragStartRef.current = {
            x: e.clientX,
            y: e.clientY,
            panX: pan.x,
            panY: pan.y,
        };
    };

    const handleWheel = (e: WheelEvent<HTMLDivElement>) => {
        e.preventDefault();
        const delta = e.deltaY < 0 ? 0.35 : -0.35;
        setZoom((prev) => Math.min(4, Math.max(1, Number((prev + delta).toFixed(2)))));
    };

    const resetView = () => {
        setZoom(1);
        setPan({ x: 0, y: 0 });
        setOrigin({ x: 50, y: 50 });
    };

    return (
        <div onClick={onClose} className="fixed inset-0 z-50 flex items-center justify-center bg-black/85 p-3 sm:p-6">
            <div
                onClick={(e) => e.stopPropagation()}
                className="flex max-h-[92vh] w-full max-w-5xl flex-col overflow-hidden rounded-2xl bg-slate-900 text-white shadow-2xl"
            >
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 px-4 py-3">
                    <div className="flex flex-wrap items-center gap-2 text-xs">
                        <span className="rounded bg-teal-600 px-2 py-0.5 font-semibold uppercase">
                            {current.photoType}
                        </span>
                        <span className="font-medium text-slate-200">{current.bodyArea || 'Area Klinis'}</span>
                        {current.caption && <span className="text-slate-400">· {current.caption}</span>}
                        {photos.length > 1 && (
                            <span className="text-slate-400">
                                ({index + 1} / {photos.length})
                            </span>
                        )}
                    </div>

                    <div className="flex flex-wrap items-center gap-1.5">
                        <div className="inline-flex rounded-lg border border-slate-700 bg-slate-800 p-0.5 text-xs">
                            <button
                                type="button"
                                onClick={() => {
                                    setMode('auto');
                                    setPan({ x: 0, y: 0 });
                                }}
                                className={`rounded-md px-2.5 py-1 font-medium transition ${
                                    mode === 'auto' ? 'bg-teal-600 text-white' : 'text-slate-300 hover:text-white'
                                }`}
                            >
                                Auto-Zoom Kursor
                            </button>
                            <button
                                type="button"
                                onClick={() => {
                                    setMode('drag');
                                    if (zoom < 1.8) setZoom(2);
                                }}
                                className={`rounded-md px-2.5 py-1 font-medium transition ${
                                    mode === 'drag' ? 'bg-teal-600 text-white' : 'text-slate-300 hover:text-white'
                                }`}
                            >
                                Drag &amp; Geser
                            </button>
                        </div>

                        <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={() => setZoom((z) => Math.max(1, Number((z - 0.5).toFixed(2))))}
                            className="border-slate-700 bg-slate-800 text-white hover:bg-slate-700"
                        >
                            −
                        </Button>
                        <span className="min-w-12 text-center text-xs font-mono text-slate-200">
                            {Math.round(effectiveZoom * 100)}%
                        </span>
                        <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={() => setZoom((z) => Math.min(4, Number((z + 0.5).toFixed(2))))}
                            className="border-slate-700 bg-slate-800 text-white hover:bg-slate-700"
                        >
                            +
                        </Button>
                        <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={resetView}
                            className="border-slate-700 bg-slate-800 text-white hover:bg-slate-700"
                        >
                            Reset
                        </Button>
                        <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            onClick={onClose}
                            className="border-slate-700 bg-slate-800 text-white hover:bg-slate-700"
                        >
                            Tutup
                        </Button>
                    </div>
                </div>

                <div
                    ref={stageRef}
                    onMouseEnter={() => setHovering(true)}
                    onMouseLeave={() => {
                        setHovering(false);
                        setDragging(false);
                    }}
                    onMouseMove={handleMouseMove}
                    onMouseDown={handleMouseDown}
                    onMouseUp={() => setDragging(false)}
                    onWheel={handleWheel}
                    className={`relative flex h-[68vh] w-full select-none items-center justify-center overflow-hidden bg-black ${
                        mode === 'auto' ? 'cursor-zoom-in' : dragging ? 'cursor-grabbing' : 'cursor-grab'
                    }`}
                >
                    <img
                        src={current.imageUrl}
                        alt={current.caption || current.photoType}
                        draggable={false}
                        style={{
                            transformOrigin: mode === 'auto' ? `${origin.x}% ${origin.y}%` : 'center center',
                            transform:
                                mode === 'auto'
                                    ? `scale(${effectiveZoom})`
                                    : `translate(${pan.x}px, ${pan.y}px) scale(${effectiveZoom})`,
                        }}
                        className={`max-h-full max-w-full object-contain ${
                            dragging ? '' : 'transition-transform duration-200 ease-out'
                        }`}
                    />

                    {photos.length > 1 && (
                        <>
                            <button
                                type="button"
                                aria-label="Foto sebelumnya"
                                onClick={() => {
                                    setIndex((i) => (i - 1 + photos.length) % photos.length);
                                    resetView();
                                }}
                                className="absolute left-3 top-1/2 flex h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full bg-black/60 text-lg text-white hover:bg-black/85"
                            >
                                ‹
                            </button>
                            <button
                                type="button"
                                aria-label="Foto berikutnya"
                                onClick={() => {
                                    setIndex((i) => (i + 1) % photos.length);
                                    resetView();
                                }}
                                className="absolute right-3 top-1/2 flex h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full bg-black/60 text-lg text-white hover:bg-black/85"
                            >
                                ›
                            </button>
                        </>
                    )}
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-800 bg-slate-900 px-4 py-2 text-[11px] text-slate-400">
                    <span>
                        {mode === 'auto'
                            ? 'Arahkan & geser kursor di atas foto untuk zoom otomatis pada area kursor · Scroll mouse untuk atur level zoom'
                            : 'Klik & tahan lalu geser (drag) foto ke kanan/kiri/atas/bawah · Scroll mouse untuk zoom in/out'}
                    </span>
                    <span>ESC untuk menutup</span>
                </div>
            </div>
        </div>
    );
}
