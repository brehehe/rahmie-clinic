import { type KeyboardEvent, type PointerEvent, type ReactNode, useEffect, useRef, useState } from 'react';

interface WindowBounds {
    x: number;
    y: number;
    width: number;
    height: number;
}

type WindowGesture = 'move' | 'width' | 'height' | 'resize';

const arrowSteps: Record<string, [number, number]> = {
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
    ArrowUp: [0, -1],
    ArrowDown: [0, 1],
};

interface DesktopWindowProps {
    windowId: string;
    title: string;
    isActive: boolean;
    isMaximized: boolean;
    zIndex: number;
    initialOffset?: { x: number; y: number };
    onFocus: () => void;
    onMinimize: () => void;
    onToggleMaximize: () => void;
    onClose: () => void;
    children: ReactNode;
}

export function DesktopWindow({
    windowId,
    title,
    isActive,
    isMaximized,
    zIndex,
    initialOffset = { x: 48, y: 24 },
    onFocus,
    onMinimize,
    onToggleMaximize,
    onClose,
    children,
}: DesktopWindowProps) {
    const [bounds, setBounds] = useState<WindowBounds>({ ...initialOffset, width: 1060, height: 640 });
    const windowRef = useRef<HTMLElement>(null);
    const dragRef = useRef<{
        pointerId: number;
        startX: number;
        startY: number;
        start: WindowBounds;
        latest: WindowBounds;
        gesture: WindowGesture;
    } | null>(null);
    const storageKey = `rahmie_pos_window_${windowId}`;

    useEffect(() => {
        try {
            const saved = JSON.parse(localStorage.getItem(storageKey) ?? 'null');
            if (
                saved &&
                [saved.x, saved.y, saved.width, saved.height].every(Number.isFinite) &&
                saved.x >= 0 &&
                saved.y >= 0 &&
                saved.width > 0 &&
                saved.height > 0
            ) {
                setBounds(saved);
            }
        } catch {
            // Keep the default layout if browser storage is unavailable.
        }
    }, [storageKey]);

    function saveBounds(next: WindowBounds) {
        try {
            localStorage.setItem(storageKey, JSON.stringify(next));
        } catch {
            // The layout still applies for the current session.
        }
    }

    function currentBounds(): WindowBounds | null {
        const element = windowRef.current;
        return (
            element && {
                x: element.offsetLeft,
                y: element.offsetTop,
                width: element.offsetWidth,
                height: element.offsetHeight,
            }
        );
    }

    function changeBounds(start: WindowBounds, dx: number, dy: number, gesture: WindowGesture): WindowBounds {
        const desktop = windowRef.current?.parentElement;
        if (!desktop) return start;
        const maxWidth = desktop.clientWidth - start.x;
        const maxHeight = desktop.clientHeight - start.y;
        if (gesture === 'move') {
            return {
                ...start,
                x: Math.max(0, Math.min(start.x + dx, desktop.clientWidth - start.width)),
                y: Math.max(0, Math.min(start.y + dy, desktop.clientHeight - start.height)),
            };
        }
        return {
            ...start,
            width:
                gesture === 'height'
                    ? start.width
                    : Math.min(maxWidth, Math.max(Math.min(360, maxWidth), start.width + dx)),
            height:
                gesture === 'width'
                    ? start.height
                    : Math.min(maxHeight, Math.max(Math.min(240, maxHeight), start.height + dy)),
        };
    }

    function startGesture(e: PointerEvent<HTMLElement>, gesture: WindowGesture) {
        if (isMaximized || e.button !== 0 || dragRef.current) return;
        if (gesture === 'move' && (e.target as HTMLElement).closest('button')) return;
        const start = currentBounds();
        if (!start) return;
        onFocus();
        dragRef.current = {
            pointerId: e.pointerId,
            startX: e.clientX,
            startY: e.clientY,
            start,
            latest: start,
            gesture,
        };
        e.currentTarget.setPointerCapture(e.pointerId);
    }

    function moveGesture(e: PointerEvent<HTMLElement>) {
        const drag = dragRef.current;
        if (!drag || drag.pointerId !== e.pointerId || isMaximized) return;
        drag.latest = changeBounds(drag.start, e.clientX - drag.startX, e.clientY - drag.startY, drag.gesture);
        setBounds(drag.latest);
    }

    function finishGesture(e: PointerEvent<HTMLElement>) {
        const drag = dragRef.current;
        if (!drag || drag.pointerId !== e.pointerId) return;
        dragRef.current = null;
        if (drag.latest !== drag.start) saveBounds(drag.latest);
    }

    function handleArrows(e: KeyboardEvent<HTMLElement>, gesture: WindowGesture) {
        if (isMaximized || e.target !== e.currentTarget) return;
        const step = arrowSteps[e.key];
        const start = currentBounds();
        if (!step || !start) return;
        e.preventDefault();
        const next = changeBounds(start, step[0] * 16, step[1] * 16, gesture);
        setBounds(next);
        saveBounds(next);
    }

    return (
        <section
            ref={windowRef}
            onMouseDown={onFocus}
            onPointerMove={moveGesture}
            onPointerUp={finishGesture}
            onPointerCancel={finishGesture}
            onLostPointerCapture={finishGesture}
            style={
                isMaximized
                    ? { zIndex }
                    : {
                          zIndex,
                          left: `min(${bounds.x}px, max(0px, calc(100% - ${bounds.width}px)))`,
                          top: `min(${bounds.y}px, max(0px, calc(100% - ${bounds.height}px)))`,
                          width: `min(${bounds.width}px, 100%)`,
                          height: `min(${bounds.height}px, 100%)`,
                      }
            }
            className={`absolute flex flex-col overflow-hidden rounded-t-[6px] rounded-b-[4px] border bg-white ring-1 ring-inset ring-white/70 ${
                isActive
                    ? 'border-[#145c96] shadow-[0_12px_36px_rgba(0,0,0,0.42)]'
                    : 'border-[#5a8ab3] shadow-[0_6px_18px_rgba(0,0,0,0.25)]'
            } ${isMaximized ? 'inset-1' : ''}`}
        >
            {/* Classic Windows / ExtJS Aero Blue Title Bar */}
            <header
                tabIndex={isMaximized ? undefined : 0}
                title={isMaximized ? undefined : 'Geser bilah judul untuk memindahkan jendela'}
                onDoubleClick={(event) => {
                    if (!(event.target as HTMLElement).closest('button')) onToggleMaximize();
                }}
                onPointerDown={(event) => startGesture(event, 'move')}
                onKeyDown={(event) => handleArrows(event, 'move')}
                style={{
                    background: isActive
                        ? 'linear-gradient(to bottom, #54a8eb 0%, #2a83cb 48%, #1a6eb6 52%, #2c86d2 100%)'
                        : 'linear-gradient(to bottom, #8dbbe0 0%, #6d9fc9 48%, #5b8eb9 52%, #6ca0ca 100%)',
                }}
                className={`flex h-8 shrink-0 select-none items-center justify-between border-b border-[#14558a] px-2.5 text-white focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-white ${
                    isMaximized ? 'cursor-default' : 'touch-none cursor-move'
                }`}
            >
                <div className="flex items-center gap-2 truncate">
                    <span className="inline-block h-3.5 w-3.5 rounded-[2px] border border-white/80 bg-gradient-to-b from-white/50 to-white/15 shadow-xs" />
                    <h2 className="truncate text-xs font-bold tracking-wide drop-shadow-[0_1px_1px_rgba(0,0,0,0.4)]">
                        {title}
                    </h2>
                </div>

                <div className="flex items-center gap-1">
                    <button
                        type="button"
                        title="Minimize"
                        onClick={(e) => {
                            e.stopPropagation();
                            onMinimize();
                        }}
                        className="flex h-5 w-6 items-center justify-center rounded-[3px] border border-white/35 bg-white/15 text-[11px] font-bold shadow-xs hover:bg-white/30"
                    >
                        −
                    </button>
                    <button
                        type="button"
                        title={isMaximized ? 'Restore' : 'Maximize'}
                        onClick={(e) => {
                            e.stopPropagation();
                            onToggleMaximize();
                        }}
                        className="flex h-5 w-6 items-center justify-center rounded-[3px] border border-white/35 bg-white/15 text-[10px] font-bold shadow-xs hover:bg-white/30"
                    >
                        {isMaximized ? '❐' : '□'}
                    </button>
                    <button
                        type="button"
                        title="Close"
                        onClick={(e) => {
                            e.stopPropagation();
                            onClose();
                        }}
                        className="flex h-5 w-7 items-center justify-center rounded-[3px] border border-white/35 bg-gradient-to-b from-[#e86b5c] to-[#c43a2b] text-xs font-bold shadow-xs hover:from-[#f27c6e] hover:to-[#d94434]"
                    >
                        ×
                    </button>
                </div>
            </header>

            <div className="flex flex-1 flex-col overflow-hidden border-t border-white/60 bg-[#f8fafc]">{children}</div>
            {!isMaximized && (
                <>
                    <div
                        aria-hidden="true"
                        className="absolute top-8 right-0 bottom-4 z-10 w-1.5 touch-none cursor-ew-resize"
                        onPointerDown={(event) => startGesture(event, 'width')}
                    />
                    <div
                        aria-hidden="true"
                        className="absolute right-4 bottom-0 left-0 z-10 h-1.5 touch-none cursor-ns-resize"
                        onPointerDown={(event) => startGesture(event, 'height')}
                    />
                    <button
                        type="button"
                        aria-label="Ubah ukuran jendela dengan tombol panah"
                        title="Seret untuk mengubah ukuran jendela"
                        className="absolute right-0 bottom-0 z-10 flex size-4 touch-none cursor-nwse-resize items-end justify-end p-0.5 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600"
                        onPointerDown={(event) => startGesture(event, 'resize')}
                        onKeyDown={(event) => handleArrows(event, 'resize')}
                    >
                        <span aria-hidden="true" className="size-2 border-r-2 border-b-2 border-slate-500" />
                    </button>
                </>
            )}
        </section>
    );
}
