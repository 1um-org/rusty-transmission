#!/usr/bin/env python3
"""Join RT, VPN, and Web daily telemetry snapshots by UTC date and deduplicate log warnings."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import json
import math
import re
import sys
import time
from pathlib import Path
from typing import Any

MISSING_PRIOR_DAYS_RE = re.compile(
    r"^(\S+)\s+WARN\s+missing_prior_days=("
    r"\d{4}-\d{2}-\d{2}(?:\s*,\s*\d{4}-\d{2}-\d{2})*"
    r"|\d+_days\(\d{4}-\d{2}-\d{2}\.\.\d{4}-\d{2}-\d{2}\)"
    r"|\d+\s+days\s+\(\d{4}-\d{2}-\d{2}\s*\.\.\s*\d{4}-\d{2}-\d{2}\)"
    r")"
)
RANGE_SUMMARY_RE = re.compile(r"\((\d{4}-\d{2}-\d{2})\s*\.\.\s*(\d{4}-\d{2}-\d{2})\)")


def _load_check_module():
    """Import the sibling regression checker (hyphenated filename) for its shared loaders."""
    path = Path(__file__).resolve().parent / "check-telemetry-regressions.py"
    spec = importlib.util.spec_from_file_location("check_telemetry_regressions", path)
    assert spec is not None and spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


check = _load_check_module()


def _extract_host_cgroup(envelope: dict[str, Any]) -> dict[str, Any] | None:
    """Extract host/cgroup memory and io metrics from a Tower envelope when present."""
    host = envelope.get("host")
    if not isinstance(host, dict):
        return None
    extracted = {
        k: host[k]
        for k in ("cgroup_version", "cgroup_memory", "proc_io", "cgroup_io")
        if host.get(k) is not None
    }
    return extracted or None


def load_rt_by_utc_date(rt_dir: Path) -> dict[str, list[dict[str, Any]]]:
    """Load RT snapshots keyed by UTC date, with host metrics and source path."""
    return {
        utc_date: [
            {"rt": rt, "host_cgroup": _extract_host_cgroup(data), "source": str(path.relative_to(rt_dir))}
            for path, data, rt in items
        ]
        for utc_date, items in check.load_rt_entries(rt_dir).items()
    }


def summarize_rt_utc_day(items: list[dict[str, Any]]) -> dict[str, Any]:
    """Aggregate multi-boot RT snapshots for a UTC day."""
    boots: dict[int, list[dict[str, Any]]] = {}
    cgroups: list[dict[str, Any]] = []
    sources: list[str] = []

    for item in items:
        rt = item["rt"]
        sources.append(item["source"])
        if item.get("host_cgroup"):
            cgroups.append(item["host_cgroup"])
        boot_id = int(rt.get("meta", {}).get("boot_unix_s", 0))
        boots.setdefault(boot_id, []).append(rt)

    boot_summaries: list[dict[str, Any]] = []
    build_commits: list[str] = []
    total_uptime_s = 0
    downloaded_bytes = 0
    uploaded_bytes = 0
    corrupt_bytes = 0
    piece_hash_fail = 0
    latest_rss_kib = None
    max_rss_kib_peak = 0
    latest_key = (-1, -1)

    for boot_id in sorted(boots.keys()):
        snaps = boots[boot_id]
        max_up = max(int(s.get("meta", {}).get("uptime_s", 0)) for s in snaps)
        total_uptime_s += max_up
        commits_in_boot = []
        for s in snaps:
            commit = s.get("meta", {}).get("build_commit")
            if commit and commit not in commits_in_boot:
                commits_in_boot.append(commit)
            if commit and commit not in build_commits:
                build_commits.append(commit)
            proc = s.get("process", {})
            max_rss_kib_peak = max(max_rss_kib_peak, int(proc.get("rss_kib_peak", proc.get("rss_kib_now", 0))))
            key = (
                int(s.get("meta", {}).get("captured_unix_s", 0)),
                int(s.get("meta", {}).get("uptime_s", 0)),
            )
            if key > latest_key:
                latest_key = key
                latest_rss_kib = proc.get("rss_kib_now")

        downloaded_bytes += max(int(s.get("swarm", {}).get("downloaded_bytes", 0)) for s in snaps)
        uploaded_bytes += max(int(s.get("swarm", {}).get("uploaded_bytes", 0)) for s in snaps)
        corrupt_bytes += max(int(s.get("swarm", {}).get("corrupt_bytes", 0)) for s in snaps)
        piece_hash_fail += max(int(s.get("swarm", {}).get("piece_hash_fail", 0)) for s in snaps)

        boot_summaries.append(
            {
                "boot_unix_s": boot_id,
                "build_commit": commits_in_boot[-1] if commits_in_boot else None,
                "uptime_s": max_up,
                "snapshot_count": len(snaps),
            }
        )

    return {
        "snapshot_count": len(items),
        "boot_count": len(boot_summaries),
        "boots": boot_summaries,
        "build_commits": build_commits,
        "total_uptime_s": total_uptime_s,
        "downloaded_bytes": downloaded_bytes,
        "uploaded_bytes": uploaded_bytes,
        "corrupt_bytes": corrupt_bytes,
        "piece_hash_fail": piece_hash_fail,
        "rss_kib_now": latest_rss_kib,
        "rss_kib_peak": max_rss_kib_peak,
        "host_cgroup": cgroups[-1] if cgroups else None,
        "sources": sources,
    }


def load_vpn_by_utc_date(vpn_dir: Path | None) -> dict[str, dict[str, Any]]:
    """Summarize VPN schema v2 snapshots keyed by UTC date."""
    if vpn_dir is None:
        return {}
    by_date: dict[str, dict[str, Any]] = {}
    for utc_date, data in check.load_vpn_snapshots(vpn_dir).items():
        tr = data["transitions"]
        by_date[utc_date] = {
            **{k: data.get(k) for k in ("schema_version", "healthy", "handshake_state")},
            **{k: tr.get(k) for k in ("unhealthy_secs_total", "stale_episodes", "longest_outage_secs")},
            **{k: data.get(k) for k in ("wg_rx_bytes", "wg_tx_bytes")},
            "partial_log_coverage": tr.get("partial_log_coverage"),
            **{k: data.get(k) for k in ("uptime_s", "docker_restart_count", "revision", "captured_unix_s")},
        }
    return by_date


def _extract_status_502(data: dict[str, Any]) -> int | None:
    if data.get("status_502") is not None:
        return data.get("status_502")
    for key in ("status_counts", "http_status"):
        mapping = data.get(key)
        if isinstance(mapping, dict) and "502" in mapping:
            return mapping["502"]
    return None


def load_web_by_utc_date(web_dir: Path | None) -> dict[str, dict[str, Any]]:
    """Load Web daily snapshots keyed by UTC date, tolerating partial schemas."""
    by_date: dict[str, dict[str, Any]] = {}
    if web_dir is None or not web_dir.is_dir():
        return by_date

    for entry in sorted(web_dir.rglob("*.json")):
        if not entry.is_file() or any(part.startswith(".") for part in entry.relative_to(web_dir).parts):
            continue
        try:
            data = json.loads(entry.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if not isinstance(data, dict):
            continue

        try:
            captured = int(data.get("captured_unix_s") or 0)
            if data.get("collector") == "tower-web-v1":
                # At UTC rollover, yesterday's log window is finalized after midnight.
                utc_date = dt.date.fromisoformat(data.get("utc_date")).isoformat()
            else:
                utc_date = check.snapshot_date(entry, data)
        except (TypeError, ValueError, OverflowError, OSError):
            continue
        if not utc_date:
            continue

        prev = by_date.get(utc_date)
        if prev is None or captured >= prev["captured_unix_s"]:
            by_date[utc_date] = {
                "captured_unix_s": captured,
                "healthy": data.get("healthy"),
                "running": data.get("running"),
                "docker_restart_count": data.get("docker_restart_count"),
                "uptime_s": data.get("uptime_s"),
                "requests_total": data.get("requests_total", data.get("http_requests_total")),
                "status_502": _extract_status_502(data),
                "slow_requests": data.get("slow_requests"),
                "process_rss_kib": data.get("process_rss_kib", data.get("rss_kib")),
                "revision": data.get("revision"),
            }
    return by_date


def _expand_missing_days(raw_days: str) -> list[str]:
    """Expand either a comma-separated list of dates or an `N_days(start..end)` summary."""
    rm = RANGE_SUMMARY_RE.search(raw_days)
    if rm:
        try:
            start = dt.date.fromisoformat(rm.group(1))
            end = dt.date.fromisoformat(rm.group(2))
        except ValueError:
            return re.findall(r"\d{4}-\d{2}-\d{2}", raw_days)
        if start <= end and (end - start).days <= 366:
            days: list[str] = []
            cur = start
            while cur <= end:
                days.append(cur.isoformat())
                cur += dt.timedelta(days=1)
            return days
    return re.findall(r"\d{4}-\d{2}-\d{2}", raw_days)


def deduplicate_missing_day_warnings(log_files: list[Path]) -> list[dict[str, Any]]:
    """Parse `WARN missing_prior_days=...` lines and deduplicate by missing date."""
    entries: dict[str, dict[str, Any]] = {}
    for log_path in log_files:
        if not log_path.is_file():
            continue
        source_name = log_path.name
        for line in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
            m = MISSING_PRIOR_DAYS_RE.match(line.strip())
            if not m:
                continue
            ts_str, raw_days = m.group(1), m.group(2)
            for missing_date in _expand_missing_days(raw_days):
                rec = entries.get(missing_date)
                if rec is None:
                    entries[missing_date] = {
                        "date": missing_date,
                        "first_seen": ts_str,
                        "last_seen": ts_str,
                        "raw_occurrences": 1,
                        "sources": {source_name},
                    }
                else:
                    if ts_str < rec["first_seen"]:
                        rec["first_seen"] = ts_str
                    if ts_str > rec["last_seen"]:
                        rec["last_seen"] = ts_str
                    rec["raw_occurrences"] += 1
                    rec["sources"].add(source_name)

    result = []
    for missing_date in sorted(entries.keys()):
        rec = entries[missing_date]
        result.append(
            {
                "date": rec["date"],
                "first_seen": rec["first_seen"],
                "last_seen": rec["last_seen"],
                "raw_occurrences": rec["raw_occurrences"],
                "sources": sorted(rec["sources"]),
            }
        )
    return result


# Canonical telemetry-sync.log line: "<UTC ISO ts> <LEVEL> <message>"; matched anchored, never by substring.
SYNC_LINE_RE = re.compile(r"^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z) (INFO|WARN|ERROR) (.*)$")
SYNC_SOURCE_TOKEN_RE = re.compile(r"^(?:(synced|sync_failed|ssh_probe_failed) source=(rt|vpn|web)\b|source=(web) status=(absent)$)")
# Preflight class may vary (connection/timeout/unavailable); only the token is used, the class is ignored.
SYNC_PREFLIGHT_RE = re.compile(r"^ssh_preflight_failed(?:\s|$)")
SYNC_RT_PARTIAL_RE = re.compile(r"^synced source=rt\b.*\bstatus=partial\b")
SYNC_FAILURE_TOKENS = ("sync_failed", "ssh_probe_failed", "ssh_preflight_failed")
SYNC_SOURCES = ("rt", "vpn", "web")


def _iso_utc(ts: int | float) -> str:
    return dt.datetime.fromtimestamp(int(ts), tz=dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def load_sync_status(log_files: list[Path]) -> dict[str, dict[str, Any]]:
    """Latest sync status per source across all telemetry-sync.log files, by line timestamp.

    A global `ssh_preflight_failed` applies to every source. RT reports the literal `status=partial` token
    of its newest summary; no partial status is inferred from older failure lines. Historical failure
    lines stay in `sync_failure_lines`. Raw text is never emitted.
    """
    events: dict[str, list[tuple[str, str]]] = {src: [] for src in SYNC_SOURCES}
    for path in log_files:
        if path.name != "telemetry-sync.log" or not path.is_file():
            continue
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            m = SYNC_LINE_RE.match(line)
            if not m:
                continue
            ts, _level, msg = m.groups()
            if SYNC_RT_PARTIAL_RE.match(msg):
                events["rt"].append((ts, "partial"))
                continue
            if SYNC_PREFLIGHT_RE.match(msg):
                for src in SYNC_SOURCES:
                    events[src].append((ts, "ssh_preflight_failed"))
                continue
            t = SYNC_SOURCE_TOKEN_RE.match(msg)
            if not t:
                continue
            if t.group(3):  # "source=web status=absent"
                events["web"].append((ts, t.group(4)))
            else:
                events[t.group(2)].append((ts, t.group(1)))

    status: dict[str, dict[str, Any]] = {}
    for src in SYNC_SOURCES:
        evs = sorted(events[src], key=lambda e: e[0])  # stable: file order breaks timestamp ties
        if not evs:
            continue
        failures = sum(1 for _, tok in evs if tok in SYNC_FAILURE_TOKENS)
        status[src] = {"last_sync_status": evs[-1][1], "sync_failure_lines": failures}
    return status


def build_freshness(
    rt_by_date: dict[str, list[dict[str, Any]]],
    vpn_by_date: dict[str, dict[str, Any]],
    web_by_date: dict[str, dict[str, Any]],
    sync: dict[str, dict[str, Any]],
    now: float,
    max_age_h: float | None,
    vpn_configured: bool,
) -> dict[str, Any]:
    """Report-level latest capture per source, assessed against `now`; optional Web never fails the check."""
    rt_ts = [int(item["rt"].get("meta", {}).get("captured_unix_s", 0) or 0) for items in rt_by_date.values() for item in items]
    vpn_ts = [int(row.get("captured_unix_s") or 0) for row in vpn_by_date.values()]
    web_ts = [int(row.get("captured_unix_s") or 0) for row in web_by_date.values()]
    latest = {"rt": max(rt_ts, default=0), "vpn": max(vpn_ts, default=0), "web": max(web_ts, default=0)}

    required = ["rt"] + (["vpn"] if vpn_configured else [])
    sources: dict[str, Any] = {}
    problems: list[str] = []
    for src in ("rt", "vpn", "web"):
        ts = latest[src] or None
        raw_age_h = (now - ts) / 3600.0 if ts else None
        age_h = round(raw_age_h, 2) if raw_age_h is not None else None
        stale = None
        if max_age_h is not None and src in required:
            stale = raw_age_h is None or raw_age_h > max_age_h
            if raw_age_h is None:
                problems.append(f"{src}:missing")
            elif stale:
                problems.append(f"{src}:stale age_h={age_h}>{max_age_h}")
        sync_rec = sync.get(src, {})
        sources[src] = {
            "latest_capture_utc": _iso_utc(ts) if ts else None,
            "age_h": age_h,
            "absent": ts is None,
            "last_sync_status": sync_rec.get("last_sync_status", "unknown"),
            "sync_failure_lines": sync_rec.get("sync_failure_lines", 0),
            "stale": stale,
        }
    return {
        "now_utc": _iso_utc(now),
        "status": "unchecked" if max_age_h is None else ("flagged" if problems else "ok"),
        "max_age_h": max_age_h,
        "required": required,
        "problems": problems,
        "sources": sources,
    }


def compare_boots(rt_by_date: dict[str, list[dict[str, Any]]], prefixes: list[str]) -> dict[str, list[dict[str, Any]]]:
    """Per-boot RSS/uptime/sample range for each build-commit prefix (Wave 1 evidence)."""
    result: dict[str, list[dict[str, Any]]] = {}
    for prefix in prefixes:
        boots: dict[int, list[dict[str, Any]]] = {}
        for items in rt_by_date.values():
            for item in items:
                rt = item["rt"]
                commit = str(rt.get("meta", {}).get("build_commit", ""))
                if prefix and commit.startswith(prefix):
                    boots.setdefault(int(rt.get("meta", {}).get("boot_unix_s", 0) or 0), []).append(rt)
        records = []
        for boot_id in sorted(boots):
            snaps = sorted(boots[boot_id], key=lambda s: int(s.get("meta", {}).get("captured_unix_s", 0) or 0))
            rss = [int(s.get("process", {}).get("rss_kib_now", 0) or 0) for s in snaps]
            first_ts = int(snaps[0].get("meta", {}).get("captured_unix_s", 0) or 0)
            last_ts = int(snaps[-1].get("meta", {}).get("captured_unix_s", 0) or 0)
            records.append(
                {
                    "revision_prefix": prefix,
                    "boot_unix_s": boot_id,
                    "rss_kib_first": rss[0],
                    "rss_kib_last": rss[-1],
                    "rss_kib_peak": max(
                        int(s.get("process", {}).get("rss_kib_peak", s.get("process", {}).get("rss_kib_now", 0)) or 0)
                        for s in snaps
                    ),
                    "sample_first_utc": _iso_utc(first_ts) if first_ts else None,
                    "sample_last_utc": _iso_utc(last_ts) if last_ts else None,
                    "sample_count": len(snaps),
                    "uptime_s": max(int(s.get("meta", {}).get("uptime_s", 0) or 0) for s in snaps),
                }
            )
        result[prefix] = records
    return result


def format_compare_markdown(result: dict[str, list[dict[str, Any]]]) -> str:
    lines = ["# Boot Comparison", ""]
    lines.append("| Revision | Boot (unix) | RSS KiB first | RSS KiB last | RSS KiB peak | First sample (UTC) | Last sample (UTC) | Samples | Uptime (s) |")
    lines.append("| --- | ---: | ---: | ---: | ---: | --- | --- | ---: | ---: |")
    for prefix, records in result.items():
        if not records:
            lines.append(f"| {prefix} | - | - | - | - | - | - | 0 | - |")
        for r in records:
            lines.append(
                f"| {r['revision_prefix']} | {r['boot_unix_s']} | {r['rss_kib_first']} | {r['rss_kib_last']} | "
                f"{r['rss_kib_peak']} | {r['sample_first_utc']} | {r['sample_last_utc']} | {r['sample_count']} | {r['uptime_s']} |"
            )
    return "\n".join(lines)


def _without_capture(row: dict[str, Any] | None) -> dict[str, Any] | None:
    """Per-day rows keep their existing keys; capture times are reported only in `freshness`."""
    if row is None:
        return None
    return {k: v for k, v in row.items() if k != "captured_unix_s"}


def build_utc_report(
    rt_dir: Path,
    vpn_dir: Path | None = None,
    web_dir: Path | None = None,
    log_files: list[Path] | None = None,
    date: str | None = None,
    days: int | None = None,
    max_age_h: float | None = None,
    now: float | None = None,
) -> dict[str, Any]:
    """Build a unified UTC daily report joining RT, VPN, Web, and log warnings."""
    rt_by_date = load_rt_by_utc_date(rt_dir)
    vpn_by_date = load_vpn_by_utc_date(vpn_dir)
    web_by_date = load_web_by_utc_date(web_dir)

    all_dates = sorted(set(rt_by_date.keys()) | set(vpn_by_date.keys()) | set(web_by_date.keys()))
    if date is not None:
        selected_dates = [date]
    elif days is not None:
        selected_dates = all_dates[-days:] if days > 0 else []
    else:
        selected_dates = all_dates

    freshness = build_freshness(
        rt_by_date,
        vpn_by_date,
        web_by_date,
        load_sync_status(log_files or []),
        time.time() if now is None else now,
        max_age_h,
        vpn_configured=vpn_dir is not None,
    )

    joined_days: list[dict[str, Any]] = []
    for utc_date in selected_dates:
        rt_items = rt_by_date.get(utc_date)
        joined_days.append(
            {
                "utc_date": utc_date,
                "rt": summarize_rt_utc_day(rt_items) if rt_items else None,
                "vpn": _without_capture(vpn_by_date.get(utc_date)),
                "web": _without_capture(web_by_date.get(utc_date)),
            }
        )

    warnings = deduplicate_missing_day_warnings(log_files or [])
    return {
        "counters_scope": "since_boot_cumulative",
        "freshness": freshness,
        "days": joined_days,
        "missing_day_warnings": warnings,
    }


def format_markdown(report: dict[str, Any]) -> str:
    """Render the unified UTC report as Markdown."""
    lines = [
        "# Daily UTC Telemetry Report",
        "",
        "_Note: RT DL/UL GiB are since-boot cumulative totals summed across boot sessions active on that UTC date._",
        "_Web liveness is the latest local health probe. Web RPC and 502 counts use the available proxy logs for that UTC day and may be incomplete._",
        "",
    ]
    lines.append("| UTC Date | RT Boots | RT Uptime (h) | RT DL (GiB, boot) | RT UL (GiB, boot) | VPN Healthy | VPN Unhealthy (s) | Web Live | Web RPC | Web 502 |")
    lines.append("| --- | ---: | ---: | ---: | ---: | :---: | ---: | :---: | ---: | ---: |")
    for row in report["days"]:
        rt = row["rt"]
        vpn = row["vpn"]
        web = row["web"]
        rt_boots = str(rt["boot_count"]) if rt else "-"
        rt_up = f"{rt['total_uptime_s'] / 3600.0:.2f}" if rt else "-"
        rt_dl = f"{rt['downloaded_bytes'] / (1024 ** 3):.2f}" if rt else "-"
        rt_ul = f"{rt['uploaded_bytes'] / (1024 ** 3):.2f}" if rt else "-"
        vpn_h = str(vpn["healthy"]) if vpn and vpn["healthy"] is not None else "-"
        vpn_u = str(vpn["unhealthy_secs_total"]) if vpn and vpn["unhealthy_secs_total"] is not None else "-"
        web_live = str(web["healthy"]) if web and web.get("healthy") is not None else "-"
        web_req = str(web["requests_total"]) if web and web["requests_total"] is not None else "-"
        web_502 = str(web["status_502"]) if web and web["status_502"] is not None else "-"
        lines.append(
            f"| {row['utc_date']} | {rt_boots} | {rt_up} | {rt_dl} | {rt_ul} | {vpn_h} | {vpn_u} | {web_live} | {web_req} | {web_502} |"
        )

    fr = report["freshness"]
    lines.extend(["", f"## Source Freshness (as of {fr['now_utc']}, status: {fr['status']})", ""])
    lines.append("| Source | Latest Capture (UTC) | Age (h) | Last Sync | Stale |")
    lines.append("| --- | --- | ---: | --- | :---: |")
    for src, info in fr["sources"].items():
        if info["absent"]:
            label = "MISSING" if src in fr["required"] else "absent (optional)"
            lines.append(f"| {src} | {label} | - | {info['last_sync_status']} | - |")
        else:
            stale = "-" if info["stale"] is None else ("STALE" if info["stale"] else "no")
            lines.append(
                f"| {src} | {info['latest_capture_utc']} | {info['age_h']} | {info['last_sync_status']} | {stale} |"
            )
    if fr["problems"]:
        lines.append("")
        lines.append("Problems: " + "; ".join(fr["problems"]))

    lines.extend(["", "## Deduplicated Missing-Day Warnings", ""])
    if not report["missing_day_warnings"]:
        lines.append("None.")
    else:
        lines.append("| Missing Date | First Seen | Last Seen | Raw Occurrences | Sources |")
        lines.append("| --- | --- | --- | ---: | --- |")
        for w in report["missing_day_warnings"]:
            lines.append(
                f"| {w['date']} | {w['first_seen']} | {w['last_seen']} | {w['raw_occurrences']} | {', '.join(w['sources'])} |"
            )
    return "\n".join(lines)


def _default_rt_dir() -> Path:
    here = Path(__file__).resolve().parent
    synced = here / "synced" / "rt"
    return synced if synced.is_dir() else here


def _max_age_hours(value: str) -> float:
    try:
        hours = float(value)
    except ValueError:
        raise argparse.ArgumentTypeError(f"--max-age must be a number of hours, got {value!r}")
    if not math.isfinite(hours) or hours < 0:
        raise argparse.ArgumentTypeError(f"--max-age must be finite and >= 0, got {value!r}")
    return hours


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Join RT, VPN, and Web daily telemetry by UTC date.")
    parser.add_argument(
        "--rt-dir",
        default=None,
        help="Directory with RT snapshots (default: ./synced/rt if present, else script dir).",
    )
    parser.add_argument("--vpn-dir", default=None, help="Optional directory with VPN schema v2 snapshots.")
    parser.add_argument("--web-dir", default=None, help="Optional directory with Web daily snapshots.")
    parser.add_argument("--log-files", nargs="*", default=[], help="Optional telemetry log files for warning deduplication.")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--date", default=None, help="Single UTC date YYYY-MM-DD.")
    group.add_argument("--days", type=int, default=None, help="Include latest N UTC dates.")
    parser.add_argument("--format", choices=("json", "markdown"), default="json", help="Output format.")
    parser.add_argument(
        "--max-age",
        type=_max_age_hours,
        default=None,
        metavar="HOURS",
        help="Flag required sources (RT; VPN when --vpn-dir given) older than HOURS or missing; exit 3 only when set and flagged.",
    )
    parser.add_argument(
        "--compare-boots",
        nargs=2,
        metavar=("SHA1", "SHA2"),
        default=None,
        help="Per-boot RSS/uptime/sample summary for two build-commit prefixes, instead of the daily report.",
    )
    args = parser.parse_args(argv)
    if args.compare_boots and args.max_age is not None:
        parser.error("--max-age requires the daily report and cannot be used with --compare-boots")

    rt_dir = Path(args.rt_dir) if args.rt_dir else _default_rt_dir()

    if args.compare_boots:
        result = compare_boots(load_rt_by_utc_date(rt_dir), args.compare_boots)
        if args.format == "json":
            print(json.dumps({"compare_boots": result}, indent=2))
        else:
            print(format_compare_markdown(result))
        return 0

    report = build_utc_report(
        rt_dir=rt_dir,
        vpn_dir=Path(args.vpn_dir) if args.vpn_dir else None,
        web_dir=Path(args.web_dir) if args.web_dir else None,
        log_files=[Path(p) for p in args.log_files],
        date=args.date,
        days=args.days,
        max_age_h=args.max_age,
    )

    if args.format == "json":
        print(json.dumps(report, indent=2))
    else:
        print(format_markdown(report))
    if args.max_age is not None and report["freshness"]["problems"]:
        print("freshness check flagged: " + "; ".join(report["freshness"]["problems"]), file=sys.stderr)
        return 3
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
