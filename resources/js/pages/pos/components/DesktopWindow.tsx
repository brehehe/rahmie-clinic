import { type ReactNode, useRef, useState } from 'react';

interface DesktopWindowProps {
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
    const [pos, setPos] = useState(initialOffset);
    const dragRef = useRef<{ startX: number; startY: number; origX: number; origY: number } | null>(null);

    const handlePointerDown = (e: React.PointerEvent<HTMLElement>) => {
        onFocus();
        if (isMaximized) return;
        if ((e.target as HTMLElement).closest('button')) return;

        dragRef.current = {
            startX: e.clientX,
            startY: e.clientY,
            origX: pos.x,
            origY: pos.y,
        };
        (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    };

    const handlePointerMove = (e: React.PointerEvent<HTMLElement>) => {
        if (!dragRef.current || isMaximized) return;
        const dx = e.clientX - dragRef.current.startX;
        const dy = e.clientY - dragRef.current.startY;
        setPos({
            x: Math.max(0, dragRef.current.origX + dx),
            y: Math.max(0, dragRef.current.origY + dy),
        });
    };

    const handlePointerUp = (e: React.PointerEvent<HTMLElement>) => {
        if (dragRef.current) {
            dragRef.current = null;
            try {
                (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
            } catch {
                // ignore
            }
        }
    };

    return (
        <section
            onMouseDown={onFocus}
            style={
                isMaximized
                    ? { zIndex }
                    : {
                          zIndex,
                          left: `${pos.x}px`,
                          top: `${pos.y}px`,
                          width: 'min(1060px, calc(100vw - 64px))',
                          height: 'min(640px, calc(100vh - 88px))',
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
                onDoubleClick={onToggleMaximize}
                onPointerDown={handlePointerDown}
                onPointerMove={handlePointerMove}
                onPointerUp={handlePointerUp}
                style={{
                    background: isActive
                        ? 'linear-gradient(to bottom, #54a8eb 0%, #2a83cb 48%, #1a6eb6 52%, #2c86d2 100%)'
                        : 'linear-gradient(to bottom, #8dbbe0 0%, #6d9fc9 48%, #5b8eb9 52%, #6ca0ca 100%)',
                }}
                className={`flex h-8 shrink-0 select-none items-center justify-between border-b border-[#14558a] px-2.5 text-white ${
                    isMaximized ? 'cursor-default' : 'cursor-move'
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
        </section>
    );
}
