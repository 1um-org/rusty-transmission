#!/usr/bin/env bash
# C120 E1 (scratch, never merged): force the BUG-115 + HK-50 port collision. Runs INSIDE the dev container:
#   scripts/dev.sh bash docs/audit/batches/C115/bug115-C120-e1.sh <forced|control> <rounds> <lanes>
# Builds both test binaries once, then runs rounds as waves of <lanes> concurrent rounds. A round runs
# rw25_lock_contended_start_exits_1 and rw31e_session_close_always_answers_200 (RW31E_CLOSE_ROUNDS=1) in parallel,
# one test each. forced: RW_FORCE_PORT_FILE is set (per-round file); control: it is not.
set -u
mode="${1:?forced|control}"; n="${2:?rounds}"; lanes="${3:-1}"
out="$(mktemp -d)"
echo "=== build once: $(date -u +%T) mode=$mode rounds=$n lanes=$lanes loadavg: $(cut -d' ' -f1-3 /proc/loadavg)"
cargo test -p daemon --test rw25_daemon --test rw31e_daemon --no-run 2>&1 | tail -3
one_round() {
  i="$1"
  f="$out/port-$i"
  rm -f "$f" "$f.held"
  if [ "$mode" = forced ]; then export RW_FORCE_PORT_FILE="$f"; else unset RW_FORCE_PORT_FILE; fi
  RW31E_CLOSE_ROUNDS=1 timeout 300 cargo test -q -p daemon --test rw31e_daemon rw31e_session_close_always_answers_200 -- --exact --nocapture > "$out/r$i-rw31e.log" 2>&1 &
  p1=$!
  timeout 300 cargo test -q -p daemon --test rw25_daemon rw25_lock_contended_start_exits_1 -- --exact --nocapture > "$out/r$i-rw25.log" 2>&1
  echo $? > "$out/r$i-rw25.rc"
  wait "$p1"; echo $? > "$out/r$i-rw31e.rc"
}
i=1
while [ "$i" -le "$n" ]; do
  j=0
  while [ "$j" -lt "$lanes" ] && [ "$i" -le "$n" ]; do
    one_round "$i" &
    i=$((i + 1)); j=$((j + 1))
  done
  wait
done
fails25=0; fails31=0
for k in $(seq 1 "$n"); do
  r25=$(cat "$out/r$k-rw25.rc"); r31=$(cat "$out/r$k-rw31e.rc")
  echo "round $k rw25 rc=$r25 rw31e rc=$r31"
  [ "$r25" -ne 0 ] && fails25=$((fails25 + 1))
  [ "$r31" -ne 0 ] && fails31=$((fails31 + 1))
done
echo "=== summary: mode=$mode rounds=$n rw25_failed=$fails25 rw31e_failed=$fails31"
for k in $(seq 1 "$n"); do
  for t in rw25 rw31e; do
    echo "----- round $k $t (rc $(cat "$out/r$k-$t.rc")) -----"
    cut -c1-600 "$out/r$k-$t.log" | head -80
  done
done
echo "=== end: $(date -u +%T) loadavg: $(cut -d' ' -f1-3 /proc/loadavg)"
exit 0
