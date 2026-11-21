#!/usr/bin/env bash
# C87 signal-parity harness: C++ reference transmission-daemon vs the port daemon, signals sent inside Linux containers.
#
#   docs/audit/batches/C87/sigparity.sh <worktree>        worktree whose port daemon is tested (default: this worktree)
#   env: REF_IMAGE (default rusty-transmission/reference:4.1.4; built from docker/reference/Dockerfile if missing)
#        SKIP_BUILD=1  reuse <worktree>/target/linux/release/transmission-daemon as is
#
# Build: <worktree>/scripts/dev.sh cargo build --release --locked -p daemon (Linux binary). The caller holds the heavy slot
# (lock dir) around this script; the script takes none. A worktree without upstream/ gets it from the main checkout (rsync,
# no .git). The port binary runs inside the reference image (mounted read-only at /p), so both daemons see the same libc/libs.
#
# Per case a fresh container per implementation (names swc-c87sig-<impl>-<case>), `sh` as pid 1, the daemon its child with
# `-f -g /cfg -x /cfg/d.pid`. Signals go with `docker exec kill` to the daemon pid inside the container.
# Cases: HUP (edit settings.json, SIGHUP, check reload via log line + RPC session-get, still running, then SIGTERM to end),
#        INT, TERM, TERM2 (second SIGTERM right after the first).
# Per run facts: exit code, pid file removed, settings.json saved at shutdown (deleted before the signal), shutdown log lines
# in order. Normalised: [timestamps], (file:line) suffixes, versions, pids, hex ids. Every other difference is reported.
# Exit 0 when every case is PASS, 1 on any DIFF, 2 on a harness error.
set -uo pipefail
WT="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)}"
WT="$(cd "$WT" && pwd)" || exit 2
REF_IMAGE="${REF_IMAGE:-rusty-transmission/reference:4.1.4}"
BIN="$WT/target/linux/release/transmission-daemon"
P=swc-c87sig
SCR="$WT/target/sigparity-scratch"
mkdir -p "$SCR"

say() { echo "$*"; }
CASES="hup int term term2"
cleanup() {
  local i c
  for i in ref port; do for c in $CASES; do docker rm -f -v "$P-$i-$c" >/dev/null 2>&1; done; done
}
trap cleanup EXIT

say "== sigparity: worktree $WT head $(git -C "$WT" rev-parse --short HEAD) $(date -u +%FT%TZ)"
if [ "${SKIP_BUILD:-0}" != 1 ]; then
  if [ ! -d "$WT/upstream/third-party" ]; then
    main="$(cd "$(git -C "$WT" rev-parse --git-common-dir)/.." && pwd)"
    rsync -a --exclude=.git "$main/upstream/" "$WT/upstream/" || { say "FATAL: cannot copy upstream"; exit 2; }
  fi
  "$WT/scripts/dev.sh" cargo build --release --locked -p daemon >"$SCR/build.log" 2>&1 \
    || { tail -20 "$SCR/build.log"; say "FATAL: build failed"; exit 2; }
fi
[ -x "$BIN" ] || { say "FATAL: no $BIN"; exit 2; }
if ! docker image inspect "$REF_IMAGE" >/dev/null 2>&1; then
  say "reference image $REF_IMAGE missing: building"
  docker build -f "$WT/docker/reference/Dockerfile" -t "$REF_IMAGE" "$WT" >"$SCR/refbuild.log" 2>&1 \
    || { tail -20 "$SCR/refbuild.log"; say "FATAL: reference image build failed"; exit 2; }
fi

# RPC helper run inside the container: prints one JSON value path of session-get ("speed-limit-down").
RPC_PY='
import json,sys,urllib.request,urllib.error
u="http://127.0.0.1:9091/transmission/rpc"
sid=""
for _ in range(2):
    r=urllib.request.Request(u,data=json.dumps({"method":"session-get"}).encode(),headers={"X-Transmission-Session-Id":sid})
    try:
        d=json.load(urllib.request.urlopen(r,timeout=5)); print(d["arguments"].get(sys.argv[1])); sys.exit(0)
    except urllib.error.HTTPError as e:
        if e.code==409: sid=e.headers.get("X-Transmission-Session-Id"); continue
        print("HTTP",e.code); sys.exit(1)
    except Exception as e:
        print("ERR",type(e).__name__); sys.exit(1)
'
EDIT_PY='
import json
p="/cfg/settings.json"; d=json.load(open(p)); d["speed-limit-down"]=777; d["speed-limit-down-enabled"]=True
json.dump(d,open(p,"w"),indent=1)
'

start_c() { # impl case
  local impl=$1 c=$2 name=$P-$1-$2 cmd
  [ "$impl" = ref ] && cmd=/usr/local/bin/transmission-daemon || cmd=/p/transmission-daemon
  docker run -d --name "$name" -v "$(dirname "$BIN"):/p:ro" --entrypoint sh "$REF_IMAGE" -c \
    "mkdir -p /cfg /dl; $cmd -f -g /cfg -x /cfg/d.pid -w /dl -p 9091 -P 51413 -O -Y -M -T --log-level=info >/cfg/out 2>/cfg/err; echo \$? >/cfg/rc; sleep 600" >/dev/null || return 1
  local i
  for i in $(seq 1 100); do
    docker exec "$name" sh -c 'test -s /cfg/d.pid && test -f /cfg/settings.json && grep -q "Saved pidfile" /cfg/err' 2>/dev/null && \
      docker exec -i "$name" python3 -I -c "$RPC_PY" speed-limit-down >/dev/null 2>&1 && return 0
    sleep 0.3
  done
  return 1
}
sig() { docker exec "$P-$1-$2" sh -c "kill -$3 \$(cat /cfg/d.pid)"; }
wait_rc() { local i; for i in $(seq 1 100); do docker exec "$P-$1-$2" test -s /cfg/rc 2>/dev/null && return 0; sleep 0.3; done; return 1; }
running() { docker exec "$P-$1-$2" sh -c 'test ! -s /cfg/rc && kill -0 $(cat /cfg/d.pid) 2>/dev/null' && echo yes || echo no; }

norm() { # normalise a log on stdin
  sed -E \
    -e 's/^\[[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9:.]+\] //' \
    -e 's/^\[[0-9T:.Z+-]+\] //' \
    -e 's/^([a-z]{3}|ERR|WRN|INF|DBG|TRC) [A-Za-z0-9_.-]+\.(cc|c|rs|h|cpp):[0-9]+ /\1 /' \
    -e 's/^[A-Za-z0-9_.-]+\.(cc|c|rs|h|cpp):[0-9]+: //' \
    -e 's/ \([A-Za-z0-9_./-]+:[0-9]+\)$//' \
    -e 's/ \([a-z0-9_.-]+\.(cc|c|rs|h):[0-9]+\)//' \
    -e 's/4\.1\.4 \([0-9a-f]+\)/VERSION/g; s/4\.1\.4/VERSION/g' \
    -e 's/[0-9a-f]{40}/HEX40/g' \
    -e 's/pid [0-9]+/pid N/g; s/PID [0-9]+/PID N/g' \
    -e 's/^(transmission-daemon|Transmission) /DAEMON /' \
    -e 's/^[A-Za-z_-]+: //' \
    -e 's/^[a-z_]+\[[0-9]+\] //' | grep -v '^$'
}

# result files per run: $SCR/<impl>-<case>.{facts,log}
run_case() { # impl case
  local impl=$1 c=$2 f="$SCR/$1-$2" n
  : >"$f.facts"; : >"$f.log"
  start_c "$impl" "$c" || { echo "start=FAIL" >>"$f.facts"; docker logs "$P-$impl-$c" 2>&1 | tail -5 >>"$f.log"; return; }
  n=$(docker exec "$P-$impl-$c" sh -c 'wc -l </cfg/err')
  echo "start_marker_err_lines=ok" >>"$f.facts"
  case $c in
  hup)
    docker exec -i "$P-$impl-$c" python3 -I -c "$EDIT_PY"
    sig "$impl" "$c" HUP; sleep 2
    echo "running_after_HUP=$(running "$impl" "$c")" >>"$f.facts"
    echo "rpc_speed-limit-down_after_HUP=$(docker exec -i "$P-$impl-$c" python3 -I -c "$RPC_PY" speed-limit-down 2>&1)" >>"$f.facts"
    echo "rpc_speed-limit-down-enabled_after_HUP=$(docker exec -i "$P-$impl-$c" python3 -I -c "$RPC_PY" speed-limit-down-enabled 2>&1)" >>"$f.facts"
    echo "reload_log_line=$(docker exec "$P-$impl-$c" sh -c 'grep -c "Reloading settings from" /cfg/err')" >>"$f.facts"
    docker exec "$P-$impl-$c" sh -c "rm -f /cfg/settings.json"
    sig "$impl" "$c" TERM ;;
  int)  docker exec "$P-$impl-$c" sh -c "rm -f /cfg/settings.json"; sig "$impl" "$c" INT ;;
  term) docker exec "$P-$impl-$c" sh -c "rm -f /cfg/settings.json"; sig "$impl" "$c" TERM ;;
  term2) docker exec "$P-$impl-$c" sh -c "rm -f /cfg/settings.json; kill -TERM \$(cat /cfg/d.pid); kill -TERM \$(cat /cfg/d.pid) 2>/dev/null; true" ;;
  esac
  wait_rc "$impl" "$c" || echo "exited=NO(timeout)" >>"$f.facts"
  {
    echo "exit_code=$(docker exec "$P-$impl-$c" cat /cfg/rc 2>/dev/null)"
    echo "pidfile_removed=$(docker exec "$P-$impl-$c" sh -c 'test -e /cfg/d.pid && echo no || echo yes')"
    echo "settings_saved_at_shutdown=$(docker exec "$P-$impl-$c" sh -c 'test -s /cfg/settings.json && echo yes || echo no')"
    echo "settings_valid_json=$(docker exec -i "$P-$impl-$c" python3 -I -c 'import json;json.load(open("/cfg/settings.json"));print("yes")' 2>/dev/null || echo no)"
  } >>"$f.facts"
  # log: stderr from the signal on (lines after start marker n), then stdout
  { echo "--- stderr after start"; docker exec "$P-$impl-$c" sh -c "tail -n +$((n+1)) /cfg/err" | norm
    echo "--- stdout"; docker exec "$P-$impl-$c" cat /cfg/out | norm; } >"$f.log"
  docker exec "$P-$impl-$c" cat /cfg/err | norm >"$f.fulllog"
  docker rm -f -v "$P-$impl-$c" >/dev/null 2>&1
}

fail=0
for c in $CASES; do
  run_case ref "$c"; run_case port "$c"
done

say
for c in $CASES; do
  rf="$SCR/ref-$c"; pf="$SCR/port-$c"
  say "=== case $c  (normalised, reference | port)"
  { printf '%-42s | %-24s | %s\n' FACT REFERENCE PORT
    keys=$( (sed 's/=.*//' "$rf.facts"; sed 's/=.*//' "$pf.facts") | awk '!s[$0]++')
    for k in $keys; do
      rv=$(grep -m1 "^$k=" "$rf.facts" | cut -d= -f2-); pv=$(grep -m1 "^$k=" "$pf.facts" | cut -d= -f2-)
      printf '%-42s | %-24s | %s\n' "$k" "${rv:-<none>}" "${pv:-<none>}"
    done; } | sed 's/^/  /'
  say "  -- reference log after start:"; sed 's/^/     R: /' "$rf.log"
  say "  -- port log after start:";      sed 's/^/     P: /' "$pf.log"
  verdict=PASS
  diff -u "$rf.facts" "$pf.facts" >"$SCR/d-$c.facts" || verdict=DIFF
  diff -u "$rf.log" "$pf.log" >"$SCR/d-$c.log" || verdict=DIFF
  say "  VERDICT $c: $verdict"
  if [ "$verdict" = DIFF ]; then
    fail=1
    say "  -- differing facts:"; sed 's/^/     /' "$SCR/d-$c.facts"
    say "  -- differing log lines:"; sed 's/^/     /' "$SCR/d-$c.log"
  fi
  say
done
say "== SUMMARY: $( [ $fail = 0 ] && echo 'ALL PASS' || echo 'DIFF present' )"
exit $fail
