"""Exercise the Tower scripts with local command fixtures."""

from __future__ import annotations

import json
import os
import shlex
import stat
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

TELEMETRY = Path(__file__).resolve().parent

MOCK = r'''
import json
import os
import subprocess
import sys
import time
from pathlib import Path

command = Path(sys.argv[0]).name
args = sys.argv[1:]
journal = Path(os.environ["MOCK_JOURNAL"])
events = [json.loads(line) for line in journal.read_text().splitlines()] if journal.exists() else []
scenario = os.environ.get("MOCK_SCENARIO")

def record(*event):
    with journal.open("a") as journal_file:
        journal_file.write(json.dumps(event) + "\n")

if command == "curl":
    assert args[0] == "-q"
    assert args[args.index("--noproxy") + 1] == "*"
    if args[-1].endswith("/healthz"):
        assert args[-1] == "http://127.0.0.1:9092/healthz"
        record("web-probe")
        print("503" if scenario in {"web-partial", "rollover"} else "200", end="")
        sys.exit(0)
    assert args[-1] == "http://127.0.0.1:9091/transmission/rpc"
    config = sys.stdin.read()
    assert 'user = "fixture-user:fixture-pass"' in config
    request = json.loads(args[args.index("--data-binary") + 1])
    assert request["jsonrpc"] == "2.0"
    method = request["method"]
    if "X-Transmission-Session-Id: fixtureSession123" not in config:
        record("challenge", method)
        sys.stdout.write("HTTP/1.1 409 Conflict\r\nx-transmission-session-id: fixtureSession123\r\n\r\n")
        sys.exit(0)
    record("rpc", method)
    if method == "torrent_stop":
        assert request["params"] == {}
        result = {}
    elif method == "session_stats":
        polls = events.count(["rpc", "session_stats"])
        active = int(polls == 0 or scenario == "active-timeout")
        result = {"active_torrent_count": None if scenario == "invalid-count" else active}
    elif method == "torrent_get":
        assert request["params"] == {"fields": ["status", "tracker_stats"]}
        active = scenario == "reactivated" and ["prestop"] in events
        trackers = [{"announce_state": 0, "next_announce_time": 0}] if scenario == "hidden-retry" else []
        result = {"torrents": [{"status": 4 if active else 0, "tracker_stats": trackers}]}
    else:
        sys.exit(99)
    reply = {"id": request["id"], "jsonrpc": "2.0", "result": result}
    if scenario == "rejected-stop" and method == "torrent_stop":
        reply = {"id": 1, "jsonrpc": "2.0", "error": {"message": "fixture-private-detail"}}
    sys.stdout.write("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n" + json.dumps(reply))
elif command == "docker":
    verb = args[0]
    name = args[-1]
    if verb == "logs":
        assert args[1] == "--since" and args[3] == "--until" and name == "rusty-transmission-web"
        record("logs", args[2], args[4])
        print('INFO rusty_transmission_web::proxy: rpc proxy request method=POST path="/transmission/rpc" status=200 latency_ms=2')
        print('WARN rusty_transmission_web::proxy: rpc proxy error method=POST path="/transmission/rpc" status=502 latency_ms=2', file=sys.stderr)
        print('WARN unrelated path=/transmission/rpc status=502 endpoint=http://192.0.2.1/fixture-private-detail')
        if scenario == "rollover" and args[4] == "1798416000":
            print('INFO rusty_transmission_web::proxy: rpc proxy request method=POST path="/transmission/rpc" status=200 latency_ms=1')
        sys.exit(int(scenario in {"web-partial", "rollover-logs-failed"}))
    if verb == "stop":
        assert args == ["stop", "--time", "60", "rusty-transmission"]
        record("container-stop", name)
        sys.exit(int(scenario == "docker-stop-failed"))
    assert verb == "inspect" and args[1] == "--format"
    fmt = args[2]
    if fmt.startswith("{{.State.Running}}|"):
        assert name == "rusty-transmission-web"
        record("web-inspect")
        if scenario == "web-inspect-failed":
            sys.exit(1)
        revision = "fixture-private-detail" if scenario == "web-partial" else "abcdef1234"
        print(f"true|2026-12-27T10:00:00.123456789Z|2|{revision}")
    elif fmt == "{{.Config.StopTimeout}}":
        record("stop-timeout", name)
        print("<nil>" if scenario == "bad-stop-timeout" else "60")
    elif fmt == "{{.Id}}":
        record("container-id", name)
        new = ["recreate", name] in events and scenario != "same-container"
        print(("b" if new else "a") * 64)
    elif fmt == "{{.State.Running}}":
        record("running", name)
        print("true")
    elif fmt == "{{.State.Health.Status}}":
        record("health", name)
        healthy = ["health", name] in events
        print("healthy" if healthy else "starting")
    else:
        sys.exit(99)
elif command == "date":
    assert args == ["-u", "+%s"]
    print("1798416300" if scenario in {"rollover", "rollover-logs-failed"} else "1798372800")
elif command == "mountpoint":
    assert args == ["-q", "/mnt/user"]
    record("mountpoint")
    sys.exit(1)
elif command == "mkdir":
    record("mkdir", *args)
    sys.exit(99)
elif command == "flock":
    assert args == ["-n", "9"]
    sys.exit(int(scenario == "locked"))
elif command == "timeout":
    assert args[1] == "docker"
    if scenario == "vpn-inspect-timeout":
        sys.exit(124)
    sys.exit(subprocess.run(args[1:], timeout=int(args[0]), check=False).returncode)
elif command == "sleep":
    record("sleep", *args)
    if scenario == "active-timeout" and args == ["1"]:
        time.sleep(1)
elif command == "prestop":
    assert args == ["--mode", "prestop"]
    record("prestop")
    sys.exit(int(scenario == "prestop-failed"))
elif command == "recreate-fixture":
    record("recreate", *args)
    if scenario == "sidecar-failed":
        assert args == ["rusty-vpn-sidecar"]
        sys.exit(1)
else:
    sys.exit(99)
'''


def mock_tower_commands(root: Path) -> dict[str, str]:
    mock = root / "fixture-command"
    mock.write_text(f"#!{sys.executable}\n" + MOCK, encoding="utf-8")
    mock.chmod(0o755)
    for name in ("docker", "curl", "date", "flock", "sleep", "timeout", "recreate-fixture", "ssh", "rsync", "mountpoint"):
        (root / name).symlink_to(mock)
    recreate = root / "recreate"
    recreate.write_text(
        f'exec {shlex.quote(str(root / "recreate-fixture"))} "$@"\n',
        encoding="utf-8",
    )
    recreate.chmod(0o644)
    prestop_fixture = root / "hooks" / "prestop"
    prestop_fixture.parent.mkdir()
    prestop_fixture.symlink_to(mock)
    prestop = root / "prestop"
    prestop.write_text(f'exec {shlex.quote(str(prestop_fixture))} "$@"\n', encoding="utf-8")
    prestop.chmod(0o644)
    return {
        "PATH": f"{root}:/usr/bin:/bin",
        "TOWER_WEB_LOCK": str(root / "web.lock"),
        "TOWER_WEB_DIR": str(root / "web"),
        "MOCK_JOURNAL": str(root / "calls.jsonl"),
        "RT_RECREATE_LOCK": str(root / "recreate.lock"),
    }


class TestTowerScripts(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for script in TELEMETRY.glob("tower-*.sh"):
            installed = self.root / script.name
            installed.write_bytes(script.read_bytes())
            installed.chmod(0o644)
        self.env = mock_tower_commands(self.root)
        self.journal = Path(self.env["MOCK_JOURNAL"])

    def calls(self) -> list[list[str]]:
        if not self.journal.exists():
            return []
        return [json.loads(line) for line in self.journal.read_text().splitlines()]

    def script(self, script: str, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["/bin/bash", str(self.root / script), *args],
            input="fixture-user\nfixture-pass\n",
            env=self.env, capture_output=True, text=True, timeout=15, check=False,
        )

    def apply_recreate(self, *args: str) -> subprocess.CompletedProcess[str]:
        return self.script(
            "tower-safe-recreate.sh", "--apply", "--recreate", str(self.root / "recreate"),
            "--prestop", str(self.root / "prestop"), *args,
        )

    @property
    def web_snapshot(self) -> Path:
        return self.root / "web" / "2026-12-27.json"

    def test_web_unmounted_share_is_rejected_before_any_writes(self) -> None:
        del self.env["TOWER_WEB_DIR"]
        (self.root / "mkdir").symlink_to(self.root / "fixture-command")
        proc = self.script("tower-collect-web.sh")
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("/mnt/user must be mounted", proc.stderr)
        self.assertEqual(self.calls(), [["mountpoint"]])
        self.assertFalse(Path(self.env["TOWER_WEB_LOCK"]).exists())

    def test_web_lock_contention_skips_collection(self) -> None:
        self.env["MOCK_SCENARIO"] = "locked"
        proc = self.script("tower-collect-web.sh")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(self.calls(), [])
        self.assertFalse(self.web_snapshot.parent.exists())

    def test_web_snapshot_contains_only_safe_aggregates(self) -> None:
        proc = self.script("tower-collect-web.sh")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(self.calls(), [["web-inspect"], ["web-probe"], ["logs", "2026-12-27T00:00:00Z", "1798372800"]])
        raw = self.web_snapshot.read_text()
        self.assertNotIn("fixture-private-detail", raw)
        self.assertNotIn("192.0.2.1", raw)
        self.assertEqual(stat.S_IMODE(self.web_snapshot.stat().st_mode), 0o600)
        self.assertEqual(json.loads(raw), {
            "schema_version": 1, "collector": "tower-web-v1", "utc_date": "2026-12-27",
            "captured_unix_s": 1798372800, "running": True, "healthy": True,
            "docker_restart_count": 2, "uptime_s": 7200, "revision": "abcdef1234",
            "requests_total": 2, "status_502": 1,
        })
        self.assertEqual(list(self.web_snapshot.parent.iterdir()), [self.web_snapshot])

    def test_web_unavailable_logs_leave_null_counts_and_inspect_failure_keeps_snapshot(self) -> None:
        self.env["MOCK_SCENARIO"] = "web-partial"
        proc = self.script("tower-collect-web.sh")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        raw = self.web_snapshot.read_text()
        data = json.loads(raw)
        self.assertIs(data["healthy"], False)
        for field in ("requests_total", "status_502", "revision"):
            self.assertIsNone(data[field])
        self.assertNotIn("fixture-private-detail", proc.stdout + proc.stderr + raw)

        self.env["MOCK_SCENARIO"] = "web-inspect-failed"
        self.assertNotEqual(self.script("tower-collect-web.sh").returncode, 0)
        self.assertEqual(self.web_snapshot.read_text(), raw)

    def test_web_finalizes_the_previous_utc_day_at_rollover(self) -> None:
        self.assertEqual(self.script("tower-collect-web.sh").returncode, 0)
        prior = json.loads(self.web_snapshot.read_text())
        self.env["MOCK_SCENARIO"] = "rollover"
        proc = self.script("tower-collect-web.sh")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(self.calls()[-2:], [
            ["logs", "2026-12-27T00:00:00Z", "1798416000"],
            ["logs", "2026-12-28T00:00:00Z", "1798416300"],
        ])
        raw = self.web_snapshot.read_text()
        self.assertEqual(json.loads(raw), {**prior, "requests_total": 3})
        today = json.loads(self.web_snapshot.with_name("2026-12-28.json").read_text())
        self.assertEqual(today["captured_unix_s"], 1798416300)
        self.assertIs(today["healthy"], False)

        self.env["MOCK_SCENARIO"] = "rollover-logs-failed"
        self.assertEqual(self.script("tower-collect-web.sh").returncode, 0)
        self.assertEqual(self.web_snapshot.read_text(), raw)
        self.assertIsNone(json.loads(self.web_snapshot.with_name("2026-12-28.json").read_text())["requests_total"])

    def test_web_rollover_without_prior_probe_finalizes_logs_only(self) -> None:
        self.env["MOCK_SCENARIO"] = "rollover"
        proc = self.script("tower-collect-web.sh")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertEqual(json.loads(self.web_snapshot.read_text()), {
            "schema_version": 1, "collector": "tower-web-v1", "utc_date": "2026-12-27",
            "captured_unix_s": None, "running": None, "healthy": None,
            "docker_restart_count": None, "uptime_s": None, "revision": None,
            "requests_total": 3, "status_502": 1,
        })

    def test_deploy_check_matches_unraid_template_and_rejects_unset_timeout(self) -> None:
        template = ET.parse(TELEMETRY.parent / "unraid" / "rusty-transmission.xml")
        flags = shlex.split(template.findtext("ExtraParams"))
        self.assertEqual([flag for flag in flags if flag.startswith("--stop-timeout")], ["--stop-timeout=60"])
        self.assertEqual(self.script("tower-deploy-check.sh").returncode, 0)
        self.env["MOCK_SCENARIO"] = "bad-stop-timeout"
        proc = self.script("tower-deploy-check.sh")
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("--stop-timeout=60", proc.stderr)

    def test_default_dry_run_executes_no_transport_or_hook(self) -> None:
        proc = self.script("tower-safe-recreate.sh")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertIn("Dry run", proc.stdout)
        self.assertEqual(self.calls(), [])
        self.assertFalse((self.root / "recreate.lock").exists())
        conflict = self.script("tower-safe-recreate.sh", "--dry-run", "--apply")
        self.assertNotEqual(conflict.returncode, 0)
        self.assertEqual(self.calls(), [])

    def test_recreate_drains_rechecks_and_waits_for_vpn_in_order(self) -> None:
        proc = self.apply_recreate()
        self.assertEqual(proc.returncode, 0, proc.stderr)
        relevant = [event for event in self.calls() if event[0] not in {"container-id", "running"}]
        self.assertEqual(relevant, [
            ["challenge", "torrent_stop"], ["rpc", "torrent_stop"],
            ["rpc", "session_stats"], ["sleep", "1"],
            ["rpc", "session_stats"], ["rpc", "torrent_get"], ["prestop"],
            ["rpc", "session_stats"], ["rpc", "torrent_get"], ["container-stop", "rusty-transmission"],
            ["recreate", "rusty-vpn-sidecar"], ["health", "rusty-vpn-sidecar"],
            ["sleep", "1"], ["health", "rusty-vpn-sidecar"], ["recreate", "rusty-transmission"],
            ["stop-timeout", "rusty-transmission"], ["recreate", "rusty-transmission-web"],
        ])

    def test_failed_rpc_drain_or_prestop_never_stops_a_container(self) -> None:
        for scenario, error in (
            ("locked", "another recreate"),
            ("rejected-stop", "RPC rejected"),
            ("invalid-count", "invalid active_torrent_count"),
            ("active-timeout", "timed out|before the timeout"),
            ("reactivated", "became active before container stop"),
            ("hidden-retry", "cannot verify stopped announce completion"),
            ("prestop-failed", "pre-stop telemetry failed"),
        ):
            with self.subTest(scenario=scenario):
                self.journal.write_text("")
                self.env["MOCK_SCENARIO"] = scenario
                args = ("--timeout", "2") if scenario == "active-timeout" else ()
                proc = self.apply_recreate(*args)
                self.assertNotEqual(proc.returncode, 0)
                self.assertRegex(proc.stderr, error)
                self.assertNotIn("fixture-private-detail", proc.stdout + proc.stderr)
                self.assertFalse({"container-stop", "recreate"} & {event[0] for event in self.calls()})

    def test_container_failure_prevents_later_recreates(self) -> None:
        for scenario, expected in (
            ("docker-stop-failed", []),
            ("sidecar-failed", ["rusty-vpn-sidecar"]),
            ("same-container", ["rusty-vpn-sidecar"]),
            ("vpn-inspect-timeout", ["rusty-vpn-sidecar"]),
            ("bad-stop-timeout", ["rusty-vpn-sidecar", "rusty-transmission"]),
        ):
            with self.subTest(scenario=scenario):
                self.journal.write_text("")
                self.env["MOCK_SCENARIO"] = scenario
                proc = self.apply_recreate()
                self.assertNotEqual(proc.returncode, 0)
                self.assertEqual([event[1] for event in self.calls() if event[0] == "recreate"], expected)
