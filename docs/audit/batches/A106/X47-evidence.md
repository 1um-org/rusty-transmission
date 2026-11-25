# X47: TimerTest_repeatingStop, Miri SB failure at timer_test.rs:606 (0 vs 1)

Question: late tick (armed, fired after the test thread lagged) or lost/wrong start?

## Native (part 1)
Script docs/audit/batches/A106/X47-native-repeat.sh, container swa-a114-x47-nat, code 0ba2ba9a9, one built test binary, `--exact tests::timer_test::TimerTest_repeatingStop`.
Result: `runs 1000 fail 0` (ci-logs/X47-native.log, .rc 0; load 0.0 to 1.8).

## Miri SB trace (part 2)
Scratch branch A106-X47scratch in worktree A106-E2 (commit 4045cb7bb, never landed; E2 is back on A106-G4). `#[cfg(miri)] eprintln!` lines carry microseconds since process start and the thread id. Script X47-miri-trace.sh (committed on the scratch branch only), same MIRIFLAGS as miri-A114g-rs-head-1.log. The first run failed (run 1 of at most 10): ci-logs/X47-miri-trace-1.log.

Failing run (all on ThreadId(2), the test thread, which also runs the loop in waitFor):

| t (us) | event |
|---|---|
| 3651 | TEST before start_repeating |
| 247568 | EvTimer::start before arm (interval 200000 us, repeating) |
| 468817 | arm_timer id=1 delay 200000 us: deadline = 468817 + 200000 = about 668800 |
| 608385 | EvTimer::start after arm |
| 674146 | TEST after start_repeating (deadline 668800 already past) |
| 734929 | TEST before sleepMsec(Interval/2) |
| 1004865 | loop fires timer id=1, overdue_us=384170 |
| 1162195 | handleTimer enter |
| 1236347 | callback runs (n_calls++) |
| 1417708 | TEST after sleepMsec(Interval/2), pre-stop check n_calls=1 (line 606 fails) |
| 1638682 | TEST before stop; stop enter at 1724939 running=true; after stop 1855219 |
| 2280990 | after sleepMsec(Interval): line 615 fails too (count stays 1, it is the same tick, not a tick after stop) |

## Classification: ARMED-LATE (not a lost or wrong start)
- The timer was armed once, with the right interval (200000 us) and the right deadline (arm time + 200 ms, `deadline_in_us` 193869 measured after the 6.9 ms of log cost), repeating = Some(200 ms), is_running_ true at stop. No fire before the deadline (overdue 384 ms, never negative), no second arm.
- The test thread was slow: under Miri, `start_repeating` alone took 426 ms (247568 to 674146, the arm closure and the id/lock work run interpreted), more than the whole 200 ms interval. The test's 100 ms pump then starts after the deadline, the first loop iteration fires the already due timer, and the pre-stop check sees 1. Line 615 counts the same single tick (nothing fires after stop).
- Cause: the margin. The test assumes `start_repeating` returns within Interval/2 (100 ms, k=1); the check passes only when the thread reaches the check before arm + 200 ms. Native: arm to check is about 100 ms of wall time plus microseconds (1000 of 1000 pass). Under Miri the interpreted code between arm and the check costs hundreds of ms, and the added eprintln lines widen it (so this run is a worse case than the untraced 1 in 3). The earlier head 1/3 vs base 0/3 is consistent with the cell having added interpreted work on this path (BUG-98 state stores and bridge checks before the arm, BUG-95 local_callback), not with a changed timer semantic.
- Caveat: one failing trace only, and the tracing slows the path; the untraced probability of a lag beyond 200 ms is not measured here.
