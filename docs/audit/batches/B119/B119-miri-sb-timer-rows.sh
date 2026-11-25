#!/usr/bin/env bash
# B119 (D-19084 item 3): the 2 SB Miri rows only, 3 passes each (timer_test, Stacked Borrows, no MIRI_TREE).
# Usage (in-container, /w = the worktree, env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly): bash /w/docs/audit/batches/B119/B119-miri-sb-timer-rows.sh <tag>
# Same miri.sh, 4 jobs, 300 s. A fresh results .tsv per pass.
set -uo pipefail
cd /w
tag="${1:?tag}"
mkdir -p /w/ci-logs
SB='::(TimerTest_destroyedTimersStop|TimerTest_RW31_timerSetFromInsideCallback)$'
for run in 1 2 3; do
  log="/w/ci-logs/miri-B119-$tag-sb-$run.log"
  tsv=/w/target/linux-nightly/miri-results.tsv
  rm -f "$tsv"
  { echo "pass start $tag sb $run"; uptime; } > "$log"
  MIRI_ONLY="$SB" MIRI_JOBS=4 MIRI_TIMEOUT=300 bash /w/scripts/miri.sh timer_test >> "$log" 2>&1
  echo "miri.sh rc $?" >> "$log"
  { echo "pass end $tag sb $run"; uptime; } >> "$log"
  cp "$tsv" "/w/ci-logs/miri-B119-$tag-sb-$run.tsv"
done
