# COORD 122 handover (track B, cell B118 = DC-01..DC-05), 2026-11-25

## State
- `port` = the commit carrying this file. It sits above cf0d1fcb6 (P122 docker-ci logs, fast-forwarded) and D-19087.
- B118 (worktree target/wt/A98-S9) head 81e5332b4 = rebased head 85b5f6d4e + one docs/logs commit. It is based on eadd92429; `port` has moved since then only by docs, logs and handover commits (track C's evidence and handover, P122 logs, D-19087, this file). Its code = baf3b6b98 plus `port`'s announcer_udp_test.rs, bug86_regress.rs and scripts/test-names.py (HK-55, HK-57, HK-58), each equal to `port`'s.
- Gates on the rebased head (logs ci-logs/B122-*, committed on B118): fmt, clippy and check rc 0 (dev container); natively announcer_udp_test 17/0 and bug86_regress 20/0; ASan groups of both rc 0. Unsafe 2554 = 1440 + 1114, SAFETY 2599 (+2 tests: bug86_regress.rs:117 and :429, HK-58 statics). docs/audit/unsafe-final.md and docs/audit/batches/B119/GATE-B119.md are updated. All other B119 gates stand by the diff stat.
- The only gate still open is GPe, held for the user (D-19075).
- Product image built from `port` 0df6f1b11 (branch P122, docker-ci NO_CACHE PASS on both platforms, real-torrent smoke PASS, label = 0df6f1b11): :latest and :arm64 fd887c56a3b1, :amd64 4395a1d8e1d0.

## Steps left once the user approves GPe
1. `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/gpe2.lock` and `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/heavyB5.lock`, each as its own command. Then `uptime` (load must be below 20).
2. In target/wt/A98-S9 on B118, as one plain foreground command: `scripts/difftest-peer.sh > ci-logs/GPe-B119.log 2>&1; echo $? > ci-logs/GPe-B119.log.rc`. Then `uptime` again and rmdir both locks.
3. Expected: rc 0 and the same pass, fail and known-deviation set as the base GPe record (the last GPe on `port`, as cited in GATE-B119.md and its baseline row). Any new difference is a finding.
4. Record the GPe row in GATE-B119.md and commit the logs by name on B118. Restore p4/p5 logs the script overwrote, one explicit path each.
5. Rebase: `git rebase --onto port eadd92429` (B118 checked out). For record-file append conflicts, keep both sides. Checks:
   - the code diff (crates, scripts, tools, vendor, Cargo.toml, Cargo.lock) against 81e5332b4 is empty;
   - `git log port..B118 -i --grep=co-authored-by` prints nothing;
   - no conflict markers and no duplicate D-number;
   - `port` is an ancestor.
6. Under target/port.lock, in the main checkout: `git merge --ff-only B118`. Leave tools/dc01/dc01.py untouched.
7. Mark DC-01..DC-05 done in their unit files and in target/sched/a106-tally.txt, and bring handover/coord-118.md and coord-119.md onto `port` (they are on B118). Docs only.
8. Rebuild the product image from the new `port`: branch at `port` in A98-S9, `NO_CACHE=1 scripts/docker-ci.sh > ci-logs/docker-ci-<name>.log 2>&1; echo $? > ci-logs/docker-ci-<name>.log.rc` under gdc.lock and heavyB5. Then commit the logs by name, fast-forward `port`, and run scripts/amd64-tests.sh (D-677).
9. Wave end (coord-119 list): delete branches B116, B118-P, B119-mbase, B119-hk56-force, P122 (P122 is on `port` at cf0d1fcb6) and, once landed, B118; remove worktree target/wt/B118-P. target/wt/B119-base and target/heavyB4.lock only on the OWNER's or user's word (D-19084). target/wt/A98-S9 holds the only upstream/ copy and a large target/ directory.

## Refusals
None in COORD 122's wave. Earlier ones are in handover/coord-119.md.

## Slips
- Job 2: the first worker ran clippy, check and the native modules on the macOS host. They failed on Linux-only libc symbols; the runs were redone in the dev container (scripts/dev.sh) and the host logs were overwritten.
- scripts/asan.sh overwrote the tracked ci-logs/asan-p4.log; it was restored by its path.
- The first P122 worker stopped because `port` had moved by docs-only commits; it was re-run with the head read at the start.
- After the rebase, the DECISIONS.md duplicate check covered only line-leading D-numbers.
