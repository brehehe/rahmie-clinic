Rahmie Clinic — UI/UX Design System & Frontend Standard
Versi 1.0 | 3 Desember 2026 | Status: standar usulan untuk implementasi
1. Ruang lingkup dan sumber kebenaran
Standar ini berlaku untuk seluruh web admin, POS dan antarmuka mobile responsif Rahmie Clinic. Baca bersama Blueprint_Sistem_Klinik_Kecantikan.md dan Business Process Klinik.pdf. Empat referensi visual: image(3).webp (dashboard mobile), image(4).webp (login mobile), image(5).webp (login desktop), image(6).webp (dashboard desktop). Gambar adalah arahan visual, bukan data produksi atau spesifikasi piksel final. Jangan menyalin nama pasien, angka simulasi, foto mockup, klaim keamanan atau cabang tambahan sebagai fakta. Cabang existing yang terkonfirmasi: Cerme, Duduk Sampeyan, Giri–Kebomas; cabang lain hanya dari konfigurasi backend.

MUST = wajib; SHOULD = disarankan kecuali ada alasan terdokumentasi; MAY = opsional. Prioritas: keselamatan pasien, izin akses dan business rules > aksesibilitas > standar ini > referensi gambar > preferensi skill eksternal. Jangan mengubah alur bisnis untuk mengikuti estetika. Flowchart PDF tidak ditampilkan pada dashboard; wujudkan sebagai antrean, status, tindakan dan handoff antar-role.
2. Arah visual
- Premium clinical SaaS: bersih, tenang, profesional, padat informasi tetapi mudah dipindai; teal sebagai aksen utama, putih dan off-white sebagai bidang kerja.
- Sidebar teal gelap; area konten terang; ikon outline konsisten; angka KPI tegas; kartu berbingkai tipis, radius sedang, bayangan minimal.
- Foto interior klinik hanya untuk login/brand banner kecil, dengan aset milik klinik atau berlisensi. Jangan membuat foto mockup sebagai latar di semua halaman. Tidak boleh menggunakan gambar screenshot sebagai UI produksi.
- Hindari glassmorphism berat, glow, gradient pelangi, kartu bersarang, badge dekoratif, hero marketing pada halaman kerja, emoji sebagai ikon, teks generik, animasi tanpa fungsi.
- Gradient teal yang halus diperbolehkan khusus login/brand area karena referensi visual; halaman operasional menggunakan warna solid. Foto tidak boleh mengurangi kontras.
- Bahasa Indonesia, terminologi konsisten: Pasien, Pendaftaran, Pemeriksaan, Resep, Tagihan, Pembayaran, Penyerahan Barang, Mutasi Produk. Gunakan kapitalisasi kalimat; jangan mencampur bahasa tanpa alasan.
3. Design tokens
Nilai berikut merupakan token usulan yang terinspirasi dari referensi, bukan hasil sampling piksel. Definisikan sekali pada stylesheet tema proyek (mis. resources/css/app.css atau resources/css/tokens.css), petakan ke Tailwind sesuai versi existing. Komponen memakai token semantik, bukan hex lokal.
:root {
  --color-primary: #0F766E;
  --color-primary-hover: #115E59;
  --color-primary-active: #134E4A;
  --color-primary-soft: #E6F4F1;
  --color-sidebar: #0B4249;
  --color-sidebar-text: #FFFFFF;
  --color-sidebar-active: #146C70;
  --color-background: #F5F7FA;
  --color-surface: #FFFFFF;
  --color-surface-muted: #F1F5F9;
  --color-text: #0F172A;
  --color-text-muted: #475569;
  --color-border: #E2E8F0;
  --color-control-border: #64748B;
  --color-focus: #0F766E;
  --color-success: #166534;
  --color-success-soft: #DCFCE7;
  --color-warning: #92400E;
  --color-warning-soft: #FEF3C7;
  --color-danger: #B91C1C;
  --color-danger-soft: #FEE2E2;
  --color-info: #1D4ED8;
  --color-info-soft: #DBEAFE;
  --color-treatment: #6D28D9;
  --color-treatment-soft: #F3E8FF;
  --chart-treatment: #0F766E;
  --chart-product: #A16207;
  --chart-3: #2563EB;
  --chart-4: #7C3AED;
  --radius-control: 8px;
  --radius-card: 12px;
  --radius-dialog: 16px;
  --shadow-card: 0 1px 2px rgb(15 23 42 / 0.06);
  --sidebar-width: 248px;
  --sidebar-rail-width: 72px;
  --header-height: 64px;
  --bottom-nav-height: 64px;
  --duration-fast: 120ms;
  --duration-normal: 180ms;
  --z-sticky: 10;
  --z-header: 20;
  --z-drawer: 40;
  --z-dialog: 50;
  --z-toast: 60;
}
Token	Aturan
Font	Inter atau Plus Jakarta Sans (pilih satu sesuai aset yang tersedia), system-ui fallback; self-host bila memungkinkan
Page heading	24–28px desktop, 22–24px mobile, 600–700
Section heading	16–18px, 600
Body	14–16px, line-height 1.5
Label / metadata	12–14px; input mobile minimal 16px
KPI	24–32px desktop, 20–24px mobile, tabular numbers
Spacing	4, 8, 12, 16, 20, 24, 32, 40, 48px
Icons	Lucide atau set existing; 16/20/24px; icon-only memiliki accessible name
Kontrol	desktop 40px tinggi minimum; target sentuh mobile 44×44px (ideal 48)
Focus	outline 2px + offset 2px; jangan hilangkan focus ring
Kontras	target WCAG 2.2 AA: teks biasa 4.5:1, teks besar 3:1, batas kontrol/fokus 3:1; uji kombinasi aktual


Gunakan text-balance untuk heading yang pendek, text-pretty bila sesuai, tabular-nums untuk uang dan angka. Warna status tidak boleh menjadi satu-satunya penanda. Tema dark tidak wajib pada versi awal; jika diterapkan, buat token lengkap dan uji ulang.
4. Responsive layout — mobile first
Breakpoint usulan mengikuti skala Tailwind umum; sesuaikan konfigurasi existing tanpa menciptakan dua sistem breakpoint.
Lebar CSS viewport	Navigasi	Grid KPI	Form	Tabel
320–639	Top bar + bottom navigation/drawer	1 kolom pada 320 jika nominal tidak muat, selain itu 2	1 kolom	List card atau scroll lokal
640–767	Drawer	2–3	1–2	Scroll lokal/kolom prioritas
768–1023	Drawer atau rail	3	2	Tabel dengan kolom prioritas
1024–1279	Rail 72px, expandable	3–4	2	Tabel standar
1280–1535	Sidebar 248px	4–6 jika muat	2–3	Tabel standar
1536+	Sidebar penuh	4–6	2–3	Tabel standar, ruang terkontrol


MUST: no horizontal overflow pada body; flex/grid children min-w-0; gunakan min-h-dvh, bukan h-screen; safe area atas/bawah; keyboard virtual tidak menutup input atau tombol; jangan memaksa orientasi. Gunakan max-width pada form panjang dan ruang konten yang nyaman, bukan fixed pixel canvas. Scroll pada tabel lebar di dalam wrapper berlabel, bukan seluruh halaman. Jangan menyembunyikan data penting tanpa alternatif detail. Semua tindakan tersedia lewat touch, keyboard dan mouse. Tidak ada fitur yang hanya muncul saat hover. Sidebar collapse menyimpan preferensi tanpa menyimpan informasi medis.
4.1 Desktop shell
Sidebar berisi identitas, menu berdasarkan izin, active route, submenu dan logout/profil. Topbar sticky: menu toggle, cabang aktif, pencarian sesuai izin, notifikasi, profil. Main: breadcrumb, judul, deskripsi singkat, satu aksi utama, filter, konten. Gunakan gutter 24px (32px pada layar lebar), gap 16–24px. Sidebar dapat scroll mandiri; hindari gambar dekoratif yang menghalangi menu.
4.2 Mobile shell
Topbar ringkas: menu, identitas klinik, notifikasi, profil. Banner sambutan opsional, tidak lebih dari sekitar 120px dan bisa dihilangkan pada layar kecil. Bottom nav maksimum lima: Dashboard, Jadwal, Pasien, Persediaan, Menu sebagai contoh admin. Sesuaikan role, jangan tampilkan menu yang tidak berhak diakses. Menu membuka drawer yang dapat diakses keyboard. Hindari duplikasi fungsi topbar dan bottom nav yang membingungkan. Bottom nav sticky/fixed dengan padding-bottom: env(safe-area-inset-bottom) dan konten diberi ruang setara. Pada POS/dialog checkout boleh sembunyikan nav agar CTA tidak bertabrakan. Gunakan list dan card, bukan desktop yang diperkecil.
4.3 Matriks pengujian perangkat
320×568, 360×800, 375×667, 390×844, 412×915, 768×1024, 820×1180, 1024×768, 1280×800, 1366×768, 1440×900, 1920×1080, 2560×1440; portrait/landscape; zoom 200%, reflow 320 CSS px; Chrome, Edge, Firefox, Safari, iOS Safari, Android Chrome. Uji perangkat nyata jika tersedia. Ini target cakupan, bukan klaim sudah lulus semua device.
5. Standar halaman login
Desktop split 50/50 (boleh 55/45) dengan brand panel teal, foto klinik dan pesan singkat; panel kanan form max-width 440px, background terang. Mobile satu kolom, logo, judul, deskripsi singkat, form dan bantuan; foto ringan opsional. Tidak perlu dua pemilih cabang seperti pada mockup. Sediakan satu pemilihan cabang; rekomendasi keamanan: autentikasi dulu, tampilkan cabang yang diizinkan server setelah login apabila lebih dari satu. Jika existing mewajibkan cabang saat login, server tetap memvalidasi keanggotaan cabang tanpa membocorkan data pengguna.

Field email/username, password dengan show/hide, autocomplete username dan current-password; tombol Masuk, Ingat saya (opsional sesuai kebijakan), Lupa password, Hubungi Admin jika kanal nyata tersedia. Jangan blokir paste atau password manager. Error umum untuk kredensial salah; error jaringan berbeda; loading mencegah submit ganda; focus pada error relevan. Tidak ada pemilihan role manual untuk menaikkan izin. Redirect ke dashboard sesuai role. Jangan klaim enkripsi, MFA atau real-time jika belum diterapkan. MFA jika diwajibkan backend. Logout dan session expiry jelas.
6. Standar dashboard
Dashboard umum, bukan flowchart. Susunan desktop: judul/filter cabang dan periode, KPI, grafik tren dan distribusi, ringkasan pekerjaan per role, aktivitas terbaru, stok perlu perhatian, promo terdekat, aksi cepat. Mobile: prioritas pekerjaan mendesak, KPI ringkas, chart responsif, agenda, list aktivitas, akses ke modul lainnya. Untuk owner, KPI bisnis dapat didahulukan; untuk petugas, antrean kerja di atas chart.
Komponen	Data dan perilaku
KPI pendapatan, biaya, pasien, treatment, penjualan produk	sumber API resmi; label periode; perubahan vs periode pembanding jelas; null bukan nol
Tren pendapatan	line/area dua seri treatment dan produk; satuan konsisten; filter periode
Distribusi cabang	donut atau bar, total dan legenda; hanya cabang yang diizinkan; tabel alternatif
Ringkasan operasional	count tugas per role, klik ke daftar dengan filter status terkait
Aktivitas terakhir	waktu, tipe, referensi, status; masking data pasien sesuai izin
Stok perlu perhatian	stok minimum, kedaluwarsa, lokasi; klik ke inventory
Promo	nama dan periode aktif; hanya event valid
Aksi cepat	berdasarkan izin; tambah pasien, tagihan, mutasi, laporan, dll.


Jangan gunakan persentase pertumbuhan tanpa pembanding valid; jangan mencampur jumlah produk dengan jumlah treatment. Dashboard scope cabang tunggal versus semua cabang harus eksplisit. Filter global mengubah widget yang relevan; agenda hari ini tetap dilabeli hari ini bila independen. Gunakan waktu pembaruan terakhir hanya bila ada data. Nilai loading/empty/error tidak boleh disamakan.
7. Role-based UX dan handoff resmi client
Role	Landing / prioritas	Aksi dan handoff
Owner	KPI seluruh cabang, profit jika akuntansi tersedia	drill-down laporan, bukan akses rekam medis otomatis
Super Admin	ringkasan sistem, izin, cabang, audit	konfigurasi; tidak otomatis berwenang atas catatan klinis
Admin Management/Cabang	operasional cabang, antrean, kendala	koordinasi dan approval yang diberi izin
Resepsionis / Front Liner	booking, pasien menunggu	input form, registrasi terjadwal -> antrean dokter
Dokter	daftar pasien belum diperiksa	pemeriksaan -> daftar tindakan untuk kasir, resep untuk apotek
Beauty Therapist	tugas treatment yang ditugaskan	catat pelaksanaan sesuai kewenangan; usulan, belum detail PDF
Perawat	tugas pendampingan	catat tugas klinis yang diotorisasi; usulan
Apoteker	resep masuk, stok, siap serah	tagihan resep / input nama dan HP pelanggan untuk penjualan langsung, cek stok -> kasir; serahkan setelah bayar valid
Kasir / Operator POS	tagihan menunggu bayar, shift	terima pembayaran, bukti, kwitansi -> apotek
Gudang Pusat	stok minimum, repeat order, penerimaan	cek stok -> order vendor -> penerimaan -> tambah stok -> mutasi
Gudang Cabang / Admin Gudang	mutasi masuk, opname	terima dan validasi barang; update stok sesuai kebijakan
Admin Ecommerce	pesanan, stok tersedia	kelola katalog/order dan sinkronisasi stok yang dialokasikan
Keuangan / Akunting	deposit, pendapatan, biaya, rekonsiliasi	pencatatan dan approval sesuai wewenang, hindari duplikasi POS
HR / SDM	absensi, cuti, payroll	tugas SDM; tidak perlu data klinis
Data Entry	tugas input	hanya field dan cabang yang ditugaskan
IT Admin	kesehatan sistem, konfigurasi teknis	maintenance; jangan otomatis melihat data pasien
Vendor / Pelanggan	bukan role admin default	vendor kirim barang; pelanggan registrasi, membayar dan menerima barang


Tiga proses PDF wajib dipertahankan: (1) registrasi -> pemeriksaan -> tindakan dan resep -> tagihan -> bayar -> kwitansi/penyerahan; (2) pembelian langsung -> apotek input pelanggan dan cek stok -> tagihan -> kasir -> barang diserahkan; (3) gudang pusat cek stok/repeat order -> vendor kirim -> tambah stok -> mutasi dan update stok cabang/apotek/ecommerce. Dokumen tidak menentukan detail approval, partial payment, pemesanan tanpa resep atau waktu posting stok; validasi dengan client dan backend. UI dilarang mengizinkan penyerahan sebelum konfirmasi bayar yang memenuhi aturan server.

Pisahkan status kunjungan, tindakan, resep, pembayaran, dan penyerahan; jangan jadikan satu status global. Contoh status usulan: kunjungan registered/waiting/in_progress/completed/cancelled; pembayaran unpaid/partial/paid/refunded/void; penyerahan pending/ready/handed_over; mutasi draft/in_transit/received/cancelled. Pemetaan final harus mengikuti backend. Status transisi invalid tampilkan penjelasan dan tidak dapat dieksekusi. Permissions disediakan server dan dicek lagi pada endpoint; hide menu bukan kontrol keamanan.
8. Arsitektur frontend dan lokasi komponen (wajib)
Asumsi awal: Laravel + Inertia + React + TypeScript + Tailwind karena resources/js/components dan Motion React. Belum ada source repository yang diberikan; audit package.json, konfigurasi build, alias import, layout existing, library primitive, dan versi sebelum implementasi. Jika existing Vue/JS atau folder casing berbeda, jangan migrasi otomatis; adaptasikan standar dengan persetujuan. Gunakan path lowercase resources/js/components sesuai instruksi pengguna, selesaikan casing lintas OS dengan aman. Jangan menaruh reusable UI dalam folder Pages.
resources/
  css/
    app.css
    tokens.css
  js/
    components/
      ui/                 # primitives
        button.tsx
        input.tsx
        label.tsx
        select.tsx
        checkbox.tsx
        radio-group.tsx
        textarea.tsx
        badge.tsx
        dialog.tsx
        alert-dialog.tsx
        sheet.tsx
        dropdown-menu.tsx
        tabs.tsx
        tooltip.tsx
        skeleton.tsx
        toast.tsx
      layout/
        app-shell.tsx
        sidebar.tsx
        topbar.tsx
        mobile-nav.tsx
        page-header.tsx
        page-container.tsx
        auth-layout.tsx
      forms/
        form-field.tsx
        form-section.tsx
        form-actions.tsx
        text-field.tsx
        password-field.tsx
        currency-field.tsx
        number-field.tsx
        date-field.tsx
        date-range-field.tsx
        search-select.tsx
        file-upload.tsx
        validation-summary.tsx
      tables/
        data-table.tsx
        table-toolbar.tsx
        table-pagination.tsx
        table-column-header.tsx
        table-row-actions.tsx
        table-empty.tsx
        table-skeleton.tsx
        responsive-record-list.tsx
      cards/
        card.tsx
        stat-card.tsx
        task-card.tsx
        activity-card.tsx
        stock-alert-card.tsx
        patient-summary-card.tsx
      charts/
        chart-card.tsx
        chart-container.tsx
        revenue-chart.tsx
        branch-distribution-chart.tsx
        bar-chart.tsx
        chart-legend.tsx
        chart-data-table.tsx
      feedback/
        empty-state.tsx
        error-state.tsx
        loading-state.tsx
        permission-denied.tsx
        confirm-action.tsx
      shared/
        branch-selector.tsx
        date-range-filter.tsx
        status-badge.tsx
        money.tsx
        pagination.tsx
        permission-gate.tsx
      clinic/             # reusable domain compositions
        patient-picker.tsx
        visit-status.tsx
        prescription-summary.tsx
        payment-summary.tsx
        stock-transfer-summary.tsx
    pages/                # route-level composition; respect existing Inertia casing
    hooks/
    lib/
      cn.ts
      formatters.ts
    types/
Folder tree adalah target, bukan perintah membuat seluruh file kosong. Bangun saat dibutuhkan, gunakan komponen existing dahulu. Primitive satu sumber, tidak mencampur Radix/Base UI/React Aria di satu interaction. Page mengatur fetching, permission, route dan submit; component menerima props dan emit callback. Domain logic transaksi ada service/backend; chart/table tidak melakukan API call tersembunyi. Gunakan TypeScript strict jika repo sudah TS; jangan any tanpa alasan. Nama file kebab-case, nama React export PascalCase. Alias @/components/... jika sudah dikonfigurasi.
9. Kontrak komponen form
Setiap form memakai FormSection, FormField, FormActions dan primitive shared. Label di atas field; required marker dan instruksi singkat; error di bawah field; aria-invalid dan aria-describedby; placeholder bukan label. Read-only dapat disalin. Field disabled diberi alasan jika perlu. Form panjang dikelompokkan berdasarkan tugas, bukan seluruhnya modal. Gunakan drawer untuk edit ringan, full page untuk rekam medis/registrasi kompleks, alert dialog untuk irreversible actions.
Komponen	Props minimal
FormField	id, label, required, hint, error, children
TextField	name, value, onChange, error, disabled, autoComplete
CurrencyField	value (integer rupiah atau tipe minor unit existing), onChange, min, max, error
NumberField	value, onChange, min, max, step, unit
SearchSelect	value, options, onChange, loading, disabled, emptyText
DateRangeField	from, to, onChange, minDate, maxDate
FileUpload	accept, maxSize, files, onChange, error, uploading
FormActions	onCancel, submitting, submitLabel, disabled


Semua form: validasi client untuk feedback cepat dan server sebagai otoritas; tampilkan 422 field errors, 403, 409 konflik, 429, network/500 dengan pesan aman. Jangan reset input pada kegagalan. Cegah submit ganda, gunakan idempotency pada pembayaran dari backend. Konfirmasi perubahan unsaved bila meninggalkan halaman. Upload foto pasien perlu izin, pembatasan jenis/ukuran, akses privat, preview dan penghapusan sesuai aturan backend; jangan taruh file pribadi pada public storage. Form mobile satu kolom, action sticky jika tidak menutupi field, keyboard input type sesuai data. Rupiah pakai Intl.NumberFormat('id-ID',{style:'currency',currency:'IDR',maximumFractionDigits:0}) jika data integer; jangan membulatkan nilai akuntansi yang memiliki pecahan tanpa aturan. Tanggal display Indonesia, timezone Asia/Jakarta sesuai cabang, simpan timestamp mengikuti kontrak API.

Contoh layout halaman:
<form onSubmit={handleSubmit}>
  <FormSection title="Identitas pasien">
    <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
      <TextField name="name" label="Nama pasien" value={data.name}
        onChange={v => setData('name', v)} error={errors.name} required />
      <TextField name="phone" label="Nomor HP" value={data.phone}
        onChange={v => setData('phone', v)} error={errors.phone} />
    </div>
  </FormSection>
  <FormActions submitting={processing} submitLabel="Simpan pasien" onCancel={onCancel} />
</form>
Contoh hanya kontrak target, bukan kode yang telah diuji di repo.
10. Kontrak tabel dan list
DataTable<T> generik, gunakan library existing; TanStack Table boleh dipilih bila belum ada dan sesuai stack. Props: columns, rows, getRowId, loading, error, pagination, sorting, filters, onQueryChange, rowActions, emptyState, mobileRenderer. Query server-side untuk data besar; filter, sort, search, pagination terkontrol; debounce pencarian 250–400ms; abort/abaikan respons usang; reset page saat filter berubah. Total data dari server; selection berbasis stable ID; clear selection ketika scope berubah. Export menghormati filter dan izin server, audit jika sensitif. Gunakan semantic table, caption, th scope, aria-sort; header sticky opsional. Angka kanan, status dengan teks dan ikon, ID mudah disalin, row action menu jika lebih dari dua. Desktop row 44–52px; compact hanya jika terbaca. Mobile tampilkan field utama dan detail melalui row card/drawer, atau scroll lokal untuk laporan yang memang perlu perbandingan kolom. Jangan gunakan tabel untuk layout.
Modul	Kolom utama desktop	Prioritas mobile
Pendaftaran	Registrasi, pasien, waktu, layanan, dokter, status, aksi	Pasien, waktu, tahap, aksi
Pasien	ID, nama, kontak terotorisasi, membership, kunjungan terakhir	Nama, ID, terakhir kunjungan
Apotek	Tagihan, pelanggan, tanggal, total, bayar, penyerahan	Tagihan, total, dua status, aksi
Kasir	Invoice, pelanggan, total, saldo tagihan, status	Invoice, total, bayar
Persediaan	SKU, produk, gudang, stok, satuan, status	Produk, gudang, stok, status
Mutasi	Dokumen, asal, tujuan, tanggal, status, PIC	Dokumen, asal/tujuan, status
SDM	ID, nama, departemen, cabang, role, status	Nama, role, cabang
Keuangan	Faktur, kategori, tanggal, nominal, status	Faktur, nominal, tanggal
Laporan	periode, kelompok, qty, bruto, diskon, neto	ringkasan + detail atau scroll lokal


Empty state berbeda untuk tidak ada data dan filter tanpa hasil; error ada retry; loading skeleton mengikuti struktur; akses ditolak tidak memuat rows. Jangan tampilkan seluruh nama/HP pasien pada layar umum. Aksi hapus/void/refund harus tersedia hanya dengan izin, alasan, konfirmasi dan hasil backend.
11. Kontrak kartu
Card memiliki header/content/footer opsional, padding 16–20 desktop, 12–16 mobile; jangan menumpuk kartu tanpa alasan. StatCard: label, value, unit, delta, comparisonLabel, icon, tone, loading, href/onClick opsional; delta tidak otomatis hijau untuk biaya meningkat. TaskCard: role/queue, count, status, href, priority; count 0 berarti benar-benar kosong. ActivityCard: type, reference, timestamp, status, link. StockAlertCard: product, warehouse, quantity, threshold, expiry bila tersedia, link. PatientSummaryCard: identitas minimum sesuai permission, tanpa diagnosis publik. Kartu interaktif harus semantik link/button dan focusable, jangan nested button dalam link. Sediakan skeleton dan error state dengan tinggi stabil. Nilai KPI panjang tidak dipotong tanpa cara membaca seluruh nominal.
12. Kontrak chart
Pilih library chart yang sudah digunakan repo; jika belum ada, Recharts untuk React merupakan opsi usulan. Semua chart dibungkus ChartCard + ChartContainer: title, description, period, data, series, valueFormatter, loading, error, empty, dataTable, actions. Jangan hardcode data produksi. Chart responsif lebar 100%, container parent min-w-0, tinggi 240–320px desktop, 200–260px mobile, legenda wrap. Tooltip tidak hanya hover: alternatif keyboard/touch atau tabel data. Satuan sumbu dan periode wajib; tanggal/angka format lokal; warna seri konsisten; marker/label/pattern selain warna bila diperlukan. Nilai grafik, legenda dan total harus dapat direkonsiliasi. Donut hanya untuk bagian terhadap keseluruhan (jumlah tidak negatif); bila cabang banyak gunakan bar. Hindari 3D dan dual-axis membingungkan. Bar untuk perbandingan; line untuk tren; tabel untuk angka presisi. Loading skeleton; empty jangan gambar tren palsu; no-data dan nol berbeda. Grafik jangan memiliki animasi berulang, dan matikan animasi pada reduced motion.

Contoh kontrak TypeScript:
export type ChartSeries = { key: string; label: string; colorToken: string };
export type RevenuePoint = { date: string; treatment: number | null; product: number | null };
export interface RevenueChartProps {
  data: RevenuePoint[];
  loading?: boolean;
  error?: string;
  periodLabel: string;
  onRetry?: () => void;
}
13. Standar halaman semua modul
Modul	Komposisi reusable
Booking & Pendaftaran	PageHeader, DateRangeFilter, DataTable, PatientPicker, FormSection, VisitStatus
Data Pasien	DataTable, PatientSummaryCard, Tabs, FormField, PermissionGate
Rekam Medis	FormSection, SearchSelect, FileUpload, ValidationSummary, ConfirmAction
Treatment	DataTable, TaskCard, StatusBadge, FormSection
Apotek	DataTable, PatientPicker, PrescriptionSummary, PaymentSummary
Kasir/POS	PaymentSummary, CurrencyField, DataTable/record list, ConfirmAction; mobile checkout fokus
Deposit & Keuangan	StatCard, DataTable, CurrencyField, DateRangeFilter
Persediaan	StockAlertCard, DataTable, BranchSelector, StockTransferSummary
Purchasing	DataTable, FormSection, SearchSelect, StatusBadge
SDM	DataTable, Card, FormField, Tabs
Marketing/CRM	Card, DateRangeField, DataTable, FormSection
Ecommerce	DataTable, FileUpload, Card, StockAlertCard
Multi Cabang	BranchSelector, Card, DataTable, FormSection
Laporan	ChartCard, ChartDataTable, DateRangeFilter, export toolbar
Unduh	DataTable, filter, permission, progress/error feedback
Pengaturan	Tabs, FormSection, ConfirmAction, audit table


Semua halaman: header konsisten, satu primary action sesuai izin, filter jika relevan, loading/empty/error/permission states, navigasi kembali, layout mobile. Tidak perlu memaksa chart di master data CRUD.
14. Motion dan interaksi
Gunakan CSS untuk hover/focus/warna sederhana. Framer Motion (Motion for React) untuk animasi JS yang memang disetujui: drawer/menu, dialog, transisi kecil opacity/translate. Jika proyek baru dan kompatibel, dokumentasi Motion menggunakan npm install motion + motion/react. Jika sudah framer-motion, pertahankan import existing atau migrasikan terencana; jangan install dua library untuk fungsi sama. MotionConfig reducedMotion="user" ditambah useReducedMotion untuk menghilangkan fade/gerakan non-esensial sesuai preferensi. Feedback 120–180ms, maksimal 200ms; hindari animasi width/height/top/left dan layout besar; tidak ada count-up palsu, parallax, loop, blur besar. Jangan membuat animasi syarat membaca status. Gunakan primitive accessible untuk focus trap, Escape, restore focus; Motion bukan pengganti aksesibilitas.
15. Agent skills dan integrasi workflow
Sumber eksternal ditinjau 3 Desember 2026. Terapkan sebagai alat bantu, bukan instruksi yang mengalahkan aturan proyek. Jangan mengeksekusi installer tanpa review sumber, izin, scope, versi dan perubahan file. Pin versi/commit yang disetujui bila tooling memungkinkan. Jangan memberikan data pasien, kredensial, dump database atau screenshot produksi kepada layanan eksternal. Catat skill aktif dan versi. Tidak semua agent mendukung perintah slash/hook yang sama.
Referensi	Peran dalam proyek	Output yang diminta
UI UX Pro Max	riset design system, palette, typography, chart dan UX	rekomendasi sesuai clinical SaaS dan token existing
Gemini Frontend Design	arah visual yang spesifik dan verifikasi render	rancangan layar sesuai tugas, tidak sekadar dekorasi
Impeccable	review visual dan polish	daftar masalah hierarchy, spacing, clarity; perbaiki tanpa mengubah workflow
Baseline UI	baseline primitive, typography, accessibility, motion	review implementasi dan perbaikan konkret
Framer Motion / Motion docs	library runtime motion, bukan agent skill inti	animasi minimal, reduced motion, tanpa dependensi ganda
Anti-slop	audit UI, copy, mobile, accessibility dan kualitas kode	temuan dan delivery gate sebelum selesai


15.1 Instalasi opsional (jalankan di root proyek setelah review)
# Pilih installer yang cocok dengan coding agent; jangan otomatis jalankan semuanya.
npx skills add nextlevelbuilder/ui-ux-pro-max-skill
npx skills add https://github.com/google-gemini/demolab --skill gemini-frontend-design
npx skills add pbakaus/impeccable
npx skills add https://github.com/ibelick/skills --skill baseline-ui
npx skills add miqdadbadjuber/anti-slop
# Alternatif Anti-slop: npx antislop-ai (installer interaktif)
# Alternatif Impeccable: npx impeccable install (installer interaktif)
# Runtime React, hanya bila belum ada library motion kompatibel:
npm install motion
Perintah UI UX Pro Max menggunakan repo resmi yang dirujuk situs dan pola CLI skills; cek README/CLI sebelum menjalankannya. Perintah lain mengikuti opsi instalasi yang ditampilkan situs terkait. Npm link framer-motion tidak dapat dibuka saat riset; gunakan dokumentasi resmi Motion sebagai rujukan pengganti. Skill Gemini yang terbaca adalah ringkasan dan perintah instalasi, bukan seluruh isi SKILL.md; baca file yang benar-benar terinstal sebelum menerapkannya. Installer belum dijalankan pada repository pengguna. Hook Impeccable opsional setelah workspace trust dan review; jangan menonaktifkan kontrol keamanan untuk mengaktifkannya.
15.2 Urutan kerja agent wajib
1. Audit repo existing, baca AGENTS.md, DESIGN.md, blueprint bisnis dan kontrak API; identifikasi skill yang tersedia.
2. Gunakan UI UX Pro Max untuk mengevaluasi pilihan layout dan visualisasi, lalu pertahankan token klinik yang disetujui.
3. Gunakan Gemini Frontend Design untuk menyusun hierarchy layar sesuai tugas role dan ukuran viewport.
4. Implementasikan primitive/shared components dahulu; susun halaman dari komponen tersebut. Jangan menduplikasi komponen per halaman.
5. Gunakan Baseline UI sebagai pemeriksaan konsistensi dan aksesibilitas. Motion hanya bila ada manfaat dan diminta standar.
6. Gunakan Impeccable untuk review visual dan Anti-slop untuk audit UI, mobile, aksesibilitas, copy dan kode. Jika skill belum terinstal, terapkan checklist lokal dan nyatakan keterbatasan, jangan mengklaim telah menjalankannya.
7. Jalankan lint, typecheck, test dan build sesuai script existing; render browser, ambil screenshot viewport yang relevan, uji keyboard dan touch. Laporkan hasil aktual, bukan klaim tanpa bukti.
16. Keamanan, data, dan performa
Server mengotorisasi setiap operasi, cabang, record dan export. Terapkan masking, session expiry, CSRF sesuai stack, audit tindakan sensitif dan penanganan error tanpa stack trace. Tidak menyimpan data pasien di localStorage atau log frontend. PermissionGate hanya affordance. Notifikasi tidak mengekspos informasi sensitif. Hindari data mock pada production. Gunakan caching sesuai otorisasi; invalidate saat mutation; hindari N+1, virtualisasi hanya bila perlu, pagination server-side, lazy load chart dan halaman bila sesuai build. Optimalkan foto login WebP/AVIF dengan fallback, ukuran intrinsik, dan hindari load foto di halaman kerja. Jangan memasang library yang menduplikasi fungsi existing. Ukur performa pada perangkat kelas menengah; target usulan LCP ≤2.5s, INP ≤200ms, CLS ≤0.1 pada p75 jika telemetry tersedia, bukan jaminan.
17. Definition of Done / acceptance checklist
- [ ] Referensi visual diterapkan, tanpa menyalin data mock atau menampilkan flowchart di dashboard.
- [ ] Semua reusable form/table/card/chart berada di resources/js/components, tidak ada variasi duplikat tanpa alasan.
- [ ] Token semantik dipakai; tidak ada hex ad hoc kecuali aset/chart yang didokumentasikan.
- [ ] Login dan navigasi mengikuti permission/cabang server; tidak ada eskalasi akses melalui UI.
- [ ] Ketiga flow resmi PDF berjalan melalui status dan handoff yang benar; penyerahan barang hanya setelah pembayaran valid.
- [ ] Loading, empty, error, retry, forbidden, disabled, validasi, confirmation dan success states dapat diuji.
- [ ] Keyboard tab order, visible focus, label, screen reader, kontras, reduced motion dan target sentuh diuji.
- [ ] Mobile 320–412px, tablet, laptop, desktop lebar, zoom dan orientasi diuji tanpa overflow body.
- [ ] Nominal besar, teks panjang, data 0/null, 100+ rows, pagination, filter dan chart no-data diuji.
- [ ] Submit ganda, konflik status, timeout, retry pembayaran dan gagal upload diuji sesuai backend.
- [ ] Export, audit, private data dan cabang dibatasi server.
- [ ] Lint, typecheck, unit/integration/e2e dan build dijalankan sesuai tooling proyek; laporkan yang tidak tersedia.
- [ ] Screenshot hasil render desktop/mobile ditinjau; isu visual dan accessibility diperbaiki atau dicatat.
- [ ] Agent melaporkan file yang berubah, skill yang benar-benar dipakai, hasil test, asumsi dan risiko tersisa.
18. Batas implementasi dan keputusan terbuka
Dokumen ini standar desain dan kontrak arsitektur, bukan komponen yang sudah ditambahkan ke repository Laravel. Versi framework, library UI, chart, endpoint, role permissions, autentikasi cabang, aturan pembayaran parsial dan posting stok perlu diverifikasi sebelum coding. Semua contoh code adalah target pola implementasi, bukan hasil build. Standar visual dapat direvisi setelah review client, tetapi perubahan harus dilakukan pada token/shared components agar seluruh halaman tetap konsisten.