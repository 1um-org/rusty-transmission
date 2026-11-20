# COORD 74 handover (track B, cell B74), 2026-11-20 — INTERIM (run ended before the gate)

State
- Branch B74 in target/wt/B74-A: port af7eb711 + HK-19 (1bf2830a b89f3987 5bc917d1 b3bf8118 bbcc4700 9c1e64f2 50620b08; ids differ after cherry-pick) + HK-22 (a75b1fc5 ed99db22) + HK-24 (5dfbe2b1) + HK-23 (159a92fa fcf185df 0069db64) + demo logs a39426c8 + records dfca873e (D-8001..D-8006, PLAN-units-hk HK-19, HK-21..24). Head before rebase 50620b08+dfca873e.
- Worker B74-R (may still be running): rebase B74 onto port c561de1e, cherry-pick HK-21 ba0a2cd4 + HK-21b 5b35fab3 (branch B74-C), then in target/wt/B74-C (detached at new B74 head) 10 x u8-queue + 3 x u8-queue-verify-race at 1-min load < 20; table to target/sched/b74/hk21-lowload.md. Check its result, `git -C target/wt/B74-A log --oneline port..B74`, and whether heavyB5.lock / swb containers are still held by it.
- Coord log with every decision: target/sched/b74/coord-log.md. Reviews and notes: target/sched/b74/*.md. Toolkit: target/sched/b74/toolkit.md (D-19004 rule added).

Done (all units reviewed by opus, accepted)
- Stream 0: NO_CACHE docker-ci on b6458e0c PASS both arch (131/68/0 = V66); amd64-tests 1486/0/12 (2 qemu skips). Logs ci-logs/docker-ci-B74.log, docker-build/smoke-B74-<arch>.log, amd64-tests-B74.log (main checkout, uncommitted at hand-back unless committed below).
- HK-19: classifier by first project frame FILE:LINE; escalation step 2 used after 2 rejected name-based attempts; 6 reviews; container demos (test leak -> harness-test rc 0; prod leak -> rust-project UNALLOWED rc 123; ip_cache row matches). Dead allow row BUG-75c removed. Non-lib group drops lib exe (1292 tests covered).
- HK-22: TR_TEST_DEADLINE_SCALE (asan.sh exports 5) on wait-for deadlines only; quark group timeout min(3x,1500). OPEN: timer_test V66 failure is a timing assertion (unchanged, C61 file); pkg:difftest rc 101 unknown.
- HK-23: crash inputs saved + copied to ci-logs/difftest-peer-crashes; TEARDOWN/BETWEEN crashes recorded; Rust ones fail the gate; GPe summary = B72.
- HK-24: getter signals first poll before toggler; 30/30.
- HK-21 (+21b): one-at-a-time adds behind verification wait; monitor single snapshot; additive u8-queue-verify-race. Diagnosis (target/sched/b74/BUG-83-diagnosis.md): NO product bug, verification order smallest-size-then-hash in both daemons, the ref flips too; so no BUG number was used. OWNER D-19005 evidence (b) = B74-R's low-load runs (pending).

Next
1. Finish B74-R evidence; write D-8007 (HK-21, with diagnosis and low-load table).
2. Gate on final B74 head, start each at 1-min load < 20 (D-19005): G0 (base ci-B72.log 1488/0/12, unsafe 1849; port added A73 tests: compare with A73's G0 log), full `scripts/asan.sh test` rc 0, GS full list incl. u8-queue-verify-race, GPe; load at start/end in the gate record.
3. Co-author check, integrate under target/port.lock, clean-up.

Gotchas / for the OWNER
- Stream 0 worker launched runs with nohup (allowed by RULEBOOK "Waiting", against the brief).
- Host SIGSEGV crash reports came from the HK-23 fake drivers (D-19004); stopped.
- Self-made load reached 139 and 104 in two workers despite a cap; later tasks forbid self-made load.
- Lows open: HK-24 recv without timeout; HK-23 retry overwrite (:133), Rust mid-record crash rc 0; HK-21b first snapshot not in max_dl; HK-19 --inlining=false, no source manifest.

Clean-up still owed (nothing deleted yet except target/wt/B74-dci worktree and B74-B/target)
- Worktrees: target/wt/B74-A, B74-B, B74-C (upstream clone + release build), B74-D, B74-A19r. Branches: B74-A, B74-B, B74-C, B74-D, B74-A19r, B74. Heavy locks: check heavyB4/heavyB5 are released. Docker: project swb.
- Free disk at start 108 GiB.
