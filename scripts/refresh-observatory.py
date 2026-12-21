#!/usr/bin/env python3
"""Refresh only aggregate local dashboard data using an existing Azure CLI login."""
import argparse
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
SNAPSHOT = ROOT / "data" / "observatory" / "snapshot.json"
CM = "https://management.azure.com"
APP_ID = re.compile(r"/subscriptions/([0-9a-f-]{36})/resourceGroups/[A-Za-z0-9_.()-]+/providers/Microsoft.Insights/components/[A-Za-z0-9_.()-]+", re.I)


def cost_total(reply):
    p = reply["properties"]
    if p.get("nextLink"):
        raise ValueError("single aggregate cost row was expected")
    cols = [col["name"] for col in p["columns"]]
    rows = p["rows"]
    if len(rows) != 1 or len(rows[0]) != len(cols):
        raise ValueError("no single-currency cost aggregate")
    amount_columns = [i for i, col in enumerate(cols) if col in {"Cost", "PreTaxCost"}]
    if len(amount_columns) != 1:
        raise ValueError("ambiguous cost column")
    amount = rows[0][amount_columns[0]]
    currency = rows[0][cols.index("Currency")]
    if type(amount) not in (int, float) or not math.isfinite(amount) or not isinstance(currency, str) or not re.fullmatch(r"[A-Z]{3}", currency):
        raise ValueError("invalid cost aggregate")
    return amount, currency


def telemetry_total(reply):
    tables = reply["tables"]
    if len(tables) != 1 or len(tables[0]["columns"]) != 1 or tables[0]["columns"][0]["name"] != "count_" or len(tables[0]["rows"]) != 1 or len(tables[0]["rows"][0]) != 1:
        raise ValueError("expected one count and no log data")
    n = tables[0]["rows"][0][0]
    if type(n) is not int or n < 0:
        raise ValueError("expected a nonnegative count")
    return n


def read_old():
    try:
        if SNAPSHOT.is_symlink() or SNAPSHOT.stat().st_size > 16 * 1024:
            return {}
        data = json.loads(SNAPSHOT.read_bytes())
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError):
        return {}


def save(metrics):
    SNAPSHOT.parent.mkdir(exist_ok=True, parents=True, mode=0o700)
    if not SNAPSHOT.parent.resolve().is_relative_to(ROOT / "data") or SNAPSHOT.parent.is_symlink():
        raise ValueError("snapshot directory must be local and not a symlink")
    with tempfile.NamedTemporaryFile(dir=SNAPSHOT.parent, mode="w", delete=False) as out:
        try:
            json.dump(metrics, out, allow_nan=False, separators=(",", ":"))
            out.flush()
            os.fsync(out.fileno())
            os.replace(out.name, SNAPSHOT)
        finally:
            if os.path.exists(out.name):
                os.unlink(out.name)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--subscription", type=uuid.UUID)
    p.add_argument("--app-insights-resource-id")
    p.add_argument("--monthly-subscriptions-usd", type=float)
    args = p.parse_args()
    if args.subscription is None and args.monthly_subscriptions_usd is None:
        p.error("name the Azure subscription or enter a monthly total")
    sub = str(args.subscription) if args.subscription else None
    app = args.app_insights_resource_id
    if app and (not sub or not (match := APP_ID.fullmatch(app)) or match[1].lower() != sub):
        p.error("use one Application Insights resource ID in the named subscription")
    az = shutil.which("az") if sub else None
    if sub and not az:
        p.error("Azure CLI with an existing sign-in is required")
    if args.monthly_subscriptions_usd is not None and (
        not math.isfinite(args.monthly_subscriptions_usd) or not 0 <= args.monthly_subscriptions_usd <= 1e12
    ):
        p.error("monthly USD total must be nonnegative and finite")

    env = {**os.environ, "AZURE_EXTENSION_USE_DYNAMIC_INSTALL": "no", "AZURE_CORE_ONLY_SHOW_ERRORS": "true"}
    def read(*argv):
        result = subprocess.run([az, *argv, "--subscription", sub, "-o", "json"], env=env, capture_output=True, timeout=60, check=True)
        if len(result.stdout) > 2 * 1024 * 1024:
            raise ValueError("Azure output exceeded the local aggregate reader limit")
        return json.loads(result.stdout)

    metrics = read_old()
    failed = []
    now = int(time.time() * 1000)
    def entry(key, result, currency=None):
        metrics[key] = {"value":result, "observed_at":now}
        if currency:
            metrics[key]["currency"] = currency

    if args.monthly_subscriptions_usd is not None:
        entry("subscriptions", args.monthly_subscriptions_usd, "USD")

    if sub:
        # Microsoft uses POST for this read-only billing query.
        cost_query = {"type":"ActualCost","timeframe":"MonthToDate","dataset":{"granularity":"None","aggregation":{"totalCost":{"name":"Cost","function":"Sum"}}}}
        try:
            amount, currency = cost_total(read(
                "rest","--method","post","--url", f"{CM}/subscriptions/{sub}/providers/Microsoft.CostManagement/query?api-version=2025-03-01",
                "--body",json.dumps(cost_query,separators=(",",":"))))
            entry("azure_cost", amount, currency)
        except (subprocess.SubprocessError, ValueError, KeyError, TypeError, IndexError):
            failed.append("azure_cost")

        try:
            kinds = read("resource","list","--query","[].type")
            if not isinstance(kinds,list) or any(not isinstance(kind,str) for kind in kinds):
                raise ValueError("invalid inventory")
            kinds = [kind.lower() for kind in kinds]
            entry("azure_resources", len(kinds))
            entry("foundry", sum(kind in {"microsoft.cognitiveservices/accounts","microsoft.machinelearningservices/workspaces"} for kind in kinds))
            entry("analytics", sum(kind in {"microsoft.databricks/workspaces","microsoft.synapse/workspaces","microsoft.kusto/clusters","microsoft.operationalinsights/workspaces"} for kind in kinds))
        except (subprocess.SubprocessError, ValueError, KeyError, TypeError, IndexError):
            failed.extend(["azure_resources","foundry","analytics"])

        if app:
            for key, table in (("exceptions","exceptions"),("app_insights","requests")):
                try:
                    entry(key, telemetry_total(read("monitor","app-insights","query","--app",app,"--analytics-query",f"{table} | where timestamp > ago(24h) | count")))
                except (subprocess.SubprocessError, ValueError, KeyError, TypeError, IndexError):
                    failed.append(key)

    if any(isinstance(item,dict) and item.get("observed_at") == now for item in metrics.values()):
        save(metrics)
    print("Azure telemetry gaps:", ", ".join(failed) if failed else "none among requested metrics")
    print("No resource IDs, costs, or logs printed. Failed metrics retain their previous timestamp.")
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())
