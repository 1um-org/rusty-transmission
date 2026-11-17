#!/usr/bin/env bash
# Multi-day soak (X6 follow-up): the Phase 4 soak (docker/soak/compose.yml, tools/soak/) in a fully isolated copy.
# See docs/phase4/soak-long.md.
#   scripts/soak-long.sh start     snapshot images (soak-* tags), binary and tools into target/soak-long/, launch detached
#   scripts/soak-long.sh status    start/end, containers, driver counters, latest sample per daemon
#   scripts/soak-long.sh sync      copy samples/counters/logs/container states to ci-logs/soak-long/ (the host watcher does this every 10 min)
#   scripts/soak-long.sh stop      stop early (orderly: driver session_close)
#   scripts/soak-long.sh collect   final sync + docs/phase4/soak-long-results.md (tools/soak/analyse.py)
#   scripts/soak-long.sh clean     remove containers (data stays under target/soak-long)
# Env (start): SOAK_TIMEOUT=259200 (72 h hard limit), SOAK_SECONDS (default SOAK_TIMEOUT-120), SOAK_NTORRENTS=40, SOAK_WORKERS=3,
#   SRC_BIN=target/linux/release (Rust build to snapshot), FORCE=1.
set -uo pipefail
root="${SOAK_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cd "$root"
LONG="$root/target/soak-long"
export SOAK_DIR="$LONG/data" BIN_DIR="$LONG/bin"
PROJ=soaklong
COMPOSE="$LONG/compose.yml"
OUT="$root/ci-logs/soak-long"
C=(docker compose -p $PROJ -f "$COMPOSE")
export SOAK_TIMEOUT="${SOAK_TIMEOUT:-259200}"
export SOAK_SECONDS="${SOAK_SECONDS:-$((SOAK_TIMEOUT - 120))}"
export DAEMON_TIMEOUT="${DAEMON_TIMEOUT:-$((SOAK_TIMEOUT + 600))}"
export SAMPLER_TIMEOUT="${SAMPLER_TIMEOUT:-$((SOAK_TIMEOUT + 300))}"
REF_TAG=rusty-transmission/reference:soak-4.1.4
DEV_TAG=rusty-transmission/dev:soak-latest

# portable stamps and hashes (GNU/Linux and BSD/macOS): python3 is already a dependency of these scripts
utc_iso() { python3 -c 'import datetime,sys;print(datetime.datetime.fromtimestamp(int(sys.argv[1]),datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"))' "$1"; }
mtime_iso() { python3 -c 'import datetime,os,sys;print(datetime.datetime.fromtimestamp(os.stat(sys.argv[1]).st_mtime).astimezone().strftime("%Y-%m-%dT%H:%M:%S%z"))' "$1"; }
sha256_of() { if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }
running() { docker ps --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}}' | grep -qE '^soaklong-(driver|ref1|ref2|rs1|rs2)$'; }

cmd_start() {
  if running && [ "${FORCE:-}" != 1 ]; then echo "FAIL: a long soak is running (scripts/soak-long.sh status; FORCE=1 replaces it)"; exit 1; fi
  src="$root/${SRC_BIN:-target/linux/release}"
  [ -x "$src/transmission-daemon" ] || { echo "FAIL: $src/transmission-daemon missing"; exit 1; }
  docker image inspect rusty-transmission/reference:4.1.4 rusty-transmission/dev:latest >/dev/null || { echo "FAIL: images missing"; exit 1; }
  # refuse to delete an uncollected run (A15-B10): collect writes $LONG/collected
  if [ -e "$SOAK_DIR/start-info.txt" ] && [ ! -e "$LONG/collected" ] && [ "${FORCE:-}" != 1 ]; then echo "FAIL: the previous long soak was not collected (scripts/soak-long.sh collect first; FORCE=1 deletes it)"; exit 1; fi
  rm -f "$LONG/collected"
  "${C[@]}" down -v --remove-orphans -t 30 >/dev/null 2>&1
  # snapshot: images re-tagged (rebuilds of :latest cannot change them), binary and tools copied, compose file rewritten
  docker tag rusty-transmission/reference:4.1.4 $REF_TAG && docker tag rusty-transmission/dev:latest $DEV_TAG || exit 1
  rm -rf "$BIN_DIR" "$SOAK_DIR" 2>/dev/null
  mkdir -p "$BIN_DIR/lib" "$BIN_DIR/tools"
  cp "$src/transmission-daemon" "$BIN_DIR/"; [ -x "$src/transmission-remote" ] && cp "$src/transmission-remote" "$BIN_DIR/"
  cp tools/swarm/tracker.py tools/swarm/addroute.py "$BIN_DIR/"
  cp tools/swarm/swarm.py "$BIN_DIR/lib/"
  cp tools/soak/driver.py tools/soak/sampler.py tools/soak/analyse.py tools/soak/panic_pattern.py "$BIN_DIR/tools/"
  cp docker/soak/daemon-entry.sh docker/soak/settings.json "$BIN_DIR/"
  cp scripts/soak-long.sh "$LONG/soak-long.sh"
  sed -e 's/^name: soak$/name: soaklong/' -e 's/container_name: soak-/container_name: soaklong-/' \
      -e "s#rusty-transmission/reference:4.1.4#$REF_TAG#" -e "s#rusty-transmission/dev:latest#$DEV_TAG#" \
      docker/soak/compose.yml >"$COMPOSE"
  mkdir -p "$SOAK_DIR"/{cfg,dl,logs,work} "$OUT"
  for d in ref1 ref2 rs1 rs2; do mkdir -p "$SOAK_DIR/cfg/$d" "$SOAK_DIR/dl/$d"; done
  echo "utc,epoch,daemon,kind,pid,rss_kb,hwm_kb,fds,threads,cpu_s,rpc_ok,rpc_ms,torrents,active,peers,dl_bps,ul_bps,up_bytes,down_bytes" >"$SOAK_DIR/samples.csv"
  sha=$(sha256_of "$BIN_DIR/transmission-daemon")
  start_epoch=$(date -u +%s)
  {
    echo "start_utc=$(utc_iso "$start_epoch")"
    echo "start_epoch=$start_epoch"
    echo "soak_timeout_s=$SOAK_TIMEOUT"
    echo "workload_seconds=$SOAK_SECONDS"
    echo "expected_end_utc=$(utc_iso $((start_epoch + SOAK_TIMEOUT)))"
    echo "git_head=$(git rev-parse HEAD)"
    echo "git_dirty_crates=$(git status --short crates | grep -v 'transmission-test-' | tr '\n' ' ')"
    echo "daemon_binary=$src/transmission-daemon (copied to target/soak-long/bin/)"
    echo "daemon_binary_mtime=$(mtime_iso "$src/transmission-daemon")"
    echo "daemon_sha256=$sha"
    [ -f "$BIN_DIR/transmission-remote" ] && echo "remote_sha256=$(sha256_of "$BIN_DIR/transmission-remote")"
    echo "reference_image=$(docker image inspect -f '{{.Id}}' $REF_TAG) ($REF_TAG)"
    echo "dev_image=$(docker image inspect -f '{{.Id}}' $DEV_TAG) ($DEV_TAG)"
    echo "ntorrents=${SOAK_NTORRENTS:-40} workers=${SOAK_WORKERS:-3}"
  } >"$SOAK_DIR/start-info.txt"
  cp "$SOAK_DIR/start-info.txt" "$BIN_DIR/start-info.txt"
  if ! "${C[@]}" up -d >"$SOAK_DIR/compose-up.log" 2>&1; then cat "$SOAK_DIR/compose-up.log"; echo "FAIL: compose up"; exit 1; fi
  internal=$(docker network inspect -f '{{.Internal}}' ${PROJ}_soak 2>/dev/null)
  echo "network_internal=$internal" >>"$SOAK_DIR/start-info.txt"
  if [ "$internal" != true ]; then echo "FAIL: network is not internal"; "${C[@]}" down -t 20; exit 1; fi
  # host side, detached (new session, survives this shell): keep the Mac awake and copy evidence to ci-logs/soak-long/ every 10 min
  nohup caffeinate -ims -t $((SOAK_TIMEOUT + 3600)) >/dev/null 2>&1 &
  echo $! >"$LONG/caffeinate.pid"
  SOAK_ROOT="$root" nohup perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' bash "$LONG/soak-long.sh" watch >"$LONG/watch.log" 2>&1 &
  echo $! >"$LONG/watch.pid"
  cat "$SOAK_DIR/start-info.txt"
}

cmd_watch() {
  # copies evidence every 10 minutes until the driver container has exited and one more sync has run
  while true; do
    cmd_sync >/dev/null 2>&1
    st=$(docker inspect -f '{{.State.Status}}' soaklong-driver 2>/dev/null || echo gone)
    [ "$st" != running ] && [ "$st" != created ] && { sleep 30; cmd_sync >/dev/null 2>&1; break; }
    sleep 600
  done
}

cmd_sync() {
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak data"; return 1; }
  mkdir -p "$OUT"
  cp "$SOAK_DIR"/samples.csv "$SOAK_DIR"/driver.log "$SOAK_DIR"/start-info.txt "$OUT/" 2>/dev/null
  cp "$SOAK_DIR"/counters.json "$SOAK_DIR"/crash-*.txt "$SOAK_DIR"/logs/*.log "$OUT/" 2>/dev/null
  { for c in tracker ref1 ref2 rs1 rs2 samp-ref1 samp-ref2 samp-rs1 samp-rs2 driver; do
      docker inspect -f "soak-$c {{.State.Status}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}} started={{.State.StartedAt}} finished={{.State.FinishedAt}}" "soaklong-$c" 2>&1 | sed 's/soaklong-/soak-/g'
    done; } >"$OUT/container-states.txt"
  docker logs soaklong-driver 2>&1 | tail -200 >"$OUT/driver-container-tail.txt"
  du -sh "$SOAK_DIR"/dl/* 2>/dev/null >"$OUT/disk-usage.txt"
  echo "last_sync_utc=$(date -u +%FT%TZ)" >"$OUT/last-sync.txt"
}

cmd_status() {
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak (target/soak-long/data/start-info.txt missing)"; exit 1; }
  grep -E "^(start_utc|expected_end_utc|git_head|daemon_sha256)=" "$SOAK_DIR/start-info.txt"
  echo "now_utc=$(date -u +%FT%TZ)"
  echo "--- containers"
  docker ps -a --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}}\t{{.Status}}' | sort
  echo "--- host watcher: $(ps -p "$(cat "$LONG/watch.pid" 2>/dev/null)" -o pid= >/dev/null 2>&1 && echo alive || echo not running)"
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
  perl -e 'alarm shift; exec @ARGV' 120 docker wait soaklong-ref1 soaklong-ref2 soaklong-rs1 soaklong-rs2
  "${C[@]}" stop -t 40 ref1 ref2 rs1 rs2   # a daemon still running gets SIGTERM here
  "${C[@]}" stop -t 40
  python3 - "$SOAK_DIR/driver.log" soaklong-ref1 soaklong-ref2 soaklong-rs1 soaklong-rs2 <<'PY'
import datetime, re, subprocess, sys
log, names = sys.argv[1], sys.argv[2:]
sent = {m.group(1): float(m.group(2)) for m in re.finditer(r"session_close_sent (\S+) epoch=(\S+)", open(log).read())}
for c in names:
    fin = subprocess.run(["docker", "inspect", "-f", "{{.State.FinishedAt}}", c], capture_output=True, text=True).stdout.strip()
    code = subprocess.run(["docker", "inspect", "-f", "{{.State.ExitCode}}", c], capture_output=True, text=True).stdout.strip()
    base = c.split("-", 1)[1]
    frac = float(fin[19:26]) if fin[19:20] == "." else 0.0
    t = datetime.datetime.strptime(fin[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=datetime.timezone.utc).timestamp() + frac
    dt = "%.2f" % (t - sent[base]) if base in sent else "n/a"
    print("time_to_exit %s exit=%s finished=%s session_close_dt=%s" % (base, code, fin, dt))
PY
  echo "stopped; data under target/soak; scripts/soak-long.sh collect, then clean"
}

cmd_collect() {
  cmd_sync || exit 1
  python3 tools/soak/analyse.py --dir "$OUT" --out "$root/docs/phase4/soak-long-results.md" || exit 1
  echo "collected_utc=$(date -u +%FT%TZ)" >"$LONG/collected"
  echo "collected into $OUT; summary: docs/phase4/soak-long-results.md"
}

cmd_clean() {
  "${C[@]}" down -v --remove-orphans -t 30
  [ -f "$LONG/watch.pid" ] && kill "$(cat "$LONG/watch.pid")" 2>/dev/null
  [ -f "$LONG/caffeinate.pid" ] && kill "$(cat "$LONG/caffeinate.pid")" 2>/dev/null
  docker rmi $REF_TAG $DEV_TAG >/dev/null 2>&1; true
}

case "${1:-}" in
  start) cmd_start ;;
  watch) cmd_watch ;;
  sync) cmd_sync ;;
  status) cmd_status ;;
  stop) cmd_stop ;;
  collect) cmd_collect ;;
  clean) cmd_clean ;;
  *) echo "usage: $0 start|status|sync|stop|collect|clean"; exit 2 ;;
esac
