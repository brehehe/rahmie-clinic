#!/usr/bin/env python3
"""Exercise invoice creation and cash payment on a disposable, seeded loopback staging instance."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from copy import copy
import json
import os
import subprocess
from time import perf_counter
from urllib.parse import unquote, urlsplit
from uuid import uuid4

from performance_http import login, request, session, summary


def run(base, psql, clients, version, login_cookies):
    prefix = f"STAGEPOS-{uuid4().hex}-"

    def post(path, data):
        client, cookies = session()
        for cookie in login_cookies:
            cookies.set_cookie(copy(cookie))
        token = next(cookie.value for cookie in cookies if cookie.name == "XSRF-TOKEN")
        status, body, _, elapsed = request(
            client, base, path, data=json.dumps(data).encode(),
            headers={"X-Inertia": "true", "X-Inertia-Version": version,
                     "X-XSRF-TOKEN": unquote(token), "Content-Type": "application/json",
                     "Referer": f"{base}/pos"},
        )
        return elapsed, status in (302, 303), len(body), status

    def create(index):
        return post("/pos/invoices", {"patient_id": None, "items": [
            {"item_type": "treatment", "source_id": str(uuid4()), "description": prefix + str(index),
             "qty": 1, "unit_price": "125000.00"}
        ]})

    def pay(invoice):
        return post(f"/pos/invoices/{invoice}/pay", {
            "payment_method": "cash", "amount": "125000.00", "cash_received": "125000.00",
            "idempotency_key": prefix + invoice, "reference_no": None, "deposit_id": None,
        })

    def execute(operation, values):
        start = perf_counter()
        with ThreadPoolExecutor(max_workers=clients) as pool:
            rows = list(pool.map(operation, values))
        if not rows:
            return None
        return {**summary(rows, perf_counter() - start), "status": {
            str(status): sum(row[3] == status for row in rows) for status in sorted({row[3] for row in rows})
        }}

    creation = execute(create, range(clients))
    invoices = subprocess.check_output(
        [*psql, "-c", f"SELECT invoice_id FROM invoice_items WHERE description LIKE '{prefix}%'"], text=True,
    ).splitlines()
    payment = execute(pay, invoices)
    values = subprocess.check_output([*psql, "-c", f"""
        SELECT count(*), count(*) FILTER (WHERE i.status = 'paid' AND i.paid_amount = 125000),
               count(a.id), count(DISTINCT p.idempotency_key), coalesce(sum(a.allocated_amount), 0)
        FROM invoices i JOIN invoice_items t ON t.invoice_id = i.id
        LEFT JOIN payment_allocations a ON a.invoice_id = i.id
        LEFT JOIN payments p ON p.id = a.payment_id
        WHERE t.description LIKE '{prefix}%'
    """], text=True).strip().split("|")
    return {
        "clients": clients, "invoice_creation": creation, "cash_payment": payment,
        "database": dict(zip(("invoices", "paid", "allocations", "idempotency_keys", "amount"), values)),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True, help="Separate Rahmie staging origin on loopback")
    parser.add_argument("--postgres-port", required=True, type=int, help="Port of disposable PostgreSQL")
    parser.add_argument("--clients", nargs="+", type=int, default=[1, 10, 50, 100])
    args = parser.parse_args()
    url = urlsplit(args.base)
    if url.scheme != "http" or url.hostname not in ("127.0.0.1", "localhost") or url.port in (None, 8000):
        parser.error("Use a separate loopback HTTP staging port")
    if url.path not in ("", "/") or url.query or url.fragment or url.username or url.password:
        parser.error("Supply only the staging origin")
    if args.postgres_port in (0, 5432) or not 1 <= args.postgres_port <= 65535:
        parser.error("Use a separate PostgreSQL port for the disposable rahmie_audit database")
    if not 1 <= min(args.clients) <= max(args.clients) <= 100:
        parser.error("Use 1–100 concurrent staging clients")
    if not os.getenv("RAHMIE_BENCH_USER") or not os.getenv("RAHMIE_BENCH_PASSWORD"):
        parser.error("Set staging credentials in RAHMIE_BENCH_USER and RAHMIE_BENCH_PASSWORD")

    psql = ["psql", "-XAt", "-F", "|", "-v", "ON_ERROR_STOP=1", "-h", "127.0.0.1",
            "-p", str(args.postgres_port), "-d", "rahmie_audit"]
    base = args.base.rstrip("/")
    client, cookies = session()
    version, status, _ = login(client, cookies, base)
    if version is None:
        parser.error(f"Staging login failed with HTTP {status}")
    status, body, _, _ = request(
        client, base, "/pos", headers={"X-Inertia": "true", "X-Inertia-Version": version},
    )
    if status != 200:
        parser.error(f"Staging POS returned HTTP {status}")
    active_branch = json.loads(body)["props"]["auth"].get("activeBranchId")
    branches = subprocess.check_output([*psql, "-c", "SELECT id FROM branches"], text=True).splitlines()
    if active_branch not in branches:
        parser.error("The staging app's active branch differs from the selected fixture database")
    for clients in args.clients:
        print(json.dumps(run(base, psql, clients, version, cookies)), flush=True)


if __name__ == "__main__":
    main()
