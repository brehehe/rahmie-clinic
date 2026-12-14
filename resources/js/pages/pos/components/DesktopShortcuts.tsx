import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from 'react';
import { Icon, type IconName } from '@/components/ui/icon';
import { cn } from '@/lib/cn';
import type { PosWindowKey } from '../types';

const shortcuts: { key: PosWindowKey; label: string; icon: IconName }[] = [
    { key: 'cashier', label: 'Kasir', icon: 'credit-card' },
    { key: 'daily-report', label: 'Laporan Harian', icon: 'bar-chart' },
    { key: 'shift-list', label: 'Riwayat Shift', icon: 'clipboard-check' },
    { key: 'printer-manager', label: 'Printer', icon: 'file-text' },
    { key: 'master-pos', label: 'Master POS', icon: 'package' },
    { key: 'report-sales', label: 'Laporan Penjualan', icon: 'bar-chart' },
    { key: 'report-recap', label: 'Rekap Penjualan', icon: 'trending-up' },
];

const columns = 2;
const rows = Math.ceil(shortcuts.length / columns);
const iconWidth = 96;
const iconHeight = 92;
const margin = 12;
const storageKey = 'rahmie_pos_shortcut_positions';

interface Position {
    x: number;
    y: number;
}

type Positions = Partial<Record<PosWindowKey, Position>>;
type Drag = Position & { key: PosWindowKey };

const defaultPositions = Object.fromEntries(shortcuts.map(({ key }, index) => [key, slotPosition(index)])) as Positions;

function slotPosition(index: number): Position {
    return { x: margin + Math.floor(index / rows) * (iconWidth + 8), y: margin + (index % rows) * (iconHeight + 6) };
}

function restorePositions(): Positions {
    try {
        const positions = JSON.parse(localStorage.getItem(storageKey) ?? 'null');
        if (positions && typeof positions === 'object') {
            return Object.fromEntries(
                shortcuts.flatMap(({ key }) => {
                    const pos = positions[key];
                    return pos && Number.isFinite(pos.x) && Number.isFinite(pos.y) && pos.x >= 0 && pos.y >= 0
                        ? [[key, { x: pos.x, y: pos.y }]]
                        : [];
                }),
            );
        }
        const slots: unknown = JSON.parse(localStorage.getItem('rahmie_pos_shortcut_slots') ?? 'null');
        if (Array.isArray(slots)) {
            const positions: Positions = {};
            slots.slice(0, rows * columns).forEach((key, index) => {
                if (shortcuts.some((shortcut) => shortcut.key === key) && !positions[key as PosWindowKey]) {
                    positions[key as PosWindowKey] = slotPosition(index);
                }
            });
            return positions;
        }
    } catch {
        // Keep the default layout when browser storage is unavailable.
    }
    return {};
}

function savePositions(positions: Positions) {
    try {
        localStorage.setItem(storageKey, JSON.stringify(positions));
    } catch {
        // Position changes still apply while the desktop is open.
    }
}

export function DesktopShortcuts({ onOpen, resetCount }: { onOpen: (key: PosWindowKey) => void; resetCount: number }) {
    const [positions, setPositions] = useState<Positions>({});
    const [dropTarget, setDropTarget] = useState<PosWindowKey | null>(null);
    const [preview, setPreview] = useState<Drag | null>(null);
    const [announcement, setAnnouncement] = useState('');
    const desktop = useRef<HTMLUListElement>(null);
    const drag = useRef<Drag | null>(null);
    const touchDrag = useRef<{ pointerId: number; x: number; y: number; drag: Drag } | null>(null);
    const ignoreClick = useRef(false);

    useEffect(() => {
        if (resetCount === 0) {
            setPositions(restorePositions());
            return;
        }
        setPositions({});
        // Keep an empty layout in storage so an older custom layout is not restored.
        savePositions({});
        setAnnouncement('Ikon menu POS dikembalikan ke susunan awal.');
    }, [resetCount]);

    function clamp(pos: Position): Position {
        const area = desktop.current;
        if (!area) return pos;
        return {
            x: Math.max(0, Math.min(pos.x, area.clientWidth - iconWidth)),
            y: Math.max(0, Math.min(pos.y, area.clientHeight - iconHeight)),
        };
    }

    function currentPosition(key: PosWindowKey): Position {
        return clamp(positions[key] ?? defaultPositions[key] ?? { x: 0, y: 0 });
    }

    function hoveredIcon(key: PosWindowKey, clientX: number, clientY: number): PosWindowKey | null {
        const icon = document.elementFromPoint(clientX, clientY)?.closest<HTMLElement>('[data-pos-shortcut]');
        const target = icon?.dataset.posShortcut as PosWindowKey | undefined;
        return target && target !== key && desktop.current?.contains(icon ?? null) ? target : null;
    }

    function move(key: PosWindowKey, position: Position, target: PosWindowKey | null = null) {
        const next = { ...positions, [key]: clamp(position) };
        if (target) {
            next[key] = currentPosition(target);
            next[target] = currentPosition(key);
        }
        setPositions(next);
        setAnnouncement(`${shortcuts.find((shortcut) => shortcut.key === key)?.label} dipindahkan.`);
        savePositions(next);
    }

    function pointerPosition(active: Drag, clientX: number, clientY: number): Position {
        const rect = desktop.current?.getBoundingClientRect();
        return clamp({ x: clientX - (rect?.left ?? 0) - active.x, y: clientY - (rect?.top ?? 0) - active.y });
    }

    function startPoint(key: PosWindowKey, element: HTMLElement, clientX: number, clientY: number): Drag {
        const rect = element.getBoundingClientRect();
        return { key, x: clientX - rect.left, y: clientY - rect.top };
    }

    function moveByKeyboard(event: KeyboardEvent, key: PosWindowKey) {
        if (!event.altKey || !['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(event.key)) return;
        event.preventDefault();
        const { x, y } = currentPosition(key);
        const dx = event.key === 'ArrowLeft' ? -24 : event.key === 'ArrowRight' ? 24 : 0;
        const dy = event.key === 'ArrowUp' ? -24 : event.key === 'ArrowDown' ? 24 : 0;
        move(key, { x: x + dx, y: y + dy });
    }

    function endTouch(event: PointerEvent, commit: boolean) {
        const active = touchDrag.current;
        if (!active || event.pointerId !== active.pointerId) return;
        touchDrag.current = null;
        if (commit && preview) move(active.drag.key, preview, dropTarget);
        setPreview(null);
        setDropTarget(null);
    }

    return (
        <nav aria-label="Pintasan POS" className="absolute inset-0 overflow-y-auto">
            <ul
                ref={desktop}
                className="relative h-full"
                style={{ minHeight: rows * (iconHeight + 6) + margin }}
                onDragOver={(event) => {
                    const active = drag.current;
                    if (!active) return;
                    event.preventDefault();
                    event.dataTransfer.dropEffect = 'move';
                    setDropTarget(hoveredIcon(active.key, event.clientX, event.clientY));
                }}
                onDragLeave={(event) => {
                    const next = event.relatedTarget;
                    if (!(next instanceof Node) || !event.currentTarget.contains(next)) setDropTarget(null);
                }}
                onDrop={(event) => {
                    const active = drag.current;
                    if (!active) return;
                    event.preventDefault();
                    move(
                        active.key,
                        pointerPosition(active, event.clientX, event.clientY),
                        hoveredIcon(active.key, event.clientX, event.clientY),
                    );
                    drag.current = null;
                    setDropTarget(null);
                }}
            >
                {shortcuts.map(({ key, label, icon }) => {
                    const isPreview = preview?.key === key;
                    const position = isPreview ? preview : (positions[key] ?? defaultPositions[key] ?? { x: 0, y: 0 });
                    return (
                        <li
                            key={key}
                            data-pos-shortcut={key}
                            className={cn(
                                'absolute rounded',
                                dropTarget === key && 'bg-white/20 ring-1 ring-inset ring-white/70',
                                isPreview && 'pointer-events-none z-10 opacity-80',
                            )}
                            style={{
                                left: `min(${position.x}px, max(0px, calc(100% - ${iconWidth}px)))`,
                                top: `min(${position.y}px, max(0px, calc(100% - ${iconHeight}px)))`,
                                width: iconWidth,
                                height: iconHeight,
                            }}
                        >
                            <button
                                type="button"
                                draggable
                                title="Klik untuk membuka, seret untuk memindahkan"
                                aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown Alt+ArrowLeft Alt+ArrowRight"
                                onClick={(event) => {
                                    if (!ignoreClick.current || event.detail === 0) onOpen(key);
                                    ignoreClick.current = false;
                                }}
                                onDragStart={(event) => {
                                    if (touchDrag.current) {
                                        event.preventDefault();
                                        return;
                                    }
                                    drag.current = startPoint(key, event.currentTarget, event.clientX, event.clientY);
                                    event.dataTransfer.effectAllowed = 'move';
                                    event.dataTransfer.setData('text/plain', label);
                                }}
                                onDragEnd={() => {
                                    drag.current = null;
                                    setDropTarget(null);
                                }}
                                onPointerDown={(event) => {
                                    ignoreClick.current = false;
                                    if (event.pointerType === 'mouse' || event.button !== 0 || touchDrag.current)
                                        return;
                                    event.preventDefault();
                                    touchDrag.current = {
                                        pointerId: event.pointerId,
                                        x: event.clientX,
                                        y: event.clientY,
                                        drag: startPoint(key, event.currentTarget, event.clientX, event.clientY),
                                    };
                                    event.currentTarget.setPointerCapture(event.pointerId);
                                }}
                                onPointerMove={(event) => {
                                    const active = touchDrag.current;
                                    if (!active || active.pointerId !== event.pointerId) return;
                                    if (
                                        !ignoreClick.current &&
                                        Math.hypot(event.clientX - active.x, event.clientY - active.y) < 6
                                    )
                                        return;
                                    ignoreClick.current = true;
                                    setPreview({ key, ...pointerPosition(active.drag, event.clientX, event.clientY) });
                                    setDropTarget(hoveredIcon(key, event.clientX, event.clientY));
                                }}
                                onPointerUp={(event) => endTouch(event, true)}
                                onPointerCancel={(event) => endTouch(event, false)}
                                onLostPointerCapture={(event) => endTouch(event, false)}
                                onKeyDown={(event) => moveByKeyboard(event, key)}
                                className="flex h-full w-full touch-none cursor-grab flex-col items-center gap-1.5 rounded border border-transparent p-2 text-center text-xs leading-tight font-medium text-white hover:border-white/40 hover:bg-white/15 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-white active:cursor-grabbing"
                            >
                                <span
                                    aria-hidden="true"
                                    className="flex size-11 shrink-0 items-center justify-center rounded-md border border-white/35 bg-gradient-to-b from-white/25 to-white/10 shadow-md"
                                >
                                    <Icon name={icon} size={22} />
                                </span>
                                <span className="w-full break-words drop-shadow-[0_1px_2px_rgba(0,0,0,0.85)]">
                                    {label}
                                </span>
                            </button>
                        </li>
                    );
                })}
            </ul>
            <span role="status" className="sr-only">
                {announcement}
            </span>
        </nav>
    );
}
