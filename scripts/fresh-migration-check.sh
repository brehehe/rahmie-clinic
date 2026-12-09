#!/usr/bin/env bash
# Migrates a throwaway database from zero and runs the full suite against it.
#
# Why: the dev database has accumulated migrations over months. A migration that only works on
# an already-migrated database (or a duplicate prefix that sorts differently on a fresh run) is
# invisible there but breaks the first deploy to an empty environment. Four migration prefixes are
# known duplicates and cannot be renamed, so the ordering they produce must be proven, not assumed.
#
# Usage: scripts/fresh-migration-check.sh [database_name]
# Env:   DATABASE_URL must point at a superuser connection able to create databases.

set -euo pipefail

DB_NAME="${1:-rahmie_fresh_check}"
ADMIN_URL="${DATABASE_URL:-postgres://postgres@127.0.0.1/rahmie}"
BASE_URL="${ADMIN_URL%/*}"
FRESH_URL="${BASE_URL}/${DB_NAME}"

cd "$(dirname "$0")/.."

echo "==> Membuat ulang database ${DB_NAME}"
psql "$BASE_URL/postgres" -v ON_ERROR_STOP=1 -q \
    -c "DROP DATABASE IF EXISTS ${DB_NAME}" \
    -c "CREATE DATABASE ${DB_NAME}"

echo "==> Menjalankan seluruh migrasi dari nol"
DATABASE_URL="$FRESH_URL" cargo run --quiet -- migrate

APPLIED=$(psql "$FRESH_URL" -tAc "SELECT COUNT(*) FROM migrations")
FILES=$(ls database/migrations/*.rs | wc -l | tr -d ' ')
echo "==> Migrasi tercatat: ${APPLIED} dari ${FILES} berkas"
if [ "$APPLIED" != "$FILES" ]; then
    echo "GAGAL: jumlah migrasi yang tercatat tidak sama dengan jumlah berkas." >&2
    exit 1
fi

echo "==> Memeriksa skema identik dengan database acuan"
if [ -n "${SCHEMA_REFERENCE_URL:-}" ]; then
    pg_dump -s --no-owner --no-privileges "$SCHEMA_REFERENCE_URL" \
        | grep -v '^\\\(un\)\?restrict' > /tmp/fresh_schema_ref.sql
    pg_dump -s --no-owner --no-privileges "$FRESH_URL" \
        | grep -v '^\\\(un\)\?restrict' > /tmp/fresh_schema_new.sql
    if ! diff -q /tmp/fresh_schema_ref.sql /tmp/fresh_schema_new.sql > /dev/null; then
        echo "GAGAL: skema database baru berbeda dari acuan." >&2
        diff /tmp/fresh_schema_ref.sql /tmp/fresh_schema_new.sql | head -40 >&2
        exit 1
    fi
    echo "    Skema identik."
else
    echo "    Dilewati (set SCHEMA_REFERENCE_URL untuk membandingkan dengan database lain)."
fi

echo "==> Menjalankan seed dan verifikasi konsistensi"
DATABASE_URL="$FRESH_URL" cargo run --quiet -- db:seed > /dev/null
DATABASE_URL="$FRESH_URL" cargo run --quiet -- db:verify

echo "==> Menjalankan seluruh test pada database baru"
DATABASE_URL="$FRESH_URL" cargo test -- --test-threads=1

echo
echo "Selesai: migrasi, seed, verifikasi, dan test berjalan pada database kosong."
