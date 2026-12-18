const FIELD_LABELS: Record<string, string> = {
    name: 'Nama',
    code: 'Kode',
    sku: 'SKU',
    email: 'Email',
    phone: 'Telepon',
    nik: 'No. KTP (NIK)',
    address: 'Alamat',
    birth_date: 'Tanggal Lahir',
    gender: 'Jenis Kelamin',
    sell_price: 'Harga Jual',
    purchase_price: 'Harga Beli',
    base_price: 'Tarif',
    amount: 'Nominal',
    qty: 'Jumlah',
    title: 'Judul',
    recorded_on: 'Tanggal',
    scheduled_at: 'Jadwal',
    start_at: 'Tanggal Mulai',
    end_at: 'Tanggal Selesai',
    variance_reason: 'Alasan Selisih',
    reference_no: 'Nomor Referensi',
    password: 'Kata Sandi',
    username: 'Username',
    branch_id: 'Cabang',
    warehouse_id: 'Gudang',
    supplier_id: 'Supplier',
    patient_id: 'Pasien',
    consultant_id: 'Dokter/Konsultan',
};

function labelFor(raw: string): string {
    const key = raw.trim().toLowerCase().replace(/\s+/g, '_');
    return FIELD_LABELS[key] ?? raw;
}

/**
 * Translates default English `laravel-rust` `Valid<T>` validation messages to Indonesian.
 */
export function translateValidationMessage(message: string): string {
    const trimmed = message.trim();
    if (!trimmed) return trimmed;

    let match = trimmed.match(/^The (.+?) field is required\.$/i);
    if (match) return `${labelFor(match[1])} wajib diisi.`;

    match = trimmed.match(/^The (.+?) field must be a valid email address\.$/i);
    if (match) return `Format email ${labelFor(match[1])} tidak valid.`;

    match = trimmed.match(/^The (.+?) field is invalid\.$/i);
    if (match) return `${labelFor(match[1])} tidak valid.`;

    match = trimmed.match(/^The selected (.+?) is invalid\.$/i);
    if (match) return `Pilihan ${labelFor(match[1])} tidak valid.`;

    match = trimmed.match(/^The (.+?) field must be at least (\d+)(?: characters)?\.$/i);
    if (match) return `${labelFor(match[1])} minimal ${match[2]} karakter/nilai.`;

    match = trimmed.match(/^The (.+?) field must not be greater than (\d+)(?: characters)?\.$/i);
    if (match) return `${labelFor(match[1])} maksimal ${match[2]} karakter/nilai.`;

    match = trimmed.match(/^The (.+?) has already been taken\.$/i);
    if (match) return `${labelFor(match[1])} sudah digunakan.`;

    return trimmed;
}
