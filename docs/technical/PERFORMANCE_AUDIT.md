# Audit performa aplikasi Rahmie

7 Desember 2026 · Pengukuran lokal dan staging sintetis

Audit mencakup 14 kelompok menu, 54 URL navigasi unik, 166 rute web, satu rute API eksplisit, health check, serta 80 tabel PostgreSQL dengan 151 foreign key. Seluruh URL navigasi dan 14 laporan diperiksa dengan HTTP di staging. Rute dinamis, mutasi, job, dan integrasi dicocokkan dengan kode, konfigurasi, dan tes yang tersedia. [Inventaris menu, endpoint, dan relasi](PERFORMANCE_INVENTORY.md)

## Peta arsitektur

```mermaid
flowchart LR
    Browser["Browser · Inertia, React, TypeScript, Tailwind"] --> HTTP["Laravel for Rust · web, API, health"]
    Vite["Vite Plus · aset per halaman"] --> Browser
    HTTP --> Auth["Session · CSRF · RBAC · scope cabang"]
    Auth --> Handler["Handler Rust · dashboard, klinis, POS, inventory, pendukung, laporan"]
    Handler --> Action["Actions · model · transaksi"]
    Action --> Pool["SQLx pool per proses"]
    Pool --> PG[("PostgreSQL · data, session, cache, queue lokal")]
    Handler --> Queue["Queue worker · ekspor PDF POS"]
    Queue --> Pool
    Queue --> Storage["Storage lokal · status dan berkas PDF"]
    Storage --> Handler
    Action --> Events["Event dan kanal private per cabang"]
    Events --> Reverb["Broadcast log lokal · Reverb opsional"]
    Reverb -. konfigurasi realtime .-> Browser
    Queue -. driver opsional .-> SQS["SQS"]
    Auth -. driver opsional .-> Redis[("Redis")]
    Queue -. driver opsional .-> Redis
```

Runtime lokal memakai Rust 1.100.1, Laravel for Rust 0.1.5, Tokio 1.54.1, SQLx 0.9.1, PostgreSQL 17.11, dan Node 24.13.0. PostgreSQL menjadi sumber data utama, session store, cache store, dan antrean database. Development menjalankan server dan worker di bawah Nodemon serta Vite dalam proses terpisah. Dockerfile menggunakan build Rust release dan user non-root. Compose menyediakan PostgreSQL 17 dan Redis 7. CI menguji PostgreSQL 18. Konfigurasi reverse proxy, data lapangan browser, deployment produksi, dan endpoint integrasi eksternal belum tersedia untuk pengukuran.

## Baseline PostgreSQL

Mesin audit memiliki 8 core dan RAM 8 GiB. Database proyek berisi sekitar 3 juta pembayaran, invoice, item invoice, dan alokasi pembayaran. Modul lain memiliki volume lokal jauh lebih rendah. Statistik kumulatif yang terlihat mencatat sekitar 4,50 GB file sementara, 1,83 GB WAL, dan nol deadlock. Snapshot tidak menunjukkan lock yang menunggu atau transaksi lain berumur lebih dari 30 detik. Observasi tersebut hanya berlaku pada waktu pengambilan data. Tidak ada replika yang terlihat.

- Konfigurasi teramati mencakup `shared_buffers=128MB`, `effective_cache_size=4GB`, `work_mem=4MB`, dan `maintenance_work_mem=64MB`.
- `max_connections=100`, `max_worker_processes=8`, `max_parallel_workers=8`, dan `max_parallel_workers_per_gather=2`. Pool Laravel menggunakan default maksimum 10 per koneksi/proses dalam baseline staging. Kapasitas harus dihitung untuk gabungan web, worker, dan koneksi operasional.
- `random_page_cost=4`, `effective_io_concurrency=0`, `checkpoint_timeout=5min`, `max_wal_size=1GB`, autovacuum aktif dengan tiga worker. Disk lokal hampir penuh. Setelah database benchmark dibersihkan, host memiliki sekitar 2,3 GiB ruang kosong dan memakai sekitar 5 GiB swap. Dua sampel disk menunjukkan 460–2.317 operasi/detik pada aktivitas host gabungan, tanpa atribusi per proses. Statistik dead tuple merupakan estimasi dan belum mengukur bloat. Latensi I/O, swap pada jam sibuk, dan efektivitas vacuum produksi memerlukan pengamatan host deployment.
- Katalog menampilkan 307 indeks. Enam kelompok berbagi signature key/predicate, pada `medical_records`, `invoice_items`, `handovers`, `incomes`, `expenses`, dan `doctor_schedules`. Sebagian pasangan memiliki semantik constraint unik berbeda. Tidak ada indeks yang dihapus.
- Indeks covering kasir dan invoice sudah terdaftar. Planner tetap memilih parallel sequential scan untuk beberapa agregat dengan rentang sangat lebar. Penggunaan BRIN, GIN, partisi, atau summary persisten belum diuji dengan distribusi data dan biaya tulis yang sesuai.

`EXPLAIN (ANALYZE, BUFFERS)` dilakukan read-only pada query terpilih. Rentang laporan luas membaca 3 juta pembayaran. Sebelum perubahan, median tiga pengukuran sekitar 99 ms untuk COUNT ledger, 7.806 ms untuk metode pembayaran, dan 8.714 ms untuk grafik harian. Sesudah perubahan, median agregasi gabungan 8.436 ms dan hitungan non-POS &lt;1 ms, sekitar 49% lebih rendah dibanding jumlah median ketiga query awal. Query agregasi transaksi harian terpisah masih sekitar 8.127 ms pada median tiga pengukuran. Planner membaca heap pembayaran sekitar 65 ribu blok per agregat metode/hari pada contoh awal. Hasil SQL berdiri sendiri, sehingga penjumlahan durasi menggambarkan kerja SQL sekuensial dan tidak mewakili durasi HTTP saat query dijalankan paralel.

### Tindak lanjut laporan Kasir dan Transaksi

Untuk cabang Cerme dan rentang 1 Januari–7 Desember 2026, query awal menggunakan parallel sequential scan dengan waktu 7.444 ms untuk Kasir dan 6.999 ms untuk Transaksi. Optimasi pertama memakai index-only scan per cabang dan potongan 31 hari. Dalam tiga pengukuran, median Kasir 882 ms (729–4.670 ms) dan median Transaksi 1.346 ms (1.273–1.569 ms). Log HTTP lanjutan mencatat 1,28 detik untuk Kasir dan 1,34 detik untuk Transaksi.

Optimasi berikutnya memakai agregasi paralel melalui indeks covering yang sama. Hanya transaksi agregasi kedua laporan yang menurunkan `random_page_cost` ke 1 dan memakai custom plan untuk rentang serta cabang aktual. Tiga sampel pada cabang dan rentang yang sama mencatat median SQL Kasir 490 ms (378–921 ms) dan Transaksi 344 ms (334–355 ms), dengan dua worker paralel per query pada pengukuran. Durasi HTTP dapat berbeda saat cache dingin atau worker sibuk.

Perbandingan `EXCEPT ALL` dua arah di snapshot yang sama menghasilkan nol perbedaan untuk keduanya. Tes HTTP menguji batas tengah malam antarpotongan, akhir tanggal inklusif, status pembayaran dan invoice, nominal, dan cakupan cabang. Tes juga mencakup agregat semua cabang. Tidak diperlukan migrasi tambahan.

### Ringkasan harian untuk dua laporan

Log HTTP lanjutan menunjukkan bahwa agregasi paralel masih bervariasi, mencapai 2,28 detik pada Kasir dan 1,06 detik pada Transaksi. Migrasi `2026_12_07_000039_add_daily_report_totals` mengisi tabel ringkasan per cabang, tanggal, dan shard. Trigger statement-level menyimpan delta insert, update, delete, dan truncate dalam transaksi yang sama dengan sumber. Shard diturunkan dari UUID untuk membagi kontensi penulisan. Nominal tetap `numeric` sampai dikonversi ke tipe respons semula. Baris detail dan pagination tetap membaca tabel sumber.

Migrasi diterapkan di PostgreSQL lokal. Backfill menahan penulisan invoice dan pembayaran selama sekitar 20 detik, dengan batas tunggu perolehan lock 5 detik. Pembacaan tetap tersedia. Kedua tabel ringkasan berisi 23.360 baris pembayaran dan 5.840 baris invoice. Pada rentang Cerme yang sama, median tiga sampel SQL ialah 15,0 ms untuk Kasir (14,1–39,4 ms) dan 4,5 ms untuk Transaksi (3,6–5,5 ms). Perbandingan dengan tabel sumber melalui `EXCEPT ALL` dua arah memberi nol perbedaan. Ini mengukur agregasi SQL, di luar waktu HTTP, detail, dan pagination.

Tujuh tes regresi laporan dan POS lulus, termasuk perubahan status, tanggal, cabang, delete, dan rollback. Dalam satu perbandingan staging dengan 100 pembayaran paralel, P95 pembayaran 186,53 ms dengan trigger aktif dan 176,45 ms pada kontrol tanpa trigger. Masing-masing menghasilkan 100 invoice lunas dan 100 alokasi dengan nilai Rp12.500.000. Kontrol hanya berjalan pada database disposable.

Untuk deploy, jalankan migrasi sebelum mengalihkan trafik ke versi yang membaca ringkasan. Jadwalkan backfill saat beban tulis rendah. Untuk rollback aplikasi, gunakan artefak sebelumnya yang membaca tabel sumber. Jika trigger perlu dihentikan, alihkan pembacaan ke versi tersebut terlebih dahulu dan isi ulang ringkasan sebelum pemakaian kembali.

## Perubahan yang diterapkan

- **Laporan Keuangan.** PostgreSQL menghitung nominal dan jumlah pembayaran per hari/metode melalui satu scan. Agregat antara memakai `numeric`, lalu dikonversi ke tipe respons semula. Jumlah baris pembayaran diambil dari breakdown yang sama. Total dan grafik non-POS, status, filter tanggal/cabang, limit grafik, dan format respons tetap memakai aturan yang sama. Fixture staging mengonfirmasi output ringkasan dan grafik sama sebelum dan sesudah. Ledger ber-offset sangat dalam masih perlu profil khusus.
- **RBAC bersama.** Pengambilan cabang pengguna memakai satu subquery assignment di dalam query model Branch. Filter cabang aktif dan belum dihapus tetap berlaku. Ini menghilangkan satu round trip untuk pengguna dengan assignment pada jalur shared Inertia yang memakai fungsi tersebut.
- **Nomor pembayaran POS.** Uji tulis menemukan HTTP 500 di PostgreSQL akibat collision pada unique constraint nomor pembayaran. Prefiks delapan karakter UUIDv7 hanya memuat bagian waktu, sehingga tidak unik selama satu interval sekitar 65 detik. Nomor baru memakai prefiks `PAY-` dan seluruh 32 karakter heksadesimal dari ID pembayaran. Kolom 64 karakter sudah mencukupi. Nomor historis tetap dapat dibaca, dan string API tetap bertipe sama.
- **Pagination laporan.** Aritmetika offset/limit memakai operasi saturating untuk nilai ekstrem. Laporan Transaksi langsung mengembalikan baris kosong jika offset melampaui total hasil agregasi, sehingga tidak menjalankan scan offset yang sia-sia. Perlindungan ini berlaku tanpa menetapkan batas halaman buatan.
- **Validasi dan pengukuran.** Tes HTTP menambah fixture pendapatan, pengeluaran, status pembayaran, lintas cabang, dan batas halaman. Skrip loopback menyediakan inventaris HTTP, perbandingan beban baca, dan skenario login terpisah.

Perubahan tidak memerlukan migrasi, indeks baru, dependency baru, atau perubahan konfigurasi database proyek. Rollback melalui deploy artefak sebelum perubahan sumber. Bila rollback source, pulihkan hunk terkait pada `src/actions/reports.rs`, `src/actions/rbac.rs`, atau `src/actions/pharmacy_pos.rs` bersama tesnya. Rollback generator pembayaran mengembalikan risiko collision. Artefak lama masih dapat membaca dan menampilkan nomor baru yang sudah tersimpan. Migrasi historis `000036`–`000038` tidak termasuk rollback ini.

## Benchmark HTTP staging

PostgreSQL sementara memiliki 250.000 invoice dan pembayaran sintetis dengan item dan alokasi, rentang transaksi satu tahun, dan akun seed. Profile menggunakan binary debug, loopback, koneksi HTTP pendek, satu session autentikasi bersama, dan tiga putaran per klien. Tujuh jalur dibaca per putaran, meliputi dashboard, pencarian pasien, POS, kasir, pendapatan, transaksi, dan keuangan. Masing-masing tahap memakai dataset yang sama. Tes login per klien dijalankan terpisah. Angka adalah sampel dari satu perbandingan dan sensitif terhadap cache serta aktivitas host.

| Klien baca | Permintaan / versi | P50 sebelum → sesudah (ms) | P95 sebelum → sesudah (ms) | P99 sebelum → sesudah (ms) | Request/detik sebelum → sesudah |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 21 | 13,50 → 13,06 | 59,14 → 24,75 | 233,03 → 83,99 | 38,55 → 63,40 |
| 10 | 210 | 23,00 → 22,58 | 73,35 → 71,12 | 105,61 → 77,81 | 298,53 → 341,85 |
| 50 | 1.050 | 104,18 → 100,16 | 314,59 → 448,95 | 371,35 → 617,32 | 342,91 → 322,21 |
| 100 | 2.100 | 231,85 → 233,40 | 728,84 → 644,92 | 938,09 → 772,45 | 318,51 → 323,59 |

| Metrik | Sebelum | Sesudah | Selisih |
| --- | ---: | ---: | ---: |
| Eksekusi SQL teramati, seluruh tahap | 55.631 | 51.274 | −7,8% |
| Waktu eksekusi SQL kumulatif, seluruh tahap | 45.592 ms | 46.475 ms | +1,9% |
| P95 Keuangan, 100 klien | 595,04 ms | 577,09 ms | −3,0% |
| P95 Dashboard, 100 klien | 946,12 ms | 777,76 ms | −17,8% |
| P95 Transaksi, 100 klien | 522,42 ms | 423,99 ms | −18,8% |
| RSS puncak sampel aplikasi | 80,80 MiB | 82,69 MiB | +2,3% |
| CPU puncak sampel aplikasi, 100% per core | 326,8% | 334,0% | +7,2 poin |
| CPU puncak sampel worker PostgreSQL, 100% per core | 429,0% | 392,2% | −36,8 poin |
| Error HTTP pada jalur baca benchmark | 0 / 3.381 | 0 / 3.381 | 0 |

Waktu SQL kumulatif mencakup eksekusi antar-request yang bertumpuk. CPU dan RSS adalah maksimum sampel 1 detik, bukan peak presisi atau ukuran konsumsi rata-rata. Koneksi PostgreSQL teramati 10 kemudian 20 saat kedua proses staging masih hidup, sehingga sampel koneksi gabungan tidak dapat dipakai untuk menyimpulkan perubahan pool per instance.

Semua 14 laporan mengembalikan HTTP 200. Dua URL Rekam Medis mengembalikan 403 untuk akun admin benchmark lalu 200 untuk akun dokter yang memiliki izin. Pada skenario login burst terpisah, limit lima permintaan per menit per klien memicu 429. Pada tahap 10 klien, 4 login memperoleh redirect sukses dan 6 terkena limit karena satu login tahap sebelumnya masih dihitung. Tahap 50 dan 100 saat bucket masih aktif seluruhnya terkena limit. Tes ini memverifikasi perlindungan login dan belum mengukur kapasitas login dari banyak IP. Uji 500 klien belum dijalankan pada host ini.


### Profil per endpoint

Tiga request berurutan per endpoint di staging setelah login. Kolom query menghitung eksekusi SQL per request dari snapshot `pg_stat_statements`. Payload merupakan byte JSON Inertia tanpa kompresi.

| Endpoint | Query/request awal → akhir | Median HTTP awal → akhir (ms) | Payload (byte) |
| --- | ---: | ---: | ---: |
| Dashboard | 31 → 29 | 18,15 → 18,68 | 3.582 |
| Pencarian pasien | 11 → 10 | 4,07 → 3,66 | 2.291 |
| Kasir/POS | 20 → 19 | 6,72 → 7,06 | 23.947 |
| Laporan Kasir | 14 → 13 | 6,73 → 6,44 | 2.717 |
| Pendapatan halaman 2 | 12 → 11 | 7,32 → 5,12 | 4.519 |
| Transaksi halaman 2 | 12 → 11 | 12,06 → 11,55 | 8.058 |
| Keuangan | 15 → 13 | 13,32 → 16,89 | 7.482 |


### Uji tulis POS

Staging menjalankan dua tahap per level. Klien membuat invoice sintetis yang berbeda, lalu masing-masing mengirim satu pembayaran kas Rp125.000. HTTP 302 merupakan respons sukses, dan PostgreSQL memverifikasi status lunas, idempotency key, jumlah alokasi, dan nilai alokasi untuk setiap tahap. Baseline tulis memakai versi setelah optimasi query dan sebelum perbaikan nomor pembayaran.

| Klien | Invoice berhasil awal → akhir | Pembayaran berhasil awal → akhir | P95 pembuatan akhir (ms) | P95 pembayaran akhir (ms) | Total alokasi akhir |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1 → 1 | 1 → 1 | 17,08 | 35,09 | Rp125.000 |
| 10 | 10 → 10 | 0 → 10 | 55,29 | 33,73 | Rp1.250.000 |
| 50 | 50 → 50 | 0 → 50 | 51,70 | 71,99 | Rp6.250.000 |
| 100 | 100 → 100 | 0 → 100 | 150,18 | 89,40 | Rp12.500.000 |

Total 161 invoice dan 161 pembayaran berhasil setelah perbaikan. Skenario memakai satu cabang, pembayaran kas, dan satu session autentikasi bersama. Uji menilai pembayaran invoice berbeda. Skenario retry dua kali untuk kunci yang sama ditangani tes regresi terpisah.

## Frontend, pemrosesan latar, dan reliabilitas

- Sampel HTTP lokal `/up`, `/api/version`, dan `/login` mengembalikan 200 dengan `X-Request-Id`. Login mengirim `Vary: X-Inertia`. Tiga respons sampel tidak menampilkan `Content-Encoding`. Kebijakan kompresi untuk payload besar dan cache reverse proxy produksi belum diukur.
- Build memecah aset per halaman. Entry JavaScript 363,22 kB mentah atau 112,86 kB gzip dan CSS 81,38 kB atau 13,73 kB gzip. Scene terrain sekitar 165,41 kB mentah. Font Plus Jakarta Sans berasal dari Bunny Fonts. Biaya eksekusi, gambar, layout shift, cache browser, dan Core Web Vitals belum diukur dengan trace browser autentikasi atau RUM.
- Navigasi dan filter laporan memakai Inertia. Monitor antrean melakukan partial reload sekitar setiap lima detik. Pengujian koneksi Reverb/SQS nyata, reconnect, dan failover belum dilakukan. Broadcast lokal memakai log dan kanal produksi dikendalikan per pengguna/cabang.
- PDF POS sudah diantrekan. Job melakukan batch offset hingga batas hasil 100.000, memfilter tanggal setelah mengambil invoice, menyimpan semua isi halaman PDF di memori, dan memakai operasi filesystem sinkron. Status/download berkas berada di disk lokal. Akses status/download perlu pemeriksaan kepemilikan dan cabang dalam tindak lanjut keamanan yang diuji tersendiri. Belum ada pengukuran puncak RSS job, durasi render PDF, queue wait, atau kapasitas multi-worker.
- Pemeriksaan kode mempertahankan transaksi pembayaran, idempotency key, guard/CSRF, dan scope cabang. Belum ada simulasi putus koneksi, graceful failover worker, latihan restore, atau pemeriksaan RPO/RTO. [Runbook backup dan restore](BACKUP_RESTORE.md)

## Hasil regresi

Seluruh 21 tes Rust lulus di database regresi terisolasi setelah migrasi, termasuk alur klinis menuju pembayaran, RBAC, ketepatan nominal dan grafik, serta retry pembayaran. Test browser manual tidak digunakan untuk menyimpulkan Core Web Vitals. Typecheck, lint/format, serta build frontend lulus. Typecheck Canvas lulus. `cargo fmt --check` dan `cargo clippy --all-targets -- -D warnings` masih melaporkan masalah yang sudah ada pada repo. Clippy melaporkan 13 temuan pada lokasi di luar perubahan yang diuji.

## Roadmap

1. **Critical · kapasitas disk.** Tetapkan ambang disk/WAL/temp dan ukur I/O di staging representatif sebelum memperbesar data uji. Hindari operasi maintenance yang membuat salinan besar pada volume sempit.
2. **High · jalur agregasi dan tail latency.** Profil ulang Keuangan, Transaksi, dashboard, dan Kasir dengan banyak cabang, strategi rentang tanggal, serta distribusi data produksi yang telah disanitasi. Hitung persentase visibility map dan biaya write sebelum mengubah indeks atau autovacuum. Evaluasi summary inkremental hanya jika volume dan SLO terukur mendukungnya.
3. **High · file dan queue.** Uji akses export per pengguna/cabang, pindahkan filter tanggal ke query dengan tes kompatibilitas, pertimbangkan cursor batch, dan ukur memori/I/O untuk export besar. Pisahkan worker berat bila queue latency dan backlog membuktikan kebutuhan.
4. **Medium · indeks mirip dan koneksi.** Uji dependensi constraint, penggunaan per query, dan write amplification pada kandidat indeks. Ukur acquire latency dan worker saturation per proses sebelum menyesuaikan pool. Ukur efek Redis secara A/B pada session/cache dengan key environment, tenant, cabang, dan filter.
5. **Medium · observability dan browser.** Kumpulkan histogram HTTP berdasarkan route template/status dan korelasikan dengan `X-Request-Id` bawaan. Gunakan query ID `pg_stat_statements` di staging, logging terstruktur, dan tracing sampel bila collector disetujui. Tambahkan queue wait/error, penggunaan pool, lock waits, cache hit ratio, CPU/RSS/disk, serta trace browser autentikasi dan Core Web Vitals sebelum optimasi UI.
6. **Low · produksi.** Ulangi pengujian di staging setara produksi dengan build release, reverse proxy/TLS, dataset multi-cabang, dan beberapa siklus uji. Ukur login dari beberapa sumber, skenario pembayaran campuran (deposit, refund, dan retry paralel), recovery worker, restore terisolasi, dan skala 500 klien jika kapasitas memungkinkan.

### Mengulang pengukuran

Jalankan pada staging loopback dengan PostgreSQL terpisah serta akun seed non-produksi. Gunakan origin staging, misalnya port 18080, dan set `RAHMIE_BENCH_USER` serta `RAHMIE_BENCH_PASSWORD` di environment shell. Versi sebelahnya memakai dataset dan parameter yang sama.

```sh
python3 scripts/performance_http.py --base http://127.0.0.1:18080 --users 1 --inventory
python3 scripts/performance_http.py --base http://127.0.0.1:18080 --users 1 10 50 100 --rounds 3
python3 scripts/performance_http.py --base http://127.0.0.1:18080 --users 1 10 --login-per-client
# Hanya instance dan database rahmie_audit yang dapat dibuang. Perintah ini membuat transaksi sintetis.
python3 scripts/performance_pos.py --base http://127.0.0.1:18082 --postgres-port 55441 --clients 1 10 50 100
```

Jalankan `psql -X -f scripts/performance_postgres.sql` terhadap target staging dengan koneksi yang sudah dipilih. Skrip membaca snapshot status PostgreSQL, queue database, dan statistik berdasarkan query ID jika ekstensi aktif. Ambil snapshot sebelum dan sesudah, lalu bandingkan `calls`, `total_exec_time`, block reads, dan temp blocks. Gunakan `EXPLAIN (ANALYZE, BUFFERS)` pada SELECT target yang sama, simpan observasi cold/warm terpisah, dan nonaktifkan logging binding sensitif. Padukan statistik koneksi/lock/wait dengan metrik host dan queue. Jalankan migrasi dan `cargo test --locked` dengan DATABASE_URL database regresi terisolasi, lalu jalankan `npm run types:check`, `npm run check`, serta `npm run build`.

## Verifikasi data dan ekspor laporan

Audit lanjutan mencakup 14 rute laporan. Staging menggunakan PostgreSQL terpisah dengan 1.000 transaksi sintetis dan data uji untuk farmasi, perawatan, gudang, SDM, kasir, keuangan, dan kunjungan. Semua rute mengembalikan HTTP 200 dengan data. Pemeriksaan mencocokkan nominal desimal, komisi, stok, antrean, piutang, dan sampel data antarcabang. Pilihan cabang dan gudang mengikuti penugasan pengguna. Order pagination memakai pembeda ID bila nilai utama sama.

Sebanyak 59 bentuk query diprofil dengan `EXPLAIN (ANALYZE, BUFFERS)` pada PostgreSQL lokal dalam mode baca saja. Query rincian metode pembayaran Keuangan untuk Cerme pada 1 Januari–7 Desember 2026 turun dari satu sampel 11,07 detik ke 1,41–3,59 detik dalam tiga sampel sesudah perubahan. Perbandingan dua arah dengan `EXCEPT ALL` menemukan nol selisih hasil. SELECT baris Pendapatan halaman 120.000 terukur 451 ms. Dua sampel COUNT Pendapatan yang berbeda terukur 607–810 ms, sehingga laporan dengan rentang lebar masih melampaui target awal. Angka SQL ini mengukur eksekusi statement secara terpisah dari waktu respons HTTP.

Ke-14 pasangan CSV/PDF dibuat melalui fungsi ekspor halaman menggunakan respons Inertia staging. CSV diperiksa terhadap jumlah baris, skema kolom, data uji, UTF-8, serta teks pemicu formula. PDF diperiksa melalui PDFKit, termasuk sampel visual, teks beraksen, nominal desimal, dan kasus tiga halaman. Ekspor mencakup halaman aktif hingga 200 baris. Ekspor Kasir mencakup tabel shift. Sebagian ringkasan PDF menghitung seluruh periode yang dipilih. Font PDF berbasis WinAnsi mengganti karakter di luar cakupannya dengan tanda tanya. Tombol ekspor mengikuti izin `reports.export` melalui antarmuka, sementara akses ke data mengikuti `reports.view` dan scope pada server.

Perubahan audit ekspor ini tidak memerlukan migrasi atau perubahan konfigurasi. Rollback menggunakan versi sebelumnya dari handler dan action laporan, halaman laporan, serta generator ekspor terkait. Perbaikan eksekusi query dan pembatasan akses perlu dipertahankan jika rollback hanya untuk masalah tampilan.

### Tindak lanjut query Keuangan

Untuk sesi PostgreSQL `Asia/Jakarta`, Keuangan memakai ringkasan pembayaran harian yang sudah diperbarui dalam transaksi pembayaran. Sesi zona waktu lain memakai query sebelumnya agar tanggal grafik tetap sesuai dengan perilaku sesi. Pada Cerme untuk 1 Januari–7 Desember 2026, satu pengukuran berpasangan mencatat 2.403 ms sebelum perubahan dan 91 ms sesudah perubahan. Tiga eksekusi berparameter sesudah perubahan dengan generic plan mencatat 63,35, 15,57, dan 15,37 ms. Rencana eksekusi mengonfirmasi scan tabel pembayaran tidak berjalan untuk sesi `Asia/Jakarta`.

Perbandingan dua arah mencatat nol selisih hasil untuk Cerme pada sesi `Asia/Jakarta` dan UTC, serta tanpa filter cabang pada sesi `Asia/Jakarta`. Angka tersebut adalah waktu SQL lokal. Perubahan menggunakan tabel ringkasan yang sudah ada melalui migrasi 000039, sehingga tidak menambah migrasi baru.

## Tindak lanjut POS

Profil PostgreSQL lokal pada sekitar 3 juta invoice menunjukkan daftar dan filter status normal di bawah 2 ms. Sampel pencarian substring nomor invoice melewati batas pengukuran 12 detik dan laporan diskon tanpa filter tanggal memerlukan 6.585 ms sebelum indeks baru. Setelah migrasi `2026_12_07_000040_add_pos_search_report_indexes` indeks trigram terpakai dan sampel pencarian yang sama selesai dalam 164 ms. Rencana laporan diskon yang tidak memiliki hasil selesai dalam kurang dari 1 ms dengan indeks parsial. Indeks trigram menempati 88 MB di database lokal dan kedua indeks parsial berukuran 8 KB per indeks pada distribusi data ini. Indeks dibangun konkuren.

Pada staging sintetis dengan sekitar 81.000 invoice, median lima request pencarian turun dari 42,82 menjadi 13,17 ms dan laporan diskon dari 9,54 menjadi 3,23 ms. Median pembukaan POS tercatat 11,98 ms sebelum dan 12,89 ms sesudah. Rentang laporan penjualan yang semula mengembalikan halaman kosong menghasilkan 25 baris setelah tanggal WIB diterapkan di SQL sebelum pagination. Urutan laporan menggunakan tanggal invoice dan ID. Panel dan data sumber CSV memakai endpoint yang sama, sementara job PDF memakai query bersama dengan cursor tanggal dan ID. Perbandingan ekspor mengonfirmasi urutan dan jumlah 6.882 nomor invoice di 238 halaman PDF cocok dengan data sumber CSV. PDF menampilkan waktu WIB. Filter cabang dipertahankan dan pembacaan POS membutuhkan cabang yang diizinkan.

Uji tulis dilakukan dengan indeks baru pada staging. Pada 1, 10, dan 50 klien serentak, seluruh 61 invoice sintetis lunas dengan satu alokasi dan idempotency key per pembayaran. Total alokasi Rp7.625.000. P95 pembuatan invoice dan pembayaran kas pada 50 klien masing-masing 88,98 dan 69,61 ms. Nilai estimasi jumlah invoice pada antarmuka POS masih menggunakan statistik tabel. Rollback kode dapat dilakukan terpisah. Bila indeks perlu dilepas, jalankan `DROP INDEX CONCURRENTLY` untuk ketiga indeks POS tersebut melalui migrasi operasional berikutnya.

## Tindak lanjut Keuangan · 8 Desember 2026

SQLx menginisialisasi sesi PostgreSQL dalam UTC. Pengukuran sebelumnya di `psql` memakai zona default server `Asia/Jakarta`, sehingga hanya mengukur jalur ringkasan untuk zona tersebut. Pada sesi aplikasi, query masih membaca pembayaran mentah sepanjang rentang untuk membentuk tanggal grafik.

Total metode pembayaran sekarang selalu membaca `report_daily_payments`. Grafik sesi UTC dengan format tanggal ISO mengambil batas bawah dari 62 tanggal pembayaran berisi data yang paling baru dan membaca satu tanggal sebelumnya untuk mencakup sumbangan pada batas hari. Dua tanggal sumber dapat masuk ke satu tanggal grafik UTC, sehingga 62 tanggal sumber cukup untuk menentukan 31 tanggal grafik ketika semuanya tersedia. Sesi Jakarta tetap memakai ringkasan untuk grafik. Zona atau format sesi lain tetap memakai perhitungan tanggal grafik sebelumnya.

Untuk Cerme pada 1 Januari–8 Desember 2026, pengujian read-only dengan generic plan mencatat SQL lama 2.114–2.260 ms (dua sampel) dan SQL baru 218–233 ms (tiga sampel). Perbandingan dua arah menghasilkan nol selisih untuk UTC ISO, Jakarta ISO, UTC dengan format DMY, dan America/New_York. Pengukuran tambahan juga mencakup rentang pendek, hasil kosong, dan pemanggilan tanpa filter cabang. Perubahan menggunakan ringkasan yang sudah tersedia dan tidak membutuhkan migrasi atau perubahan konfigurasi PostgreSQL.

Regresi Keuangan dan laporan operasional lulus. Lima request Keuangan terautentikasi pada staging terpisah dengan 15.000 transaksi sintetis mengembalikan HTTP 200, masing-masing dengan 31 tanggal grafik. Median HTTP staging 12,8 ms.
