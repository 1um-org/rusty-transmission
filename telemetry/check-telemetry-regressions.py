#!/usr/bin/env python3
"""Check rusty-transmission (and optional VPN) daily telemetry for regressions.

Compares a target date against a rolling-median baseline of prior days in
`[target_date - window_days, target_date - 1]`, and flags missing snapshots
within `[target_date - window_days, target_date]`.

Supports both legacy RT daily `YYYY-MM-DD.json` files and Tower envelope
snapshots (`schema_version: 1, collector: "tower-rt-v1", rt: {...}`),
aggregating multiple snapshots per UTC day by `(boot_unix_s)`.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import statistics
import sys
from pathlib import Path
from typing import Any

DATE_FILENAME_RE = re.compile(r"^(\d{4}-\d{2}-\d{2})\.json$")
MIN_XFER_BYTES_FOR_CPU = 10 * 1024 * 1024  # 10 MiB
MAX_BOOTS_PER_DAY = 3


def parse_date(value: str) -> dt.date:
    """Parse YYYY-MM-DD into a date object."""
    return dt.date.fromisoformat(value)


def unix_to_utc_date(ts: int | float) -> str:
    """Convert a Unix timestamp in seconds to a UTC YYYY-MM-DD string."""
    return dt.datetime.fromtimestamp(int(ts), tz=dt.timezone.utc).strftime("%Y-%m-%d")


def is_tower_rt_envelope(data: Any) -> bool:
    """Return True if data is a Tower RT envelope snapshot."""
    return (
        isinstance(data, dict)
        and data.get("schema_version") == 1
        and data.get("collector") == "tower-rt-v1"
        and isinstance(data.get("rt"), dict)
    )


def snapshot_date(path: Path, data: dict[str, Any]) -> str | None:
    """UTC date of a snapshot: captured_unix_s, else utc_date, else the filename."""
    ts = data.get("captured_unix_s")
    if ts is None:
        meta = (data["rt"] if is_tower_rt_envelope(data) else data).get("meta")
        ts = meta.get("captured_unix_s") if isinstance(meta, dict) else None
    if isinstance(ts, (int, float)):
        return unix_to_utc_date(ts)
    if isinstance(data.get("utc_date"), str) and data["utc_date"]:
        return data["utc_date"]
    m = DATE_FILENAME_RE.match(path.name)
    return m.group(1) if m else None


def _collect_json_files(root: Path, subdirs: tuple[str, ...]) -> list[Path]:
    """Collect JSON snapshot files from root and known nested subdirectories, skipping hidden paths."""
    candidates: list[Path] = []
    seen: set[Path] = set()

    def _add(p: Path) -> None:
        if not p.is_file() or p.suffix != ".json":
            return
        if any(part.startswith(".") for part in p.relative_to(root).parts):
            return
        if p.name == "latest.json":
            return
        if p not in seen:
            seen.add(p)
            candidates.append(p)

    # Prefer recursive snapshots/ and daily-utc/ over daily-rt-raw/ for deduplication ordering
    for sub in subdirs:
        sub_path = root / sub
        if sub_path.is_dir():
            for p in sorted(sub_path.rglob("*.json")):
                _add(p)
    for p in sorted(root.iterdir()):
        if p.is_file():
            _add(p)
    return candidates


def _mount_count(document: dict[str, Any]) -> int | None:
    """Containers seen on the config mount, when the snapshot carries it."""
    host = document.get("host")
    count = host.get("config_mount_containers") if isinstance(host, dict) else None
    return count if isinstance(count, int) else None


def _with_peak_mount_count(kept: dict[str, Any], duplicate: dict[str, Any]) -> dict[str, Any]:
    """The kept document, raised to a duplicate's higher mount count."""
    count, best = _mount_count(duplicate), _mount_count(kept)
    if count is None or (best is not None and best >= count):
        return kept
    host = kept.get("host") if isinstance(kept.get("host"), dict) else {}
    return {**kept, "host": {**host, "config_mount_containers": count}}


def load_rt_entries(rt_dir: Path) -> dict[str, list[tuple[Path, dict[str, Any], dict[str, Any]]]]:
    """Load RT snapshots as (path, document, rt_payload), grouped by UTC date and deduplicated.

    Copies of one snapshot collapse into the first, which keeps the highest mount count of all.
    """
    by_date: dict[str, list[tuple[Path, dict[str, Any], dict[str, Any]]]] = {}
    if not rt_dir.is_dir():
        return by_date

    seen: dict[tuple[str, int, int, str], int] = {}  # key -> index within its date
    for entry in _collect_json_files(rt_dir, ("snapshots", "daily-utc", "daily-rt-raw")):
        try:
            data = json.loads(entry.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if not isinstance(data, dict):
            continue
        if is_tower_rt_envelope(data):
            rt = data["rt"]
        elif (
            isinstance(data.get("meta"), dict)
            and isinstance(data.get("swarm"), dict)
            # ad-hoc files such as recovery-*.json are not daily snapshots
            and (DATE_FILENAME_RE.match(entry.name) or entry.name.startswith("rt-"))
        ):
            rt = data
        else:
            continue
        date_str = snapshot_date(entry, data)
        if not date_str:
            continue
        meta = rt.get("meta", {})
        dedup_key = (
            date_str,
            int(meta.get("boot_unix_s", 0) or 0),
            int(meta.get("captured_unix_s", 0) or 0),
            str(meta.get("build_commit", "")),
        )
        items = by_date.setdefault(date_str, [])
        if dedup_key[1] > 0 and dedup_key[2] > 0:
            if dedup_key in seen:
                index = seen[dedup_key]
                path, kept, kept_rt = items[index]
                items[index] = (path, _with_peak_mount_count(kept, data), kept_rt)
                continue
            seen[dedup_key] = len(items)
        items.append((entry, data, rt))
    return by_date


def load_rt_snapshots(rt_dir: Path) -> dict[str, list[dict[str, Any]]]:
    """Load RT payloads grouped by UTC date."""
    return {d: [rt for _, _, rt in items] for d, items in load_rt_entries(rt_dir).items()}


def _elementwise_max(lists: list[list[int | float]]) -> list[float]:
    """Compute element-wise max across numeric lists of potentially varying lengths."""
    if not lists:
        return []
    width = max(len(lst) for lst in lists)
    out: list[float] = []
    for idx in range(width):
        vals = [lst[idx] for lst in lists if idx < len(lst) and isinstance(lst[idx], (int, float))]
        out.append(max(vals) if vals else 0)
    return out


def _elementwise_sum(lists: list[list[int | float]]) -> list[float]:
    """Compute element-wise sum across numeric lists of potentially varying lengths."""
    if not lists:
        return []
    width = max(len(lst) for lst in lists)
    out: list[float] = []
    for idx in range(width):
        out.append(sum(lst[idx] for lst in lists if idx < len(lst) and isinstance(lst[idx], (int, float))))
    return out


def aggregate_rt_day(snapshots: list[dict[str, Any]]) -> dict[str, Any]:
    """Aggregate one or more RT snapshots for a single day, grouped by boot_unix_s."""
    boots: dict[int, list[dict[str, Any]]] = {}
    for snap in snapshots:
        meta = snap.get("meta", {})
        boot = int(meta.get("boot_unix_s", 0))
        boots.setdefault(boot, []).append(snap)

    uptime_s = 0.0
    cpu_user_ticks = 0.0
    cpu_sys_ticks = 0.0
    downloaded_bytes = 0.0
    uploaded_bytes = 0.0
    corrupt_bytes = 0.0
    piece_hash_fail = 0.0
    dials_tcp_ok = 0.0
    dials_utp_ok = 0.0
    dials_tcp_err = 0.0
    dials_tcp_timeout = 0.0
    dials_utp_err = 0.0
    dials_utp_timeout = 0.0

    tick_lag_per_boot: list[list[int | float]] = []
    slow_handlers_per_boot: list[list[int | float]] = []
    has_slow_handlers = False

    latest_snap: dict[str, Any] | None = None
    latest_key = (-1, -1)
    rss_kib_peak = 0.0

    for boot_snaps in boots.values():
        boot_uptime = max(float(s.get("meta", {}).get("uptime_s", 0)) for s in boot_snaps)
        uptime_s += boot_uptime

        cpu_user_ticks += max(float(s.get("process", {}).get("cpu_user_ticks", 0)) for s in boot_snaps)
        cpu_sys_ticks += max(float(s.get("process", {}).get("cpu_sys_ticks", 0)) for s in boot_snaps)

        downloaded_bytes += max(float(s.get("swarm", {}).get("downloaded_bytes", 0)) for s in boot_snaps)
        uploaded_bytes += max(float(s.get("swarm", {}).get("uploaded_bytes", 0)) for s in boot_snaps)
        corrupt_bytes += max(float(s.get("swarm", {}).get("corrupt_bytes", 0)) for s in boot_snaps)
        piece_hash_fail += max(float(s.get("swarm", {}).get("piece_hash_fail", 0)) for s in boot_snaps)

        dials_tcp_ok += max(float(s.get("transport", {}).get("dials_tcp_ok", 0)) for s in boot_snaps)
        dials_utp_ok += max(float(s.get("transport", {}).get("dials_utp_ok", 0)) for s in boot_snaps)
        dials_tcp_err += max(float(s.get("transport", {}).get("dials_tcp_err", 0)) for s in boot_snaps)
        dials_tcp_timeout += max(float(s.get("transport", {}).get("dials_tcp_timeout", 0)) for s in boot_snaps)
        dials_utp_err += max(float(s.get("transport", {}).get("dials_utp_err", 0)) for s in boot_snaps)
        dials_utp_timeout += max(float(s.get("transport", {}).get("dials_utp_timeout", 0)) for s in boot_snaps)

        tick_lists = [
            s.get("reactor_disk", {}).get("tick_lag_ms_buckets", [])
            for s in boot_snaps
            if isinstance(s.get("reactor_disk", {}).get("tick_lag_ms_buckets"), list)
        ]
        if tick_lists:
            tick_lag_per_boot.append(_elementwise_max(tick_lists))

        slow_lists = [
            s.get("reactor_disk", {}).get("slow_handlers_by_kind")
            for s in boot_snaps
            if isinstance(s.get("reactor_disk", {}).get("slow_handlers_by_kind"), list)
        ]
        if slow_lists:
            has_slow_handlers = True
            slow_handlers_per_boot.append(_elementwise_max(slow_lists))

        for s in boot_snaps:
            proc = s.get("process", {})
            rss_kib_peak = max(rss_kib_peak, float(proc.get("rss_kib_peak", proc.get("rss_kib_now", 0))))
            key = (
                int(s.get("meta", {}).get("captured_unix_s", 0)),
                int(s.get("meta", {}).get("uptime_s", 0)),
            )
            if key > latest_key:
                latest_key = key
                latest_snap = s

    latest_proc = (latest_snap or {}).get("process", {})
    clk_tck = float(latest_proc.get("clk_tck", 100) or 100)
    rss_kib_now = float(latest_proc.get("rss_kib_now", 0))

    uptime_h = uptime_s / 3600.0 if uptime_s > 0 else 0.0
    total_xfer_bytes = downloaded_bytes + uploaded_bytes
    if total_xfer_bytes >= MIN_XFER_BYTES_FOR_CPU and clk_tck > 0:
        cpu_s = (cpu_user_ticks + cpu_sys_ticks) / clk_tck
        cpu_s_per_gib: float | None = cpu_s / (total_xfer_bytes / (1024 ** 3))
    else:
        cpu_s_per_gib = None

    tick_lag_buckets = _elementwise_sum(tick_lag_per_boot)
    tick_lag_gt_100ms_count = sum(tick_lag_buckets[4:]) if len(tick_lag_buckets) > 4 else 0.0
    tick_lag_gt_100ms_per_h = (tick_lag_gt_100ms_count / uptime_h) if uptime_h > 0 else None

    if has_slow_handlers:
        slow_buckets = _elementwise_sum(slow_handlers_per_boot)
        slow_handlers_count: float | None = float(sum(slow_buckets))
        slow_handlers_per_h: float | None = (slow_handlers_count / uptime_h) if uptime_h > 0 else None
    else:
        slow_handlers_count = None
        slow_handlers_per_h = None

    failed_dials_count = dials_tcp_err + dials_tcp_timeout + dials_utp_err + dials_utp_timeout
    total_dials = failed_dials_count + dials_tcp_ok + dials_utp_ok
    failed_dials_per_h = (failed_dials_count / uptime_h) if uptime_h > 0 else None
    failed_dials_ratio = (failed_dials_count / total_dials) if total_dials > 0 else 0.0

    return {
        "boot_count": len(boots),
        "snapshot_count": len(snapshots),
        "uptime_s": uptime_s,
        "cpu_s_per_gib": cpu_s_per_gib,
        "rss_kib": rss_kib_now,
        "rss_kib_peak": rss_kib_peak,
        "tick_lag_gt_100ms_per_h": tick_lag_gt_100ms_per_h,
        "tick_lag_gt_100ms_count": int(tick_lag_gt_100ms_count),
        "slow_handlers_per_h": slow_handlers_per_h,
        "slow_handlers_count": int(slow_handlers_count) if slow_handlers_count is not None else None,
        "failed_dials_per_h": failed_dials_per_h,
        "failed_dials_ratio": failed_dials_ratio,
        "corrupt_bytes": int(corrupt_bytes),
        "piece_hash_fail": int(piece_hash_fail),
    }


def new_corruption_by_date(rt_by_date: dict[str, list[dict[str, Any]]]) -> dict[str, dict[str, int]]:
    """Per-date growth of the since-boot corruption counters, so old damage alerts only once."""
    keys = ("corrupt_bytes", "piece_hash_fail")
    seen: dict[tuple[int, str], int] = {}
    out: dict[str, dict[str, int]] = {}
    for date_str in sorted(rt_by_date):
        day = dict.fromkeys(keys, 0)
        for snap in sorted(rt_by_date[date_str], key=lambda s: int(s.get("meta", {}).get("captured_unix_s", 0))):
            boot = int(snap.get("meta", {}).get("boot_unix_s", 0))
            for key in keys:
                value = int(snap.get("swarm", {}).get(key, 0))
                prev = seen.get((boot, key), 0)
                if value > prev:
                    day[key] += value - prev
                    seen[(boot, key)] = value
        out[date_str] = day
    return out


def load_vpn_snapshots(vpn_dir: Path) -> dict[str, dict[str, Any]]:
    """Load VPN schema v2 snapshots keyed by date string."""
    by_date: dict[str, dict[str, Any]] = {}
    if not vpn_dir.is_dir():
        return by_date

    for entry in sorted(vpn_dir.rglob("*.json")):
        if not entry.is_file() or any(part.startswith(".") for part in entry.relative_to(vpn_dir).parts):
            continue
        try:
            data = json.loads(entry.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if not isinstance(data, dict) or not isinstance(data.get("transitions"), dict):
            continue

        date_str = snapshot_date(entry, data)
        if not date_str:
            continue

        prev = by_date.get(date_str)
        if prev is None or int(data.get("captured_unix_s", 0)) >= int(prev.get("captured_unix_s", 0)):
            by_date[date_str] = data
    return by_date


def _safe_median(values: list[float | None]) -> float | None:
    """Return median of non-None numeric values, or None if empty."""
    clean = [float(v) for v in values if v is not None]
    if not clean:
        return None
    return float(statistics.median(clean))


def evaluate_regressions(
    rt_dir: Path,
    vpn_dir: Path | None = None,
    target_date: str | None = None,
    window_days: int = 7,
) -> dict[str, Any]:
    """Run rolling-median regression checks and missing-snapshot checks."""
    entries = load_rt_entries(rt_dir)
    rt_by_date = {d: [rt for _, _, rt in items] for d, items in entries.items()}
    if not rt_by_date:
        raise ValueError(f"No valid RT snapshots found in {rt_dir}")

    if target_date is None:
        target_date = max(rt_by_date.keys())
    target_dt = parse_date(target_date)

    baseline_dates = [
        (target_dt - dt.timedelta(days=offset)).isoformat()
        for offset in range(window_days, 0, -1)
    ]
    window_all_dates = baseline_dates + [target_date]

    missing_rt_dates = [d for d in window_all_dates if d not in rt_by_date]

    agg_by_date = {
        d: aggregate_rt_day(rt_by_date[d])
        for d in window_all_dates
        if d in rt_by_date
    }
    corruption = new_corruption_by_date(rt_by_date)
    for d, agg in agg_by_date.items():
        agg.update(corruption[d])

    target_agg = agg_by_date.get(target_date)
    if target_agg is None:
        raise ValueError(f"Target date {target_date} has no RT snapshot in {rt_dir}")

    baseline_aggs = [agg_by_date[d] for d in baseline_dates if d in agg_by_date]

    metrics: dict[str, Any] = {}
    alerts: list[dict[str, Any]] = []

    def add_alert(metric: str, value: Any, threshold: Any, baseline_median: Any, message: str) -> None:
        alerts.append(
            {
                "metric": metric,
                "value": value,
                "threshold": threshold,
                "baseline_median": baseline_median,
                "message": message,
            }
        )

    # 1. cpu_s_per_gib
    cpu_med = _safe_median([a["cpu_s_per_gib"] for a in baseline_aggs])
    cpu_val = target_agg["cpu_s_per_gib"]
    cpu_thresh = max(10.0, 2.0 * cpu_med) if cpu_med is not None else None
    metrics["cpu_s_per_gib"] = {"value": cpu_val, "baseline_median": cpu_med, "threshold": cpu_thresh}
    if cpu_val is not None and cpu_thresh is not None and cpu_val > cpu_thresh:
        add_alert("cpu_s_per_gib", cpu_val, cpu_thresh, cpu_med, f"cpu_s_per_gib {cpu_val:.2f} > {cpu_thresh:.2f}")

    # 2. rss_kib (and rss_kib_peak)
    rss_med = _safe_median([a["rss_kib"] for a in baseline_aggs])
    rss_val = target_agg["rss_kib"]
    rss_thresh = max(131072.0, 2.0 * rss_med) if rss_med is not None else None
    metrics["rss_kib"] = {
        "value": rss_val,
        "rss_kib_peak": target_agg["rss_kib_peak"],
        "baseline_median": rss_med,
        "threshold": rss_thresh,
    }
    if rss_thresh is not None and rss_val > rss_thresh:
        add_alert("rss_kib", rss_val, rss_thresh, rss_med, f"rss_kib {rss_val:.0f} > {rss_thresh:.0f}")

    # 3. tick_lag_gt_100ms_per_h
    lag_med = _safe_median([a["tick_lag_gt_100ms_per_h"] for a in baseline_aggs])
    lag_val = target_agg["tick_lag_gt_100ms_per_h"]
    lag_thresh = max(20.0, 3.0 * lag_med) if lag_med is not None else None
    metrics["tick_lag_gt_100ms_per_h"] = {
        "value": lag_val,
        "raw_count": target_agg["tick_lag_gt_100ms_count"],
        "baseline_median": lag_med,
        "threshold": lag_thresh,
    }
    if lag_val is not None and lag_thresh is not None and lag_val > lag_thresh:
        add_alert(
            "tick_lag_gt_100ms_per_h",
            lag_val,
            lag_thresh,
            lag_med,
            f"tick_lag_gt_100ms_per_h {lag_val:.2f} > {lag_thresh:.2f}",
        )

    # 4. slow_handlers_per_h (missing in older snapshots -> None, excluded from median)
    slow_med = _safe_median([a["slow_handlers_per_h"] for a in baseline_aggs])
    slow_val = target_agg["slow_handlers_per_h"]
    slow_thresh = max(20.0, 3.0 * slow_med) if slow_med is not None else None
    metrics["slow_handlers_per_h"] = {
        "value": slow_val,
        "raw_count": target_agg["slow_handlers_count"],
        "baseline_median": slow_med,
        "threshold": slow_thresh,
    }
    if slow_val is not None and slow_thresh is not None and slow_val > slow_thresh:
        add_alert(
            "slow_handlers_per_h",
            slow_val,
            slow_thresh,
            slow_med,
            f"slow_handlers_per_h {slow_val:.2f} > {slow_thresh:.2f}",
        )

    # 5. failed_dials_per_h
    dials_med = _safe_median([a["failed_dials_per_h"] for a in baseline_aggs])
    dials_val = target_agg["failed_dials_per_h"]
    dials_thresh = max(500.0, 2.5 * dials_med) if dials_med is not None else None
    metrics["failed_dials_per_h"] = {
        "value": dials_val,
        "fail_ratio": target_agg["failed_dials_ratio"],
        "baseline_median": dials_med,
        "threshold": dials_thresh,
    }
    if dials_val is not None and dials_thresh is not None and dials_val > dials_thresh:
        add_alert(
            "failed_dials_per_h",
            dials_val,
            dials_thresh,
            dials_med,
            f"failed_dials_per_h {dials_val:.1f} > {dials_thresh:.1f}",
        )

    # 6. new corrupt_bytes & piece_hash_fail (flag any increase even when median == 0)
    corrupt_med = _safe_median([a["corrupt_bytes"] for a in baseline_aggs])
    corrupt_val = target_agg["corrupt_bytes"]
    hash_fail_val = target_agg["piece_hash_fail"]
    metrics["corrupt_bytes"] = {
        "value": corrupt_val,
        "piece_hash_fail": hash_fail_val,
        "baseline_median": corrupt_med,
        "threshold": 0,
    }
    if corrupt_val > 0 or hash_fail_val > 0:
        add_alert(
            "corrupt_bytes",
            corrupt_val,
            0,
            corrupt_med,
            f"new corrupt_bytes={corrupt_val}, piece_hash_fail={hash_fail_val} (> 0)",
        )

    # 7. vpn_unhealthy_secs (when --vpn-dir is provided)
    missing_vpn_dates: list[str] = []
    if vpn_dir is not None:
        vpn_by_date = load_vpn_snapshots(vpn_dir)
        missing_vpn_dates = [d for d in window_all_dates if d not in vpn_by_date]
        vpn_target = vpn_by_date.get(target_date)
        vpn_baseline_vals: list[float | None] = [
            float(vpn_by_date[d]["transitions"]["unhealthy_secs_total"])
            for d in baseline_dates
            if d in vpn_by_date
        ]
        vpn_med = _safe_median(vpn_baseline_vals)
        vpn_thresh = max(60.0, 2.5 * (vpn_med if vpn_med is not None else 0.0))
        vpn_val = float(vpn_target["transitions"]["unhealthy_secs_total"]) if vpn_target else None
        metrics["vpn_unhealthy_secs"] = {
            "value": vpn_val,
            "baseline_median": vpn_med,
            "threshold": vpn_thresh,
        }
        if vpn_val is not None and vpn_val > vpn_thresh:
            add_alert(
                "vpn_unhealthy_secs",
                vpn_val,
                vpn_thresh,
                vpn_med,
                f"vpn_unhealthy_secs {vpn_val:.0f} > {vpn_thresh:.0f}",
            )
    else:
        metrics["vpn_unhealthy_secs"] = None

    # 8. missing_snapshots
    metrics["missing_snapshots"] = {
        "missing_rt_dates": missing_rt_dates,
        "missing_vpn_dates": missing_vpn_dates if vpn_dir is not None else None,
        "window_dates": window_all_dates,
    }
    if missing_rt_dates:
        add_alert(
            "missing_snapshots",
            missing_rt_dates,
            0,
            0,
            f"Missing RT snapshots in window: {', '.join(missing_rt_dates)}",
        )
    if vpn_dir is not None and missing_vpn_dates:
        add_alert(
            "missing_vpn_snapshots",
            missing_vpn_dates,
            0,
            0,
            f"Missing VPN snapshots in window: {', '.join(missing_vpn_dates)}",
        )

    # 9. a second container on the daemon's /config (envelope host data; older snapshots lack it)
    mount_counts = [
        count
        for _, document, _ in entries[target_date]
        if isinstance(document.get("host"), dict)
        and isinstance(count := document["host"].get("config_mount_containers"), int)
    ]
    mount_peak = max(mount_counts, default=None)
    metrics["config_mount_containers"] = {"value": mount_peak, "baseline_median": None, "threshold": 1}
    if mount_peak is not None and mount_peak > 1:
        add_alert(
            "config_mount_containers",
            mount_peak,
            1,
            None,
            f"{mount_peak} containers shared the daemon's /config (> 1)",
        )

    # 10. restarts: warning only, since hourly snapshots miss short-lived boots
    boots = {int(rt.get("meta", {}).get("boot_unix_s", 0) or 0) for rt in rt_by_date[target_date]}
    boot_count = sum(1 for boot in boots if boot > 0)
    warnings: list[dict[str, Any]] = []
    if boot_count > MAX_BOOTS_PER_DAY:
        warnings.append(
            {
                "metric": "daemon_boots",
                "value": boot_count,
                "threshold": MAX_BOOTS_PER_DAY,
                "message": f"at least {boot_count} daemon boots on {target_date} (> {MAX_BOOTS_PER_DAY})",
            }
        )

    present_baseline_dates = [d for d in baseline_dates if d in agg_by_date]

    return {
        "target_date": target_date,
        "warnings": warnings,
        "baseline_dates": present_baseline_dates,
        "baseline_days": len(present_baseline_dates),
        "window_days": window_days,
        "target_summary": {
            "boot_count": target_agg["boot_count"],
            "snapshot_count": target_agg["snapshot_count"],
            "uptime_s": target_agg["uptime_s"],
        },
        "metrics": metrics,
        "alerts": alerts,
        "status": "alert" if alerts else "ok",
    }


def format_text(report: dict[str, Any]) -> str:
    """Format regression report as a concise text table."""
    baseline_days = report.get("baseline_days", len(report["baseline_dates"]))
    window_days = report.get("window_days", baseline_days)
    lines = [
        f"Telemetry Regression Check: {report['target_date']} (status: {report['status'].upper()})",
        f"Baseline dates (baseline_days={baseline_days}/{window_days}): {', '.join(report['baseline_dates']) or 'none'}",
        "",
        f"{'Metric':<26} {'Value':>12} {'Median':>12} {'Threshold':>12}",
        "-" * 66,
    ]
    for name, info in report["metrics"].items():
        if name == "missing_snapshots" or info is None:
            continue
        val = info.get("value")
        med = info.get("baseline_median")
        thr = info.get("threshold")
        val_s = f"{val:.2f}" if isinstance(val, float) else (str(val) if val is not None else "n/a")
        med_s = f"{med:.2f}" if isinstance(med, float) else (str(med) if med is not None else "n/a")
        thr_s = f"{thr:.2f}" if isinstance(thr, float) else (str(thr) if thr is not None else "n/a")
        lines.append(f"{name:<26} {val_s:>12} {med_s:>12} {thr_s:>12}")

    missing = report["metrics"]["missing_snapshots"]["missing_rt_dates"]
    lines.append("")
    lines.append(f"Missing RT snapshots: {', '.join(missing) if missing else 'none'}")
    if report["alerts"]:
        lines.append("")
        lines.append("Alerts:")
        for alert in report["alerts"]:
            lines.append(f"  - [{alert['metric']}] {alert['message']}")
    if report["warnings"]:
        lines.append("")
        lines.append("Warnings:")
        for warning in report["warnings"]:
            lines.append(f"  - [{warning['metric']}] {warning['message']}")
    return "\n".join(lines)


def _default_rt_dir() -> Path:
    here = Path(__file__).resolve().parent
    synced = here / "synced" / "rt"
    return synced if synced.is_dir() else here


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check telemetry snapshots for regressions.")
    parser.add_argument(
        "--rt-dir",
        default=None,
        help="Directory with RT daily/envelope JSON snapshots (default: ./synced/rt if present, else script dir).",
    )
    parser.add_argument("--vpn-dir", default=None, help="Optional directory with VPN schema v2 JSON snapshots.")
    parser.add_argument("--target-date", default=None, help="Target date YYYY-MM-DD (default: latest available).")
    parser.add_argument("--window-days", type=int, default=7, help="Rolling baseline window in days (default: 7).")
    parser.add_argument("--format", choices=("json", "text"), default="json", help="Output format.")
    parser.add_argument("--exit-on-alert", action="store_true", help="Exit 1 when alerts are non-empty.")
    args = parser.parse_args(argv)

    rt_dir = Path(args.rt_dir) if args.rt_dir else _default_rt_dir()

    try:
        report = evaluate_regressions(
            rt_dir=rt_dir,
            vpn_dir=Path(args.vpn_dir) if args.vpn_dir else None,
            target_date=args.target_date,
            window_days=args.window_days,
        )
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2

    if args.format == "json":
        print(json.dumps(report, indent=2))
    else:
        print(format_text(report))

    if args.exit_on_alert and report["alerts"]:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
