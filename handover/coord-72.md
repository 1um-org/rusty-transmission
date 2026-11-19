# COORD 72 handover (track B, cell B72), 2026-11-19

State: cells B65, B67, B72 are integrated on port (code e7cc14d5, gate logs 4fc244d4, record cba706d1). G0 1488/0/12 (D-7890). Nothing held; target/sched/inflight-B.txt says so.

Done
- Phase 1: rebased B67 (37 commits, includes B65) onto 9d7b3646; 1 conflict, in a record file.
- HK-20e: restored 2625 `//|` lines; only tests/peer_mgr_wishlist_test.rs had lost them (D-7801).
- HK-20a: DEV rows global.002/.003, anchored by tag comments in shim/mod.rs. A first fix that WITHDREW the rows was rejected (D-7802).
- HK-20b: fileTruncate closed-descriptor check on fd i32::MAX (D-7803). HK-20d: decision row for the stricter bitwiseAnd assert (D-7804).
- Phase 2: rebased onto 9b0f6cc0 (A63); conflicts only in record files.
- RS-16 bug found by the full ASan run: `$tgt` was not exported in scripts/asan.sh, so 15 pkg:* groups failed the doc-test step (D-7805). B67 had never run full ASan. Fixed in e7cc14d5.
- G0 found that the bug15a polling test is flaky under load -> HK-24 (open).

Next
- HK-24 (bug15a polling test under load).
- Rest items of B65 and B67: `git show 84896813:handover/coord-65.md` (branch B65 deleted; the commit is still in the object store until gc, so read it soon or use target/sched/b65 notes) and handover/coord-67.md on port.
- docker-ci was NOT run for this cell (not a differential gate); run it at the next checkpoint.

Gotchas
- Docker images rusty-transmission/transmission:arm64 and :amd64 come from B67's docker-ci; left for the OWNER to decide.
- The main checkout's target/linux-asan may hold partial output from a B67 slip.
- Worktrees holding the upstream submodule refuse plain `git worktree remove` (needs --force after a status check; git status there can fail with "not a git repository: upstream/../.git/modules/upstream").
- Briefs and reviews stay in target/sched/b65*, b67, b72.

Clean-up (free disk 88 GiB before, 112 GiB after)
- Worktrees removed (12): target/wt/B65, B65-AN, B65-VM, B65-NW, B65-gate, B67, B67-SH, B67-TS, B67-UT, B72-E, B72-F, B72-P. Plain dirs deleted: target/wt/B67-gate, target/wt/B72-gate, target/b65-gate-SYNCED.
- Branches deleted (name id): B65 84896813, B65-AN b81f0da5, B65-VM 56c6c35a, B65-NW 5232fb12, B67 bcab6863, B67-UT e5702cfe, B67-SH 33a26a51, B67-TS 40851d58, B72 0644d932, B72-p1 6e120834, B72f 8097d8ac, B72g e7cc14d5 (ancestor of port), B72-E 33a44874, B72-F 37703748, B72-P 4960c3f0.
- Docker: project swb down -v (nothing to remove), no swb containers left.
