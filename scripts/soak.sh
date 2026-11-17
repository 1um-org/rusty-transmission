#!/usr/bin/env bash
# Phase 4 U6: bounded soak of 2 Rust and 2 reference daemons (docker/soak/compose.yml, tools/soak/). See docs/phase4/U6-soak.md.
#   scripts/soak.sh start     freeze binaries and tools into target/soak-bin, wipe target/soak, launch detached (docker compose up -d)
#   scripts/soak.sh status    start time, expected end, container states, driver counters, latest sample of every daemon
#   scripts/soak.sh stop      stop early: the driver stops the daemons with session_close, then everything is stopped
#   scripts/soak.sh collect   copy samples, logs, counters, container states to ci-logs/soak-p4/ and write docs/phase4/U6-soak-results.md
#   scripts/soak.sh clean     remove the containers (data under target/soak stays)
# Env (start): SOAK_TIMEOUT=28800 (s, hard limit of driver and tracker/daemon safety nets), SOAK_SECONDS (workload length, default
#   SOAK_TIMEOUT-120), SOAK_NTORRENTS=40, SOAK_WORKERS=3, PROFILE=release (Rust build to freeze), FORCE=1 (replace a running soak).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
export SOAK_DIR="$root/target/soak" BIN_DIR="$root/target/soak-bin"
PROJ=soak
C=(docker compose -p $PROJ -f "$root/docker/soak/compose.yml")
SVCS="tracker ref1 ref2 rs1 rs2 samp-ref1 samp-ref2 samp-rs1 samp-rs2 driver"
# compose needs these variables to parse the file for every subcommand
export SOAK_TIMEOUT="${SOAK_TIMEOUT:-28800}"
export SOAK_SECONDS="${SOAK_SECONDS:-$((SOAK_TIMEOUT - 120))}"
export DAEMON_TIMEOUT="${DAEMON_TIMEOUT:-$((SOAK_TIMEOUT + 600))}"
export SAMPLER_TIMEOUT="${SAMPLER_TIMEOUT:-$((SOAK_TIMEOUT + 300))}"

# portable stamps and hashes (GNU/Linux and BSD/macOS): python3 is already a dependency of these scripts
utc_iso() { python3 -c 'import datetime,sys;print(datetime.datetime.fromtimestamp(int(sys.argv[1]),datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"))' "$1"; }
mtime_iso() { python3 -c 'import datetime,os,sys;print(datetime.datetime.fromtimestamp(os.stat(sys.argv[1]).st_mtime).astimezone().strftime("%Y-%m-%dT%H:%M:%S%z"))' "$1"; }
sha256_of() { if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }
running() { docker ps --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}}' | grep -qE '^soak-(driver|ref1|ref2|rs1|rs2)$'; }

cmd_start() {
  if running && [ "${FORCE:-}" != 1 ]; then echo "FAIL: a soak is running (scripts/soak.sh status; FORCE=1 replaces it)"; exit 1; fi
  PROFILE="${PROFILE:-release}"
  src="$root/target/linux/$PROFILE"
  [ -x "$src/transmission-daemon" ] || { echo "FAIL: $src/transmission-daemon missing"; exit 1; }
  docker image inspect rusty-transmission/reference:4.1.4 rusty-transmission/dev:latest >/dev/null || { echo "FAIL: images missing"; exit 1; }
  "${C[@]}" down -v --remove-orphans -t 30 >/dev/null 2>&1
  # frozen copy: later rebuilds and edits by others must not touch a running soak
  rm -rf "$BIN_DIR"; mkdir -p "$BIN_DIR/lib" "$BIN_DIR/tools"
  cp "$src/transmission-daemon" "$BIN_DIR/"; [ -x "$src/transmission-remote" ] && cp "$src/transmission-remote" "$BIN_DIR/"
  cp tools/swarm/tracker.py tools/swarm/addroute.py "$BIN_DIR/"
  cp tools/swarm/swarm.py "$BIN_DIR/lib/"
  cp tools/soak/driver.py tools/soak/sampler.py tools/soak/analyse.py tools/soak/panic_pattern.py "$BIN_DIR/tools/"
  cp docker/soak/daemon-entry.sh docker/soak/settings.json "$BIN_DIR/"
  sha=$(sha256_of "$BIN_DIR/transmission-daemon")
  # wipe the previous run (files written by containers; fall back to a container if the host cannot delete them)
  rm -rf "$SOAK_DIR" 2>/dev/null
  if [ -e "$SOAK_DIR" ]; then
    docker run --rm -v "$root/target:/t" rusty-transmission/reference:4.1.4 sh -c 'rm -rf /t/soak'
  fi
  mkdir -p "$SOAK_DIR"/{cfg,dl,logs,work}/.keep 2>/dev/null; rm -rf "$SOAK_DIR"/{cfg,dl,logs,work}/.keep
  for d in ref1 ref2 rs1 rs2; do mkdir -p "$SOAK_DIR/cfg/$d" "$SOAK_DIR/dl/$d"; done
  echo "utc,epoch,daemon,kind,pid,rss_kb,hwm_kb,fds,threads,cpu_s,rpc_ok,rpc_ms,torrents,active,peers,dl_bps,ul_bps,up_bytes,down_bytes" >"$SOAK_DIR/samples.csv"
  start_epoch=$(date -u +%s)
  {
    echo "start_utc=$(utc_iso "$start_epoch")"
    echo "start_epoch=$start_epoch"
    echo "soak_timeout_s=$SOAK_TIMEOUT"
    echo "workload_seconds=$SOAK_SECONDS"
    echo "expected_end_utc=$(utc_iso $((start_epoch + SOAK_TIMEOUT)))"
    echo "git_head=$(git rev-parse HEAD)"
    echo "git_dirty_crates=$(git status --short crates | tr '\n' ' ')"
    echo "daemon_binary=$src/transmission-daemon (copied to target/soak-bin/)"
    echo "daemon_binary_mtime=$(mtime_iso "$src/transmission-daemon")"
    echo "daemon_sha256=$sha"
    [ -f "$BIN_DIR/transmission-remote" ] && echo "remote_sha256=$(sha256_of "$BIN_DIR/transmission-remote")"
    echo "reference_image=$(docker image inspect -f '{{.Id}}' rusty-transmission/reference:4.1.4)"
    echo "dev_image=$(docker image inspect -f '{{.Id}}' rusty-transmission/dev:latest)"
    echo "ntorrents=${SOAK_NTORRENTS:-40} workers=${SOAK_WORKERS:-3}"
  } >"$SOAK_DIR/start-info.txt"
  cp "$SOAK_DIR/start-info.txt" "$BIN_DIR/start-info.txt"
  if ! "${C[@]}" up -d >"$SOAK_DIR/compose-up.log" 2>&1; then cat "$SOAK_DIR/compose-up.log"; echo "FAIL: compose up"; exit 1; fi
  internal=$(docker network inspect -f '{{.Internal}}' ${PROJ}_soak 2>/dev/null)
  echo "network_internal=$internal" >>"$SOAK_DIR/start-info.txt"
  if [ "$internal" != true ]; then echo "FAIL: network is not internal"; "${C[@]}" down -t 20; exit 1; fi
  cat "$SOAK_DIR/start-info.txt"
}

cmd_status() {
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak (target/soak/start-info.txt missing)"; exit 1; }
  grep -E "^(start_utc|expected_end_utc|git_head|daemon_sha256)=" "$SOAK_DIR/start-info.txt"
  echo "now_utc=$(date -u +%FT%TZ)"
  echo "--- containers"
  docker ps -a --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}}\t{{.Status}}' | sort
  echo "--- driver counters and latest samples"
  python3 - "$SOAK_DIR" <<'PY'
import csv, json, os, sys
d = sys.argv[1]
try:
    c = json.load(open(os.path.join(d, "counters.json")))
    st = c["state"]
    print("phase=%s elapsed=%ds torrents=%s workload_end=%s finished=%s" % (st["phase"], c["elapsed_s"], st.get("torrents"), st.get("workload_end_utc"), st["finished"]))
    keys = ["downloads_ok", "downloads_failed", "file_check_failed", "verifies_ok", "verifies_failed", "removes", "readds", "stopstarts_ok",
            "speed_changes", "action_errors", "rpc_err", "restarts_detected", "crashes", "hangs", "log_panic_lines"]
    print("%-5s %-4s " % ("name", "kind") + " ".join("%s" % k[:12].rjust(12) for k in keys))
    for n, v in c["daemons"].items():
        print("%-5s %-4s " % (n, v["kind"]) + " ".join(str(v[k]).rjust(12) for k in keys) + ("   DEAD" if v["dead"] else ""))
    for e in c["events"][-6:]:
        print("event:", e)
except Exception as e:
    print("counters.json not available:", e)
rows = {}
try:
    for r in csv.DictReader(open(os.path.join(d, "samples.csv"))):
        rows[r["daemon"]] = r
        rows.setdefault("_n", {}).setdefault(r["daemon"], 0)
        rows["_n"][r["daemon"]] += 1
except Exception as e:
    print("samples.csv:", e)
n = rows.pop("_n", {})
for dn, r in sorted(rows.items()):
    print("sample %s %s n=%d %s pid=%s rss=%dMiB fds=%s threads=%s cpu=%ss rpc_ok=%s rpc_ms=%s torrents=%s peers=%s up=%s down=%s" % (
        dn, r["kind"], n[dn], r["utc"], r["pid"], int(r["rss_kb"]) // 1024, r["fds"], r["threads"], r["cpu_s"], r["rpc_ok"], r["rpc_ms"],
        r["torrents"], r["peers"], r["up_bytes"], r["down_bytes"]))
PY
}

cmd_stop() {
  echo "stopping the driver (it sends session_close to the daemons, then waits 25 s)"
  "${C[@]}" stop -t 150 driver
  # the daemons exit on their own after session_close: wait for their exit before the tracker goes away (stop announces need it)
  perl -e 'alarm shift; exec @ARGV' 120 docker wait soak-ref1 soak-ref2 soak-rs1 soak-rs2
  "${C[@]}" stop -t 40 ref1 ref2 rs1 rs2   # a daemon still running gets SIGTERM here
  "${C[@]}" stop -t 40
  python3 - "$SOAK_DIR/driver.log" soak-ref1 soak-ref2 soak-rs1 soak-rs2 <<'PY'
import datetime, re, subprocess, sys
log, names = sys.argv[1], sys.argv[2:]
sent = {m.group(1): float(m.group(2)) for m in re.finditer(r"session_close_sent (\S+) epoch=(\S+)", open(log).read())}
for c in names:
    fin = subprocess.run(["docker", "inspect", "-f", "{{.State.FinishedAt}}", c], capture_output=True, text=True).stdout.strip()
    code = subprocess.run(["docker", "inspect", "-f", "{{.State.ExitCode}}", c], capture_output=True, text=True).stdout.strip()
    base = c[len("soak-"):]
    frac = float(fin[19:26]) if fin[19:20] == "." else 0.0
    t = datetime.datetime.strptime(fin[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=datetime.timezone.utc).timestamp() + frac
    dt = "%.2f" % (t - sent[base]) if base in sent else "n/a"
    print("time_to_exit %s exit=%s finished=%s session_close_dt=%s" % (base, code, fin, dt))
PY
  echo "stopped; data under target/soak; scripts/soak.sh collect, then scripts/soak.sh clean"
}

cmd_collect() {
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak data"; exit 1; }
  out="$root/ci-logs/soak-p4"
  rm -rf "$out"; mkdir -p "$out"
  cp "$SOAK_DIR"/samples.csv "$SOAK_DIR"/driver.log "$SOAK_DIR"/start-info.txt "$out/" 2>/dev/null
  cp "$SOAK_DIR"/counters.json "$out/" 2>/dev/null
  cp "$SOAK_DIR"/crash-*.txt "$out/" 2>/dev/null
  cp "$SOAK_DIR"/logs/*.log "$out/" 2>/dev/null
  { for c in soak-tracker soak-ref1 soak-ref2 soak-rs1 soak-rs2 soak-samp-ref1 soak-samp-ref2 soak-samp-rs1 soak-samp-rs2 soak-driver; do
      docker inspect -f "$c {{.State.Status}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}} started={{.State.StartedAt}} finished={{.State.FinishedAt}}" "$c" 2>&1
    done; } >"$out/container-states.txt"
  { docker logs soak-driver 2>&1 | tail -200; } >"$out/driver-container-tail.txt" 2>&1
  du -sh "$SOAK_DIR"/dl/* 2>/dev/null >"$out/disk-usage.txt"
  python3 tools/soak/analyse.py --dir "$out" --out "$root/docs/phase4/U6-soak-results.md"
  echo "collected into $out; summary: docs/phase4/U6-soak-results.md"
}

cmd_clean() { "${C[@]}" down -v --remove-orphans -t 30; }

case "${1:-}" in
  start) cmd_start ;;
  status) cmd_status ;;
  stop) cmd_stop ;;
  collect) cmd_collect ;;
  clean) cmd_clean ;;
  *) echo "usage: $0 start|status|stop|collect|clean"; exit 2 ;;
esac
