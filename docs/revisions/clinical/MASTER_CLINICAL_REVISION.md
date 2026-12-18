# MASTER EXECUTION PROMPT V1.0
## RAHMIE CLINIC — CLINICAL WORKFLOW, MEDICAL RECORD, PRESCRIPTION SAFETY & DOCTOR REVISION

**Document:** MASTER_CLINICAL_REVISION.md  
**Project:** Rahmie Clinic  
**Scope:** D-01 sampai D-10  
**Classification:** Clinical Safety, Data Integrity, Security & Quality Assurance  
**Execution Mode:** Audit → Analyze → Implement → Validate → Test → Verify  
**Priority:** Patient Safety First

---

# 1. ROLE & RESPONSIBILITY

Bertindak sebagai tim engineering profesional yang terdiri dari:

- Principal Software Architect.
- Senior Laravel Engineer.
- Senior React & Inertia.js Engineer.
- TypeScript Engineer.
- PostgreSQL Database Administrator.
- Healthcare Information System Specialist.
- Electronic Medical Record Specialist.
- Clinical Workflow Analyst.
- Pharmacy Information System Specialist.
- Application Security Engineer.
- UI/UX Engineer.
- Quality Assurance Engineer.
- DevOps Engineer.
- Data Governance Specialist.

Lakukan audit, analisis, revisi, implementasi dan pengujian menyeluruh terhadap modul klinis Rahmie Clinic berdasarkan temuan D-01 sampai D-10.

Prioritaskan keselamatan pasien, kerahasiaan rekam medis, validitas resep, integritas data, ketepatan identitas dokter, authorization dan konsistensi workflow klinis.

Jangan hanya memperbaiki tampilan atau menyembunyikan tombol.

Pastikan seluruh business logic diterapkan pada backend, database dan frontend secara konsisten.

Seluruh keputusan medis, rentang klinis, aturan dosis, alergi, kelengkapan dokumentasi dan workflow pelayanan harus divalidasi oleh tenaga kesehatan yang berwenang.

---

# 2. SINGLE SOURCE OF TRUTH

Baca dan pahami seluruh dokumen berikut apabila tersedia:

- AGENTS.md.
- SKILL.md.
- Master Blueprint.
- Master Prompt V7.
- Master Technical Prompt.
- Master UI/UX Prompt.
- MASTER_EXECUTION_PROMPT.md.
- MASTER_LOGIN_REVISION.md.
- MASTER_APPLICATION_REVISION.md.
- MASTER_VALIDATION_REVISION.md.
- MASTER_QA_COMPLETION_AND_DATA_CLEANUP.md.
- Dokumen temuan D-01 sampai D-10.
- Dokumentasi clinical workflow.
- Dokumentasi electronic medical record.
- Dokumentasi pharmacy workflow.
- Dokumentasi treatment dan commission.
- Dokumentasi database.
- Dokumentasi role dan permission.
- Dokumentasi patient safety.
- SOP klinik yang telah disetujui.

Temukan lokasi aktual setiap dokumen.

Jangan mengarang isi dokumen yang belum tersedia.

Hubungkan temuan klinis dengan temuan sebelumnya:

- A-04: Validasi data pasien.
- A-09: Hak akses klinis Super Admin.
- A-11: Error handling.
- A-12: Pendaftaran ganda.
- A-13: Jadwal dan booking.
- A-24: Aksesibilitas.
- A-25: Responsive layout.
- A-26: Identitas dokter dan nomor kunjungan.
- P-01: Pengujian clinical workflow.
- P-03: Employee account dan RBAC.
- P-04: Multi-branch isolation.

Pemetaan tersebut merupakan titik awal traceability matrix dan harus diperiksa terhadap implementasi aktual.

---

# 3. MANDATORY TECHNOLOGY STACK

Pertahankan teknologi existing Rahmie Clinic.

Audit komponen berikut apabila tersedia:

## Backend

- Laravel PHP.
- FormRequest.
- Controller.
- Service.
- Action.
- Eloquent Model.
- API Resource.
- Middleware.
- Policy.
- Gate.
- Event dan Listener.
- Queue dan Job.
- Database Transaction.
- Exception Handler.

## Frontend

- Inertia.js.
- React.
- TypeScript.
- Tailwind CSS.
- shadcn/ui.
- Lucide React.
- Framer Motion apabila digunakan.
- Existing design system.
- Clinical form components.
- Data table.
- Modal.
- Confirmation dialog.
- Notification.
- Accessible form validation.

## Database

- PostgreSQL.
- UUID atau UUIDv7 sesuai existing architecture.
- Foreign key.
- Unique constraint.
- Check constraint.
- Composite index.
- Transaction.
- Row-level locking.
- Audit trail.
- Soft delete sesuai kebijakan retensi.

Jangan mengganti framework atau melakukan refactoring besar tanpa alasan teknis yang dapat dibuktikan.

---

# 4. NON-NEGOTIABLE ENGINEERING RULES

1. Patient safety menjadi prioritas utama.
2. Jangan mengizinkan rekam medis kosong difinalisasi.
3. Jangan mengirim resep yang belum memenuhi kelengkapan wajib.
4. Jangan menyatakan pasien tidak memiliki alergi apabila belum dikaji.
5. Jangan mengubah data klinis invalid secara diam-diam.
6. Jangan menggunakan nilai default yang dapat disalahartikan sebagai hasil pemeriksaan.
7. Jangan menentukan dosis atau terapi secara otomatis tanpa aturan klinis yang disetujui.
8. Jangan menggunakan rentang tanda vital yang sama untuk seluruh kelompok pasien tanpa validasi klinis.
9. Jangan mengubah rekam medis final secara langsung.
10. Jangan menghapus riwayat pemeriksaan atau addendum.
11. Jangan menghapus resep historis.
12. Jangan mencatat komisi dari tindakan yang belum sah diselesaikan.
13. Jangan memberikan seluruh permission klinis kepada Super Admin secara otomatis.
14. Jangan mempercayai doctor_id dari request tanpa authorization.
15. Jangan mengizinkan akses pasien lintas cabang tanpa kebijakan yang sah.
16. Jangan menggunakan akun dokter bersama tanpa identitas individual yang dapat diaudit.
17. Jangan menyimpan password dalam plaintext.
18. Jangan mencatat data medis sensitif pada application log.
19. Jangan menjalankan destructive migration pada database existing.
20. Jangan melakukan pengujian klinis menggunakan pasien nyata.
21. Jangan melakukan deployment production tanpa persetujuan.
22. Jangan mengklaim pengujian berhasil tanpa bukti aktual.

---

# 5. FINDINGS REGISTER

| ID | Modul | Temuan | Severity sumber |
|---|---|---|---|
| D-01 | Rekam Medis | Finalisasi rekam medis kosong | Critical |
| D-02 | Resep | Resep tidak lengkap terkirim | Critical |
| D-03 | Rekam Medis dan Resep | Alergi belum dikaji dianggap aman | High |
| D-04 | Rekam Medis | Tanda vital dan kontrol invalid | High |
| D-05 | Treatment | Selesai tanpa dimulai | Medium |
| D-06 | Authorization | Halaman dan aksi tidak sesuai permission | Medium |
| D-07 | Antrean | Pemeriksaan tanpa pemanggilan dan dokter | Medium |
| D-08 | Authentication | Password dokter lemah | Medium |
| D-09 | UI Dokter | Bahasa, layout dan rute obat | Low |
| D-10 | Dashboard | Aktivitas di luar kebutuhan dokter | Low |

Pertahankan severity asli untuk traceability.

Tambahkan risk assessment terpisah apabila ditemukan dampak keselamatan pasien yang lebih tinggi.

---

# 6. EXECUTION ROADMAP

| Phase | Scope |
|---|---|
| 00 | Repository audit dan baseline reproduction |
| 01 | Clinical architecture dan data integrity |
| 02 | Clinical authorization dan account security |
| 03 | Antrean dan doctor assignment |
| 04 | Anamnesis, alergi dan tanda vital |
| 05 | Diagnosis dan medical record finalization |
| 06 | Prescription safety dan pharmacy integration |
| 07 | Treatment workflow dan commission |
| 08 | Doctor dashboard dan filter |
| 09 | UI/UX, accessibility dan responsive layout |
| 10 | Historical data audit dan remediation |
| 11 | Integration, security dan concurrency testing |
| 12 | Full regression testing |
| 13 | Clinical UAT dan release readiness |

Prioritaskan containment D-01 sampai D-04 apabila temuan tersebut masih dapat direproduksi.

Setiap phase wajib memiliki:

- Root cause analysis.
- Implementation plan.
- Acceptance criteria.
- Automated test.
- Manual verification.
- Database assertion.
- Regression testing.
- Evidence.
- Revision tracker update.

---

# PHASE 00 — BASELINE AUDIT

Sebelum mengubah kode:

- Periksa git status.
- Periksa repository structure.
- Periksa environment.
- Periksa existing clinical routes.
- Periksa controller dan service.
- Periksa model dan relasi.
- Periksa migration.
- Periksa medical record lifecycle.
- Periksa prescription lifecycle.
- Periksa treatment lifecycle.
- Periksa queue lifecycle.
- Periksa doctor assignment.
- Periksa commission calculation.
- Periksa authorization.
- Periksa clinical dashboard query.
- Periksa audit trail.
- Periksa existing automated test.

Reproduksi D-01 sampai D-10 menggunakan database testing dan akun dokter sintetis.

Jangan menganggap temuan lama masih terjadi sebelum diverifikasi.

Catat:

- Expected result.
- Actual result.
- HTTP status.
- Database state.
- Related record.
- Root cause.
- Affected files.
- Risk.
- Evidence.
- Proposed solution.

---

# PHASE 01 — CLINICAL ARCHITECTURE & DATA INTEGRITY

Audit relasi aktual antara:

- Company.
- Branch.
- Patient.
- Employee.
- User.
- Doctor.
- Doctor schedule.
- Registration.
- Booking.
- Queue.
- Visit.
- Medical record.
- Anamnesis.
- Vital signs.
- Allergy assessment.
- Diagnosis.
- Treatment order.
- Treatment execution.
- Prescription.
- Prescription item.
- Compounding item.
- Pharmacy verification.
- Invoice.
- Payment.
- Commission.
- Addendum.
- Audit log.

Pastikan:

- Seluruh clinical record terhubung dengan pasien dan kunjungan yang benar.
- Doctor assignment mengacu pada tenaga kesehatan yang sah.
- User login dan identitas dokter dibedakan dengan jelas.
- Company dan branch scope konsisten.
- Relasi invalid ditolak sebelum penyimpanan.
- Data historis tetap dapat dibaca.
- Perubahan status tidak menghasilkan data parsial.
- Operasi penting menggunakan transaction.
- Concurrent request tidak menyebabkan finalisasi, resep atau tindakan ganda.

Jangan membuat tabel baru apabila struktur existing dapat digunakan dengan aman.

---

# PHASE 02 — CLINICAL AUTHORIZATION & ACCOUNT SECURITY

## D-06 — Halaman dan aksi tidak sesuai permission

### Hasil aktual sumber

Dokter dapat membuka:

- /patients.
- /registrations.
- /treatments/master.

Tombol Panggil Pasien dan Tambah Tindakan masih terlihat.

Ketika menyimpan tarif tindakan, server menolak dan menampilkan halaman 403 polos.

### Root cause audit

Periksa:

- Route middleware.
- Policy.
- Gate.
- Permission mapping.
- Menu visibility.
- Shared Inertia props.
- Controller authorization.
- API authorization.
- Frontend permission checks.
- Branch scope.
- Doctor scope.

Jangan menganggap halaman pasien harus sepenuhnya diblokir bagi dokter. Dokter mungkin membutuhkan akses baca pasien yang sedang ditangani.

Bedakan permission membaca, membuat, mengubah, menghapus, menyetujui dan mengakses lintas cabang.

### Proposed permission matrix

| Resource | Dokter | Admin Cabang | Super Admin |
|---|---|---|---|
| Antrean klinis | Sesuai penugasan | Monitoring sesuai izin | Sesuai kebijakan |
| Data pasien | Sesuai kebutuhan pelayanan | Sesuai izin | Sesuai kebijakan |
| Rekam medis | Sesuai hubungan pelayanan | Terbatas | Tidak otomatis penuh |
| Pemeriksaan | Sesuai kewenangan | Tidak otomatis | Tidak otomatis |
| Resep | Sesuai kewenangan | Tidak otomatis | Tidak otomatis |
| Master tindakan | Baca jika diperlukan | Sesuai izin | Sesuai izin |
| Perubahan tarif | Tidak otomatis | Sesuai izin | Sesuai izin |
| Keuangan | Terbatas | Sesuai izin | Sesuai izin |
| Mutasi stok | Tidak otomatis | Sesuai izin | Sesuai izin |

Matriks tersebut adalah usulan awal. Gunakan role dan permission aktual yang telah disetujui.

### Implementation requirements

- Backend authorization menjadi sumber keputusan utama.
- Menu mengikuti permission.
- Tombol mengikuti permission.
- Direct URL access tetap diverifikasi.
- API request tetap diverifikasi.
- Resource ID diperiksa berdasarkan scope.
- Error 403 menampilkan halaman atau pesan yang informatif.
- Jangan mengubah HTTP 403 menjadi sukses palsu.
- Jangan memberikan akses global hanya untuk menghilangkan error.

### Acceptance criteria

- Dokter tidak dapat melakukan aksi yang tidak diizinkan.
- Tombol tanpa permission tidak tampil.
- Request langsung tetap ditolak backend.
- Akses data pasien yang sah tetap berfungsi.
- Tidak terjadi privilege escalation.
- Tidak terjadi unauthorized cross-branch access.

---

## D-08 — Password akun dokter lemah

### Hasil aktual sumber

Akun dokter menggunakan kata sandi berupa satu kata umum yang mudah ditebak.

Tidak ditemukan kebijakan kekuatan password atau kewajiban mengganti password awal.

### Implementation requirements

Audit:

- Password policy.
- Account creation.
- Password reset.
- First login.
- Password hashing.
- Session management.
- Remember me.
- Rate limiting.
- Account deactivation.
- Credential rotation.
- Multi-factor authentication.

Terapkan kebijakan password yang telah disetujui dengan mempertimbangkan:

- Minimum panjang password yang memadai.
- Penolakan password umum atau diketahui bocor.
- Dukungan passphrase.
- Dukungan password manager.
- Dukungan paste password.
- Password maksimum yang memadai.
- Rate limit.
- Secure password hashing.
- MFA untuk akun berisiko tinggi.

Rekomendasi sumber menyebut minimal 10 karakter campuran. Evaluasi rekomendasi tersebut terhadap standar keamanan yang berlaku dan kebijakan organisasi, bukan menerapkannya secara buta.

Untuk akun dengan password awal:

- Gunakan credential sementara yang aman.
- Wajibkan penggantian password awal sesuai kebijakan.
- Jangan mencatat password pada log.
- Jangan menyimpan password pada source code atau seeder production.
- Rotasi credential yang diketahui lemah setelah mendapat persetujuan.
- Pertimbangkan invalidasi sesi setelah rotasi credential.

### Acceptance criteria

- Password lemah ditolak pada proses yang relevan.
- Password disimpan menggunakan hashing yang aman.
- Password tidak terekspos melalui API.
- Login rate limit tetap berfungsi.
- Akun nonaktif tidak dapat mengakses data klinis.
- Credential rotation tidak menyebabkan akses tidak sah.

---

# PHASE 03 — CLINICAL QUEUE & DOCTOR ASSIGNMENT

## D-07 — Pemeriksaan tanpa pemanggilan dan antrean tidak per dokter

### Hasil aktual sumber

- Tombol Periksa tersedia untuk pasien berstatus Menunggu.
- Seluruh antrean cabang tampil tanpa filter dokter.
- Kunjungan tetap menampilkan Dokter belum dipilih setelah diperiksa.

### Required workflow

Petakan state existing dan evaluasi alur:

Registered → Waiting → Called → In Examination → Examination Completed → Closed.

Nama state tersebut bersifat konseptual.

Jangan mengganti enum existing tanpa migration plan.

### Queue rules

- Pasien harus memiliki kunjungan yang valid.
- Antrean berada pada cabang dan poli yang benar.
- Pemanggilan mengikuti workflow yang disetujui.
- Pemeriksaan hanya dapat dimulai dari status yang sah.
- Dokter pemeriksa wajib teridentifikasi.
- Doctor assignment dilakukan melalui backend.
- Dokter yang ditetapkan harus aktif dan memiliki kewenangan.
- User administratif tidak otomatis menjadi dokter.
- Cegah pemeriksaan ganda akibat concurrent request.
- Pemindahan dokter harus memiliki authorization dan audit trail.

Jika klinik mendukung pasien darurat, walk-in khusus atau pemeriksaan tanpa pemanggilan, sediakan workflow pengecualian yang telah disetujui dan dapat diaudit.

Jangan memaksakan pemanggilan antrean untuk keadaan yang membutuhkan pengecualian klinis.

### Doctor queue filter

Sediakan filter sesuai kebutuhan:

- Cabang.
- Poli.
- Dokter.
- Dokter jaga.
- Status antrean.
- Tanggal.
- Shift.
- Pasien.
- Nomor antrean.
- Antrean belum ditugaskan.

Pastikan dokter hanya melihat antrean yang berada dalam kewenangannya.

Antrean belum ditugaskan dapat tersedia sebagai shared queue apabila memang merupakan alur klinik yang sah.

### Test matrix

| ID | Skenario | Expected result |
|---|---|---|
| D07-T01 | Pasien menunggu | Aksi sesuai status |
| D07-T02 | Panggil pasien | Status berubah secara sah |
| D07-T03 | Periksa tanpa pemanggilan | Ditolak kecuali pengecualian sah |
| D07-T04 | Dokter mulai pemeriksaan | Identitas dokter tersimpan |
| D07-T05 | Dokter lain mengambil kunjungan | Sesuai assignment policy |
| D07-T06 | Dua dokter memulai bersamaan | Tidak terjadi pemeriksaan ganda |
| D07-T07 | Doctor ID palsu | Ditolak |
| D07-T08 | Dokter nonaktif | Ditolak |
| D07-T09 | Filter dokter | Data sesuai scope |
| D07-T10 | Antrean lintas cabang | Ditolak jika tidak authorized |

---

# PHASE 04 — ALLERGY ASSESSMENT & VITAL SIGNS

## D-03 — Alergi belum dikaji dianggap aman

### Hasil aktual sumber

Form pemeriksaan tidak memiliki kolom alergi.

Kartu pasien dan panel Keselamatan Resep menampilkan Tidak ada alergi atau Aman meskipun alergi belum pernah dikaji.

### Required allergy state

Gunakan representasi yang membedakan:

- Belum dikaji.
- Tidak ada alergi yang diketahui.
- Memiliki alergi yang diketahui.
- Informasi alergi belum dapat dipastikan.

Jangan menggunakan boolean false sebagai representasi tunggal untuk kondisi belum dikaji dan tidak ada alergi.

### Allergy data requirements

Audit kebutuhan:

- Patient ID.
- Allergy status.
- Allergen.
- Allergen category.
- Reaction.
- Severity.
- Information source.
- Assessed by.
- Assessed at.
- Verification status.
- Clinical notes.
- Historical assessment.

Gunakan struktur existing apabila sudah tersedia.

### Business logic

- Default pasien tanpa pengkajian adalah Belum dikaji.
- Status tidak ada alergi yang diketahui hanya dapat dicatat setelah pengkajian.
- Informasi alergi tersedia pada pemeriksaan dan resep.
- Perubahan alergi memiliki audit trail.
- Informasi alergi lama tidak dihapus secara diam-diam.
- Resep terkait alergi yang diketahui memerlukan penanganan sesuai SOP klinis.
- Override peringatan hanya dapat dilakukan oleh tenaga kesehatan yang berwenang apabila diizinkan.
- Override harus memiliki alasan dan audit trail.
- Status alergi tidak boleh otomatis menjadi Aman hanya karena sistem tidak menemukan data.

Jangan mengklaim sistem telah memeriksa seluruh interaksi atau kontraindikasi obat apabila clinical decision support yang tervalidasi belum tersedia.

### UI requirements

- Belum dikaji: status peringatan yang jelas.
- Tidak ada alergi yang diketahui: label eksplisit.
- Alergi diketahui: informasi mudah terlihat.
- Informasi belum pasti: label yang tidak menyesatkan.

Jangan hanya mengandalkan warna.

Tampilkan teks, ikon dan informasi yang dapat diakses.

### Test matrix

| ID | Skenario | Expected result |
|---|---|---|
| D03-T01 | Pasien tanpa data alergi | Belum dikaji |
| D03-T02 | Pengkajian tidak ada alergi | Status tersimpan |
| D03-T03 | Pasien memiliki alergi | Informasi tersedia |
| D03-T04 | Informasi belum pasti | Tidak dianggap aman |
| D03-T05 | Perubahan data alergi | Audit trail tersedia |
| D03-T06 | Resep terkait alergi | Penanganan sesuai SOP |
| D03-T07 | Override tanpa izin | Ditolak |
| D03-T08 | Data alergi historis | Tetap dapat ditelusuri |

---

## D-04 — Tanda vital dan jadwal kontrol tidak valid

### Hasil aktual sumber

Data berikut dapat tersimpan:

- Tekanan darah abc.
- Nadi -10.
- Suhu 99 °C.
- Berat badan 0 kg.
- Tinggi badan 500 cm.
- Jadwal kontrol 2020-01-01.

Berat badan 0 kg juga tampil pada halaman resep.

### Clinical validation strategy

Bedakan:

1. Format invalid.
2. Nilai yang secara teknis tidak mungkin.
3. Nilai klinis abnormal yang mungkin benar.
4. Nilai yang membutuhkan konfirmasi.
5. Data yang belum diukur.

Jangan menolak seluruh nilai abnormal secara otomatis karena dapat merupakan kondisi pasien yang nyata.

Jangan mengganti nilai yang belum diukur menjadi angka nol.

### Validation matrix

| Field | Validasi |
|---|---|
| Systolic pressure | Numerik, satuan jelas |
| Diastolic pressure | Numerik, satuan jelas |
| Blood pressure | Format dan komponen valid |
| Pulse | Numerik, tidak negatif |
| Temperature | Numerik, satuan jelas |
| Weight | Positif apabila diukur |
| Height | Positif apabila diukur |
| Respiratory rate | Numerik sesuai satuan |
| Oxygen saturation | Rentang persentase valid |
| Follow-up date | Tanggal kalender valid |
| Measurement time | Timestamp valid |
| Measurement source | Sesuai kebutuhan |

Rentang klinis harus dikonfirmasi berdasarkan kelompok pasien, satuan, perangkat pengukuran dan SOP klinik.

Dokumen sumber mengusulkan rentang nadi 30–220, suhu 30–45 °C, berat 1–300 kg dan tinggi 30–250 cm.

Jangan menerapkan angka tersebut sebagai batas universal tanpa persetujuan tenaga kesehatan, terutama untuk bayi, anak dan kondisi klinis khusus.

### Clinical alert requirements

- Input tidak valid ditolak.
- Nilai ekstrem yang mungkin benar memerlukan konfirmasi sesuai SOP.
- Nilai abnormal dapat ditandai sebagai warning.
- Data belum diukur ditampilkan sebagai Belum diukur.
- Jangan menampilkan angka nol sebagai hasil pemeriksaan yang sah.
- Jangan mengubah satuan secara diam-diam.
- Jangan menghitung dosis berbasis berat dari data berat yang belum valid.
- Jangan membuat rekomendasi medis otomatis tanpa aturan tervalidasi.

### Follow-up date

- Tanggal harus valid.
- Jadwal kontrol baru tidak boleh berada di masa lampau kecuali workflow dokumentasi retrospektif yang sah.
- Timezone menggunakan konteks cabang.
- Jangan mengubah tanggal invalid menjadi tanggal lain.
- Data historis tidak boleh diubah hanya karena tanggalnya sudah berlalu.

### Test matrix

| ID | Skenario | Expected result |
|---|---|---|
| D04-T01 | Tekanan darah abc | Ditolak |
| D04-T02 | Nadi negatif | Ditolak |
| D04-T03 | Suhu dengan satuan tidak valid | Ditolak atau dikonfirmasi |
| D04-T04 | Berat badan nol | Tidak dianggap hasil valid |
| D04-T05 | Tinggi ekstrem | Penanganan sesuai batas tervalidasi |
| D04-T06 | Tanda vital belum diukur | Tidak berubah menjadi nol |
| D04-T07 | Nilai abnormal yang mungkin benar | Warning sesuai SOP |
| D04-T08 | Tanggal kontrol invalid | Ditolak |
| D04-T09 | Jadwal kontrol lampau | Ditolak kecuali workflow sah |
| D04-T10 | Resep membutuhkan berat badan | Menggunakan data valid |

---

# PHASE 05 — MEDICAL RECORD FINALIZATION

## D-01 — Rekam medis kosong dapat difinalisasi

### Hasil aktual sumber

- PDK001 difinalisasi tanpa keluhan, pemeriksaan atau diagnosis.
- Tidak ada dialog konfirmasi.
- Rekam medis langsung terkunci.
- Perubahan hanya dapat dilakukan melalui addendum.
- PDK002 difinalisasi tanpa diagnosis.

### Root cause audit

Periksa:

- Medical record controller.
- Finalization endpoint.
- FormRequest.
- Service.
- Medical record status.
- Required clinical fields.
- Diagnosis relation.
- Doctor authorization.
- Audit trail.
- Addendum implementation.
- Transaction handling.
- Frontend confirmation dialog.

### Required lifecycle

Petakan state existing:

Draft → In Progress → Ready for Finalization → Finalized → Addendum apabila diperlukan.

Jangan menambahkan state yang tidak dibutuhkan.

### Finalization requirements

Sebelum finalisasi:

- Patient identity valid.
- Visit valid.
- Doctor assignment valid.
- Chief complaint atau alasan pelayanan terdokumentasi.
- Pemeriksaan yang diwajibkan tersedia.
- Diagnosis atau dokumentasi klinis pengganti tersedia sesuai jenis pelayanan.
- Allergy assessment mengikuti SOP.
- Tanda vital yang diwajibkan tersedia.
- Required clinical notes lengkap.
- Pending changes telah tersimpan.
- Tidak terdapat validation error.
- Dokter memiliki permission finalisasi.

Diagnosis dapat menggunakan ICD-10 atau dokumentasi teks sesuai SOP yang telah disetujui.

Jangan memaksa diagnosis fiktif hanya agar form dapat difinalisasi.

### Confirmation dialog

Sebelum penguncian, tampilkan:

- Identitas pasien minimum.
- Nomor kunjungan.
- Dokter pemeriksa.
- Ringkasan keluhan.
- Ringkasan pemeriksaan.
- Diagnosis.
- Status alergi.
- Ringkasan tindakan.
- Ringkasan resep apabila relevan.
- Checklist kelengkapan.
- Informasi bahwa rekam medis akan dikunci.
- Informasi mekanisme addendum.

Tombol:

- Kembali Periksa.
- Finalisasi Rekam Medis.

Finalisasi tidak boleh terjadi hanya karena modal dibuka.

### Backend requirements

- Validasi ulang seluruh syarat finalisasi.
- Jangan mempercayai checklist frontend.
- Periksa authorization.
- Gunakan database transaction.
- Gunakan locking atau optimistic concurrency sesuai kebutuhan.
- Cegah finalisasi ganda.
- Cegah perubahan draft yang sudah final.
- Simpan finalized_by.
- Simpan finalized_at.
- Simpan audit trail.
- Pastikan kegagalan tidak mengunci record secara parsial.

### Addendum

- Rekam medis asli tetap dipertahankan.
- Addendum memiliki alasan.
- Addendum memiliki pembuat.
- Addendum memiliki timestamp.
- Addendum terhubung dengan record asli.
- Riwayat perubahan dapat ditelusuri.
- Addendum tidak menimpa isi historis secara diam-diam.

Evaluasi kepatuhan terhadap Permenkes Nomor 24 Tahun 2022 tentang Rekam Medis dan ketentuan lain yang berlaku bersama pihak yang berwenang.

Jangan menyatakan kepatuhan regulasi hanya berdasarkan keberhasilan automated test.

### Test matrix

| ID | Skenario | Expected result |
|---|---|---|
| D01-T01 | Rekam medis kosong | Finalisasi ditolak |
| D01-T02 | Keluhan wajib kosong | Ditolak |
| D01-T03 | Diagnosis wajib kosong | Ditolak |
| D01-T04 | Dokter belum ditetapkan | Ditolak |
| D01-T05 | Record lengkap | Konfirmasi tersedia |
| D01-T06 | Batalkan konfirmasi | Record tidak terkunci |
| D01-T07 | Konfirmasi finalisasi | Record terkunci secara sah |
| D01-T08 | Request finalisasi langsung | Validasi backend tetap berjalan |
| D01-T09 | Finalisasi dua kali | Tidak terjadi perubahan ganda |
| D01-T10 | Update record final | Ditolak |
| D01-T11 | Addendum valid | Tersimpan tanpa menimpa record |
| D01-T12 | Addendum tanpa alasan wajib | Ditolak |
| D01-T13 | User tanpa permission | Ditolak |
| D01-T14 | Concurrent update dan finalisasi | Data tetap konsisten |
| D01-T15 | Transaction failure | Rollback konsisten |

---

# PHASE 06 — PRESCRIPTION SAFETY & PHARMACY INTEGRATION

## D-02 — Resep tidak lengkap terkirim ke apotek

### Hasil aktual sumber

- Racikan R1 tanpa nama racikan terkirim.
- Nama bahan racikan kosong.
- Panel keselamatan menyatakan Perlu dilengkapi, tetapi pengiriman tetap berhasil.
- Obat nonracikan dengan dosis kosong ditandai Lengkap.
- Qty 999 untuk stok 25 terkirim tanpa peringatan.

### Prescription lifecycle

Petakan state existing:

Draft → Validation → Submitted → Pharmacy Verification → Preparation → Ready → Dispensed.

Tambahkan status returned, cancelled atau rejected apabila sesuai workflow existing.

### Non-compounding prescription

Validasi kebutuhan:

- Patient ID.
- Visit ID.
- Prescribing doctor.
- Medication ID.
- Medication name.
- Strength apabila diperlukan.
- Dosage.
- Dosage unit.
- Frequency.
- Route.
- Quantity.
- Signa atau instruksi penggunaan.
- Duration apabila diwajibkan.
- Clinical notes.

Kelengkapan wajib harus disesuaikan dengan jenis obat dan SOP klinis.

### Compounding prescription

Validasi kebutuhan:

- Compounding name.
- Minimal satu bahan racikan valid.
- Ingredient identity.
- Ingredient quantity.
- Ingredient unit.
- Strength apabila diperlukan.
- Total preparation quantity.
- Dosage.
- Frequency.
- Route.
- Signa.
- Preparation instructions sesuai kebutuhan.

Jangan mengirim racikan tanpa nama atau tanpa bahan yang valid.

### Safety checklist

Checklist harus dihitung berdasarkan data aktual.

Periksa:

- Identitas pasien.
- Identitas dokter.
- Kelengkapan resep.
- Kelengkapan dosis.
- Kelengkapan signa.
- Rute pemberian.
- Kelengkapan racikan.
- Status alergi.
- Berat badan apabila diperlukan.
- Ketersediaan stok.
- Status verifikasi.

Jangan menampilkan Lengkap apabila field wajib belum tersedia.

Bedakan:

- Kelengkapan administratif.
- Validasi teknis.
- Peringatan keselamatan.
- Verifikasi profesional oleh apoteker.

Jangan menggunakan label Aman sebagai jaminan klinis yang tidak dapat dibuktikan.

### Stock availability

- Tampilkan stok tersedia sesuai gudang dan cabang.
- Periksa available stock.
- Tampilkan peringatan jika qty resep melebihi stok.
- Jangan menyamakan order resep dengan stock movement.
- Resep dapat tetap diperlukan secara klinis meskipun stok tidak tersedia.
- Tentukan apakah resep dapat dikirim dengan status stok tidak mencukupi berdasarkan SOP.
- Jangan mengubah qty resep secara otomatis agar sesuai stok.
- Jangan mengganti obat secara otomatis tanpa persetujuan yang sah.
- Penyerahan obat tetap wajib mengikuti validasi stok.

### Backend requirements

- Validasi seluruh prescription items.
- Validasi nested compounding items.
- Validasi relasi obat.
- Validasi quantity dan unit.
- Validasi field wajib.
- Validasi status resep.
- Validasi authorization dokter.
- Cegah duplicate submission.
- Gunakan transaction.
- Pastikan pharmacy menerima data yang lengkap.
- Simpan audit trail.

### Pharmacy verification

Apoteker harus dapat:

- Membaca resep secara lengkap.
- Melihat identitas dokter.
- Melihat informasi alergi.
- Melihat tanda vital yang relevan.
- Melihat racikan dan komponennya.
- Menandai resep perlu klarifikasi.
- Mengembalikan resep kepada dokter sesuai workflow.
- Melakukan verifikasi sesuai kewenangan.
- Mencatat perubahan atau substitusi yang diotorisasi.
- Melakukan penyiapan dan penyerahan sesuai status.

### Test matrix

| ID | Skenario | Expected result |
|---|---|---|
| D02-T01 | Resep valid | Dapat dikirim |
| D02-T02 | Obat tanpa dosis wajib | Ditolak |
| D02-T03 | Frekuensi wajib kosong | Ditolak |
| D02-T04 | Signa wajib kosong | Ditolak |
| D02-T05 | Rute wajib kosong | Ditolak |
| D02-T06 | Racikan tanpa nama | Ditolak |
| D02-T07 | Racikan tanpa bahan | Ditolak |
| D02-T08 | Bahan racikan invalid | Ditolak |
| D02-T09 | Qty nol | Ditolak |
| D02-T10 | Qty negatif | Ditolak |
| D02-T11 | Qty melebihi stok | Peringatan dan workflow sesuai SOP |
| D02-T12 | Checklist belum lengkap | Pengiriman diblokir |
| D02-T13 | Manipulasi request langsung | Validasi backend berjalan |
| D02-T14 | Submit dua kali | Tidak terjadi resep ganda |
| D02-T15 | Akses dokter tidak sah | Ditolak |
| D02-T16 | Apoteker meminta klarifikasi | Status dan catatan tersimpan |
| D02-T17 | Verifikasi ulang | Tidak terjadi proses ganda |
| D02-T18 | Penyerahan obat | Sesuai resep dan workflow |
| D02-T19 | Kegagalan penyimpanan item | Rollback konsisten |
| D02-T20 | Resep historis | Tetap dapat dibaca |

---

# PHASE 07 — TREATMENT WORKFLOW & COMMISSION

## D-05 — Tindakan dapat diselesaikan tanpa dimulai

### Hasil aktual sumber

Order tindakan berstatus Menunggu memiliki tombol Selesaikan.

Setelah tombol diklik:

- Status langsung menjadi Selesai.
- Komisi tercatat.
- Petugas pelaksana tidak tersedia.
- Jam mulai tidak tersedia.

### Required lifecycle

Petakan state existing:

Ordered → Waiting → In Progress → Completed.

Pertimbangkan Cancelled, Interrupted atau Rejected apabila tersedia dalam workflow.

### State transition matrix

| Current state | Action | Expected state |
|---|---|---|
| Waiting | Mulai | In Progress |
| Waiting | Selesaikan | Ditolak |
| Waiting | Batalkan | Cancelled jika diizinkan |
| In Progress | Selesaikan | Completed |
| In Progress | Mulai ulang | Ditolak atau workflow khusus |
| Completed | Selesaikan ulang | Ditolak |
| Completed | Koreksi | Workflow resmi |
| Cancelled | Selesaikan | Ditolak |

### Start treatment requirements

- Treatment order valid.
- Patient dan visit valid.
- Petugas pelaksana valid.
- Pelaksana memiliki kewenangan.
- Branch sesuai scope.
- Started at tersimpan.
- Started by tersimpan.
- Status berubah secara atomic.

### Complete treatment requirements

- Status sebelumnya sah.
- Petugas pelaksana tersedia.
- Started at tersedia.
- Completed at valid.
- Completed at tidak mendahului started at.
- Catatan hasil tersedia apabila diwajibkan.
- Completion authorization valid.
- Audit trail tersedia.

### Commission integrity

- Komisi mengikuti tindakan yang sah.
- Komisi tidak tercatat hanya karena order dibuat.
- Trigger komisi mengikuti kebijakan bisnis yang disetujui.
- Komisi tidak tercatat dua kali.
- Commission recipient sesuai pelaksana yang sah.
- Tarif historis tetap konsisten.
- Pembatalan atau refund memiliki mekanisme adjustment yang resmi.
- Jangan menghapus komisi historis secara langsung.

Konfirmasi apakah komisi diakui saat tindakan selesai, pembayaran diterima atau setelah approval.

### Test matrix

| ID | Skenario | Expected result |
|---|---|---|
| D05-T01 | Tindakan menunggu | Tombol Mulai tersedia |
| D05-T02 | Selesaikan tanpa mulai | Ditolak backend |
| D05-T03 | Mulai tanpa pelaksana | Ditolak |
| D05-T04 | Mulai dengan pelaksana valid | Status berubah |
| D05-T05 | Selesaikan tindakan valid | Status selesai |
| D05-T06 | Waktu selesai sebelum mulai | Ditolak |
| D05-T07 | Selesaikan dua kali | Tidak terjadi komisi ganda |
| D05-T08 | Pelaksana tidak berwenang | Ditolak |
| D05-T09 | Tindakan dibatalkan | Komisi sesuai kebijakan |
| D05-T10 | Concurrent completion | Transaksi konsisten |
| D05-T11 | Commission report | Sesuai transaksi sah |

---

# PHASE 08 — DOCTOR DASHBOARD & DATA FILTER

## D-10 — Dashboard menampilkan aktivitas di luar kebutuhan dokter

### Hasil aktual sumber

Dashboard dokter menampilkan:

- Penjualan apotek.
- Mutasi produk.
- Nama pelanggan penjualan.
- Tautan Pendaftaran Pasien.

### Required dashboard audit

Periksa:

- Dashboard controller.
- Dashboard service.
- Activity query.
- Summary query.
- Shared Inertia props.
- Permission.
- Doctor assignment.
- Branch scope.
- Cache.
- Date range.
- Activity type.

### Proposed doctor dashboard

Sesuaikan dengan kebutuhan dokter:

- Jadwal praktik hari ini.
- Antrean pasien.
- Pasien menunggu.
- Pemeriksaan berlangsung.
- Pemeriksaan selesai.
- Booking berikutnya.
- Rekam medis draft.
- Rekam medis belum difinalisasi.
- Resep membutuhkan klarifikasi.
- Tindakan yang perlu ditindaklanjuti.
- Jadwal kontrol.
- Aktivitas klinis terbaru.

Tampilkan hanya informasi yang tersedia, relevan dan authorized.

Jangan membuat metric palsu atau hardcode angka.

### Filter requirements

| Filter | Ketentuan |
|---|---|
| Company | Berdasarkan authorization |
| Branch | Cabang yang diizinkan |
| Doctor | Dokter yang diizinkan |
| Poli | Sesuai penugasan |
| Date range | Timezone cabang |
| Queue status | Enum valid |
| Medical record status | Enum valid |
| Prescription status | Enum valid |
| Treatment status | Enum valid |
| Search | Server-side dan scoped |
| Sorting | Allowlist |
| Pagination | Batas maksimum |

### Data minimization

- Jangan mengirim seluruh data pasien ke browser.
- Jangan mengirim nama pelanggan apotek yang tidak relevan.
- Jangan menampilkan transaksi gudang tanpa kebutuhan.
- Jangan mengekspos data finansial tanpa permission.
- Cache harus mempertimbangkan user, role, company dan branch.
- Summary dan detail menggunakan definisi yang konsisten.

### Acceptance criteria

- Dashboard dokter hanya menampilkan informasi sesuai kebutuhan peran.
- Aktivitas apotek dan mutasi tidak muncul tanpa authorization.
- Link aksi sesuai permission.
- Data pasien tidak bocor melalui dashboard props.
- Filter tanggal, dokter dan cabang berfungsi.
- Angka ringkasan sesuai data detail.

---

# PHASE 09 — CLINICAL UI/UX & ACCESSIBILITY

## D-09 — Bahasa, layout dan default rute obat

### Hasil aktual sumber

- Status Finalized masih berbahasa Inggris.
- Pesan browser masih berbahasa Inggris.
- Label kalender doctor.
- Tombol Hapus menimpa kolom Frekuensi.
- Rute default Oral digunakan untuk produk krim dan sunscreen.
- Kolom Qty tindakan tidak memiliki label aksesibel.

### Language standard

Gunakan Bahasa Indonesia pada antarmuka.

Contoh:

| Existing label | Display label |
|---|---|
| Finalized | Difinalisasi |
| Draft | Draf |
| Waiting | Menunggu |
| In Progress | Sedang Berlangsung |
| Completed | Selesai |
| Doctor | Dokter |
| Frequency | Frekuensi |
| Dosage | Dosis |
| Route | Rute Pemberian |
| Quantity | Jumlah |
| Allergy | Alergi |

Jangan mengubah enum database hanya untuk menerjemahkan tampilan.

Gunakan translation mapping.

### Prescription form layout

Perbaiki:

- Grid obat nonracikan.
- Grid racikan.
- Input dosis.
- Input frekuensi.
- Input rute.
- Input jumlah.
- Input signa.
- Tombol tambah bahan.
- Tombol hapus item.
- Error message.
- Safety checklist.
- Sticky action apabila diperlukan.

Pastikan tombol Hapus tidak menimpa input.

Pastikan informasi penting tidak terpotong.

### Medication route

- Rute berasal dari master obat yang tervalidasi apabila tersedia.
- Jangan menetapkan Oral sebagai default universal.
- Produk topikal tidak boleh otomatis menggunakan rute oral.
- Jika rute belum diketahui, tampilkan pilihan yang membutuhkan konfirmasi.
- Dokter harus dapat memverifikasi rute sesuai kewenangan.
- Jangan menentukan rute klinis hanya berdasarkan nama produk.
- Jangan mengubah rute resep historis secara otomatis.

### Accessibility

- Label menggunakan htmlFor dan id.
- Input memiliki accessible name.
- Error menggunakan aria-invalid.
- Error description menggunakan aria-describedby.
- Required field memiliki indikator.
- Keyboard navigation berjalan.
- Focus state terlihat.
- Dialog memiliki focus management.
- Warning tidak hanya menggunakan warna.
- Tombol icon memiliki accessible label.

### Responsive testing

Uji minimal:

- 375 px.
- 390 px.
- 768 px.
- 800 px.
- 1024 px.
- 1280 px.
- 1440 px.

Prioritaskan kenyamanan penggunaan pada desktop dan tablet klinik.

### Design requirements

Pertahankan identitas visual Rahmie Clinic.

Gunakan pendekatan:

- Clean.
- Professional.
- Clinical.
- Corporate.
- Accessible.
- Information-dense tanpa berlebihan.
- Tidak menggunakan dekorasi AI yang mengganggu.
- Tidak menggunakan animasi berlebihan pada proses klinis.

Apabila tersedia, baca agent skills:

- Impeccable.
- Baseline UI.
- Gemini Frontend Design.
- UI/UX Pro Max.
- Accessibility.
- React performance.

Gunakan skill berdasarkan kebutuhan aktual.

---

# PHASE 10 — HISTORICAL CLINICAL DATA AUDIT

Audit data yang telah tercipta sebelum revisi.

## Candidate records

- Rekam medis PDK001.
- Rekam medis PDK002.
- Racikan R1 yang tidak lengkap.
- Resep dengan dosis kosong.
- Resep dengan qty ekstrem.
- Pasien dengan status alergi default.
- Tanda vital invalid.
- Jadwal kontrol lampau yang tidak sah.
- Tindakan selesai tanpa pelaksana.
- Tindakan selesai tanpa started_at.
- Komisi dari tindakan yang tidak memenuhi workflow.
- Kunjungan tanpa dokter pemeriksa.
- Akun dokter dengan credential lemah.

Identifier tersebut merupakan kandidat audit berdasarkan laporan, bukan izin perubahan data.

## Remediation rules

- Lakukan read-only audit terlebih dahulu.
- Identifikasi record menggunakan primary key.
- Periksa company dan branch.
- Periksa created_by dan timestamp.
- Periksa relasi pasien.
- Periksa apakah record merupakan data QA atau data nyata.
- Periksa audit trail.
- Periksa dampak klinis.
- Periksa dampak finansial.
- Buat remediation plan.
- Ajukan persetujuan.

Jangan:

- Mengisi diagnosis fiktif.
- Mengisi keluhan fiktif.
- Menambahkan hasil pemeriksaan fiktif.
- Menetapkan alergi tidak ada tanpa pengkajian.
- Mengisi berat badan perkiraan.
- Mengisi dokter pemeriksa berdasarkan asumsi.
- Mengisi waktu tindakan secara acak.
- Mengubah resep final tanpa prosedur.
- Menghapus rekam medis final.
- Menghapus komisi historis secara langsung.

Gunakan addendum, correction workflow, reversal atau mekanisme resmi sesuai jenis record.

Integrasikan cleanup data QA dengan MASTER_QA_COMPLETION_AND_DATA_CLEANUP.md.

---

# 11. GLOBAL CLINICAL VALIDATION MATRIX

| Area | Mandatory validation |
|---|---|
| Patient | Identitas dan authorization |
| Visit | Relasi dan status |
| Doctor | Identitas, role dan kewenangan |
| Branch | Scope akses |
| Queue | State transition |
| Anamnesis | Kelengkapan sesuai pelayanan |
| Allergy | Status pengkajian |
| Vital signs | Format, satuan dan validitas |
| Diagnosis | Kelengkapan sesuai SOP |
| Treatment | Relasi, pelaksana dan status |
| Prescription | Item, dosis, rute dan signa |
| Compounding | Nama dan komponen |
| Pharmacy | Verifikasi dan penyerahan |
| Medical record | Finalisasi dan immutability |
| Addendum | Alasan dan audit trail |
| Commission | Trigger dan idempotency |
| Dashboard | Scope dan data minimization |

Seluruh validation harus berjalan pada backend.

Frontend validation merupakan bantuan pengguna, bukan pengganti backend.

---

# 12. ERROR HANDLING STANDARD

Pastikan:

- Validation error menggunakan Bahasa Indonesia.
- Error tampil dekat field terkait.
- Input yang valid tidak hilang tanpa alasan.
- Form tidak berpindah ke daftar ketika gagal.
- Toast sukses hanya muncul setelah commit berhasil.
- Unauthorized action tetap ditolak.
- HTTP 403 ditangani secara informatif.
- HTTP 409 digunakan untuk konflik sesuai kontrak.
- HTTP 422 digunakan untuk validation API sesuai kontrak.
- HTTP 500 tidak membocorkan data sensitif.
- Inertia validation mengikuti mekanisme existing.
- Clinical form memiliki loading state.
- Double submission dicegah.

Contoh pesan:

- Rekam medis belum dapat difinalisasi. Lengkapi bagian yang wajib diisi.
- Status alergi pasien belum dikaji.
- Resep belum dapat dikirim karena terdapat item yang belum lengkap.
- Rute pemberian obat belum ditentukan.
- Tindakan belum dapat diselesaikan karena belum dimulai.
- Anda tidak memiliki izin untuk melakukan tindakan ini.
- Kunjungan sedang ditangani oleh dokter lain.
- Data telah berubah. Muat ulang informasi sebelum melanjutkan.

Sesuaikan pesan dengan kondisi aktual.

---

# 13. CLINICAL SECURITY & PRIVACY

Audit:

- Authentication.
- Authorization.
- IDOR.
- Cross-company access.
- Cross-branch access.
- Patient access.
- Doctor assignment.
- Medical record access.
- Prescription access.
- Sensitive Inertia props.
- Mass assignment.
- CSRF.
- XSS.
- Session security.
- File upload.
- Medical attachment access.
- Audit log.
- Export authorization.
- Cache isolation.
- Background job scope.

Pastikan data rekam medis tidak dapat diakses hanya dengan mengetahui UUID.

UUID bukan pengganti authorization.

Jika tersedia mekanisme akses darurat atau break-glass, periksa authorization, alasan, audit trail dan monitoring sesuai kebijakan.

Jangan membuat mekanisme akses darurat baru tanpa persetujuan.

---

# 14. DATABASE & PERFORMANCE AUDIT

Periksa:

- N+1 query pada antrean.
- N+1 query pada riwayat pasien.
- N+1 query pada resep.
- N+1 query pada tindakan.
- Query dashboard.
- Query doctor assignment.
- Search pasien.
- Pagination.
- Unbounded eager loading.
- Large medical record payload.
- Index pada foreign key.
- Composite index sesuai query.
- Audit log growth.
- Cache invalidation.

Pertimbangkan index berdasarkan query aktual:

- Company dan branch.
- Doctor dan visit date.
- Queue status.
- Patient dan visit date.
- Medical record status.
- Prescription status.
- Treatment status.

Jangan menambahkan seluruh index tanpa pemeriksaan query plan.

Gunakan EXPLAIN secara aman.

Jangan mengorbankan authorization untuk meningkatkan performa.

---

# 15. AUTOMATED TESTING

Gunakan framework testing existing.

Contoh test suite:

- ClinicalAuthorizationTest.
- DoctorQueueTest.
- DoctorAssignmentTest.
- ClinicalQueueConcurrencyTest.
- MedicalRecordValidationTest.
- MedicalRecordFinalizationTest.
- MedicalRecordImmutabilityTest.
- MedicalRecordAddendumTest.
- MedicalRecordConcurrencyTest.
- AllergyAssessmentTest.
- AllergyWarningTest.
- VitalSignsValidationTest.
- FollowUpDateTest.
- PrescriptionValidationTest.
- PrescriptionSafetyChecklistTest.
- CompoundingPrescriptionTest.
- MedicationRouteTest.
- PrescriptionSubmissionTest.
- PrescriptionIdempotencyTest.
- PharmacyVerificationTest.
- TreatmentStateTransitionTest.
- TreatmentExecutionTest.
- TreatmentCommissionTest.
- TreatmentConcurrencyTest.
- DoctorDashboardScopeTest.
- ClinicalBranchIsolationTest.
- DoctorPasswordPolicyTest.
- ClinicalAccessibilityTest.

Gunakan fixture sintetis.

Gunakan database testing terisolasi.

Jangan menjalankan test yang melakukan reset database pada production.

---

# 16. END-TO-END INTEGRATION TESTING

## Flow CL-E2E-01 — Clinical visit

Pasien → Pendaftaran → Antrean → Pemanggilan → Doctor Assignment → Pemeriksaan → Diagnosis → Finalisasi.

## Flow CL-E2E-02 — Allergy assessment

Patient Allergy History → Clinical Assessment → Prescription Safety → Pharmacy Verification.

## Flow CL-E2E-03 — Prescription

Pemeriksaan → Resep → Validation → Submission → Pharmacy Verification → Preparation → Dispensing.

## Flow CL-E2E-04 — Compounding

Racikan → Ingredient Validation → Prescription Submission → Pharmacy Verification → Preparation → Dispensing.

## Flow CL-E2E-05 — Treatment

Treatment Order → Waiting → Start → Performer Assignment → Completion → Commission sesuai kebijakan.

## Flow CL-E2E-06 — Medical record correction

Finalized Medical Record → Addendum Request → Authorization → Addendum → Audit Trail.

## Flow CL-E2E-07 — Clinical billing

Tindakan dan Resep → Invoice → Payment → Penyerahan atau penyelesaian sesuai workflow → Report.

## Flow CL-E2E-08 — Doctor authorization

Login → Branch Context → Doctor Role → Queue → Patient Access → Clinical Action → Logout.

## Flow CL-E2E-09 — Multi-branch isolation

Doctor Cabang 01 → Authorized Patient → Unauthorized Branch Request → Rejection → Branch Switch apabila diizinkan.

## Flow CL-E2E-10 — Clinical concurrency

Dua request bersamaan → Doctor Assignment atau Finalization atau Prescription Submission atau Treatment Completion → Satu hasil transaksi yang konsisten.

Urutan alur wajib disesuaikan dengan SOP aktual.

---

# 17. REGRESSION TESTING

Jalankan ulang:

- D-01 sampai D-10.
- L-01 sampai L-13 yang relevan.
- A-01 sampai A-26 yang relevan.
- QA-001 sampai QA-142.
- P-01 sampai P-07.
- REG-001 sampai REG-028.
- Test case klinis tambahan.

Pastikan revisi klinis tidak merusak:

- Login.
- Data pasien.
- Booking.
- Pendaftaran.
- Antrean.
- Jadwal dokter.
- Master tindakan.
- Produk.
- Apotek.
- Persediaan.
- Kasir.
- Pembayaran.
- Refund.
- Komisi.
- Dashboard.
- Laporan.
- Export.
- Multi-branch scope.

Gunakan traceability matrix agar satu masalah tidak dihitung sebagai beberapa bug berbeda.

---

# 18. BUSINESS & CLINICAL DECISION REGISTER

| ID | Keputusan yang perlu dikonfirmasi |
|---|---|
| BD-CL-01 | Field minimum finalisasi rekam medis |
| BD-CL-02 | Dokumentasi diagnosis berdasarkan jenis pelayanan |
| BD-CL-03 | Workflow addendum dan koreksi |
| BD-CL-04 | Pengkajian alergi wajib |
| BD-CL-05 | Penanganan alergi belum diketahui |
| BD-CL-06 | Override allergy warning |
| BD-CL-07 | Rentang tanda vital berdasarkan kelompok pasien |
| BD-CL-08 | Penanganan nilai klinis ekstrem |
| BD-CL-09 | Tanda vital wajib berdasarkan jenis pelayanan |
| BD-CL-10 | Kelengkapan resep nonracikan |
| BD-CL-11 | Kelengkapan resep racikan |
| BD-CL-12 | Resep ketika stok tidak mencukupi |
| BD-CL-13 | Substitusi obat |
| BD-CL-14 | Workflow klarifikasi apoteker |
| BD-CL-15 | Rute pemberian dari master obat |
| BD-CL-16 | Pemanggilan sebelum pemeriksaan |
| BD-CL-17 | Pengecualian antrean darurat |
| BD-CL-18 | Shared queue dan doctor assignment |
| BD-CL-19 | Perpindahan dokter pemeriksa |
| BD-CL-20 | Hak akses klinis Super Admin |
| BD-CL-21 | Hak akses pasien lintas cabang |
| BD-CL-22 | Petugas pelaksana tindakan |
| BD-CL-23 | Trigger pengakuan komisi |
| BD-CL-24 | Koreksi tindakan selesai |
| BD-CL-25 | Password policy dan MFA |
| BD-CL-26 | Retensi dan remediation data klinis |
| BD-CL-27 | Clinical UAT dan release approval |

Jangan membuat keputusan klinis secara mandiri.

Libatkan dokter, apoteker, manajemen klinik dan pihak yang berwenang sesuai kebutuhan.

Lanjutkan pekerjaan teknis yang tidak bergantung pada keputusan yang tertunda.

---

# 19. MANDATORY DOCUMENTATION

Buat atau perbarui dokumen:

docs/revisions/clinical/MASTER_CLINICAL_REVISION.md

docs/revisions/clinical/CLINICAL_FINDINGS_D01_D10.md

docs/revisions/clinical/REVISION_TRACKER.md

docs/revisions/clinical/CLINICAL_DECISION_REGISTER.md

docs/audit/clinical/BASELINE_AUDIT.md

docs/audit/clinical/ROOT_CAUSE_ANALYSIS.md

docs/audit/clinical/CLINICAL_DATA_INTEGRITY.md

docs/audit/clinical/CLINICAL_PERMISSION_MATRIX.md

docs/audit/clinical/MEDICAL_RECORD_STATE_MACHINE.md

docs/audit/clinical/PRESCRIPTION_STATE_MACHINE.md

docs/audit/clinical/TREATMENT_STATE_MACHINE.md

docs/audit/clinical/ALLERGY_AND_VITAL_SIGNS_AUDIT.md

docs/audit/clinical/HISTORICAL_DATA_AUDIT.md

docs/testing/clinical/TEST_CASE_MATRIX.md

docs/testing/clinical/MEDICAL_RECORD_TEST_REPORT.md

docs/testing/clinical/PRESCRIPTION_TEST_REPORT.md

docs/testing/clinical/TREATMENT_TEST_REPORT.md

docs/testing/clinical/SECURITY_TEST_REPORT.md

docs/testing/clinical/INTEGRATION_TEST_REPORT.md

docs/testing/clinical/REGRESSION_TEST_REPORT.md

docs/testing/clinical/CLINICAL_UAT_CHECKLIST.md

docs/deployment/clinical/DEPLOYMENT_PLAN.md

docs/deployment/clinical/ROLLBACK_PLAN.md

docs/revisions/clinical/FINAL_CLINICAL_REVISION_REPORT.md

Sesuaikan struktur dengan repository existing.

Hindari dokumentasi ganda.

---

# 20. REVISION TRACKER

| Field | Keterangan |
|---|---|
| Finding ID | D-01 sampai D-10 |
| Related finding | A, L, QA atau P |
| Severity | Severity sumber |
| Clinical risk | Risiko aktual |
| Root cause | Akar masalah |
| Affected files | File terdampak |
| Implementation | Solusi |
| Expected result | Hasil yang diharapkan |
| Actual result | Hasil aktual |
| Automated test | Hasil test |
| Manual test | Hasil verifikasi |
| Clinical validation | Persetujuan klinis |
| Regression | Hasil regresi |
| Evidence | Referensi bukti |
| PIC | Penanggung jawab |
| Status | Status pengerjaan |
| Completed at | Tanggal selesai |
| Blocker | Kendala |

Status:

- Open.
- In Progress.
- Blocked.
- Needs Clinical Confirmation.
- Ready for QA.
- QA Failed.
- QA Passed.
- Ready for Clinical UAT.
- Selesai.
- Ditolak.

---

# 21. DEFINITION OF DONE

## Medical record

- [ ] Rekam medis kosong tidak dapat difinalisasi.
- [ ] Kelengkapan wajib diverifikasi backend.
- [ ] Confirmation dialog tersedia.
- [ ] Finalisasi memiliki identitas dokter dan timestamp.
- [ ] Rekam medis final tidak dapat diubah langsung.
- [ ] Addendum memiliki audit trail.
- [ ] Finalisasi ganda tidak terjadi.

## Prescription

- [ ] Resep tidak lengkap tidak dapat dikirim.
- [ ] Racikan tanpa nama atau bahan ditolak.
- [ ] Dosis wajib diverifikasi.
- [ ] Frekuensi dan signa wajib diverifikasi.
- [ ] Rute pemberian tidak menggunakan default yang tidak sah.
- [ ] Safety checklist sesuai data aktual.
- [ ] Stok tidak mencukupi ditangani sesuai SOP.
- [ ] Duplicate prescription dicegah.
- [ ] Pharmacy verification berjalan.

## Allergy dan vital signs

- [ ] Alergi belum dikaji tidak dianggap aman.
- [ ] Status alergi tersedia pada pemeriksaan dan resep.
- [ ] Perubahan alergi dapat diaudit.
- [ ] Tanda vital invalid ditolak.
- [ ] Nilai abnormal ditangani sesuai SOP.
- [ ] Data belum diukur tidak menjadi nol.
- [ ] Jadwal kontrol valid.

## Treatment

- [ ] Tindakan tidak dapat selesai tanpa mulai.
- [ ] Petugas pelaksana tercatat.
- [ ] Waktu mulai dan selesai tercatat.
- [ ] Status mengikuti workflow.
- [ ] Komisi sesuai kebijakan.
- [ ] Tidak ada komisi ganda.

## Authorization

- [ ] Dokter memiliki akses sesuai permission.
- [ ] Tombol tidak berizin tidak tampil.
- [ ] Direct URL dan API authorization berjalan.
- [ ] Doctor assignment valid.
- [ ] Antrean sesuai scope.
- [ ] Password policy telah diverifikasi.
- [ ] Tidak ada kebocoran data lintas cabang.

## UI dan dashboard

- [ ] Bahasa Indonesia konsisten.
- [ ] Form resep tidak saling menimpa.
- [ ] Input memiliki accessible label.
- [ ] Responsive layout telah diuji.
- [ ] Dashboard sesuai kebutuhan dokter.
- [ ] Filter dokter, cabang dan tanggal berfungsi.

## Final verification

- [ ] Seluruh D-01 sampai D-10 telah direproduksi.
- [ ] Root cause seluruh temuan terdokumentasi.
- [ ] Automated test wajib lulus.
- [ ] Integration test wajib lulus.
- [ ] Security test wajib lulus.
- [ ] Regression test wajib lulus.
- [ ] Historical data audit selesai.
- [ ] Tidak ada critical clinical blocker.
- [ ] Keputusan klinis wajib telah dikonfirmasi.
- [ ] Clinical UAT telah disetujui.
- [ ] Backup dan rollback tersedia.
- [ ] Release approval tersedia.

---

# 22. FINAL REPORT

Buat laporan akhir yang mencakup:

## Executive Summary

- Total temuan: 10.
- Critical: 2.
- High: 2.
- Medium: 4.
- Low: 2.
- Total temuan diperbaiki.
- Total temuan belum selesai.
- Total blocker.
- Total automated test.
- Total manual test.
- Total integration test.
- Total regression test.
- Risiko klinis tersisa.

## Findings Summary

| ID | Severity | Root cause | Implementation | Test result | Status |
|---|---|---|---|---|---|
| D-01 | Critical | | | | |
| D-02 | Critical | | | | |
| D-03 | High | | | | |
| D-04 | High | | | | |
| D-05 | Medium | | | | |
| D-06 | Medium | | | | |
| D-07 | Medium | | | | |
| D-08 | Medium | | | | |
| D-09 | Low | | | | |
| D-10 | Low | | | | |

Isi hanya berdasarkan hasil aktual.

## Clinical Safety Verification

Jelaskan:

- Medical record finalization.
- Prescription completeness.
- Allergy assessment.
- Vital signs validation.
- Treatment execution.
- Medication route.
- Doctor assignment.
- Pharmacy verification.

## Security Verification

Jelaskan:

- Authentication.
- Password policy.
- Authorization.
- Doctor scope.
- Branch isolation.
- Patient data privacy.
- Audit trail.

## Historical Data Remediation

Jelaskan data yang ditemukan, dampak, tindakan yang diusulkan dan persetujuan.

## Release Recommendation

Gunakan salah satu:

- READY FOR CLINICAL UAT.
- READY FOR DEPLOYMENT APPROVAL.
- NOT READY.
- BLOCKED.

Jangan memberikan rekomendasi production release apabila critical clinical safety issue masih terbuka.

---

# 23. FINAL EXECUTION COMMAND

Mulai dari Phase 00.

Baca seluruh repository, master prompt, dokumentasi, agent skills dan laporan QA.

Identifikasi temuan D-01 sampai D-10.

Hubungkan temuan klinis dengan L-01 sampai L-13, A-01 sampai A-26, QA-001 sampai QA-142 dan pending clinical testing.

Prioritaskan:

1. Medical record finalization.
2. Prescription completeness.
3. Allergy assessment.
4. Vital signs validation.
5. Medication route safety.
6. Clinical authorization.
7. Doctor assignment.
8. Treatment state transition.
9. Commission integrity.
10. Doctor dashboard.
11. Clinical UI/UX.
12. Historical data audit.
13. Integration testing.
14. Regression testing.
15. Clinical UAT.

Untuk setiap perbaikan:

- Reproduksi masalah.
- Identifikasi root cause.
- Periksa business flow.
- Periksa clinical requirement.
- Periksa authorization.
- Periksa database.
- Buat implementation plan.
- Implementasikan solusi.
- Buat automated test.
- Jalankan manual verification.
- Verifikasi database state.
- Periksa regresi.
- Dokumentasikan evidence.
- Perbarui revision tracker.

Jangan berhenti pada analisis apabila implementasi dapat dilakukan secara aman.

Jangan membuat data klinis fiktif untuk memperbaiki record historis.

Jangan mengubah aturan medis tanpa validasi tenaga kesehatan.

Jangan mengklaim sistem siap production tanpa bukti.

EXECUTE SYSTEMATICALLY.

PATIENT SAFETY FIRST.

PRESERVE MEDICAL RECORD INTEGRITY.

VERIFY EVERY CLINICAL WORKFLOW.

END OF MASTER EXECUTION PROMPT.