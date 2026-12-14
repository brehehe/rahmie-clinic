# Infrastructure & Observability — Phase 1

> **Status**: Implemented & Verified (Local/Config Baseline)  
> **Tanggal**: 3 Desember 2026

## 1. Cargo Features & Runtime Services
- `laravel-rust = "0.1"` (`0.1.5`) dikonfigurasi dengan features:
  - `database-postgres`: PostgreSQL via SQLx + pooling.
  - `redis`: Redis client untuk cache, queue, session, dan distributed lock.
  - `sqs`: Queue driver kompatibel SQS (opsional untuk cloud).
  - `reverb`: Local WebSocket server (`laravel reverb:start`) kompatibel Pusher protocol.

## 2. Konfigurasi Redis & Cache Key Scoping
- Konfigurasi didefinisikan di `src/config/redis.rs` (`Redis::from_env(env)`), menyediakan koneksi `default` (`REDIS_DB`, default `0`) dan `cache` (`REDIS_CACHE_DB`, default `1`).
- Helper penamaan key berada di `src/support/cache_keys.rs`:
  - Format: `rahmie:{env}:{scope}:{company_id}:{branch_id}:{resource}`
  - Mencegah tabrakan data antar-environment dan antar-cabang.
  - **Aturan Integritas**: PostgreSQL tetap menjadi *source of truth* untuk saldo keuangan, deposit, dan stok fisik.

## 3. Queue, Reverb & Scheduler
- **Queue**: Worker dijalankan via `cargo run -- queue:work --queue=critical,default,broadcasts,notifications,reports,exports,integrations,maintenance`.
- **Reverb & Channels**:
  - `src/routes/channels.rs` telah menghapus `example-channel` (`async || true`) dan menggantinya dengan otorisasi `users.{id}` (private channel terautentikasi).
  - Channel cabang (`branches.{branch_id}.{department}`) akan diaktifkan pada Phase 3 setelah tabel `branches` & `user_branches` tersedia.
- **Scheduler**: Terdaftar di `src/console/mod.rs` (`#[schedule::tasks]`) untuk menjalankan command/job idempotent.
- **Health Check**: Endpoint `/up` aktif melalui `src/app.rs`.

## 4. Docker & Deployment Files
- `docker-compose.yml`: Menyediakan `postgres:17-alpine` (bound ke `127.0.0.1:5432`) dan `redis:7-alpine` (`127.0.0.1:6379`) dengan healthcheck & persistent volume.
- Deployment aplikasi dengan Docker memerlukan volume persisten pada `/app/storage` untuk foto klinis privat. Jalankan [migrasi foto lama](SECURITY.md#foto-klinis) sebelum mengganti direktori publik deployment lama.
- `Dockerfile`: Multi-stage build (`frontend-builder` -> `rust-builder` -> `runtime` non-root user `rahmie` dengan `HEALTHCHECK /up`).
