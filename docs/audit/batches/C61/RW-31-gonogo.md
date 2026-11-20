# RW-31 go/no-go (PD-7), after RW-31a/b — COORD 61, track C (revised, round 3)

Rules: PLAN-units-rewrites "libevent → mio": an unexplained regression stops the series at RW-31b. D-690: correctness first; the gate is the full set, each gate compared with its base; every timing/ordering difference listed, explained or marked UNEXPLAINED.

## 1. What RW-31a/b showed
- Gates, head 37f5c399 (port 7ef247e7 = verified 07a54259 + C61) vs V66 logs on 07a54259:
  - G0 PASS 1441/0/12 (V66 1417/0/12; +24 new tests), devcheck 0. GL, GPe (--debug), GK, GRPC byte/row-identical to V66. GS 51/51 PASS (V66 failed u8-queue twice; C61 3/3).
  - GA smoke = base (known tr_ip_cache leak). GA test: 3 flakes pass on re-run (below). 4 rw25 daemon tests fail only under ASan on that leak (A68 BUG-75 fixed it on port). The peer_io UAF is on base too (A68 BUG-74 fixed it).
  - GM (timer_test + lpd_test, SB and TB): 0 UB, 26 FFI stops, 1 known fcntl stop. Cached docker-ci PASS on both platforms (amd64 lane 1439/0/12).
- Not done: the 30-min soak-like run.
- Reviews: R1 and R2 REJECT, both on threading (cross-thread timer drop; blocking event_del under the bridge lock). R3 ACCEPT. The tests failed before each fix and pass after it.
- Differences from the libevent path:
  - EXPLAINED (by design): equal-deadline ties fire in start order (libevent: heap order a,c,b; DEV row timer_ev.004). A timer can wake up to 1 tick early (Instant::now(), not the cached loop time). Stale heap entries stay until compaction.
  - EXPLAINED (by design): one extra epoll_ctl per dispatch (edge→level re-register); at most 64 ready sockets per poll, run in epoll order. Unchanged: IO before timers, repeat/re-arm, loop exit when empty.
  - EXPLAINED: the GA bug25 announcer_udp flake also fails on base (hang-base-fails.log).
  - UNEXPLAINED (minor): SessionTest_sessionIdValueSurvivesExpiry failed once under ASan and passed on re-run. It is time-based and was not seen failing on base.
  - UNEXPLAINED: in TimerTest_DISABLED_restartWithDifferentInterval, the first 200 ms single-shot fired at 379 ms (bound 300) under ASan full-test load; it passed on re-run.
    - Upstream disables this test; here it runs, and it passed in all 17 other logs, base included.
    - The failing call is a fresh timer on its own evbase, not the restart path, so the stale-entry and early-wake rules do not apply. A 179 ms lateness points to scheduler starvation, but the timer is on the new bridge heap, so the bridge cannot be excluded.
    - To settle: run timer_test 200× under the same CPU load on base and head and compare the lateness histograms.
  - UNEXPLAINED, in C61's favour: u8-queue (V66 failed it twice, C61 passed 3/3). This does not stop the series.
  - UNEXPLAINED (main risk): HANGS. Before the rebase on B64, 2 of about 4 full lib runs hung, all threads in futex_wait.
    - G0 ci-C61r-hung1.log was a parallel run; the last line printed is peer_msgs rw13a, so the hung test is not known.
    - hang-C61-stacks.log was single-thread, in rw10_webseed: mock server threads in accept, main thread in futex. No stacks (/proc permission).
    - After the rebase (B64 brings BUG-72: webseed Drop takes the session lock; curl callback vs free): 0 hangs in 8 parallel + 8 single-thread runs on C61, 0 in 16 on base, no stall in round 3. 0/16 rules out the old rate (~1 in 2: P≈1.5e-5) but not a rare hang (at 10%, P≈0.19).
    - The rw10 hang fits the BUG-72 race. The rw13a hang has no candidate. Neither can be pinned on, or cleared from, the bridge.
    - To settle: build the pre-rebase C61 head and its base 742688e5 (both without BUG-72). Run ≥20 single-thread + ≥20 parallel loops each with --cap-add SYS_PTRACE (gdb stacks), plus ≥30 loops on the current head. Base hangs in rw10 too → EXPLAINED (BUG-72). Only C61 hangs → bridge regression: fix it or revert RW-31b. rw13a never recurs → record it as a bounded rare risk in a D-row.
- Throughput, 3 runs each, means (min–max), MiB/s (u8 = limiter ratio). Before 7d005f20 vs after RW-31a/b only (ac21462e):

| scenario | before | after | delta | verdict |
|---|---|---|---|---|
| u8-speed-up | 1.002 (1–1.003) | 0.996 (0.991–1.002) | -0.5% | noise |
| u8-speed-down | 1.003 (0.997–1.007) | 1.004 (1–1.006) | +0.1% | noise |
| rs-to-ref | 17.68 (17.05–18.18) | 17.59 (17.02–17.88) | -0.5% | noise |
| ref-to-rs | 16.46 (15.78–17.13) | 17.82 (16.67–18.83) | +8.3% | ranges overlap: noise |
| tracker-smoke-utp | 2.05 (1.63–2.40) | 3.56 (1.91–4.88) | +74% | noise (wide spread, n=3) |
| u7-transport-mixed | 0.62 (0.52–0.72) | 0.79 (0.53–1.21) | +29% | noise (same) |

- Unsafe (D-685): round-3 head vs V66 2063→1985 (−78: daemon −56, daemon_posix −17, rpc_server −2, sys_net −1, timer_ev −1, tr_udp −1). Most of it is RW-25.
  - RW-31a/b's share is only −5. RW-31a −3 (3 real, 2 moved to libc). RW-31b −2 (timer_ev 5 real, 4 moved into bridge glue that RW-31f deletes; tr_udp −1; tr_lpd 1 moved).
  - mio 1.2.5 is vendored: no RustSec advisory; windows-sys adds 18 MB of vendored source.

## 2. Remaining units (unsafe now / near event_*; ESTIMATE)
- RW-31c (watchdir inotify, listeners, peer_io on mio): risk High (hot path, every transport). Removes about 20 unsafe (watchdir_inotify ~9, peer_io ~10, session listener events). Effort L, about 3 rounds. The peer_io UAF it sat next to is fixed (A68 BUG-74).
- RW-31d (evhttp → own HTTP/1.1 on httparse): risk High (framing, keep-alive, unix socket; the GRPC HTTP corpus is the oracle). Removes rpc_server ~36 FFI unsafe and evhttp. Effort L, 3–4 rounds.
- RW-31e (daemon signals on signal-hook-mio): risk Medium. Removes about 13 unsafe (daemon ~8, daemon_posix ~5) and the event-base guard. Effort M, 1–2 rounds.
- RW-31f (flip the driver; drop evthread and tr-libevent-sys): risk High (the threading class of both RW-31b rejects). Removes about 30 unsafe (session_thread ~15, utils_ev ~4, timer_ev 4 moved, conc.rs raw lock API) and the libevent C dependency. Effort L, about 3 rounds, after c/d/e.
- Total: ~90 unsafe (±20) and the last C networking dependency, in about 10–12 rounds.

## 3. If NO-GO
- The RW-31b bridge stays permanent: mio::Poll as one libevent event plus the BinaryHeap timer queue; libevent stays the driver (evthread, tr-libevent-sys, evhttp, conc.rs raw locks); mio serves only tr_udp/tr_lpd. Lost: ~90 unsafe, dropping the C dependency, one event mechanism instead of two. Mark RW-31c–f "not done" in the LEDGER with the reason.

## 4. Recommendation: NO-GO for now (stop at RW-31b, per rule and D-690); re-decide after the hang experiment
- Reason: every gate the rule and D-690 name is equal to its base, and throughput is noise. But a hang so far seen only on the bridge build is UNEXPLAINED, and the bridge cannot be excluded from the timer lateness either. Under correctness first, c–f (the same threading class, on hotter paths) should not build on an unexplained hang.
- RW-31a/b may stay on port: the full gate set is equal, and there were 0/32 hangs after the rebase.
- Turn this into GO only when all hold: (a) the hang experiment explains the rw10 hang (BUG-72 on base) and bounds rw13a in a D-row; (b) the timer lateness histogram on head matches base; (c) the 30-min soak-like run passes on head vs 7d005f20, or the OWNER waives it in a D-row.
- Then: order e → c ∥ d → f. Each review checks a lock-enabled base, cross-thread drop and no blocking libevent call under a lock. Stop at any unit with more than 3 rejects or an unexplained difference.

## 5. Hang experiment, timer lateness, soak-like run (COORD 69, D-7500)
Logs: ci-logs/C69-* on this branch. Harness target/sched/c69-hang.sh: full lib test binary, watchdog stall 300 s, then gdb `thread apply all bt` + /proc tasks + tail, kill that run only, continue. Container swc-c69-gdb (dev image + gdb), --cap-add SYS_PTRACE.
- Base choice: the pre-rebase head 3abf24d0 sits on 1ed564b9 (B60, RW-10 webseed rewrite, no BUG-72). 742688e5 has no rw10 tests at all, so 1ed564b9 is the base used.
- Runs (st = 1 thread, par = default threads), hangs / runs:

| build | bridge | BUG-72 | st | par | hung test |
|---|---|---|---|---|---|
| pre 3abf24d0 | yes | no | 1/20 | 1/20 | rw10 RequestBlocksDefersTheInlineFailureOfABadUrl (both) |
| base 1ed564b9 | no | no | 1/20 | 1/20 | same test (both) |
| head 37f5c399 | yes | yes | 3/30 | 2/30 | same test (all 5) |
| port af7eb711 | no | yes | - | 0/30 | - |

- Stacks (all 9 dumps, files C69-<build>-<mode>-run<i>-gdb.log): one and the same teardown deadlock. Test thread: `tr_sessionClose` -> session_thread.rs drop holds `is_looping_mutex_` (:522), waits 5 s, then `event_base_loopexit` + `join()` (:529) while still holding it. Session thread: after the shutdown `event_base_loop` (:667) its last `toggle_looping` (:670 -> :635) blocks on that mutex. Others: idle mock-server threads in `accept`. No mio, Bridge, timer_ev, utils_ev, FdWatch or epoll frame in any dump. Trigger: the test's parked webseeds stay alive after a failed timing assert (BUG-81), so the shutdown loop outlives the 5 s deadline. port has the same code (session_thread.rs :522/:529/:533/:635/:670); track A's diagnosis of BUG-82 agrees.
- rw10 hang: EXPLAINED. A base bug (test race BUG-81 + lock held across join, BUG-82), present without the bridge and with or without BUG-72. Correction to §1: BUG-72 is not its cause.
- rw13a hang: not seen again in 140 runs (pre 40, base 40, head 60) plus 30 on port; 100 of them on bridge builds (50 st, 50 par). Rule of three: rate on a bridge build < 3% per full-lib run at 95%. Re-reading ci-C61r-hung1.log: the last line is `rw13a_send_ut_metadata_data_and_reject_bytes ... ` with no result and no "running for over 60 seconds" warning, the form libtest prints for a test still running in serial order (INFERENCE: that test or its teardown hung; the note's "parallel, test unknown" is corrected). Unknown: no stacks, so not known whether it is the same teardown deadlock with another trigger (any SessionTest whose shutdown loop outlives 5 s hangs forever on the same lock) or something else. The BUG-82 fix (no lock across the join) would turn that class into a bounded wait.
- New finding: `TimerTest_RW31_repeatingAndSingleShotInterleave` (new in RW-31b) failed once in 30 head par runs (C69-head-par-run11-full.log, `["r"]` vs `["r","r"]`), passed in 139 other runs. Review: TEST-TIMING (INFERENCE). It needs the 40 ms repeating timer to be at least 40 ms late; the bridge re-arms a late repeating timer at now+interval exactly like libevent's persist rule, and runs due timers in deadline order. Home: widen the test's margins (or order by timestamps) on branch C61 before it integrates.
- Not product: the 4 Subprocess_SubprocessTest_SpawnAsync* tests fail in every harness run of every build (harness runs the binary bare); natpmp, bug25_unspec, rw21_dns, c30Bug12 flake in par on all builds.
- Timer lateness (C69-timer-compare.txt): TimerTest_DISABLED_restartWithDifferentInterval 200x on 7ef247e7 and 37f5c399, load = the full lib looping at 8 threads in the same container (loadavg ~11.5). Lateness of the 200 ms call, ms: base p50 -0.22 / p90 1.85 / p99 8.98 / max 77.3; head p50 -0.19 / p90 2.75 / p99 5.87 / max 84.4; >100 ms late: 0 and 0. Matches; the 379 ms event was not reproduced.
- Soak-like run (C69-soak-compare.txt): 30 min each, HEAD 37f5c399 vs BASE 7d005f20, compose project swc, own dirs, no soak-* object touched. All five criteria PASS on both: 0 crashes/hangs/restarts/panics, exit 0 no OOM, all error counters 0, RSS/fd/threads alike (threads flat 3), no new log or event kinds. No regression.
- Conditions of §4: (a) rw10 explained (base bug, not the bridge), rw13a bounded in D-7500; (b) lateness matches; (c) soak-like run passes. All three hold. Open before C61 integrates: the RW31 interleave test margin. RW-31c..f stay the OWNER's call (PD-7).
