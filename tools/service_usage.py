"""How busy RustDo sharing (hub.rustdo.app) was over the last days, against Cloudflare's free
limits, as Markdown on stdout. Run by .github/workflows/service-usage.yml.

Needs CLOUDFLARE_ANALYTICS_TOKEN (an API token with "Account Analytics: Read") and
CLOUDFLARE_ACCOUNT_ID. Exits 0 even when something can't be read: the report says what.
Sets the GitHub Actions output `warn=true` when a day used more than WARN_AT of a limit.
"""

from __future__ import annotations

import datetime as dt
import json
import os
import sys
import urllib.request

SCRIPT = "rustdo-hub"
DAYS = 7
# Cloudflare's Workers Free plan, per day (Workers requests; Durable Object requests).
FREE_REQUESTS = 100_000
FREE_DO_REQUESTS = 100_000
# Durable Objects storage on the free plan, for the whole account. The service's objects are
# SQLite-backed: durableObjectsStorageGroups only covers the key-value kind (always empty).
FREE_STORAGE = 5 * 1024**3
WARN_AT = 0.6

QUERY = """
query ($account: String!, $start: Date!, $end: Date!, $script: String!) {
  viewer {
    accounts(filter: {accountTag: $account}) {
      workers: workersInvocationsAdaptive(
        limit: 100, filter: {date_geq: $start, date_leq: $end, scriptName: $script}
      ) {
        sum { requests errors }
        dimensions { date }
      }
      objects: durableObjectsInvocationsAdaptiveGroups(
        limit: 100, filter: {date_geq: $start, date_leq: $end}
      ) {
        sum { requests }
        dimensions { date }
      }
      storage: durableObjectsSqlStorageGroups(
        limit: 100, filter: {date_geq: $start, date_leq: $end}
      ) {
        max { storedBytes }
        dimensions { date }
      }
    }
  }
}
"""


def query(token: str, account: str, start: dt.date, end: dt.date) -> dict:
    body = json.dumps(
        {"query": QUERY, "variables": {"account": account, "start": str(start), "end": str(end), "script": SCRIPT}}
    ).encode()
    req = urllib.request.Request(
        "https://api.cloudflare.com/client/v4/graphql",
        data=body,
        headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def per_day(rows: list | None, pick) -> dict[str, int]:
    out: dict[str, int] = {}
    for row in rows or []:
        day = row["dimensions"]["date"]
        out[day] = out.get(day, 0) + int(pick(row) or 0)
    return out


def pct(n: int, limit: int) -> str:
    return f"{n / limit:.0%}"


def size(n: int) -> str:
    for unit in ("bytes", "KB", "MB", "GB"):
        if n < 1024 or unit == "GB":
            return f"{n:.0f} {unit}" if unit == "bytes" else f"{n:.1f} {unit}"
        n /= 1024
    return str(n)


def main() -> int:
    token = os.environ.get("CLOUDFLARE_ANALYTICS_TOKEN", "")
    account = os.environ.get("CLOUDFLARE_ACCOUNT_ID", "")
    if not token or not account:
        print("Can't read the usage: add the repository secret `CLOUDFLARE_ANALYTICS_TOKEN` "
              "(a Cloudflare API token with *Account Analytics: Read*). `CLOUDFLARE_ACCOUNT_ID` is already used for deploys.")
        return 0
    end = dt.date.today()
    start = end - dt.timedelta(days=DAYS - 1)
    try:
        data = query(token, account, start, end)
    except Exception as e:  # network or HTTP error: say so in the report
        print(f"Couldn't ask Cloudflare for the usage: {e}")
        return 0
    if data.get("errors"):
        print("Cloudflare's analytics answered with errors (the query may need updating):")
        for err in data["errors"]:
            print(f"- {err.get('message')}")
        return 0
    accounts = data.get("data", {}).get("viewer", {}).get("accounts") or [{}]
    a = accounts[0]
    workers = per_day(a.get("workers"), lambda r: r["sum"]["requests"])
    errors = per_day(a.get("workers"), lambda r: r["sum"]["errors"])
    objects = per_day(a.get("objects"), lambda r: r["sum"]["requests"])
    storage: dict[str, int] = {}
    for row in a.get("storage") or []:
        storage[row["dimensions"]["date"]] = max(storage.get(row["dimensions"]["date"], 0), int(row["max"]["storedBytes"] or 0))

    days = [str(start + dt.timedelta(days=i)) for i in range(DAYS)]
    peak_req = max((workers.get(d, 0) for d in days), default=0)
    peak_do = max((objects.get(d, 0) for d in days), default=0)
    stored = storage.get(max(storage), 0) if storage else 0
    worst = max(peak_req / FREE_REQUESTS, peak_do / FREE_DO_REQUESTS, stored / FREE_STORAGE)

    print(f"## RustDo sharing, {start} to {end}\n")
    if worst >= WARN_AT:
        print(f"**⚠️ Getting close to the free plan:** the busiest day used {worst:.0%} of a daily limit. "
              "Past 100% Cloudflare refuses requests until the next day (00:00 UTC); the Workers Paid "
              "plan ($5 a month) raises the limits. Nothing needs doing while this stays under 100%.\n")
    else:
        print(f"Well within the free plan: the busiest day used {worst:.0%} of a daily limit.\n")
    print("| Day | Requests | Of free limit | Errors | Durable Object requests | Of free limit |")
    print("|---|---:|---:|---:|---:|---:|")
    for d in days:
        w, o = workers.get(d, 0), objects.get(d, 0)
        print(f"| {d} | {w:,} | {pct(w, FREE_REQUESTS)} | {errors.get(d, 0):,} | {o:,} | {pct(o, FREE_DO_REQUESTS)} |")
    if storage:
        print(f"\nStored: {size(stored)} of {size(FREE_STORAGE)} ({pct(stored, FREE_STORAGE)}).")
    else:
        print("\nStored: Cloudflare gave no number.")
    print(f"\nTotal for the week: {sum(workers.values()):,} requests.")

    out = os.environ.get("GITHUB_OUTPUT")
    if out:
        with open(out, "a", encoding="utf-8") as f:
            f.write(f"warn={'true' if worst >= WARN_AT else 'false'}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
