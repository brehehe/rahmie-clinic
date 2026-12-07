#!/usr/bin/env python3
"""Measure Rahmie HTTP responses against a separately seeded loopback staging server."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from copy import copy
from http.cookiejar import CookieJar
import json
import math
import os
from pathlib import Path
import re
from time import perf_counter
from urllib.error import HTTPError, URLError
from urllib.parse import unquote, urlencode, urlsplit
from urllib.request import HTTPCookieProcessor, HTTPRedirectHandler, Request, build_opener


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def session():
    cookies = CookieJar()
    return build_opener(HTTPCookieProcessor(cookies), NoRedirect()), cookies


def request(client, base, path, data=None, headers=None):
    req = Request(base + path, data=data, headers=headers or {})
    start = perf_counter()
    try:
        with client.open(req, timeout=35) as response:
            body = response.read()
            return response.status, body, response.headers, (perf_counter() - start) * 1000
    except HTTPError as error:
        with error:
            return error.code, b"", error.headers, (perf_counter() - start) * 1000
    except (TimeoutError, URLError):
        return 0, b"", {}, (perf_counter() - start) * 1000


def login(client, cookies, base):
    status, body, _, elapsed = request(client, base, "/login")
    if status != 200:
        return None, status, elapsed
    payload = re.search(rb'<script data-page="app" type="application/json">(.*?)</script>', body, re.S)
    if payload is None:
        return None, status, elapsed
    page = json.loads(payload.group(1))
    token = next((c.value for c in cookies if c.name == "XSRF-TOKEN"), None)
    if not token:
        return None, 0, 0
    status, _, headers, elapsed = request(
        client, base, "/login",
        data=urlencode({"identifier": os.environ["RAHMIE_BENCH_USER"],
                        "password": os.environ["RAHMIE_BENCH_PASSWORD"]}).encode(),
        headers={"X-Inertia": "true", "X-XSRF-TOKEN": unquote(token),
                 "Content-Type": "application/x-www-form-urlencoded"},
    )
    if status not in (302, 303) or urlsplit(headers.get("Location", "")).path not in ("/dashboard", "/pos"):
        return None, status, elapsed
    return page.get("version"), status, elapsed


def summary(rows, seconds):
    durations = sorted(r[0] for r in rows)
    sizes = sorted(r[2] for r in rows if r[1])
    percentiles = {f"p{p}_ms": round(durations[math.ceil(len(durations) * p / 100) - 1], 2)
                   for p in (50, 95, 99)}
    return {**percentiles, "requests": len(rows), "errors": sum(not r[1] for r in rows),
            "p50_bytes": sizes[(len(sizes) - 1) // 2] if sizes else None,
            "requests_per_second": round(len(rows) / seconds, 2) if seconds else None}


def run(base, routes, users, rounds, authenticated):
    def worker(_):
        client, cookies = session()
        if authenticated is None:
            version, status, elapsed = login(client, cookies, base)
            rows = [("POST /login", elapsed, version is not None, 0, status)]
            if version is None:
                return rows
        else:
            version, login_cookies = authenticated
            for cookie in login_cookies:
                cookies.set_cookie(copy(cookie))
            rows = []
        headers = {"X-Inertia": "true", "X-Inertia-Version": version}
        for _ in range(rounds):
            for path in routes:
                status, body, response_headers, elapsed = request(client, base, path, headers=headers)
                valid = status == 200 and (
                    response_headers.get("X-Inertia") == "true" or path in ("/api/version", "/up")
                )
                rows.append((path, elapsed, valid, len(body), status))
        return rows

    start = perf_counter()
    with ThreadPoolExecutor(max_workers=users) as pool:
        results = [row for batch in pool.map(worker, range(users)) for row in batch]
    wall = perf_counter() - start
    grouped = {}
    for path, elapsed, valid, size, status in results:
        grouped.setdefault(path, []).append((elapsed, valid, size, status))
    return {
        "clients": users, "rounds": rounds,
        "session_mode": "login-per-client" if authenticated is None else "shared-authenticated",
        "overall": summary([row[1:] for row in results], wall),
        "routes": {path: {**summary(rows, None), "status": {
            str(status): sum(row[3] == status for row in rows) for status in sorted({row[3] for row in rows})
        }} for path, rows in grouped.items()},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True, help="Separate loopback staging URL, with a non-8000 port")
    parser.add_argument("--users", nargs="+", type=int, default=[1, 10, 50, 100])
    parser.add_argument("--rounds", type=int, default=1)
    parser.add_argument("--inventory", action="store_true", help="Visit each URL referenced in the sidebar")
    parser.add_argument("--login-per-client", action="store_true", help="Measure simultaneous logins too")
    parser.add_argument("--routes", nargs="+", help="Override the default read-only GET journeys")
    args = parser.parse_args()
    url = urlsplit(args.base)
    if url.scheme != "http" or url.hostname not in ("127.0.0.1", "::1", "localhost") or url.port in (None, 8000):
        parser.error("Point --base at a dedicated loopback staging port")
    if url.path not in ("", "/") or url.query or url.fragment or url.username or url.password:
        parser.error("Use the staging origin without a path or credentials")
    if not 1 <= min(args.users) <= max(args.users) <= 500 or args.rounds < 1:
        parser.error("Use 1–500 users and at least one round")
    if not os.getenv("RAHMIE_BENCH_USER") or not os.getenv("RAHMIE_BENCH_PASSWORD"):
        parser.error("Set RAHMIE_BENCH_USER and RAHMIE_BENCH_PASSWORD for the seeded staging account")
    routes = args.routes or [
        "/dashboard", "/patients?search=tes", "/pos", "/reports/cashier",
        "/reports/incomes?page=2", "/reports/transactions?page=2", "/reports/finance",
    ]
    if args.inventory:
        sidebar = Path(__file__).resolve().parents[1] / "resources/js/components/layout/sidebar.tsx"
        routes = list(dict.fromkeys(re.findall(r"href: '(/[^']+)'", sidebar.read_text()))) + ["/api/version", "/up"]
    if any(not path.startswith("/") or path.startswith("//") or urlsplit(path).netloc for path in routes):
        parser.error("Routes must be relative to the staging origin")
    base = args.base.rstrip("/")
    authenticated = None
    if not args.login_per_client:
        client, cookies = session()
        version, status, _ = login(client, cookies, base)
        if version is None:
            parser.error(f"Staging login failed with HTTP {status}")
        authenticated = version, cookies
    print(json.dumps([run(base, routes, users, args.rounds, authenticated) for users in args.users], indent=2))


if __name__ == "__main__":
    main()
