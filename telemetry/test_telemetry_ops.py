#!/usr/bin/env python3
"""Unit tests for check-telemetry-regressions.py and daily-utc-report.py."""

from __future__ import annotations

import importlib.util
import json
import os
import shlex
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from test_tower_scripts import mock_tower_commands

TELEMETRY_DIR = Path(__file__).resolve().parent
CHECK_SCRIPT = TELEMETRY_DIR / "check-telemetry-regressions.py"
REPORT_SCRIPT = TELEMETRY_DIR / "daily-utc-report.py"


def _load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None and spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


check_mod = _load_module("check_telemetry_regressions", CHECK_SCRIPT)
report_mod = _load_module("daily_utc_report", REPORT_SCRIPT)


def _make_rt_snapshot(
    *,
    boot_unix_s: int = 1000,
    uptime_s: int = 3600,
    captured_unix_s: int = 1798329600,  # 2026-12-27T00:00:00Z
    build_commit: str = "deadbeef1234",
    cpu_user_ticks: int = 1000,
    cpu_sys_ticks: int = 1000,
    rss_kib_now: int = 30000,
    rss_kib_peak: int = 32000,
    downloaded_bytes: int = 2 * 1024**3,
    uploaded_bytes: int = 1 * 1024**3,
    corrupt_bytes: int = 0,
    piece_hash_fail: int = 0,
    tick_lag_buckets: list[int] | None = None,
    slow_handlers: list[int] | None = None,
    dials_tcp_err: int = 10,
    dials_tcp_timeout: int = 20,
    dials_utp_err: int = 5,
    dials_utp_timeout: int = 15,
) -> dict:
    reactor_disk: dict = {
        "tick_lag_ms_buckets": tick_lag_buckets if tick_lag_buckets is not None else [1000, 10, 0, 0, 1, 0],
    }
    if slow_handlers is not None:
        reactor_disk["slow_handlers_by_kind"] = slow_handlers
    return {
        "meta": {
            "schema_version": 1,
            "build_commit": build_commit,
            "boot_unix_s": boot_unix_s,
            "uptime_s": uptime_s,
            "captured_unix_s": captured_unix_s,
        },
        "process": {
            "rss_kib_now": rss_kib_now,
            "rss_kib_peak": rss_kib_peak,
            "cpu_user_ticks": cpu_user_ticks,
            "cpu_sys_ticks": cpu_sys_ticks,
        },
        "reactor_disk": reactor_disk,
        "transport": {
            "dials_tcp_ok": 1000,
            "dials_utp_ok": 1000,
            "dials_tcp_err": dials_tcp_err,
            "dials_tcp_timeout": dials_tcp_timeout,
            "dials_utp_err": dials_utp_err,
            "dials_utp_timeout": dials_utp_timeout,
        },
        "swarm": {
            "downloaded_bytes": downloaded_bytes,
            "uploaded_bytes": uploaded_bytes,
            "corrupt_bytes": corrupt_bytes,
            "piece_hash_fail": piece_hash_fail,
        },
    }


def _make_vpn_snapshot(
    *,
    captured_unix_s: int,
    healthy: bool = True,
    unhealthy_secs_total: int = 0,
    stale_episodes: int = 0,
) -> dict:
    return {
        "schema_version": 2,
        "captured_unix_s": captured_unix_s,
        "window_s": 86400,
        "revision": "a" * 40,
        "status": "running",
        "health": "healthy" if healthy else "unhealthy",
        "uptime_s": 86400,
        "docker_restart_count": 0,
        "handshake_state": "fresh" if healthy else "stale",
        "handshake_age_s": 10 if healthy else 240,
        "healthy": healthy,
        "wg_rx_bytes": 1000000,
        "wg_tx_bytes": 2000000,
        "pf_enabled": True,
        "port_file_present": True,
        "transmission_same_netns": True,
        "process_rss_kib": 12000,
        "process_fd_count": 20,
        "transitions": {
            "stale_episodes": stale_episodes,
            "fresh_recoveries": stale_episodes,
            "unhealthy_secs_total": unhealthy_secs_total,
            "longest_outage_secs": unhealthy_secs_total,
            "open_outage": False,
            "handshake_read_errors": 0,
            "missing_interface": 0,
            "exhausted_retries": 0,
            "pf_rollback_failures": 0,
            "partial_log_coverage": False,
        },
    }


@unittest.skipUnless(any(TELEMETRY_DIR.glob("*.json")), "private historical snapshot fixtures are not in this worktree")
class TestRealTelemetryRegressions(unittest.TestCase):
    def test_real_latest_anomalies_and_missing_day(self) -> None:
        result = check_mod.evaluate_regressions(
            rt_dir=TELEMETRY_DIR,
            target_date="2026-12-27",
            window_days=7,
        )
        self.assertEqual(result["status"], "alert")
        self.assertEqual(result["target_date"], "2026-12-27")
        alert_metrics = {a["metric"] for a in result["alerts"]}
        self.assertIn("cpu_s_per_gib", alert_metrics)
        self.assertIn("rss_kib", alert_metrics)
        self.assertIn("tick_lag_gt_100ms_per_h", alert_metrics)
        self.assertIn("slow_handlers_per_h", alert_metrics)
        self.assertIn("missing_snapshots", alert_metrics)
        self.assertEqual(
            result["metrics"]["missing_snapshots"]["missing_rt_dates"],
            ["2026-12-20"],
        )

    def test_real_corrupt_bytes_days(self) -> None:
        for target_date in ("2026-12-23", "2026-12-26"):
            result = check_mod.evaluate_regressions(
                rt_dir=TELEMETRY_DIR,
                target_date=target_date,
                window_days=7,
            )
            alert_metrics = {a["metric"] for a in result["alerts"]}
            self.assertIn("corrupt_bytes", alert_metrics)
            self.assertGreater(result["metrics"]["corrupt_bytes"]["value"], 0)
            self.assertGreater(result["metrics"]["corrupt_bytes"]["piece_hash_fail"], 0)

    def test_real_missing_slow_handlers_graceful(self) -> None:
        result = check_mod.evaluate_regressions(
            rt_dir=TELEMETRY_DIR,
            target_date="2026-12-22",
            window_days=1,
        )
        self.assertIsNone(result["metrics"]["slow_handlers_per_h"]["value"])
        self.assertIsNone(result["metrics"]["slow_handlers_per_h"]["baseline_median"])

    def test_cli_exit_on_alert_and_text_format(self) -> None:
        proc = subprocess.run(
            [
                sys.executable,
                str(CHECK_SCRIPT),
                "--rt-dir",
                str(TELEMETRY_DIR),
                "--target-date",
                "2026-12-27",
                "--format",
                "text",
                "--exit-on-alert",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 1)
        self.assertIn("Telemetry Regression Check: 2026-12-27", proc.stdout)
        self.assertIn("2026-12-20", proc.stdout)


class TestRegressionWindowLabel(unittest.TestCase):
    def test_baseline_days_and_window_are_reported_without_changing_alerts(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            rt_dir = Path(tmp)
            for day, ts in (("2026-12-24", 1798070400), ("2026-12-25", 1798156800)):
                (rt_dir / f"{day}.json").write_text(
                    json.dumps({
                        "schema_version": 1,
                        "collector": "tower-rt-v1",
                        "utc_date": day,
                        "captured_unix_s": ts,
                        "rt": _make_rt_snapshot(captured_unix_s=ts),
                    }),
                    encoding="utf-8",
                )
            target_ts = 1798243200
            (rt_dir / "2026-12-26.json").write_text(
                json.dumps({
                    "schema_version": 1,
                    "collector": "tower-rt-v1",
                    "utc_date": "2026-12-26",
                    "captured_unix_s": target_ts,
                    "rt": _make_rt_snapshot(captured_unix_s=target_ts),
                }),
                encoding="utf-8",
            )
            result = check_mod.evaluate_regressions(rt_dir=rt_dir, target_date="2026-12-26", window_days=3)
            self.assertEqual(result["baseline_days"], 2)
            self.assertEqual(result["window_days"], 3)
            self.assertIn("baseline_days=2/3", check_mod.format_text(result))


class TestSyntheticAndMultiBoot(unittest.TestCase):
    def test_multiboot_tower_envelope_aggregation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rt_dir = root / "rt"
            rt_dir.mkdir()
            # Baseline days 2026-12-24 and 2026-12-25
            for day_idx, day in enumerate(("2026-12-24", "2026-12-25")):
                ts = 1798070400 + day_idx * 86400
                env = {
                    "schema_version": 1,
                    "collector": "tower-rt-v1",
                    "utc_date": day,
                    "captured_unix_s": ts,
                    "rt": _make_rt_snapshot(boot_unix_s=100 + day_idx, uptime_s=36000, captured_unix_s=ts),
                }
                (rt_dir / f"{day}.json").write_text(json.dumps(env), encoding="utf-8")

            # Target day 2026-12-26 with two boots and multiple snapshots for boot 1
            b1_s1 = {
                "schema_version": 1,
                "collector": "tower-rt-v1",
                "utc_date": "2026-12-26",
                "captured_unix_s": 1798246800,
                "rt": _make_rt_snapshot(
                    boot_unix_s=500,
                    uptime_s=3600,
                    captured_unix_s=1798246800,
                    build_commit="commitA",
                    downloaded_bytes=1 * 1024**3,
                    uploaded_bytes=1 * 1024**3,
                    tick_lag_buckets=[100, 0, 0, 0, 2, 0],
                    slow_handlers=[0, 0, 1],
                ),
            }
            b1_s2 = {
                "schema_version": 1,
                "collector": "tower-rt-v1",
                "utc_date": "2026-12-26",
                "captured_unix_s": 1798250400,
                "host": {"cgroup_version": "v2", "cgroup_memory": {"current": 120_000_000}, "cgroup_io": {"rbytes": 9000}},
                "rt": _make_rt_snapshot(
                    boot_unix_s=500,
                    uptime_s=7200,
                    captured_unix_s=1798250400,
                    build_commit="commitA",
                    downloaded_bytes=2 * 1024**3,
                    uploaded_bytes=1 * 1024**3,
                    tick_lag_buckets=[200, 0, 0, 0, 4, 1],
                    slow_handlers=[0, 0, 3],
                ),
            }
            b2_s1 = {
                "schema_version": 1,
                "collector": "tower-rt-v1",
                "utc_date": "2026-12-26",
                "captured_unix_s": 1798261200,
                "host": {"cgroup_version": "v2", "cgroup_memory": {"current": 150_000_000}, "cgroup_io": {"rbytes": 12000}},
                "rt": _make_rt_snapshot(
                    boot_unix_s=600,
                    uptime_s=3600,
                    captured_unix_s=1798261200,
                    build_commit="commitB",
                    downloaded_bytes=1 * 1024**3,
                    uploaded_bytes=1 * 1024**3,
                    tick_lag_buckets=[100, 0, 0, 0, 1, 0],
                    slow_handlers=[0, 1, 0],
                ),
            }
            (rt_dir / "tower-2026-12-26-01.json").write_text(json.dumps(b1_s1), encoding="utf-8")
            (rt_dir / "tower-2026-12-26-02.json").write_text(json.dumps(b1_s2), encoding="utf-8")
            (rt_dir / "tower-2026-12-26-03.json").write_text(json.dumps(b2_s1), encoding="utf-8")

            res = check_mod.evaluate_regressions(rt_dir=rt_dir, target_date="2026-12-26", window_days=2)
            self.assertEqual(res["target_summary"]["boot_count"], 2)
            self.assertEqual(res["target_summary"]["snapshot_count"], 3)
            self.assertEqual(res["target_summary"]["uptime_s"], 10800.0)
            # tick_lag >100ms: boot1 max=4+1=5, boot2 max=1 -> total=6 over 3h = 2.0/h
            self.assertEqual(res["metrics"]["tick_lag_gt_100ms_per_h"]["raw_count"], 6)
            self.assertAlmostEqual(res["metrics"]["tick_lag_gt_100ms_per_h"]["value"], 2.0)
            # slow_handlers: boot1 max=3, boot2 max=1 -> total=4 over 3h
            self.assertEqual(res["metrics"]["slow_handlers_per_h"]["raw_count"], 4)

            utc_rep = report_mod.build_utc_report(rt_dir=rt_dir, date="2026-12-26")
            rt_day = utc_rep["days"][0]["rt"]
            self.assertEqual(rt_day["boot_count"], 2)
            self.assertEqual(rt_day["build_commits"], ["commitA", "commitB"])
            self.assertEqual(rt_day["total_uptime_s"], 10800)
            self.assertEqual(rt_day["downloaded_bytes"], 3 * 1024**3)
            self.assertEqual(rt_day["host_cgroup"]["cgroup_memory"]["current"], 150_000_000)

    def test_vpn_unhealthy_alert_and_missing_snapshot(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rt_dir = root / "rt"
            vpn_dir = Path(tmp) / "vpn"
            rt_dir.mkdir()
            vpn_dir.mkdir()

            # 3 days: 2026-12-24, 2026-12-25, 2026-12-26 (RT present all 3; VPN missing 2026-12-24)
            for idx, day in enumerate(("2026-12-24", "2026-12-25", "2026-12-26")):
                ts = 1798070400 + idx * 86400
                (rt_dir / f"{day}.json").write_text(
                    json.dumps(_make_rt_snapshot(captured_unix_s=ts, slow_handlers=[0, 1])),
                    encoding="utf-8",
                )
            (vpn_dir / "2026-12-25.json").write_text(
                json.dumps(_make_vpn_snapshot(captured_unix_s=1798156800, healthy=True, unhealthy_secs_total=10)),
                encoding="utf-8",
            )
            (vpn_dir / "2026-12-26.json").write_text(
                json.dumps(_make_vpn_snapshot(captured_unix_s=1798243200, healthy=False, unhealthy_secs_total=120, stale_episodes=2)),
                encoding="utf-8",
            )

            res = check_mod.evaluate_regressions(
                rt_dir=rt_dir,
                vpn_dir=vpn_dir,
                target_date="2026-12-26",
                window_days=2,
            )
            alert_metrics = {a["metric"] for a in res["alerts"]}
            self.assertIn("vpn_unhealthy_secs", alert_metrics)
            self.assertIn("missing_vpn_snapshots", alert_metrics)
            self.assertEqual(res["metrics"]["missing_snapshots"]["missing_vpn_dates"], ["2026-12-24"])


class TestDailyUtcReportAndLogDedup(unittest.TestCase):
    def test_compare_boots_rejects_freshness_option(self) -> None:
        proc = subprocess.run(
            [sys.executable, "-B", str(REPORT_SCRIPT), "--compare-boots", "aaaa", "bbbb", "--max-age", "0"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(proc.returncode, 2)
        self.assertIn("--max-age requires the daily report", proc.stderr)

    @staticmethod
    def _write_missing_day_logs(root: Path) -> list[Path]:
        first = root / "telemetry-error.log"
        second = root / "telemetry-diagnostics.log"
        first.write_text(
            "2026-12-21T23:00:01-0300 WARN missing_prior_days=2026-12-12 count=1\n"
            "2026-12-24T23:00:02-0300 WARN missing_prior_days=2026-12-12 count=1\n"
            + "2026-12-21T23:00:01-0300 WARN missing_prior_days=2026-12-19 count=1\n" * 6,
            encoding="utf-8",
        )
        second.write_text(
            "2026-12-21T23:00:01-0300 WARN missing_prior_days=2026-12-12 count=1\n" * 6
            + "2026-12-26T23:00:03-0300 WARN missing_prior_days=2026-12-19 count=1\n" * 6,
            encoding="utf-8",
        )
        return [first, second]

    def test_real_log_deduplication(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            log_files = self._write_missing_day_logs(Path(tmp))
            warnings = report_mod.deduplicate_missing_day_warnings(log_files)
        self.assertEqual(len(warnings), 2)
        by_date = {w["date"]: w for w in warnings}
        self.assertEqual(set(by_date.keys()), {"2026-12-12", "2026-12-19"})
        self.assertEqual(by_date["2026-12-12"]["raw_occurrences"], 8)
        self.assertEqual(by_date["2026-12-12"]["first_seen"], "2026-12-21T23:00:01-0300")
        self.assertEqual(by_date["2026-12-12"]["last_seen"], "2026-12-24T23:00:02-0300")
        self.assertEqual(
            by_date["2026-12-12"]["sources"],
            ["telemetry-diagnostics.log", "telemetry-error.log"],
        )
        self.assertEqual(by_date["2026-12-19"]["raw_occurrences"], 12)
        self.assertEqual(by_date["2026-12-19"]["first_seen"], "2026-12-21T23:00:01-0300")
        self.assertEqual(by_date["2026-12-19"]["last_seen"], "2026-12-26T23:00:03-0300")

    def test_unified_utc_join_rt_vpn_web_partial_and_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rt_dir = root / "rt"
            vpn_dir = root / "vpn"
            web_dir = root / "web"
            rt_dir.mkdir()
            vpn_dir.mkdir()
            web_dir.mkdir()

            # 2026-12-26 UTC (1798243200 = 2026-12-26T00:00:00Z)
            ts_26 = 1798246800  # 2026-12-26T01:00:00Z
            ts_27 = 1798333200  # 2026-12-27T01:00:00Z
            (rt_dir / "2026-12-25.json").write_text(
                json.dumps(_make_rt_snapshot(captured_unix_s=ts_26)), encoding="utf-8"
            )
            (rt_dir / "2026-12-26.json").write_text(
                json.dumps(_make_rt_snapshot(captured_unix_s=ts_27)), encoding="utf-8"
            )
            (vpn_dir / "vpn-26.json").write_text(
                json.dumps(_make_vpn_snapshot(captured_unix_s=ts_26, healthy=True, unhealthy_secs_total=5)),
                encoding="utf-8",
            )
            # Full web snapshot on 2026-12-26 UTC, partial web snapshot on 2026-12-27 UTC (only filename fallback)
            (web_dir / "web-26.json").write_text(
                json.dumps(
                    {
                        "captured_unix_s": ts_26,
                        "uptime_s": 86000,
                        "requests_total": 1200,
                        "status_counts": {"200": 1198, "502": 2},
                        "slow_requests": 3,
                        "process_rss_kib": 24000,
                        "revision": "web123",
                    }
                ),
                encoding="utf-8",
            )
            (web_dir / "2026-12-27.json").write_text(
                json.dumps({"requests_total": 50}),
                encoding="utf-8",
            )

            rep = report_mod.build_utc_report(
                rt_dir=rt_dir,
                vpn_dir=vpn_dir,
                web_dir=web_dir,
                log_files=self._write_missing_day_logs(root),
            )
            by_utc = {d["utc_date"]: d for d in rep["days"]}
            self.assertIn("2026-12-26", by_utc)
            self.assertIn("2026-12-27", by_utc)

            d26 = by_utc["2026-12-26"]
            self.assertIsNotNone(d26["rt"])
            self.assertEqual(d26["vpn"]["unhealthy_secs_total"], 5)
            self.assertEqual(d26["web"]["status_502"], 2)
            self.assertEqual(d26["web"]["revision"], "web123")

            d27 = by_utc["2026-12-27"]
            self.assertIsNotNone(d27["rt"])
            self.assertIsNone(d27["vpn"])
            self.assertEqual(d27["web"]["requests_total"], 50)
            self.assertIsNone(d27["web"]["status_502"])
            self.assertIsNone(d27["web"]["revision"])

            md = report_mod.format_markdown(rep)
            self.assertIn("# Daily UTC Telemetry Report", md)
            self.assertIn("2026-12-26", md)
            self.assertIn("2026-12-12", md)

    def test_nested_synced_layout_and_summary_range_dedup(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rt_dir = root / "synced" / "rt"
            snap_dir = rt_dir / "snapshots" / "utc-2026-12-26"
            daily_utc = rt_dir / "daily-utc"
            daily_raw = rt_dir / "daily-rt-raw"
            vpn_dir = root / "synced" / "vpn"
            snap_dir.mkdir(parents=True)
            daily_utc.mkdir(parents=True)
            daily_raw.mkdir(parents=True)
            vpn_dir.mkdir(parents=True)

            ts_25 = 1798160400  # 2026-12-25T01:00:00Z
            ts_26_b1 = 1798246800  # 2026-12-26T01:00:00Z
            ts_26_b2 = 1798268400  # 2026-12-26T07:00:00Z

            # Baseline Dec 25 in daily-utc
            env_25 = {
                "schema_version": 1,
                "collector": "tower-rt-v1",
                "utc_date": "2026-12-25",
                "captured_unix_s": ts_25,
                "rt": _make_rt_snapshot(boot_unix_s=1798150000, uptime_s=36000, captured_unix_s=ts_25),
            }
            (daily_utc / "2026-12-25.json").write_text(json.dumps(env_25), encoding="utf-8")

            # Two boots on Dec 26 inside snapshots/utc-2026-12-26/, plus duplicate of boot 2 in daily-utc and daily-rt-raw
            env_26_b1 = {
                "schema_version": 1,
                "collector": "tower-rt-v1",
                "utc_date": "2026-12-26",
                "captured_unix_s": ts_26_b1,
                "host": {"cgroup_version": "v2", "cgroup_memory": {"stat": {"anon": 100, "file": 200, "slab": 50, "sock": 10}}},
                "rt": _make_rt_snapshot(boot_unix_s=1798200000, uptime_s=7200, captured_unix_s=ts_26_b1, corrupt_bytes=0),
            }
            env_26_b2 = {
                "schema_version": 1,
                "collector": "tower-rt-v1",
                "utc_date": "2026-12-26",
                "captured_unix_s": ts_26_b2,
                "host": {"cgroup_version": "v2", "cgroup_memory": {"stat": {"anon": 120, "file": 220, "slab": 60, "sock": 12}}},
                "rt": _make_rt_snapshot(boot_unix_s=1798250000, uptime_s=3600, captured_unix_s=ts_26_b2, corrupt_bytes=8192),
            }
            (snap_dir / "rt-1-prestop.json").write_text(json.dumps(env_26_b1), encoding="utf-8")
            (snap_dir / "rt-2-hourly.json").write_text(json.dumps(env_26_b2), encoding="utf-8")
            (daily_utc / "2026-12-26.json").write_text(json.dumps(env_26_b2), encoding="utf-8")
            (daily_raw / "2026-12-26.json").write_text(json.dumps(env_26_b2["rt"]), encoding="utf-8")

            reg = check_mod.evaluate_regressions(rt_dir=rt_dir, target_date="2026-12-26", window_days=1)
            self.assertEqual(reg["target_summary"]["boot_count"], 2)
            # Duplicate of boot 2 across snapshots/, daily-utc/, daily-rt-raw/ must be deduplicated to 2 total snapshots
            self.assertEqual(reg["target_summary"]["snapshot_count"], 2)
            self.assertEqual(reg["metrics"]["corrupt_bytes"]["value"], 8192)

            # Summary range form emitted by sync-telemetry.sh when >10 missing days
            log_file = root / "telemetry-sync.log"
            log_file.write_text(
                "2026-12-27T23:05:00Z WARN missing_prior_days=3_days(2026-12-10..2026-12-12) count=3\n"
                "2026-12-28T23:05:00Z WARN missing_prior_days=2026-12-12 count=1\n",
                encoding="utf-8",
            )
            rep = report_mod.build_utc_report(rt_dir=rt_dir, log_files=[log_file])
            by_utc = {d["utc_date"]: d for d in rep["days"]}
            self.assertEqual(by_utc["2026-12-26"]["rt"]["boot_count"], 2)
            self.assertEqual(by_utc["2026-12-26"]["rt"]["snapshot_count"], 2)
            self.assertIsNotNone(by_utc["2026-12-26"]["rt"]["host_cgroup"])
            self.assertEqual(
                by_utc["2026-12-26"]["rt"]["host_cgroup"]["cgroup_memory"]["stat"]["sock"],
                12,
            )
            warn_by_date = {w["date"]: w for w in rep["missing_day_warnings"]}
            self.assertEqual(set(warn_by_date.keys()), {"2026-12-10", "2026-12-11", "2026-12-12"})
            self.assertEqual(warn_by_date["2026-12-12"]["raw_occurrences"], 2)

    def test_source_freshness_max_age_and_optional_web_absence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rt_dir, vpn_dir = root / "rt", root / "vpn"
            rt_dir.mkdir()
            vpn_dir.mkdir()
            now = 1798416000  # 2026-12-28T00:00:00Z
            captured = now - 2 * 3600
            (rt_dir / "rt.json").write_text(
                json.dumps({
                    "schema_version": 1,
                    "collector": "tower-rt-v1",
                    "utc_date": "2026-12-27",
                    "captured_unix_s": captured,
                    "rt": _make_rt_snapshot(captured_unix_s=captured),
                }),
                encoding="utf-8",
            )
            (vpn_dir / "vpn.json").write_text(
                json.dumps(_make_vpn_snapshot(captured_unix_s=captured)), encoding="utf-8"
            )
            sync_log = root / "telemetry-sync.log"
            sync_log.write_text(
                "2026-12-28T00:01:00Z ERROR sync_failed source=rt subdir=daily-utc\n"
                "2026-12-28T00:02:00Z INFO synced source=rt accepted=2\n",
                encoding="utf-8",
            )

            report = report_mod.build_utc_report(
                rt_dir=rt_dir, vpn_dir=vpn_dir, log_files=[sync_log], max_age_h=1, now=now
            )
            freshness = report["freshness"]
            self.assertEqual(freshness["status"], "flagged")
            self.assertEqual(freshness["problems"], ["rt:stale age_h=2.0>1", "vpn:stale age_h=2.0>1"])
            self.assertEqual(freshness["sources"]["rt"]["last_sync_status"], "synced")
            self.assertEqual(freshness["sources"]["rt"]["sync_failure_lines"], 1)
            self.assertTrue(freshness["sources"]["web"]["absent"])
            self.assertIsNone(freshness["sources"]["web"]["stale"])
            self.assertIn("absent (optional)", report_mod.format_markdown(report))

            empty_vpn_dir = root / "empty-vpn"
            empty_vpn_dir.mkdir()
            no_vpn_data = report_mod.build_utc_report(rt_dir=rt_dir, vpn_dir=empty_vpn_dir, max_age_h=1, now=now)
            self.assertEqual(no_vpn_data["freshness"]["status"], "flagged")
            self.assertIn("vpn:missing", no_vpn_data["freshness"]["problems"])

            preflight_log = root / "telemetry-sync.log"
            preflight_log.write_text(
                "2026-12-28T00:03:00Z ERROR ssh_preflight_failed class=connection\n"
                "2026-12-28T00:04:00Z INFO synced source=rt status=partial accepted=1 rejected=1\n",
                encoding="utf-8",
            )
            sync = report_mod.load_sync_status([preflight_log])
            self.assertEqual(sync["rt"]["last_sync_status"], "partial")
            self.assertEqual(sync["rt"]["sync_failure_lines"], 1)
            self.assertEqual(sync["vpn"]["last_sync_status"], "ssh_preflight_failed")
            self.assertEqual(sync["web"]["last_sync_status"], "ssh_preflight_failed")

            cli_missing = subprocess.run(
                [sys.executable, str(REPORT_SCRIPT), "--rt-dir", str(empty_vpn_dir), "--max-age", "1"],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(cli_missing.returncode, 3)
            self.assertIn("freshness check flagged", cli_missing.stderr)

    def test_compare_boots_reports_revision_and_per_boot_range(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            rt_dir = Path(tmp)
            for index, (capture, uptime, rss, peak) in enumerate(
                ((1798329600, 3600, 10000, 11000), (1798333200, 7200, 15000, 16000))
            ):
                (rt_dir / f"snap-{index}.json").write_text(
                    json.dumps(
                    {
                        "schema_version": 1,
                        "collector": "tower-rt-v1",
                        "utc_date": "2026-12-27",
                        "captured_unix_s": capture,
                        "rt": _make_rt_snapshot(
                            boot_unix_s=1798320000,
                            uptime_s=uptime,
                            captured_unix_s=capture,
                            build_commit="abc123456789",
                            rss_kib_now=rss,
                            rss_kib_peak=peak,
                        ),
                    }
                    ),
                    encoding="utf-8",
                )
            result = report_mod.compare_boots(report_mod.load_rt_by_utc_date(rt_dir), ["abc123", "fff"])
            boot = result["abc123"][0]
            self.assertEqual(boot["revision_prefix"], "abc123")
            self.assertEqual(boot["rss_kib_first"], 10000)
            self.assertEqual(boot["rss_kib_last"], 15000)
            self.assertEqual(boot["rss_kib_peak"], 16000)
            self.assertEqual(boot["sample_count"], 2)
            self.assertEqual(boot["uptime_s"], 7200)
            self.assertEqual(result["fff"], [])


class TestTelemetryShellWorkflows(unittest.TestCase):
    def _sync_fixture(self, root: Path) -> tuple[dict[str, str], Path, Path, Path]:
        data = root / "data"
        remote = root / "remote"
        known_hosts = root / "known_hosts"
        bin_dir = root / "bin"
        for path in (remote / "rt" / "snapshots", remote / "rt" / "daily-utc", remote / "rt" / "daily-rt-raw", remote / "vpn", remote / "web", data / "synced" / "rt" / "daily-utc", bin_dir):
            path.mkdir(parents=True, exist_ok=True)
        known_hosts.write_text("fixture.invalid ssh-ed25519 AAAAfixture\n", encoding="utf-8")
        ssh_log, rsync_log = root / "ssh.jsonl", root / "rsync.jsonl"
        ssh = bin_dir / "ssh-mock"
        ssh.write_text(
            "#!/usr/bin/env python3\nimport json, os, sys\nargs=sys.argv[1:]\n"
            "with open(os.environ['MOCK_SSH_LOG'], 'a', encoding='utf-8') as f: f.write(json.dumps({'argv':args,'cwd':os.getcwd()})+'\\n')\n"
            "if '-MNf' in args: raise SystemExit(int(os.environ.get('MOCK_PREFLIGHT_RC','0')))\n"
            "if args and args[-1].startswith('test -d '):\n"
            "    raise SystemExit(0 if os.environ.get('MOCK_WEB_PRESENT') == '1' else 1)\n"
            "raise SystemExit(0)\n",
            encoding="utf-8",
        )
        rsync = bin_dir / "rsync-mock"
        rsync.write_text(
            "#!/usr/bin/env python3\nimport json, os, shutil, sys\nargs=sys.argv[1:]\n"
            "with open(os.environ['MOCK_RSYNC_LOG'], 'a', encoding='utf-8') as f: f.write(json.dumps({'argv':args,'cwd':os.getcwd()})+'\\n')\n"
            "src, dst = args[-2:]\nsrc_path = src.split(':', 1)[1].rstrip('/')\n"
            "if os.environ.get('MOCK_FAIL_RT') == '1' and '/rt/' in src_path: raise SystemExit(23)\n"
            "ignore = shutil.ignore_patterns('.web.*') if '--exclude=.web.*' in args else None\n"
            "shutil.copytree(src_path, dst.rstrip('/'), dirs_exist_ok=True, ignore=ignore)\n",
            encoding="utf-8",
        )
        ssh.chmod(0o755)
        rsync.chmod(0o755)
        env = {
            "SYNC_DATA_DIR": str(data), "TOWER_SSH_TARGET": "test-user@fixture.invalid",
            "TOWER_KNOWN_HOSTS": str(known_hosts), "TOWER_RT_DIR": str(remote / "rt"),
            "TOWER_VPN_DIR": str(remote / "vpn"), "TOWER_WEB_DIR": str(remote / "web"),
            "SYNC_SSH_BIN": str(ssh), "SYNC_RSYNC_BIN": str(rsync), "SYNC_TODAY_OVERRIDE": "2026-12-28",
            "MOCK_SSH_LOG": str(ssh_log), "MOCK_RSYNC_LOG": str(rsync_log),
            "PATH": "/usr/bin:/bin",
        }
        return env, ssh_log, rsync_log, data

    def test_web_collector_sync_and_report(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env, _, rsync_log, data = self._sync_fixture(root)
            web_env = mock_tower_commands(root / "remote")
            env["MOCK_WEB_PRESENT"] = "1"
            for scenario in ("", "rollover"):
                web_env["MOCK_SCENARIO"] = scenario
                collector = subprocess.run(
                    ["bash", str(TELEMETRY_DIR / "tower-collect-web.sh")],
                    env=web_env, capture_output=True, text=True, check=False,
                )
                self.assertEqual(collector.returncode, 0, collector.stderr)
            (Path(web_env["TOWER_WEB_DIR"]) / ".web.unpublished.json").write_text("{}")
            sync = subprocess.run(
                ["bash", str(TELEMETRY_DIR / "sync-telemetry.sh"), "--since", "2026-12-27"],
                env=env, capture_output=True, text=True, check=False,
            )
            self.assertEqual(sync.returncode, 0, sync.stderr)
            self.assertIn("--exclude=.web.*", rsync_log.read_text())
            web = data / "synced" / "web"
            self.assertEqual(sorted(entry.name for entry in web.iterdir()), ["2026-12-27.json", "2026-12-28.json"])
            self.assertEqual(set(report_mod.load_web_by_utc_date(web)), {"2026-12-27", "2026-12-28"})
            report = report_mod.build_utc_report(
                rt_dir=data / "synced" / "rt", web_dir=web,
                log_files=[data / "telemetry-sync.log"], date="2026-12-27",
            )
            self.assertIs(report["days"][0]["web"]["healthy"], True)
            self.assertEqual(report["days"][0]["web"]["requests_total"], 3)
            self.assertEqual(report["days"][0]["web"]["status_502"], 1)
            self.assertEqual(report["freshness"]["sources"]["web"]["last_sync_status"], "synced")
            self.assertIn("| True | 3 | 1 |", report_mod.format_markdown(report))

    def test_sync_reports_full_rt_transfer_failure(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            env, _, _, data = self._sync_fixture(Path(tmp))
            env["MOCK_FAIL_RT"] = "1"
            proc = subprocess.run(
                ["bash", str(TELEMETRY_DIR / "sync-telemetry.sh")],
                env=env, capture_output=True, text=True, check=False,
            )
            self.assertEqual(proc.returncode, 1, proc.stderr)
            sync = report_mod.load_sync_status([data / "telemetry-sync.log"])
            self.assertEqual(sync["rt"], {"last_sync_status": "sync_failed", "sync_failure_lines": 3})
            self.assertEqual(sync["vpn"]["last_sync_status"], "synced")

    def test_sync_preflight_failure_is_sanitized_and_skips_rsync(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env, ssh_log, rsync_log, data = self._sync_fixture(root)
            env["MOCK_PREFLIGHT_RC"] = "255"
            proc = subprocess.run(["bash", str(TELEMETRY_DIR / "sync-telemetry.sh")], env=env, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 1)
            self.assertFalse(rsync_log.exists())
            log_text = (data / "telemetry-sync.log").read_text(encoding="utf-8")
            self.assertIn("ERROR ssh_preflight_failed class=connection", log_text)
            self.assertNotIn("fixture.invalid", log_text)
            self.assertNotIn("test-user", log_text)
            self.assertEqual(list(data.glob(".sync-stage.*")), [])
            self.assertTrue(ssh_log.exists())

    def test_sync_shares_private_control_path_and_skips_unchanged_invalid_json(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env, ssh_log, rsync_log, data = self._sync_fixture(root)
            remote_file = root / "remote" / "rt" / "daily-utc" / "2026-12-26.json"
            local_file = data / "synced" / "rt" / "daily-utc" / "2026-12-26.json"
            historical = b'{"historical-invalid":true}\n'
            remote_file.write_bytes(historical)
            local_file.write_bytes(historical)
            proc = subprocess.run(["bash", str(TELEMETRY_DIR / "sync-telemetry.sh")], env=env, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.assertEqual(local_file.read_bytes(), historical)
            self.assertEqual(list((data / ".telemetry-rejected").glob("rejected-*.json")), [])
            ssh_records = [json.loads(line) for line in ssh_log.read_text(encoding="utf-8").splitlines()]
            rsync_records = [json.loads(line) for line in rsync_log.read_text(encoding="utf-8").splitlines()]
            preflight_record = next(record for record in ssh_records if "-MNf" in record["argv"])
            preflight = preflight_record["argv"]
            preflight_path = next(arg.split("=", 1)[1] for arg in preflight if arg.startswith("ControlPath="))
            rsync_ssh_args = [shlex.split(record["argv"][record["argv"].index("-e") + 1]) for record in rsync_records]
            rsync_paths = [arg.split("=", 1)[1] for args in rsync_ssh_args for arg in args if arg.startswith("ControlPath=")]
            self.assertEqual(preflight_path, "c")
            self.assertTrue(rsync_paths)
            self.assertEqual(set(rsync_paths), {preflight_path})
            self.assertTrue(all(args[0] == env["SYNC_SSH_BIN"] for args in rsync_ssh_args))
            self.assertTrue(all(record["cwd"] == preflight_record["cwd"] for record in rsync_records))
            cleanup = next(record for record in ssh_records if "-O" in record["argv"])
            self.assertIn(f"ControlPath={preflight_path}", cleanup["argv"])
            self.assertEqual(cleanup["cwd"], preflight_record["cwd"])
            self.assertTrue(preflight_record["cwd"].startswith(str(data.resolve() / ".sync-stage.")))
            self.assertEqual(list(data.glob(".sync-stage.*")), [])
            remote_file.write_bytes(b'{"changed-invalid":true}\n')
            proc = subprocess.run(["bash", str(TELEMETRY_DIR / "sync-telemetry.sh")], env=env, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.assertEqual(local_file.read_bytes(), historical)
            self.assertTrue(list((data / ".telemetry-rejected").glob("rejected-*.json")))

    def test_nightly_wrapper_emits_report_after_alert_and_keeps_first_failure(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            scripts, fakebin, data = root / "scripts", root / "bin", root / "data"
            scripts.mkdir()
            fakebin.mkdir()
            (scripts / "nightly-telemetry.sh").write_text(
                (TELEMETRY_DIR / "nightly-telemetry.sh").read_text(encoding="utf-8"), encoding="utf-8"
            )
            for source in ("check-telemetry-regressions.py", "daily-utc-report.py"):
                (scripts / source).write_text("# fixture sibling\n", encoding="utf-8")
            sync = scripts / "sync-telemetry.sh"
            sync.write_text("#!/bin/sh\nprintf 'sync %s\\n' \"$*\" >> \"$MOCK_STAGES\"\nexit \"${MOCK_SYNC_RC:-0}\"\n", encoding="utf-8")
            sync.chmod(0o755)
            python = fakebin / "python3"
            python.write_text(
                "#!/bin/sh\ncase \"$2\" in\n"
                "  *check-telemetry-regressions.py) printf 'check %s\\n' \"$*\" >> \"$MOCK_STAGES\"; exit \"${MOCK_CHECK_RC:-0}\" ;;\n"
                "  *daily-utc-report.py) printf 'report %s\\n' \"$*\" >> \"$MOCK_STAGES\"; echo '# mock report'; exit \"${MOCK_REPORT_RC:-0}\" ;;\nesac\nexit 99\n",
                encoding="utf-8",
            )
            python.chmod(0o755)
            stage_log = root / "stages.log"
            env = {
                "PATH": f"{fakebin}:/usr/bin:/bin",
                "SYNC_DATA_DIR": str(data),
                "MOCK_STAGES": str(stage_log),
                "MOCK_CHECK_RC": "1",
                "SYNC_SSH_BIN": "/usr/bin/false",
                "SYNC_RSYNC_BIN": "/usr/bin/false",
            }
            proc = subprocess.run(["bash", str(scripts / "nightly-telemetry.sh"), "--backfill"], env=env, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 1)
            self.assertIn("# mock report", proc.stdout)
            stages = stage_log.read_text(encoding="utf-8")
            self.assertIn("sync --backfill", stages)
            self.assertIn("--window-days 7", stages)
            self.assertIn("--exit-on-alert", stages)
            self.assertIn("--days 7", stages)
            self.assertIn("--format markdown", stages)
            env["MOCK_SYNC_RC"] = "7"
            env["MOCK_CHECK_RC"] = "0"
            proc = subprocess.run(["bash", str(scripts / "nightly-telemetry.sh")], env=env, capture_output=True, text=True)
            self.assertEqual(proc.returncode, 7)
            self.assertIn("# mock report", proc.stdout)

    def test_since_boot_corruption_alerts_only_on_increase(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            rt_dir = Path(tmp)
            for idx, corrupt in enumerate((4096, 4096, 8192)):
                ts = 1798156800 + idx * 86400  # 2026-12-25..27, one boot
                (rt_dir / f"rt-{idx}.json").write_text(
                    json.dumps(_make_rt_snapshot(captured_unix_s=ts, corrupt_bytes=corrupt)), encoding="utf-8"
                )
            for date, expected in (("2026-12-25", 4096), ("2026-12-26", 0), ("2026-12-27", 4096)):
                res = check_mod.evaluate_regressions(rt_dir=rt_dir, target_date=date, window_days=1)
                self.assertEqual(res["metrics"]["corrupt_bytes"]["value"], expected)
                self.assertEqual("corrupt_bytes" in {a["metric"] for a in res["alerts"]}, expected > 0)


class TestDuplicateInstanceAndRestarts(unittest.TestCase):
    DAY = "2026-12-27"
    TS = 1798329600  # 2026-12-27T00:00:00Z

    def _write(self, rt_dir: Path, name: str, *, boot: int, offset: int, host: dict | None) -> None:
        ts = self.TS + offset
        snap = _make_rt_snapshot(boot_unix_s=boot, captured_unix_s=ts)
        if host is not None:
            snap = {"schema_version": 1, "collector": "tower-rt-v1", "captured_unix_s": ts, "host": host, "rt": snap}
        (rt_dir / f"rt-{name}.json").write_text(json.dumps(snap), encoding="utf-8")

    def _check(self, rt_dir: Path) -> dict:
        return check_mod.evaluate_regressions(rt_dir=rt_dir, target_date=self.DAY, window_days=1)

    def test_peak_mount_count_across_envelopes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            rt_dir = Path(tmp)
            # A legacy raw snapshot, a null count, an envelope without the field and a duplicate.
            self._write(rt_dir, "legacy", boot=100, offset=10, host=None)
            self._write(rt_dir, "null", boot=100, offset=20, host={"config_mount_containers": None})
            self._write(rt_dir, "old", boot=100, offset=30, host={})
            self.assertIsNone(self._check(rt_dir)["metrics"]["config_mount_containers"]["value"])

            self._write(rt_dir, "one", boot=100, offset=40, host={"config_mount_containers": 1})
            res = self._check(rt_dir)
            self.assertNotIn("config_mount_containers", {a["metric"] for a in res["alerts"]})

            for name, offset in (("two", 50), ("two-copy", 50), ("later-one", 60)):
                count = 1 if name == "later-one" else 2
                self._write(rt_dir, name, boot=100, offset=offset, host={"config_mount_containers": count})
            res = self._check(rt_dir)
            self.assertEqual(res["metrics"]["config_mount_containers"]["value"], 2)
            self.assertEqual([a["metric"] for a in res["alerts"]].count("config_mount_containers"), 1)

    def test_duplicate_snapshot_keeps_the_highest_mount_count(self) -> None:
        # Files load in name order, so the copy that is kept comes first and has the lower count.
        for first in (None, {}, {"config_mount_containers": 1}):
            with self.subTest(first=first), tempfile.TemporaryDirectory() as tmp:
                rt_dir = Path(tmp)
                self._write(rt_dir, "a", boot=100, offset=10, host=first)
                self._write(rt_dir, "b", boot=100, offset=10, host={"config_mount_containers": 2})
                self._write(rt_dir, "c", boot=100, offset=10, host={"config_mount_containers": 1})
                res = self._check(rt_dir)
                self.assertEqual(res["metrics"]["config_mount_containers"]["value"], 2)
                self.assertIn("config_mount_containers", {a["metric"] for a in res["alerts"]})
                self.assertEqual(len(check_mod.load_rt_entries(rt_dir)[self.DAY]), 1)

    def test_more_than_three_boots_is_only_a_warning(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            rt_dir = Path(tmp)
            for index, boot in enumerate((100, 200, 300, 300, 0)):
                self._write(rt_dir, str(index), boot=boot, offset=index * 100, host={})
            before = self._check(rt_dir)
            self.assertEqual(before["warnings"], [])

            self._write(rt_dir, "fourth", boot=400, offset=900, host={})
            after = self._check(rt_dir)
            self.assertEqual([w["value"] for w in after["warnings"]], [4])
            self.assertEqual(after["alerts"], before["alerts"])
            self.assertEqual(after["status"], before["status"])
            self.assertIn("[daemon_boots]", check_mod.format_text(after))


if __name__ == "__main__":
    unittest.main()
