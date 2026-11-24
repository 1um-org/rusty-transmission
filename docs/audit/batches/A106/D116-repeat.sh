#!/bin/bash
# D116: the rw31e_daemon test binary, N serial runs (default 300), same form as the daemon loop of C100/A114
# (docs/audit/batches/C100/loops.sh: resolve the executable, run it with `timeout`-style supervision, one plain run at a
# time). Runs INSIDE the Linux dev container only:
#   docker run ... -e TAG=head -e OUT=/out ... bash /w/docs/audit/batches/A106/D116-repeat.sh
# Per run one line in $OUT/D116-$TAG.log: run, rc, secs, 1-min load before and after (/proc/loadavg), test result line.
# A run still alive after SNAP s (normal run: 22-23 s) gets a snapshot BEFORE anything is killed: for every process of
# the daemon and the test, every task: comm, State, wchan, syscall; plus /proc/net/tcp{,6} and the daemons' log files in
# /tmp/rw31e-*. A run over TMO s is then killed (SIGKILL of its process group) and the loop continues. The output of
# every run with rc != 0 is kept as $OUT/D116-$TAG-fail-<n>.log, its snapshot as $OUT/D116-$TAG-snap-<n>.txt.
# Env: TAG (head), N (300), SNAP (27), TMO (90), OUT (/w/ci-logs).
TAG=${TAG:-head}
N=${N:-300}
SNAP=${SNAP:-27}
TMO=${TMO:-90}
OUT=${OUT:-/w/ci-logs}
LOG=$OUT/D116-$TAG.log
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/w/target/linux}
cd /w/crates/daemon || exit 97
mkdir -p "$OUT"

resolve_bin_c() { # crate selector -> executable of the NAMED test target (as in C100/loops.sh)
  local crate=$1 sel=$2 want kindre json line exe base
  case "$sel" in
    "--test "*) want=${sel#--test }; kindre='"kind":\["test"\]' ;;
    *) echo "resolve_bin: unsupported selector '$sel'" >&2; exit 2 ;;
  esac
  json=$(cargo test -p "$crate" $sel --no-run --message-format=json 2>"$OUT/D116-$TAG-build.err")
  line=$(printf '%s\n' "$json" | grep '"reason":"compiler-artifact"' | grep '"profile":{[^}]*"test":true' \
    | grep -E "$kindre" | grep -E "\"manifest_path\":\"[^\"]*/crates/$crate/Cargo.toml\"" | grep '"executable":"' | tail -1)
  exe=$(printf '%s\n' "$line" | grep -o '"executable":"[^"]*"' | sed 's/"executable":"\(.*\)"/\1/')
  base=$(basename "${exe:-none}")
  case "$base" in "$want"*) ;; *) echo "resolve_bin: resolved '$exe' does not match target '$want'" >&2; exit 2 ;; esac
  printf '%s\n' "$exe"
}
BIN=$(resolve_bin_c daemon "--test rw31e_daemon")
[ -n "$BIN" ] && [ -x "$BIN" ] || { echo "binary not resolved (build first): '$BIN'" > "$LOG"; echo 1 > "$OUT/D116-$TAG.rc"; exit 1; }
echo "START $(date -u +%FT%TZ) bin=$BIN code=$(git -C /w rev-parse --short HEAD 2>/dev/null) load=$(cat /proc/loadavg) ncpu=$(nproc)" > "$LOG"

snapshot() { # file
  local f=$1 p t c
  {
    echo "== snapshot $(date -u +%FT%TZ) load=$(cat /proc/loadavg)"
    for p in /proc/[0-9]*; do
      c=$(cat "$p/comm" 2>/dev/null)
      case "$c" in
        transmission-da*|rw31e_daemon*)
          echo "-- pid ${p#/proc/} comm=$c ppid=$(awk '/^PPid:/{print $2}' "$p/status" 2>/dev/null) cmdline=$(tr '\0' ' ' < "$p/cmdline" 2>/dev/null | cut -c1-200)"
          for t in "$p"/task/*; do
            echo "   tid ${t##*/} comm=$(cat "$t/comm" 2>/dev/null) $(grep -E '^State:' "$t/status" 2>/dev/null | tr -s '\t ' ' ') wchan=$(cat "$t/wchan" 2>/dev/null) syscall=$(cat "$t/syscall" 2>/dev/null)"
          done ;;
      esac
    done
    echo "== /proc/net/tcp"; cat /proc/net/tcp 2>/dev/null
    echo "== /proc/net/tcp6"; cat /proc/net/tcp6 2>/dev/null
    for p in /tmp/rw31e-*; do
      for t in "$p"/*.stderr "$p"/*.stdout "$p"/log "$p"/log.1; do
        [ -f "$t" ] && { echo "== $t"; cat "$t"; }
      done
    done
  } > "$f" 2>&1
}

fail=0
hang=0
snaps=0
for i in $(seq 1 "$N"); do
  out=/tmp/D116-run.out
  l0=$(cut -d' ' -f1 /proc/loadavg)
  t0=$(date +%s)
  setsid "$BIN" > "$out" 2>&1 &
  pid=$!
  el=0
  snapped=no
  while kill -0 "$pid" 2>/dev/null && [ "$el" -lt "$TMO" ]; do
    sleep 1
    el=$((el + 1))
    if [ "$el" -ge "$SNAP" ] && [ "$snapped" = no ] && kill -0 "$pid" 2>/dev/null; then
      snapped=yes
      snaps=$((snaps + 1))
      snapshot "$OUT/D116-$TAG-snap-$i.txt"
    fi
  done
  hg=no
  if kill -0 "$pid" 2>/dev/null; then
    hg=YES
    hang=$((hang + 1))
    kill -KILL -- "-$pid" 2>/dev/null
    kill -KILL "$pid" 2>/dev/null
  fi
  wait "$pid" 2>/dev/null
  rc=$?
  [ "$hg" = YES ] && rc=124
  echo "run=$i rc=$rc secs=$(( $(date +%s) - t0 )) hang=$hg snap=$snapped load_before=$l0 load_after=$(cut -d' ' -f1 /proc/loadavg) at=$(date -u +%FT%TZ) [$(grep 'test result' "$out" | head -1)]" >> "$LOG"
  if [ "$rc" != 0 ]; then
    fail=$((fail + 1))
    cp "$out" "$OUT/D116-$TAG-fail-$i.log"
  fi
  rm -f "$out"
  rm -rf /tmp/rw31e-*
done
echo "DONE $(date -u +%FT%TZ) load=$(cat /proc/loadavg)" >> "$LOG"
echo "runs $N fail $fail hang $hang snapshots $snaps" >> "$LOG"
[ "$fail" = 0 ] && echo 0 > "$OUT/D116-$TAG.rc" || echo 1 > "$OUT/D116-$TAG.rc"
[ "$fail" = 0 ]
