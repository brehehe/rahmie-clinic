import { Head, Link, router, usePage, usePoll } from '@inertiajs/react';
import { useCallback, useEffect, useState } from 'react';
import { Icon } from '@/components/ui/icon';
import type { SharedProps } from '@/types';
import { type QueueCall, useQueueAnnouncements } from './use-queue-announcements';
import './queue-display.css';

interface QueueDisplayRow extends QueueCall {
    doctorName: string | null;
}

interface QueueDisplayProps {
    branchId: string;
    branchName: string;
    nowCalling: QueueDisplayRow[];
    nextWaiting: QueueDisplayRow[];
}

const clinicTime = new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
});

const clinicDate = new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
});

export default function QueueDisplay(props: QueueDisplayProps) {
    return <QueueDisplayBoard key={props.branchId} {...props} />;
}

const queueProps = ['branchId', 'branchName', 'nowCalling', 'nextWaiting'];

function QueueDisplayBoard({ branchId, branchName, nowCalling, nextWaiting }: QueueDisplayProps) {
    const permissions = usePage<SharedProps>().props.auth.permissions;
    const backHref = permissions.includes('visits.view') ? '/registrations' : '/clinical/queue';
    const [clock, setClock] = useState<Date | null>(null);
    const [lastSync, setLastSync] = useState<number | null>(null);
    const [fullscreen, setFullscreen] = useState(false);
    const [fullscreenMessage, setFullscreenMessage] = useState('');
    const [waitingPage, setWaitingPage] = useState(0);
    const waitingPageCount = Math.ceil(nextWaiting.length / 4);
    const markSynced = useCallback(() => setLastSync(Date.now()), []);
    const refresh = useCallback(() => {
        router.reload({
            only: queueProps,
            onSuccess: markSynced,
            onHttpException: () => false,
            onNetworkError: () => false,
        });
    }, [markSynced]);
    const { realtime, soundSupported, soundEnabled, soundMessage, toggleSound } = useQueueAnnouncements(
        branchId,
        nowCalling,
        refresh,
    );

    useEffect(() => {
        if (waitingPageCount < 2) return;
        const timer = window.setInterval(() => setWaitingPage((page) => page + 1), 10_000);
        return () => window.clearInterval(timer);
    }, [waitingPageCount]);

    useEffect(() => {
        const updateClock = () => setClock(new Date());
        const updateFullscreen = () => setFullscreen(Boolean(document.fullscreenElement));

        updateClock();
        updateFullscreen();
        setLastSync(Date.now());
        const clockTimer = window.setInterval(updateClock, 1000);
        document.addEventListener('fullscreenchange', updateFullscreen);
        return () => {
            window.clearInterval(clockTimer);
            document.removeEventListener('fullscreenchange', updateFullscreen);
        };
    }, []);

    usePoll(
        5000,
        {
            only: queueProps,
            onSuccess: markSynced,
            onHttpException: () => false,
            onNetworkError: () => false,
        },
        { keepAlive: true },
    );

    async function toggleFullscreen() {
        setFullscreenMessage('');
        try {
            if (document.fullscreenElement) {
                await document.exitFullscreen();
            } else {
                await document.documentElement.requestFullscreen();
            }
        } catch {
            setFullscreenMessage('Mode layar penuh tersedia melalui menu browser TV.');
        }
    }

    const primary = nowCalling[0];
    const otherCalls = nowCalling.slice(1);
    const waitingOffset = (waitingPage % Math.max(1, waitingPageCount)) * 4;
    const waitingRows = nextWaiting.slice(waitingOffset, waitingOffset + 4);
    const delayed = clock !== null && lastSync !== null && clock.getTime() - lastSync > 20_000;

    return (
        <div className="queue-tv" data-fullscreen={fullscreen} data-sound-enabled={soundEnabled}>
            <Head title={`Monitor Antrean TV — ${branchName}`} />

            <header className="queue-tv__header">
                <div className="queue-tv__brand">
                    <span className="queue-tv__mark" aria-hidden="true">
                        R
                    </span>
                    <div>
                        <p className="queue-tv__clinic">Rahmie Clinic</p>
                        <h1 className="queue-tv__branch">{branchName}</h1>
                    </div>
                </div>
                <div className="queue-tv__clock">
                    <div>
                        <time dateTime={clock?.toISOString()}>
                            {clock ? clinicTime.format(clock).replace('.', ':') : '—:—'}
                        </time>
                        <span>WIB</span>
                    </div>
                    {clock && <p>{clinicDate.format(clock)}</p>}
                </div>
            </header>

            <main className="queue-tv__board">
                <section className="queue-tv__calling" aria-labelledby="queue-calling">
                    <h2 id="queue-calling" className="queue-tv__calling-title">
                        <Icon name="bell" size={24} />
                        Sedang dipanggil
                    </h2>

                    <div className="queue-tv__call-area" aria-live="polite" aria-atomic="true">
                        {primary ? (
                            <div key={`${primary.id}-${primary.callTimestamp ?? ''}`} className="queue-tv__call">
                                <p className="queue-tv__number" data-long-code={primary.queueCode.length > 7}>
                                    {primary.queueCode}
                                </p>
                                <p className="queue-tv__instruction">Silakan menuju</p>
                                <p className="queue-tv__destination">{primary.poliName}</p>
                                {primary.doctorName && <p className="queue-tv__doctor">{primary.doctorName}</p>}
                            </div>
                        ) : (
                            <div className="queue-tv__empty-call">
                                <span aria-hidden="true">—</span>
                                <p>Belum ada panggilan</p>
                            </div>
                        )}
                    </div>

                    {otherCalls.length > 0 && (
                        <div className="queue-tv__other">
                            <p>Panggilan lain</p>
                            <ul>
                                {otherCalls.map((call) => (
                                    <li key={call.id}>
                                        <strong>{call.queueCode}</strong>
                                        <span>{call.poliName}</span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <p className="queue-tv__reminder">
                        <Icon name="credit-card" size={26} />
                        <span>Mohon siapkan kartu berobat Anda.</span>
                    </p>
                </section>

                <section className="queue-tv__waiting" aria-labelledby="queue-waiting">
                    <h2 id="queue-waiting">Antrean berikutnya</h2>
                    {nextWaiting.length > 0 ? (
                        <ol className="queue-tv__list">
                            {waitingRows.map((visit) => (
                                <li key={visit.id}>
                                    <strong>{visit.queueCode}</strong>
                                    <span>{visit.poliName}</span>
                                </li>
                            ))}
                        </ol>
                    ) : (
                        <p className="queue-tv__empty-waiting">Belum ada antrean menunggu.</p>
                    )}
                </section>
            </main>

            <footer className="queue-tv__footer">
                <div className="queue-tv__status" role="status" data-delayed={delayed}>
                    <span aria-hidden="true" />
                    <strong>{delayed ? 'Pembaruan tertunda' : 'Terhubung'}</strong>
                    <small>
                        {delayed ? 'Menampilkan data terakhir' : realtime ? 'Realtime aktif' : 'Pembaruan berkala'}
                    </small>
                </div>
                <p className="queue-tv__waiting-notice">Mohon menunggu hingga nomor antrean Anda dipanggil.</p>
                {fullscreenMessage && (
                    <p className="queue-tv__feedback" role="status">
                        {fullscreenMessage}
                    </p>
                )}
                {soundMessage && (
                    <p className="queue-tv__feedback" role="status">
                        {soundMessage}
                    </p>
                )}
                <div className="queue-tv__controls">
                    {!fullscreen && <Link href={backHref}>Kembali</Link>}
                    {soundSupported ? (
                        <button type="button" onClick={toggleSound}>
                            {soundEnabled ? 'Matikan suara' : 'Aktifkan suara'}
                        </button>
                    ) : (
                        <small>Suara tidak didukung browser</small>
                    )}
                    <button type="button" onClick={() => void toggleFullscreen()}>
                        {fullscreen ? 'Keluar layar penuh' : 'Layar penuh'}
                    </button>
                </div>
            </footer>
        </div>
    );
}
