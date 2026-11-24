#!/usr/bin/env bash
# A114 copy of docs/audit/batches/C87/sigparity.sh (C87 signal-parity harness: C++ reference transmission-daemon vs the port daemon).
# Same cases, checks, signals, daemons, settings and output format. Change (OWNER ruling a): no host-side loop or wait.
# Host part (no loop): build, image check, then ONE foreground `docker run` of this script with --inside. The --inside part runs
# every loop, wait and sleep inside that one container (swa-a114-sig). Per run a fresh /cfg and /dl; the daemon is the child of a
# `sh -c` (as in C87, where sh was pid 1); signals are sent with `kill` from the in-container driver to the pid in /cfg/d.pid
# (C87: `docker exec <container> sh -c 'kill -S $(cat /cfg/d.pid)'`, same target pid, same container).
# Note: `set -m` keeps the daemon's SIGINT/SIGQUIT at default (no inherited SIG_IGN); facts sigign/sigblk_after_start record SigIgn/SigBlk.
#
#   docs/audit/batches/A106/sigparity-a114.sh <worktree>
#   env: REF_IMAGE (default rusty-transmission/reference:4.1.4), SKIP_BUILD=1 reuse <worktree>/target/linux/release/transmission-daemon
#
# Exit 0 when every case is PASS, 1 on any DIFF, 2 on a harness error.
set -uo pipefail

CASES="hup int term term2"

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

say() { echo "$*"; }

if [ "${1:-}" != "--inside" ]; then
  # ---------------- host part: no loops, no waits ----------------
  WT="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)}"
  WT="$(cd "$WT" && pwd)" || exit 2
  REF_IMAGE="${REF_IMAGE:-rusty-transmission/reference:4.1.4}"
  BIN="$WT/target/linux/release/transmission-daemon"
  SCR="$WT/target/sigparity-scratch"
  mkdir -p "$SCR"
  trap 'docker rm -f -v swa-a114-sig >/dev/null 2>&1' EXIT
  say "== sigparity: worktree $WT head $(git -C "$WT" rev-parse --short HEAD) $(date -u +%FT%TZ)"
  if [ "${SKIP_BUILD:-0}" != 1 ]; then
    [ -d "$WT/upstream/third-party" ] || { say "FATAL: no $WT/upstream"; exit 2; }
    "$WT/scripts/dev.sh" cargo build --release --locked -p daemon >"$SCR/build.log" 2>&1 \
      || { tail -20 "$SCR/build.log"; say "FATAL: build failed"; exit 2; }
  fi
  [ -x "$BIN" ] || { say "FATAL: no $BIN"; exit 2; }
  if ! docker image inspect "$REF_IMAGE" >/dev/null 2>&1; then
    say "reference image $REF_IMAGE missing: building"
    docker build -f "$WT/docker/reference/Dockerfile" -t "$REF_IMAGE" "$WT" >"$SCR/refbuild.log" 2>&1 \
      || { tail -20 "$SCR/refbuild.log"; say "FATAL: reference image build failed"; exit 2; }
  fi
  docker rm -f -v swa-a114-sig >/dev/null 2>&1
  docker run --rm --name swa-a114-sig -v "$WT:/w:ro" -v "$SCR:/scr" -v "$(dirname "$BIN"):/p:ro" \
    --entrypoint bash "$REF_IMAGE" /w/docs/audit/batches/A106/sigparity-a114.sh --inside
  exit $?
fi

# ---------------- inside the container: all loops and waits live here ----------------
SCR=/scr
# Job control on: a background job of a non-interactive bash would otherwise start with SIGINT/SIGQUIT ignored (SIG_IGN), unlike
# the C87 daemon (foreground child of pid-1 sh). Each run also records the daemon's SigIgn/SigBlk as facts.
set -m
BINP=/p/transmission-daemon

start_c() { # impl case
  local impl=$1 cmd
  [ "$impl" = ref ] && cmd=/usr/local/bin/transmission-daemon || cmd=$BINP
  rm -rf /cfg /dl; rm -f /cfg.rc
  mkdir -p /cfg /dl
  sh -c "$cmd -f -g /cfg -x /cfg/d.pid -w /dl -p 9091 -P 51413 -O -Y -M -T --log-level=info >/cfg/out 2>/cfg/err; echo \$? >/cfg/rc" &
  local i
  for i in $(seq 1 100); do
    if test -s /cfg/d.pid && test -f /cfg/settings.json && grep -q "Saved pidfile" /cfg/err 2>/dev/null; then
      python3 -I -c "$RPC_PY" speed-limit-down >/dev/null 2>&1 && return 0
    fi
    sleep 0.3
  done
  return 1
}
sig() { kill -"$1" "$(cat /cfg/d.pid)"; }
wait_rc() { local i; for i in $(seq 1 100); do test -s /cfg/rc 2>/dev/null && return 0; sleep 0.3; done; return 1; }
running() { if test ! -s /cfg/rc && kill -0 "$(cat /cfg/d.pid)" 2>/dev/null; then echo yes; else echo no; fi; }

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
  start_c "$impl" "$c" || { echo "start=FAIL" >>"$f.facts"; tail -5 /cfg/err >>"$f.log" 2>&1; kill -KILL "$(cat /cfg/d.pid 2>/dev/null)" 2>/dev/null; wait; return; }
  n=$(wc -l </cfg/err)
  echo "start_marker_err_lines=ok" >>"$f.facts"
  echo "sigign_after_start=$(grep -m1 '^SigIgn:' /proc/"$(cat /cfg/d.pid)"/status | cut -f2)" >>"$f.facts"
  echo "sigblk_after_start=$(grep -m1 '^SigBlk:' /proc/"$(cat /cfg/d.pid)"/status | cut -f2)" >>"$f.facts"
  case $c in
  hup)
    python3 -I -c "$EDIT_PY"
    sig HUP; sleep 2
    echo "running_after_HUP=$(running)" >>"$f.facts"
    echo "rpc_speed-limit-down_after_HUP=$(python3 -I -c "$RPC_PY" speed-limit-down 2>&1)" >>"$f.facts"
    echo "rpc_speed-limit-down-enabled_after_HUP=$(python3 -I -c "$RPC_PY" speed-limit-down-enabled 2>&1)" >>"$f.facts"
    echo "reload_log_line=$(grep -c "Reloading settings from" /cfg/err)" >>"$f.facts"
    rm -f /cfg/settings.json
    sig TERM ;;
  int)  rm -f /cfg/settings.json; sig INT ;;
  term) rm -f /cfg/settings.json; sig TERM ;;
  term2) rm -f /cfg/settings.json; kill -TERM "$(cat /cfg/d.pid)"; kill -TERM "$(cat /cfg/d.pid)" 2>/dev/null; true ;;
  esac
  wait_rc || echo "exited=NO(timeout)" >>"$f.facts"
  {
    echo "exit_code=$(cat /cfg/rc 2>/dev/null)"
    echo "pidfile_removed=$(test -e /cfg/d.pid && echo no || echo yes)"
    echo "settings_saved_at_shutdown=$(test -s /cfg/settings.json && echo yes || echo no)"
    echo "settings_valid_json=$(python3 -I -c 'import json;json.load(open("/cfg/settings.json"));print("yes")' 2>/dev/null || echo no)"
  } >>"$f.facts"
  # log: stderr from the signal on (lines after start marker n), then stdout
  { echo "--- stderr after start"; tail -n +$((n+1)) /cfg/err | norm
    echo "--- stdout"; cat /cfg/out | norm; } >"$f.log"
  cat /cfg/err | norm >"$f.fulllog"
  kill -KILL "$(cat /cfg/d.pid 2>/dev/null)" 2>/dev/null; wait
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
