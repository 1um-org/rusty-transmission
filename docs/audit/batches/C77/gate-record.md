# C77 gate record for C61 (RW-31a, RW-31b, RW-25): D-8390

Head under test: branch C61 rebased onto port 14f52d22 (round 4, D-19022); code head fba1b779, record head bb2528db, logs on top up to 4debb1d9. Port moved after that by docs/logs only (33b1549b): no re-run (D-642).
Reviews: step 1 units a37fd4a1 (sigfd_is_closed_once restored, D-8302), c3688206/76a6426e/a94bdf86 (RW31 timer test margins, DEV timer_ev.005, D-8301/D-8303), 8eb6f6d2 (HK-22 scale, D-8306): opus ACCEPT after fixes. Rebases 1-4: opus ACCEPT each (target/sched/c77-rebase*-review.md; records rebase.md..rebase4.md). Co-author grep `git log port..C61 -i --grep=co-authored-by`: empty.

## Round 4 (the gate that counts; head on port 14f52d22)
| gate | log (ci-logs/) | result | baseline | load start / end |
|---|---|---|---|---|
| G0 | ci-C77r4.log | rc 0, CI PASSED, 1555/0/12 summed; no test name missing (sigfd_is_closed_once moved daemon.rs -> daemon_posix.rs) | ci-A78f.log 1530/0/12 (+25 = C61 tests) | 9.72 / 13.88 |
| unsafe (D-685) | unsafe-C77r4.log | 1741 (production 1212, test 529) | port 1820 (1291 / 529): -79, daemon.rs -57, daemon_posix.rs -17, rpc_server.rs -2, sys_net.rs -1, timer_ev.rs -1, tr_udp.rs -1 | - |
| full ASan | asan-C77r4-full.log, asan-C77r4-compare.md | rc 0, 164 groups, per-group verdicts identical | asan-A78f-full.log rc 0, 164 groups | ~9.9-12 / 9.59 |
| GPe | difftest-peer-C77r4.log | rc 0, 8 MODE lines identical, 0 crashes | C77r3 / A73 | 70.91 / 35.82 (started after the 30-min wait, other tracks' load) |
| GRPC | rpc-diff-C77r4.log | rc 0, 2944 req, 2690 identical, 254 differing, 29 classes, table identical | C77r2 / A73 | 45.75 / 68.78 (same) |
| hang loops rw10+rw13a (18 tests/run) | hang-C77r4-rw10-rw13a.log | serial=60 parallel=30 hangs=0 failures=0 | - | 12.45 / 33.37 (after the last run) |

## Standing from earlier rounds (rebase 4 changed no C61 file beyond port + C61's hunks; only DECISIONS.md conflicted, review c77-rebase4-review.md)
- Round 3 (port 85de65ce): G0 ci-C77r3.log 1529/0/12 rc 0; ASan asan-C77r3-full.log rc 0, 158 groups = B74; GS gs-C77r3-summary.log 52/52 PASS incl. u8-queue (HK-21 closed); GPe identical; docker-ci-C77r3.log cached PASS arm64 + amd64; amd64-tests-C77r3.log 1527/0/12, 66 binaries (B74 1494/0/12, 65); hang loops hang-C77r3: 0 hangs, 1 failure (rw13a timing, below).
- Round 2 (port 781c5593): GRPC, GK (disk-compat-C77r2: 57 pairs, 41 views, differences identical to B67), GL (difftest-lib-C77r2: 580/574/6, 57 unclassified = B67), GS 51/51.
- Round 1: GM Miri (miri-C77-summary.md): 51 tests, 0 UB under Stacked and Tree Borrows; 32 timer_test+lpd_test results = C61 round 3; 4 test-failed rows are Miri environment (sys_bind -1, " (os error 2)" suffix), not UB. Not covered by Miri: every libevent callback path (27 function-pointer FFI stops: the bridge's timers and events never run under Miri, mio epoll is not reached), LpdTest_HelloWorld (fcntl 0x25), UDP send/recv/setsockopt tests (7), the daemon crate (stops at curl_global_init: sigfd not covered). Bridge files unchanged since then except one comment line (DEV anchor, 6b289564).

## Findings, all with homes
- RW31 interleave test 1/30 under load (C69) and RW31_timerSetFromInsideCallback 1/600: test timing; margins from C69-timer-compare.txt, scaled with TR_TEST_DEADLINE_SCALE (D-8301, D-8303, D-8306). Side finding DEV timer_ev.005 (in-callback timers armed from now, not the cached loop time).
- Old timer tests over their 150 ms bound under 4x load on base and C61 alike (D-8304): home HK-22.
- rw13a_send_ut_metadata_data_and_reject_bytes failed 1/90 in round 3 (not a hang): test timing, port 1/160 vs head 0/160 in the discriminating experiment, pulse p50 500.3 vs 500.2 ms (C77-rw13a-experiment.log; OWNER verdict A, D-19019): home HK-28 (step 2 of C77).
- GS round 1: 2 addroute.py name-resolution failures at container start (u7-enc-control-seeddial, u7-magnet-rs-to-ref), passed on re-run; not seen in rounds 2 and 3 (103 scenario runs). Infra race in the swarm harness; home: track B harness (to be named by the OWNER).
- sigfd_is_closed_once had lost its cleanup-then-Drop double-close check in RW-25: restored (D-8302).

Verdict: PASS. C61 integrates.
