#!/usr/bin/env bash
# B119 (D-19083 item 3): the 8 Miri rows, 3 repeats each, SB (timer_test) and TB (rw31f_golden, MIRI_TREE=1).
# Usage (in-container, /w = the worktree, env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly): bash /w/docs/audit/batches/B119/B119-miri-rows.sh <head|base>
# Same miri.sh, 4 jobs, 300 s. A fresh results .tsv per pass.
set -uo pipefail
cd /w
tag="${1:?tag head|base}"
mkdir -p /w/ci-logs
SB='::(TimerTest_destroyedTimersStop|TimerTest_RW31_timerSetFromInsideCallback)$'
TB='::(f1e_w_persistent_write_event_runs_in_every_pass_while_writable|f1h_ready_fd_with_all_events_re_added_in_the_pass_is_served_in_the_next_pass|l2_once_nonblock_runs_all_active_and_newly_activated_then_returns|l5b_loopexit_in_timer_callback_completes_the_batch_then_returns|t2_closure_queued_from_the_loop_runs_before_a_zero_timer|t7_watch_added_from_another_thread_serves_a_readable_fd)$'
for run in 1 2 3; do
  for fl in sb tb; do
    log="/w/ci-logs/miri-B119-rows-$tag-$fl-$run.log"
    if [ "$fl" = sb ]; then tsv=/w/target/linux-nightly/miri-results.tsv; else tsv=/w/target/linux-nightly/miri-results-tb.tsv; fi
    rm -f "$tsv"
    { echo "pass start $tag $fl $run"; uptime; } > "$log"
    if [ "$fl" = sb ]; then
      MIRI_ONLY="$SB" MIRI_JOBS=4 MIRI_TIMEOUT=300 bash /w/scripts/miri.sh timer_test >> "$log" 2>&1
    else
      MIRI_TREE=1 MIRI_ONLY="$TB" MIRI_JOBS=4 MIRI_TIMEOUT=300 bash /w/scripts/miri.sh rw31f_golden >> "$log" 2>&1
    fi
    echo "miri.sh rc $?" >> "$log"
    { echo "pass end $tag $fl $run"; uptime; } >> "$log"
    cp "$tsv" "/w/ci-logs/miri-B119-rows-$tag-$fl-$run.tsv"
  done
done
