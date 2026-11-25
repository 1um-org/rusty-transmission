#!/usr/bin/env bash
# BUG-115 / HK-50 repeat harness. Runs INSIDE the dev container only:
#   scripts/dev.sh bash docs/audit/batches/C115/bug115-repeat.sh <test-bin> <test-name> <N>
# Builds the test binary once, starts 4 `yes > /dev/null` CPU load workers (stopped on exit), runs
# `cargo test -p daemon --test <bin> <name> -- --exact --nocapture` N times, prints a per-run summary
# (rc, seconds, close-path rpc->exit gap, lock-watch changes) and the BUG115/HK50 debug lines of failing runs.
# Exit status: non-zero if any run failed.
set -u
bin="${1:?test binary}"; name="${2:?test name}"; n="${3:?runs}"
out="$(mktemp -d)"
load_pids=()
cleanup() { for p in "${load_pids[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null; done; wait 2>/dev/null; }
trap cleanup EXIT
echo "=== build once: $(date -u +%T)"
cargo test -p daemon --test "$bin" --no-run 2>&1 | tail -3 || exit 2
for _ in 1 2 3 4; do yes > /dev/null & load_pids+=("$!"); done
echo "=== load workers: ${load_pids[*]}  loadavg: $(cut -d' ' -f1-3 /proc/loadavg)"
fails=0
for i in $(seq 1 "$n"); do
  log="$out/run-$i.log"
  t0=$(date +%s.%N)
  timeout 300 cargo test -q -p daemon --test "$bin" "$name" -- --exact --nocapture > "$log" 2>&1
  rc=$?
  t1=$(date +%s.%N)
  # per daemon pid: ms after the session-close RPC callback of each HK50 step; the pid with the largest rpc->exit gap is printed
  steps=$(awk '/HK50 on_rpc_callback/ { p=""; for (k=1;k<=NF;k++) if ($k ~ /^pid=/) p=$k; rpc[p]=$2; seq[p]="" }
             /DBG115.*HK50/ { p=""; for (k=1;k<=NF;k++) if ($k ~ /^pid=/) p=$k; if (p in rpc) {
                 s=$0; sub(/.*HK50 /, "", s); sub(/ (web_idle|ip_cache).*/, "", s); d=($2-rpc[p])*1000;
                 seq[p]=seq[p] sprintf(" [%s +%.0fms]", s, d);
                 if (s ~ /tr_main returned/) { if (d>m) { m=d; best=p } } } }
             END { printf "%.0f|%s", m, seq[best] }' "$log")
  gap="${steps%%|*}"; seqline="${steps#*|}"
  chg=$(grep -c 'WATCH .*CHANGED' "$log")
  lockrel=$(grep -c 'RELEASE ' "$log")
  secs=$(awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.2f", b - a }')
  printf 'run %d rc=%d secs=%s rpc2exit_max_ms=%s watch_changes=%s lock_releases=%s load1=%s\n' "$i" "$rc" "$secs" "$gap" "$chg" "$lockrel" "$(cut -d' ' -f1 /proc/loadavg)"
  [ -n "$seqline" ] && echo "   steps:$seqline"
  if [ "$rc" -ne 0 ]; then
    fails=$((fails + 1))
    echo "--- FAILED run $i ($log): debug lines and result"
    grep -E 'DBG115|BUG115DBG|test result|panicked|assertion|Couldn.t claim|Waiting for another|Loading settings' "$log" | cut -c1-400
    echo "--- end failed run $i"
  fi
done
echo "=== summary: bin=$bin test=$name N=$n failures=$fails logs=$out"
if [ "$fails" -ne 0 ]; then exit 1; fi
exit 0
