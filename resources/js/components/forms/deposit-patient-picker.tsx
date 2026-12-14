import { useEffect, useState } from 'react';
import { SelectSearch } from './select-search';

interface DepositPatient {
    id: string;
    name: string;
    patientCode: string | null;
}

export function DepositPatientPicker({
    patients,
    value,
    onChange,
}: {
    patients: DepositPatient[];
    value: string;
    onChange: (id: string) => void;
}) {
    const [search, setSearch] = useState('');
    const [result, setResult] = useState<{ search: string; patients: DepositPatient[]; failed?: boolean } | null>(null);
    const [picked, setPicked] = useState<DepositPatient | undefined>();
    const query = search.trim();

    useEffect(() => {
        if (query.length < 2) return;
        const controller = new AbortController();
        const timer = window.setTimeout(async () => {
            try {
                const response = await fetch(`/finance/deposits/patients?${new URLSearchParams({ search: query })}`, {
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                });
                if (!response.ok) throw new Error('Pencarian pasien gagal');
                const patients: DepositPatient[] = await response.json();
                if (!controller.signal.aborted) setResult({ search: query, patients });
            } catch {
                if (!controller.signal.aborted) setResult({ search: query, patients: [], failed: true });
            }
        }, 250);
        return () => {
            window.clearTimeout(timer);
            controller.abort();
        };
    }, [query]);

    const current = result?.search === query ? result : null;
    const matches =
        query.length >= 2
            ? (current?.patients ?? [])
            : patients.filter((patient) =>
                  `${patient.name} ${patient.patientCode ?? ''}`.toLowerCase().includes(query.toLowerCase()),
              );
    const options = [...matches];
    if (!query && picked?.id === value && !options.some((patient) => patient.id === value)) options.unshift(picked);
    const selected = picked?.id === value ? picked : patients.find((patient) => patient.id === value);

    return (
        <SelectSearch
            label="Pasien"
            value={value}
            onChange={(id) => {
                setPicked(options.find((patient) => patient.id === id));
                onChange(id);
            }}
            options={options.map((patient) => ({
                value: patient.id,
                label: patient.patientCode ? `${patient.name} (${patient.patientCode})` : patient.name,
            }))}
            placeholder={selected?.name ?? 'Pilih pasien terdaftar...'}
            searchPlaceholder="Ketik nama pasien atau nomor RM"
            onSearchChange={setSearch}
            emptyResultsLabel={
                current?.failed
                    ? 'Pencarian gagal. Coba ubah kata kunci.'
                    : query.length >= 2 && !current
                      ? 'Mencari pasien...'
                      : undefined
            }
        />
    );
}
