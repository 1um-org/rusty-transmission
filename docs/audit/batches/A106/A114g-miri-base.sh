#!/usr/bin/env bash
# A106 gate A114 (114-G3): the 18 head test-failed rows (timer_test + rw31f_golden) under Stacked Borrows on the base 00537e42c.
# In-container, /w = the base worktree, env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly. Same miri.sh, 4 jobs, 300 s.
set -uo pipefail
cd /w
R='::(TimerTest_DISABLED_restartWithSameInterval|TimerTest_DISABLED_restartWithDifferentInterval|TimerTest_RW31_earlierDeadlineFiresFirst|TimerTest_RW31_timerSetFromInsideCallback|TimerTest_repeatingHonorsInterval|TimerTest_singleShotHonorsInterval|TimerTest_repeatingStop|ev_loop_socket_wake_does_not_fire_timer_early|ev_loop_waker_coalesces_cross_thread_activations|ev_loop_event_free_races_fan_out_turn|ev_loop_event_free_races_queued_activation|ev_loop_wakes_at_most_one_per_poll_return|l12_socket_wake_does_not_fire_a_timer_early|l8_loop_0_exits_when_empty_after_the_last_timer|t1_queue_from_four_threads_keeps_per_thread_order_on_the_loop_thread|t6_timer_started_from_another_thread_wakes_a_sleeping_loop|t8_repeating_timer_does_not_drift|t9_queue_from_another_thread_wakes_the_idle_loop|t11_cross_thread_arms_each_wake_the_sleeping_loop)$'
rm -f /w/target/linux-nightly/miri-results.tsv
MIRI_ONLY="$R" MIRI_JOBS=4 MIRI_TIMEOUT=300 bash /w/scripts/miri.sh timer_test rw31f_golden > /w/ci-logs/miri-A114g-base-sb.log 2>&1
echo "$?" > /w/ci-logs/miri-A114g-base-sb.log.rc
cp /w/target/linux-nightly/miri-results.tsv /w/ci-logs/miri-A114g-base-sb.tsv
