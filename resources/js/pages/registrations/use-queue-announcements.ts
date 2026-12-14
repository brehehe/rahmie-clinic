import Pusher from 'pusher-js';
import { useCallback, useEffect, useRef, useState } from 'react';

export interface QueueCall {
    id: string;
    queueCode: string;
    poliName: string;
    patientFirstName?: string | null;
    callTimestamp: number | null;
}

interface ReverbQueueCall {
    visit_id: string;
    queue_code: string;
    poli_name: string;
    patient_first_name?: string | null;
    call_timestamp: number;
}

const digits = ['nol', 'satu', 'dua', 'tiga', 'empat', 'lima', 'enam', 'tujuh', 'delapan', 'sembilan'];
const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
const letters = [
    'a',
    'be',
    'ce',
    'de',
    'e',
    'ef',
    'ge',
    'ha',
    'i',
    'je',
    'ka',
    'el',
    'em',
    'en',
    'o',
    'pe',
    'ki',
    'er',
    'es',
    'te',
    'u',
    've',
    'we',
    'eks',
    'ye',
    'zet',
];

function announcement(call: QueueCall) {
    const parts = /^([A-Z]+)?[-\s]*(\d+)$/i.exec(call.queueCode.trim());
    let queueNumber = call.queueCode;
    if (parts) {
        const [, prefix = '', number] = parts;
        const spokenPrefix = Array.from(prefix.toUpperCase(), (letter) => letters[alphabet.indexOf(letter)]).join(' ');
        const spokenNumber = Array.from(number, (digit) => digits[Number(digit)]).join(' ');
        queueNumber = [spokenPrefix, spokenNumber].filter(Boolean).join(', ');
    }
    const name = call.patientFirstName?.trim();
    return name
        ? `Nomor antrean ${queueNumber}. ${name}, silakan ke ${call.poliName}.`
        : `Nomor antrean ${queueNumber}. Silakan ke ${call.poliName}.`;
}

export function useQueueAnnouncements(branchId: string, calls: QueueCall[], refresh: () => void) {
    const [soundSupported, setSoundSupported] = useState(true);
    const [soundEnabled, setSoundEnabled] = useState(false);
    const [soundMessage, setSoundMessage] = useState('');
    const [realtime, setRealtime] = useState(false);
    const soundActive = useRef(false);
    const initialCall = useRef(Math.max(0, ...calls.map((call) => call.callTimestamp ?? 0)));
    const latestCallByVisit = useRef(new Map<string, number>());

    useEffect(() => {
        setSoundSupported('speechSynthesis' in window && 'SpeechSynthesisUtterance' in window);
        return () => {
            if (soundActive.current) window.speechSynthesis.cancel();
        };
    }, []);

    const speak = useCallback((message: string) => {
        const synthesis = window.speechSynthesis;
        const utterance = new SpeechSynthesisUtterance(message);
        utterance.lang = 'id-ID';
        utterance.rate = 0.96;
        const voices = synthesis.getVoices().filter(({ lang }) => /^id(?:-|_|$)/i.test(lang));
        const voice =
            voices.find(({ name }) => /natural|enhanced|premium|neural/i.test(name)) ??
            voices.find(({ localService }) => localService) ??
            voices[0];
        if (voice) utterance.voice = voice;
        utterance.onerror = ({ error }) => {
            if (error === 'canceled' || error === 'interrupted') return;
            soundActive.current = false;
            setSoundEnabled(false);
            setSoundMessage('Suara tidak dapat diputar. Periksa pengaturan suara browser, lalu aktifkan kembali.');
            synthesis.cancel();
        };
        synthesis.speak(utterance);
    }, []);

    const receiveCall = useCallback(
        (call: QueueCall) => {
            const timestamp = call.callTimestamp;
            if (
                timestamp === null ||
                timestamp <= initialCall.current ||
                timestamp <= (latestCallByVisit.current.get(call.id) ?? 0)
            )
                return;

            latestCallByVisit.current.set(call.id, timestamp);
            if (soundActive.current) speak(announcement(call));
        },
        [speak],
    );

    useEffect(() => {
        for (const call of [...calls].reverse()) receiveCall(call);
    }, [calls, receiveCall]);

    useEffect(() => {
        const key = import.meta.env.VITE_REVERB_APP_KEY;
        if (!key) return;

        const port = Number(import.meta.env.VITE_REVERB_PORT || 8080);
        const client = new Pusher(key, {
            cluster: '',
            wsHost: import.meta.env.VITE_REVERB_HOST || window.location.hostname,
            wsPort: port,
            wssPort: port,
            forceTLS: import.meta.env.VITE_REVERB_SCHEME
                ? import.meta.env.VITE_REVERB_SCHEME === 'https'
                : window.location.protocol === 'https:',
            enabledTransports: ['ws', 'wss'],
            disableStats: true,
            channelAuthorization: {
                endpoint: '/broadcasting/auth',
                transport: 'ajax',
                headersProvider: () => {
                    const token = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/)?.[1] ?? '';
                    return { 'X-XSRF-TOKEN': decodeURIComponent(token) };
                },
            },
        });

        const channel = client.subscribe(`private-branches.${branchId}.queue-display`);
        const subscribed = () => {
            setRealtime(true);
            refresh();
        };
        const disconnected = () => setRealtime(false);
        const called = (event: ReverbQueueCall) => {
            receiveCall({
                id: event.visit_id,
                queueCode: event.queue_code,
                poliName: event.poli_name,
                patientFirstName: event.patient_first_name,
                callTimestamp: event.call_timestamp,
            });
            refresh();
        };

        client.connection.bind('disconnected', disconnected);
        client.connection.bind('unavailable', disconnected);
        client.connection.bind('connecting', disconnected);
        channel.bind('pusher:subscription_succeeded', subscribed);
        channel.bind('pusher:subscription_error', disconnected);
        channel.bind('queue.patient.called', called);

        return () => {
            channel.unbind_all();
            client.connection.unbind('disconnected', disconnected);
            client.connection.unbind('unavailable', disconnected);
            client.connection.unbind('connecting', disconnected);
            client.unsubscribe(channel.name);
            client.disconnect();
        };
    }, [branchId, receiveCall, refresh]);

    function toggleSound() {
        setSoundMessage('');
        soundActive.current = !soundActive.current;
        setSoundEnabled(soundActive.current);
        if (soundActive.current) {
            speak('Suara antrean aktif.');
        } else {
            window.speechSynthesis.cancel();
        }
    }

    return { realtime, soundSupported, soundEnabled, soundMessage, toggleSound };
}
