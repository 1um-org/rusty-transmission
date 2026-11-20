# C77 step-2 gate record (BUG-84, HK-28): D-8391

Branch C77-S2 = port fb05e43e (C61 landed) + BUG-84 (1909088a, 08dded51, 92d8a274, 6845f81b, 627c4e71) + HK-28 (0f8ddc5d, 72aa3fe1, e305d555) + ff9aa88b (tests/mod.rs order, fmt). Code head ff9aa88b. Reviews: BUG-84 opus REJECT (test waited before drop started; Deadline line cite) -> fixed -> accepted; HK-28 opus REJECT (any-new-byte condition) -> drain on the session thread -> ACCEPT. Upstream has the same lock order (session-thread.cc:189-192, ToggleLooping :241-243, Deadline :300): UPSTREAM_BUGS row + DEV session_thread.013.
Regression test SessionThreadTest_bug84DropDoesNotDeadlockPastDeadline: fails before the fix by its bounded assertion (rc 101, ~16 s, no hang, no signal; ci-logs/C77-bug84-before.log, -r2), passes after (10/10). HK-28: 4/40 failures with the 450 ms pressure patch on the old helper (C77-hk28-before.log); new code rw13a runs=100 failed=0 under load (C77-hk28-100-r2.log), rw13b 20/20, scale 2 pass.

| gate | log (ci-logs/) | result | baseline | load start / end |
|---|---|---|---|---|
| G0 | ci-C77s2b.log | rc 0, 1556/0/12 summed, +1 test (bug84), no name missing | ci-C77r4.log 1555/0/12 | 20.23 (after wait) / 13.56 |
| unsafe | unsafe-C77s2.log | 1742 (+1: tests/bug84_regress.rs AssertSend, test-only, SAFETY note) | 1741 | - |
| full ASan | asan-C77s2b-full.log, -compare.md | rc 0, 165 groups; only new group tests::bug84_regress clean; others identical | asan-C77r4-full.log 164 | ~15 / 12.85 |
| GS | gs-C77s2-summary.log | 52/52 after one re-run; first run u7-pex-rs-receives failed at stack start (addroute.py gethostbyname, docker DNS; no test ran) | gs-C77r3 52/52 | 19.31 / 3.0 |
| rw13a closing evidence | rw13a-C77s2-100.log | serial=50 parallel=50 hangs=0 failures=0 (8 tests/run) | - | 10.16 / 8.19 |

The first G0 run (ci-C77s2.log) failed at cargo fmt: the cherry-pick resolution had put `pub mod bug84_regress;` out of order (fixed in ff9aa88b; ASan and G0 re-run on that head).
Finding with a home: swarm addroute.py DNS race at container start, now 3 times in 4 full GS runs of this cell (round 1: u7-enc-control-seeddial, u7-magnet-rs-to-ref; step 2: u7-pex-rs-receives); each passed on re-run. Home: track B swarm harness (OWNER to name the unit).
Verdict: PASS.
