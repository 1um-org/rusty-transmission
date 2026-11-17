#!/usr/bin/env bash
# Soak engine (Phase 4 U6; RW-30: also the engine of the multi-day soak). Bounded soak of 2 Rust and 2 reference daemons
# (docker/soak/compose.yml, tools/soak/). See docs/phase4/U6-soak.md; the multi-day entry point is scripts/soak-long.sh.
#   scripts/soak.sh start     freeze binaries and tools into BIN_DIR, wipe SOAK_DIR, launch detached (docker compose up -d)
#   scripts/soak.sh status    start time, expected end, container states, driver counters, latest sample of every daemon
#   scripts/soak.sh stop      stop early: the driver stops the daemons with session_close, then everything is stopped
#   scripts/soak.sh collect   copy samples, logs, counters, container states to OUT and write the results doc
#   scripts/soak.sh clean     remove the containers (data under SOAK_DIR stays)
#   long mode (SOAK_MODE=long, set by soak-long.sh) adds: image snapshot tags, uncollected-run guard, host watcher
#   (caffeinate, 10 min rotate+sync), `sync`, `rotate` and `watch`; HK-13: the Rust daemon is the binary of TX_IMAGE
#   (rusty-transmission/transmission:latest; refuses a dirty tree or an image of another commit, FORCE=1 overrides; SRC_BIN=<dir> uses
#   a host build instead), disk preflight (peak + 2 GiB free, SOAK_FAKE_FREE_BYTES fakes df), logs/*.log copytruncate at ROTATE_BYTES
#   (20 MiB), sync/collect keep only small files + last 2 MiB of driver/daemon logs + a tracker summary, clean deletes data/ after collect.
# Env (everything is derived from these; the defaults are the unchanged Phase 4 paths and names):
#   PROJ=soak (compose project; container names $PROJ-*, network ${PROJ}_soak), SOAK_DIR=target/soak, BIN_DIR=target/soak-bin,
#   SOAK_OUT=ci-logs/soak-p4, SOAK_RESULTS=docs/phase4/U6-soak-results.md, COMPOSE=docker/soak/compose.yml,
#   REF_IMAGE=rusty-transmission/reference:4.1.4, DEV_IMAGE=rusty-transmission/dev:latest (long mode: snapshot tags
#   derived from PROJ, REF_TAG/DEV_TAG override), SOAK_TIMEOUT=28800 (s, hard limit of driver and tracker/daemon safety nets),
#   SOAK_SECONDS (workload length, default SOAK_TIMEOUT-120), SOAK_NTORRENTS=40, SOAK_WORKERS=3, PROFILE=release or
#   SRC_BIN=<dir> (Rust build to freeze), FORCE=1 (replace a running soak).
set -uo pipefail
root="${SOAK_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cd "$root"
MODE="${SOAK_MODE:-short}"
PROJ="${PROJ:-soak}"
SOAK_DIR="${SOAK_DIR:-$root/target/soak}"; BIN_DIR="${BIN_DIR:-$root/target/soak-bin}"
OUT="${SOAK_OUT:-$root/ci-logs/soak-p4}"
RESULTS="${SOAK_RESULTS:-$root/docs/phase4/U6-soak-results.md}"
COMPOSE="${COMPOSE:-$root/docker/soak/compose.yml}"
LONG="${SOAK_LONG_DIR:-$root/target/soak-long}"   # long mode: pid files, collected marker, script and compose snapshots
REF_SRC=rusty-transmission/reference:4.1.4; DEV_SRC=rusty-transmission/dev:latest
if [ "$MODE" = long ]; then
  SNAP="${SOAK_SNAP:-$([ "$PROJ" = soaklong ] && echo soak || echo "$PROJ")}"
  REF_TAG="${REF_TAG:-rusty-transmission/reference:$SNAP-4.1.4}"; DEV_TAG="${DEV_TAG:-rusty-transmission/dev:$SNAP-latest}"
  export REF_IMAGE="$REF_TAG" DEV_IMAGE="$DEV_TAG"
else
  export REF_IMAGE="${REF_IMAGE:-$REF_SRC}" DEV_IMAGE="${DEV_IMAGE:-$DEV_SRC}"
fi
export PROJ SOAK_DIR BIN_DIR
C=(docker compose -p "$PROJ" -f "$COMPOSE")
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
rel() { printf '%s' "${1#"$root"/}"; }
self() { if [ "$MODE" = long ]; then echo scripts/soak-long.sh; else echo scripts/soak.sh; fi; }
running() { docker ps --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}}' | grep -qE "^$PROJ-(driver|ref1|ref2|rs1|rs2)\$"; }

# HK-13 (iii): long mode. Peak = 4 holders x seed set + work/ payload sources (one more seed set) + logs/samples (0.3 GiB);
# the seed set is the catalog of tools/soak/driver.py for SOAK_NTORRENTS. Refuses below peak + 2 GiB free (FORCE does not override).
# SOAK_FAKE_FREE_BYTES replaces the df figure (test hook).
preflight_disk() {
  local line
  line=$(python3 -I - "$(python3 -I tools/soak/catalog_size.py "${SOAK_NTORRENTS:-40}")" "$LONG" <<'PY'
import os, shutil, sys
seed, path = int(sys.argv[1]), sys.argv[2]
while not os.path.exists(path):
    path = os.path.dirname(path)
G = 1 << 30
peak = 4 * seed + seed + int(0.3 * G)
need = peak + 2 * G
fake = os.environ.get("SOAK_FAKE_FREE_BYTES")
free = int(fake) if fake else shutil.disk_usage(path).free
print("%s peak=%.2f GiB (4 holders x %.0f MiB seed set + work %.0f MiB + logs 0.3 GiB) need=%.2f GiB (peak + 2 GiB) free=%.2f GiB on %s%s" % (
    "OK" if free >= need else "FAIL", peak / G, seed / 1048576, seed / 1048576, need / G, free / G, path, " (faked)" if fake else ""))
sys.exit(0 if free >= need else 1)
PY
  ) ; rc=$?
  echo "preflight: $line"
  [ "$rc" = 0 ] || { echo "FAIL: not enough free disk for the long soak"; exit 1; }
}

# HK-13: copytruncate rotation of $SOAK_DIR/logs/*.log at ROTATE_BYTES (20 MiB). The daemons and the tracker append (>>), so
# truncating in place is safe. One rotated copy (.log.1) is kept; tracker event counts of every rotated chunk are accumulated in
# logs/tracker-counts.json so the collected summary stays complete. (driver.py re-reads a log that shrank.)
cmd_rotate() {
  python3 -I - "$SOAK_DIR/logs" "${ROTATE_BYTES:-20971520}" <<'PY'
import glob, json, os, re, shutil, sys
d, limit = sys.argv[1], int(sys.argv[2])
for f in sorted(glob.glob(os.path.join(d, "*.log"))):
    if os.path.getsize(f) < limit:
        continue
    if os.path.basename(f) == "tracker.log":
        cj = os.path.join(d, "tracker-counts.json")
        try:
            acc = json.load(open(cj))
        except (OSError, ValueError):
            acc = {"counts": {}, "first": None}
        for line in open(f, errors="replace"):
            parts = line.split()
            if len(parts) < 2:
                continue
            if acc["first"] is None:
                acc["first"] = line.rstrip()
            m = re.search(r"\bevent=(\w+)", line)
            k = parts[1] + (" event=" + m.group(1) if m else "")
            acc["counts"][k] = acc["counts"].get(k, 0) + 1
        json.dump(acc, open(cj, "w"))
    shutil.copyfile(f, f + ".1")
    open(f, "w").close()
    print("rotated %s (%d bytes)" % (f, os.path.getsize(f + ".1")))
PY
}

cmd_start() {
  if running && [ "${FORCE:-}" != 1 ]; then
    echo "FAIL: a $([ "$MODE" = long ] && echo 'long soak' || echo soak) is running ($(self) status; FORCE=1 replaces it)"; exit 1
  fi
  PROFILE="${PROFILE:-release}"
  src_image=
  if [ "$MODE" = long ] && [ -z "${SRC_BIN:-}" ]; then
    # HK-13 (ii): the Rust daemon of the long soak is the binary of the final image, not a host build
    src_image="${TX_IMAGE:-rusty-transmission/transmission:latest}"; src="image $src_image"
    docker image inspect "$src_image" >/dev/null 2>&1 || { echo "FAIL: image $src_image missing"; exit 1; }
  else
    if [ "$MODE" = long ]; then src="$SRC_BIN"; else src="${SRC_BIN:-target/linux/$PROFILE}"; fi
    case "$src" in /*) ;; *) src="$root/$src" ;; esac
    [ -x "$src/transmission-daemon" ] || { echo "FAIL: $src/transmission-daemon missing"; exit 1; }
  fi
  docker image inspect $REF_SRC $DEV_SRC >/dev/null || { echo "FAIL: images missing"; exit 1; }
  if [ "$MODE" = long ]; then
    preflight_disk
    if [ -n "$src_image" ] && [ "${FORCE:-}" != 1 ]; then
      head_sha=$(git rev-parse HEAD)
      img_commit=$(docker image inspect -f '{{index .Config.Labels "org.rusty-transmission.git-commit"}}' "$src_image")
      img_dirty=$(docker image inspect -f '{{index .Config.Labels "org.rusty-transmission.git-dirty"}}' "$src_image")
      if [ -n "$(git status --porcelain --untracked-files=no -- . ':(exclude)ci-logs')" ]; then echo "FAIL: the working tree is dirty (commit or stash first; FORCE=1 overrides)"; exit 1; fi
      if [ "$img_commit" != "$head_sha" ]; then echo "FAIL: $src_image was built from ${img_commit:-unknown}, HEAD is $head_sha (rebuild the image; FORCE=1 overrides)"; exit 1; fi
      if [ "$img_dirty" != clean ]; then echo "FAIL: $src_image was built from a dirty tree (git-dirty=${img_dirty:-unknown}; FORCE=1 overrides)"; exit 1; fi
    fi
    # refuse to delete an uncollected run (A15-B10): collect writes $LONG/collected
    if [ -e "$SOAK_DIR/start-info.txt" ] && [ ! -e "$LONG/collected" ] && [ "${FORCE:-}" != 1 ]; then
      echo "FAIL: the previous long soak was not collected ($(self) collect first; FORCE=1 deletes it)"; exit 1
    fi
    rm -f "$LONG/collected"
  fi
  "${C[@]}" down -v --remove-orphans -t 30 >/dev/null 2>&1
  if [ "$MODE" = long ]; then
    # snapshot: images re-tagged (rebuilds of :latest cannot change them), binary, tools, scripts and compose file copied
    docker tag $REF_SRC "$REF_TAG" && docker tag $DEV_SRC "$DEV_TAG" || exit 1
    rm -rf "$BIN_DIR" "$SOAK_DIR" 2>/dev/null
  else
    # frozen copy: later rebuilds and edits by others must not touch a running soak
    rm -rf "$BIN_DIR"
  fi
  mkdir -p "$BIN_DIR/lib" "$BIN_DIR/tools"
  if [ -n "$src_image" ]; then
    # the binaries of the final image (a throwaway container of this PROJ, removed right after the copy)
    docker rm -f "$PROJ-extract" >/dev/null 2>&1
    docker create --name "$PROJ-extract" "$src_image" >/dev/null || { echo "FAIL: docker create $src_image"; exit 1; }
    docker cp "$PROJ-extract:/usr/local/bin/transmission-daemon" "$BIN_DIR/" && docker cp "$PROJ-extract:/usr/local/bin/transmission-remote" "$BIN_DIR/"; rc=$?
    docker rm -f "$PROJ-extract" >/dev/null 2>&1
    [ "$rc" = 0 ] && [ -x "$BIN_DIR/transmission-daemon" ] || { echo "FAIL: cannot copy the daemon out of $src_image"; exit 1; }
  else
    cp "$src/transmission-daemon" "$BIN_DIR/"; [ -x "$src/transmission-remote" ] && cp "$src/transmission-remote" "$BIN_DIR/"
  fi
  cp tools/swarm/tracker.py tools/swarm/addroute.py "$BIN_DIR/"
  cp tools/swarm/swarm.py "$BIN_DIR/lib/"
  cp tools/soak/driver.py tools/soak/sampler.py tools/soak/analyse.py tools/soak/panic_pattern.py "$BIN_DIR/tools/"
  cp docker/soak/daemon-entry.sh docker/soak/settings.json "$BIN_DIR/"
  if [ "$MODE" = long ]; then
    cp scripts/soak.sh scripts/soak-long.sh "$LONG/"
    cp docker/soak/compose.yml "$COMPOSE"
  else
    # wipe the previous run (files written by containers; fall back to a container if the host cannot delete them)
    rm -rf "$SOAK_DIR" 2>/dev/null
    if [ -e "$SOAK_DIR" ]; then
      docker run --rm -v "$(dirname "$SOAK_DIR"):/t" $REF_SRC sh -c "rm -rf /t/$(basename "$SOAK_DIR")"
    fi
  fi
  sha=$(sha256_of "$BIN_DIR/transmission-daemon")
  mkdir -p "$SOAK_DIR"/{cfg,dl,logs,work}
  [ "$MODE" = long ] && mkdir -p "$OUT"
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
    if [ "$MODE" = long ]; then echo "git_dirty_crates=$(git status --short crates | grep -v 'transmission-test-' | tr '\n' ' ')"
    else echo "git_dirty_crates=$(git status --short crates | tr '\n' ' ')"; fi
    if [ -n "$src_image" ]; then
      echo "daemon_binary=/usr/local/bin/transmission-daemon of $src_image (copied to $(rel "$BIN_DIR")/)"
      echo "tx_image=$(docker image inspect -f '{{.Id}}' "$src_image") ($src_image)"
      echo "tx_image_git_commit=$(docker image inspect -f '{{index .Config.Labels "org.rusty-transmission.git-commit"}}' "$src_image") dirty=$(docker image inspect -f '{{index .Config.Labels "org.rusty-transmission.git-dirty"}}' "$src_image")"
    else
      echo "daemon_binary=$src/transmission-daemon (copied to $(rel "$BIN_DIR")/)"
      echo "daemon_binary_mtime=$(mtime_iso "$src/transmission-daemon")"
    fi
    echo "daemon_sha256=$sha"
    [ -f "$BIN_DIR/transmission-remote" ] && echo "remote_sha256=$(sha256_of "$BIN_DIR/transmission-remote")"
    if [ "$MODE" = long ]; then
      echo "reference_image=$(docker image inspect -f '{{.Id}}' "$REF_TAG") ($REF_TAG)"
      echo "dev_image=$(docker image inspect -f '{{.Id}}' "$DEV_TAG") ($DEV_TAG)"
    else
      echo "reference_image=$(docker image inspect -f '{{.Id}}' $REF_SRC)"
      echo "dev_image=$(docker image inspect -f '{{.Id}}' $DEV_SRC)"
    fi
    echo "ntorrents=${SOAK_NTORRENTS:-40} workers=${SOAK_WORKERS:-3}"
  } >"$SOAK_DIR/start-info.txt"
  cp "$SOAK_DIR/start-info.txt" "$BIN_DIR/start-info.txt"
  if ! "${C[@]}" up -d >"$SOAK_DIR/compose-up.log" 2>&1; then cat "$SOAK_DIR/compose-up.log"; echo "FAIL: compose up"; exit 1; fi
  internal=$(docker network inspect -f '{{.Internal}}' "${PROJ}_soak" 2>/dev/null)
  echo "network_internal=$internal" >>"$SOAK_DIR/start-info.txt"
  if [ "$internal" != true ]; then echo "FAIL: network is not internal"; "${C[@]}" down -t 20; exit 1; fi
  if [ "$MODE" = long ]; then
    # host side, detached (new session, survives this shell): keep the Mac awake and copy evidence to OUT every 10 min
    nohup caffeinate -ims -t $((SOAK_TIMEOUT + 3600)) >/dev/null 2>&1 &
    echo $! >"$LONG/caffeinate.pid"
    SOAK_ROOT="$root" nohup perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' bash "$LONG/soak-long.sh" watch >"$LONG/watch.log" 2>&1 &
    echo $! >"$LONG/watch.pid"
  fi
  cat "$SOAK_DIR/start-info.txt"
}

cmd_watch() {
  [ "$MODE" = long ] || { echo "watch is long mode only"; exit 2; }
  # copies evidence every 10 minutes until the driver container has exited and one more sync has run
  while true; do
    cmd_rotate >/dev/null 2>&1
    cmd_sync >/dev/null 2>&1
    st=$(docker inspect -f '{{.State.Status}}' "$PROJ-driver" 2>/dev/null || echo gone)
    [ "$st" != running ] && [ "$st" != created ] && { sleep 30; cmd_sync >/dev/null 2>&1; break; }
    sleep 600
  done
}

cmd_sync() {
  [ "$MODE" = long ] || { echo "sync is long mode only"; exit 2; }
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak data"; return 1; }
  mkdir -p "$OUT"
  # HK-13: small files whole, driver.log and every daemon log as the last 2 MiB, tracker.log as a summary (about 3 MB at 72 h)
  cp "$SOAK_DIR"/samples.csv "$SOAK_DIR"/start-info.txt "$OUT/" 2>/dev/null
  cp "$SOAK_DIR"/counters.json "$SOAK_DIR"/crash-*.txt "$OUT/" 2>/dev/null
  tail -c 2097152 "$SOAK_DIR/driver.log" >"$OUT/driver.log" 2>/dev/null
  for n in ref1 ref2 rs1 rs2; do tail -c 2097152 "$SOAK_DIR/logs/$n.log" >"$OUT/$n.log" 2>/dev/null; done
  tracker_summary >"$OUT/tracker-summary.txt"
  { for c in tracker ref1 ref2 rs1 rs2 samp-ref1 samp-ref2 samp-rs1 samp-rs2 driver; do
      docker inspect -f "soak-$c {{.State.Status}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}} started={{.State.StartedAt}} finished={{.State.FinishedAt}}" "$PROJ-$c" 2>&1 | sed "s/$PROJ-/soak-/g"
    done; } >"$OUT/container-states.txt"
  docker logs "$PROJ-driver" 2>&1 | tail -200 >"$OUT/driver-container-tail.txt"
  du -sh "$SOAK_DIR"/dl/* 2>/dev/null >"$OUT/disk-usage.txt"
  echo "last_sync_utc=$(date -u +%FT%TZ)" >"$OUT/last-sync.txt"
}

tracker_summary() {
  python3 -I - "$SOAK_DIR/logs" <<'PY'
import json, os, re, sys
d = sys.argv[1]
try:
    acc = json.load(open(os.path.join(d, "tracker-counts.json")))
except (OSError, ValueError):
    acc = {"counts": {}, "first": None}
counts, first, last, n = dict(acc["counts"]), acc["first"], [], 0
try:
    for line in open(os.path.join(d, "tracker.log"), errors="replace"):
        parts = line.split()
        if len(parts) < 2:
            continue
        n += 1
        first = first or line.rstrip()
        last = (last + [line.rstrip()])[-5:]
        m = re.search(r"\bevent=(\w+)", line)
        k = parts[1] + (" event=" + m.group(1) if m else "")
        counts[k] = counts.get(k, 0) + 1
except OSError as e:
    print("tracker.log: %s" % e)
print("tracker.log summary (counts include rotated chunks; the log itself is not collected)")
for k in sorted(counts):
    print("%8d  %s" % (counts[k], k))
print("first: %s" % first)
for l in last:
    print("last:  %s" % l)
PY
}

cmd_status() {
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak ($(rel "$SOAK_DIR")/start-info.txt missing)"; exit 1; }
  grep -E "^(start_utc|expected_end_utc|git_head|daemon_sha256)=" "$SOAK_DIR/start-info.txt"
  echo "now_utc=$(date -u +%FT%TZ)"
  echo "--- containers"
  docker ps -a --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}}\t{{.Status}}' | sort
  if [ "$MODE" = long ]; then echo "--- host watcher: $(ps -p "$(cat "$LONG/watch.pid" 2>/dev/null)" -o pid= >/dev/null 2>&1 && echo alive || echo not running)"; fi
  if [ "$MODE" = long ]; then
    echo "--- disk (HK-13)"
    df -h "$LONG" | tail -1
    du -sh "$SOAK_DIR" 2>/dev/null | sed "s#$root/##"
  fi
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
  perl -e 'alarm shift; exec @ARGV' 120 docker wait "$PROJ-ref1" "$PROJ-ref2" "$PROJ-rs1" "$PROJ-rs2"
  "${C[@]}" stop -t 40 ref1 ref2 rs1 rs2   # a daemon still running gets SIGTERM here
  "${C[@]}" stop -t 40
  python3 - "$SOAK_DIR/driver.log" "$PROJ-" ref1 ref2 rs1 rs2 <<'PY'
import datetime, re, subprocess, sys
log, prefix, bases = sys.argv[1], sys.argv[2], sys.argv[3:]
sent = {m.group(1): float(m.group(2)) for m in re.finditer(r"session_close_sent (\S+) epoch=(\S+)", open(log).read())}
for base in bases:
    c = prefix + base
    fin = subprocess.run(["docker", "inspect", "-f", "{{.State.FinishedAt}}", c], capture_output=True, text=True).stdout.strip()
    code = subprocess.run(["docker", "inspect", "-f", "{{.State.ExitCode}}", c], capture_output=True, text=True).stdout.strip()
    frac = float(fin[19:26]) if fin[19:20] == "." else 0.0
    t = datetime.datetime.strptime(fin[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=datetime.timezone.utc).timestamp() + frac
    dt = "%.2f" % (t - sent[base]) if base in sent else "n/a"
    print("time_to_exit %s exit=%s finished=%s session_close_dt=%s" % (base, code, fin, dt))
PY
  if [ "$MODE" = long ]; then echo "stopped; data under $(rel "$SOAK_DIR"); $(self) collect, then clean"
  else echo "stopped; data under $(rel "$SOAK_DIR"); $(self) collect, then $(self) clean"; fi
}

cmd_collect() {
  if [ "$MODE" = long ]; then
    cmd_rotate >/dev/null 2>&1
    cmd_sync || exit 1
    # analyse reads the whole driver and daemon logs: stage them (full) beside the trimmed copies in OUT, which are what stays in ci-logs
    stage="$LONG/stage"; rm -rf "$stage"; mkdir -p "$stage"
    cp "$OUT"/samples.csv "$OUT"/start-info.txt "$OUT"/counters.json "$OUT"/crash-*.txt "$OUT"/container-states.txt "$stage/" 2>/dev/null
    cp "$SOAK_DIR/driver.log" "$stage/"; for n in ref1 ref2 rs1 rs2; do cp "$SOAK_DIR/logs/$n.log" "$stage/" 2>/dev/null; done
    python3 tools/soak/analyse.py --dir "$stage" --out "$RESULTS" || exit 1
    rm -rf "$stage"
    echo "collected_utc=$(date -u +%FT%TZ)" >"$LONG/collected"
    echo "collected into $OUT; summary: $(rel "$RESULTS")"
    return
  fi
  [ -f "$SOAK_DIR/start-info.txt" ] || { echo "no soak data"; exit 1; }
  rm -rf "$OUT"; mkdir -p "$OUT"
  cp "$SOAK_DIR"/samples.csv "$SOAK_DIR"/driver.log "$SOAK_DIR"/start-info.txt "$OUT/" 2>/dev/null
  cp "$SOAK_DIR"/counters.json "$OUT/" 2>/dev/null
  cp "$SOAK_DIR"/crash-*.txt "$OUT/" 2>/dev/null
  cp "$SOAK_DIR"/logs/*.log "$OUT/" 2>/dev/null
  { for c in $SVCS; do c="$PROJ-$c"
      docker inspect -f "$c {{.State.Status}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}} started={{.State.StartedAt}} finished={{.State.FinishedAt}}" "$c" 2>&1
    done; } >"$OUT/container-states.txt"
  { docker logs "$PROJ-driver" 2>&1 | tail -200; } >"$OUT/driver-container-tail.txt" 2>&1
  du -sh "$SOAK_DIR"/dl/* 2>/dev/null >"$OUT/disk-usage.txt"
  python3 tools/soak/analyse.py --dir "$OUT" --out "$RESULTS"
  echo "collected into $OUT; summary: $(rel "$RESULTS")"
}

cmd_clean() {
  # long mode: data is deleted only after collect (FORCE=1 overrides), before anything is stopped
  if [ "$MODE" = long ] && [ -e "$SOAK_DIR/start-info.txt" ] && [ ! -e "$LONG/collected" ] && [ "${FORCE:-}" != 1 ]; then
    echo "FAIL: the long soak was not collected ($(self) collect first; FORCE=1 deletes the data anyway)"; exit 1
  fi
  "${C[@]}" down -v --remove-orphans -t 30
  if [ "$MODE" = long ]; then
    docker rm -f "$PROJ-extract" >/dev/null 2>&1
    # data/ and work/ (written by containers; fall back to a container of the reference image if the host cannot delete them)
    case "$SOAK_DIR" in
      "$root"/target/*|"$LONG"/*)
        rm -rf "$SOAK_DIR" 2>/dev/null
        if [ -e "$SOAK_DIR" ]; then docker run --rm -v "$(dirname "$SOAK_DIR"):/t" $REF_SRC sh -c "rm -rf /t/$(basename "$SOAK_DIR")"; fi ;;
      *) echo "refusing to delete $SOAK_DIR (outside $root/target and $LONG)" ;;
    esac
    rm -f "$LONG/collected"
    [ -f "$LONG/watch.pid" ] && kill "$(cat "$LONG/watch.pid")" 2>/dev/null
    [ -f "$LONG/caffeinate.pid" ] && kill "$(cat "$LONG/caffeinate.pid")" 2>/dev/null
    docker rmi "$REF_TAG" "$DEV_TAG" >/dev/null 2>&1; true
  fi
}

case "${1:-}" in
  start) cmd_start ;;
  watch) cmd_watch ;;
  rotate) cmd_rotate ;;
  sync) cmd_sync ;;
  status) cmd_status ;;
  stop) cmd_stop ;;
  collect) cmd_collect ;;
  clean) cmd_clean ;;
  *) if [ "$MODE" = long ]; then echo "usage: $0 start|status|sync|rotate|stop|collect|clean"; else echo "usage: $0 start|status|stop|collect|clean"; fi; exit 2 ;;
esac
