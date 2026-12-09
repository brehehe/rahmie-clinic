#!/usr/bin/env bash
#
# Uji restore backup (QA-04) — menjalankan prosedur di docs/technical/BACKUP_RESTORE.md §3.
#
# Skrip ini TIDAK PERNAH menyentuh database sumber. Alurnya:
#   1. pg_dump database sumber ke file .dump
#   2. buat database uji terpisah (default: rahmie_restore_test)
#   3. pg_restore ke database uji
#   4. `db:verify --json` pada sumber dan pada hasil restore, lalu bandingkan
#   5. hitung waktu restore untuk memvalidasi RTO
#
# Pemakaian:
#   ./scripts/restore-drill.sh                      # pakai DATABASE_URL dari .env
#   SOURCE_URL=postgres://... ./scripts/restore-drill.sh
#   KEEP=1 ./scripts/restore-drill.sh               # biarkan database uji setelah selesai
#
# Exit code 0 hanya bila jumlah baris dan pemeriksaan konsistensi identik.

set -euo pipefail

cd "$(dirname "$0")/.."

# ---------------------------------------------------------------------------
# Konfigurasi
# ---------------------------------------------------------------------------

SOURCE_URL="${SOURCE_URL:-}"
if [[ -z "$SOURCE_URL" ]]; then
    SOURCE_URL="$(grep -E '^DATABASE_URL=' .env | head -1 | cut -d= -f2- | tr -d '"'"'"'')"
fi
if [[ -z "$SOURCE_URL" ]]; then
    echo "GAGAL: DATABASE_URL tidak ditemukan di .env dan SOURCE_URL tidak diisi." >&2
    exit 1
fi

TEST_DB="${TEST_DB:-rahmie_restore_test}"
KEEP="${KEEP:-0}"
DUMP_DIR="${DUMP_DIR:-storage/app/backups}"
STAMP="$(date +%Y%m%d_%H%M%S)"
DUMP_FILE="${DUMP_DIR}/rahmie_${STAMP}.dump"

# Database tujuan harus berada di server yang sama supaya `pg_restore -d` sederhana. Turunkan URL
# uji dari URL sumber dengan mengganti nama database di segmen terakhir.
TEST_URL="${SOURCE_URL%/*}/${TEST_DB}"
ADMIN_URL="${SOURCE_URL%/*}/postgres"

# ---------------------------------------------------------------------------
# Alat bantu
# ---------------------------------------------------------------------------

info() { printf '\033[1;34m▸\033[0m %s\n' "$*"; }
ok()   { printf '\033[1;32m✔\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m!\033[0m %s\n' "$*"; }
fail() { printf '\033[1;31m✘\033[0m %s\n' "$*" >&2; }

command -v pg_dump >/dev/null || { fail "pg_dump tidak ditemukan"; exit 1; }
command -v pg_restore >/dev/null || { fail "pg_restore tidak ditemukan"; exit 1; }
command -v psql >/dev/null || { fail "psql tidak ditemukan"; exit 1; }

psql_admin() { psql "$ADMIN_URL" -v ON_ERROR_STOP=1 -tAc "$1"; }

cleanup() {
    if [[ "$KEEP" != "1" ]]; then
        psql_admin "DROP DATABASE IF EXISTS \"$TEST_DB\" WITH (FORCE)" >/dev/null 2>&1 || true
    fi
}
trap cleanup EXIT

# ---------------------------------------------------------------------------
# 1. Verifikasi sumber SEBELUM dump
# ---------------------------------------------------------------------------
# Diambil sebelum backup supaya pembandingnya adalah isi database pada saat dump, bukan beberapa
# detik setelahnya. Kalau database sumber masih melayani pengguna, jendela ini tetap bisa bergeser —
# karena itu langkah 4 memeriksa ulang dan memberi tahu bila sumber berubah selama uji.

info "Memverifikasi database sumber"
SOURCE_BEFORE="$(DATABASE_URL="$SOURCE_URL" cargo run --quiet -- db:verify --json 2>/dev/null)"

# ---------------------------------------------------------------------------
# 2. Backup
# ---------------------------------------------------------------------------

mkdir -p "$DUMP_DIR"
info "Membuat backup dari sumber → ${DUMP_FILE}"
BACKUP_START=$(date +%s)
pg_dump --format=custom --no-owner --no-acl "$SOURCE_URL" -f "$DUMP_FILE"
BACKUP_SECONDS=$(( $(date +%s) - BACKUP_START ))
DUMP_SIZE=$(du -h "$DUMP_FILE" | cut -f1)
ok "Backup selesai dalam ${BACKUP_SECONDS}s (${DUMP_SIZE})"

# ---------------------------------------------------------------------------
# 3. Database uji bersih
# ---------------------------------------------------------------------------

info "Menyiapkan database uji \`${TEST_DB}\`"
psql_admin "DROP DATABASE IF EXISTS \"$TEST_DB\" WITH (FORCE)" >/dev/null
psql_admin "CREATE DATABASE \"$TEST_DB\""
ok "Database uji dibuat"

# ---------------------------------------------------------------------------
# 4. Restore
# ---------------------------------------------------------------------------

info "Restore ke ${TEST_DB}"
RESTORE_START=$(date +%s)
# `--exit-on-error` penting: tanpa itu pg_restore melaporkan sukses meski ada tabel yang gagal.
pg_restore --clean --if-exists --no-owner --no-acl --exit-on-error -d "$TEST_URL" "$DUMP_FILE"
RESTORE_SECONDS=$(( $(date +%s) - RESTORE_START ))
ok "Restore selesai dalam ${RESTORE_SECONDS}s"

# ---------------------------------------------------------------------------
# 5. Verifikasi hasil restore
# ---------------------------------------------------------------------------

info "Memverifikasi database hasil restore"
RESTORED_REPORT="$(DATABASE_URL="$TEST_URL" cargo run --quiet -- db:verify --json 2>/dev/null)"

# Apakah sumber masih bergerak selama uji? Kalau ya, selisih belum tentu disebabkan restore.
SOURCE_AFTER="$(DATABASE_URL="$SOURCE_URL" cargo run --quiet -- db:verify --json 2>/dev/null)"
SOURCE_MOVED=0
if [[ "$SOURCE_BEFORE" != "$SOURCE_AFTER" ]]; then
    SOURCE_MOVED=1
fi

if [[ "$SOURCE_BEFORE" == "$RESTORED_REPORT" ]]; then
    ok "Laporan verifikasi identik"
else
    if [[ "$SOURCE_MOVED" == "1" ]]; then
        fail "Sumber berubah selama uji — hasil TIDAK dapat disimpulkan."
        warn "Hentikan aplikasi (dev server / worker) lalu ulangi, atau jalankan uji ini pada snapshot."
    else
        fail "Laporan verifikasi BERBEDA — restore kehilangan atau menggandakan data"
    fi
    diff <(printf '%s\n' "$SOURCE_BEFORE") <(printf '%s\n' "$RESTORED_REPORT") || true
    exit 1
fi

if printf '%s' "$RESTORED_REPORT" | grep -q '"problems":\[\]'; then
    ok "Tidak ada masalah konsistensi"
else
    fail "Hasil restore tidak konsisten:"
    printf '%s\n' "$RESTORED_REPORT"
    exit 1
fi

# ---------------------------------------------------------------------------
# 6. Ringkasan
# ---------------------------------------------------------------------------

printf '\n'
info "Ringkasan uji restore (QA-04)"
printf '  Backup      : %ss (%s)\n' "$BACKUP_SECONDS" "$DUMP_SIZE"
printf '  Restore     : %ss\n' "$RESTORE_SECONDS"
printf '  Database uji: %s\n' "$TEST_DB"
printf '  Dump        : %s\n' "$DUMP_FILE"
printf '\n'
warn "Catat angka di atas sebagai RPO/RTO aktual di docs/technical/BACKUP_RESTORE.md."
warn "Storage privat (storage/app/private) di-backup terpisah — skrip ini hanya menguji database."
