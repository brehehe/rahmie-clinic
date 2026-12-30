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
    category_id: 'Kategori',
    product_id: 'Produk',
    treatment_id: 'Tindakan',
    doctor_id: 'Dokter',
    customer_name: 'Nama Pelanggan',
    customer_phone: 'Telepon Pelanggan',
    prescriptions: 'Resep',
    items: 'Item',
    visit: 'Kunjungan',
    notes: 'Catatan',
    description: 'Keterangan',
    new_patient_name: 'Nama Pasien Baru',
    new_patient_phone: 'No. HP Pasien',
    poli_name: 'Poli / Ruangan',
    purpose: 'Jenis Layanan',
    source: 'Sumber Kunjungan',
    blood_pressure: 'Tekanan Darah',
    heart_rate: 'Nadi (bpm)',
    temperature_c: 'Suhu Tubuh',
    weight_kg: 'Berat Badan',
    height_cm: 'Tinggi Badan',
    chief_complaint: 'Keluhan Utama',
    assessment_diagnosis: 'Diagnosa Awal',
    plan: 'Rencana Terapi',
    service_type: 'Tipe Layanan',
    duration_minutes: 'Durasi (Menit)',
    commission_rate: 'Komisi Dokter / Pelaksana',
    recommendation_rate: 'Komisi Rekomendasi',
    stock_mode: 'Mode Stok Tindakan',
    consumables: 'Kebutuhan Produk / Bahan',
    direction: 'Jenis Mutasi',
};

export function fieldLabel(raw: string): string {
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
    if (match) return `${fieldLabel(match[1])} wajib diisi.`;

    match = trimmed.match(/^The (.+?) field must not be empty\.$/i);
    if (match) return `${fieldLabel(match[1])} tidak boleh kosong.`;

    match = trimmed.match(/^The (.+?) field must be a valid email address\.$/i);
    if (match) return `Format email ${fieldLabel(match[1])} tidak valid.`;

    match = trimmed.match(/^The (.+?) field must be a valid UUID\.$/i);
    if (match) return `${fieldLabel(match[1])} harus berupa pilihan yang valid.`;

    match = trimmed.match(/^The (.+?) field must be a valid date\.$/i);
    if (match) return `Format tanggal ${fieldLabel(match[1])} tidak valid.`;

    match = trimmed.match(/^The (.+?) field must be an integer\.$/i);
    if (match) return `${fieldLabel(match[1])} harus berupa bilangan bulat.`;

    match = trimmed.match(/^The (.+?) field must be a number\.$/i);
    if (match) return `${fieldLabel(match[1])} harus berupa angka.`;

    match = trimmed.match(/^The (.+?) field must be true or false\.$/i);
    if (match) return `${fieldLabel(match[1])} harus bernilai ya atau tidak.`;

    match = trimmed.match(/^The (.+?) field format is invalid\.$/i);
    if (match) return `Format ${fieldLabel(match[1])} tidak valid.`;

    match = trimmed.match(/^The (.+?) field is invalid\.$/i);
    if (match) return `${fieldLabel(match[1])} tidak valid.`;

    match = trimmed.match(/^The selected (.+?) is invalid\.$/i);
    if (match) return `Pilihan ${fieldLabel(match[1])} tidak valid.`;

    match = trimmed.match(/^The (.+?) field must be at least (\d+)(?: characters)?\.$/i);
    if (match) return `${fieldLabel(match[1])} minimal ${match[2]} karakter/nilai.`;

    match = trimmed.match(/^The (.+?) field must not be greater than (\d+)(?: characters)?\.$/i);
    if (match) return `${fieldLabel(match[1])} maksimal ${match[2]} karakter/nilai.`;

    match = trimmed.match(/^The (.+?) field must be between (\d+) and (\d+)(?: characters)?\.$/i);
    if (match) return `${fieldLabel(match[1])} harus antara ${match[2]} sampai ${match[3]}.`;

    match = trimmed.match(/^The (.+?) has already been taken\.$/i);
    if (match) return `${fieldLabel(match[1])} sudah digunakan.`;

    return trimmed;
}

export function formatValidationErrorSummary(errors: Record<string, string>): string {
    const entries = Object.entries(errors).filter(([, msg]) => Boolean(msg && msg.trim()));
    if (entries.length === 0) return 'Periksa kembali isian formulir.';
    const [key, msg] = entries[0];
    const translated = translateValidationMessage(msg);
    const label = fieldLabel(key);
    if (translated.toLowerCase().startsWith(label.toLowerCase())) {
        return translated;
    }
    return `${label}: ${translated}`;
}
