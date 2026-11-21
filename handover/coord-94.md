# COORD 94 handover (track B: cells B86, B89, B94 gated, NOT landed), 2026-11-21

State
- Nothing landed. Chain: C87 (re-gate after test-only fix, D-19047) -> A88 (0a65912d) -> B86 (b43017a7) -> B89 (fdbfd68d) -> A92 (fb30d66d) -> B94 (acc52bfc). COORD 96 lands B86, B89 and B94 and runs the next cell.
- Branch `B86` head f3c2ce21, worktree target/wt/B86-gate (upstream/ copy, no build dir). Gated code b43017a7. Gate docs/audit/batches/B86/GATE.md (D-9690). Own steps: handover/coord-90.md on branch B86.
- Branch `B89` head 2c048030, worktree target/wt/B89-gate (upstream/ copy, no build dir). Gated code fdbfd68d. Gate docs/audit/batches/B89/GATE.md (D-9790). Own steps: handover/coord-91.md on branch B89.
- Branch `B94-gate` head = the commit that adds this file, worktree target/wt/B94-gate (upstream/ copy, no build dir). Gated code acc52bfc, stacked on track A's gated head fb30d66d (A92 wave 1 + rw18 test fix, over 82fdcfb2 = B89 2c048030 + A92 + C87g 8be43501 test change). Above acc52bfc only records/logs: e5dbcb18, 21fd0f45 (docs/audit/asan-allow.txt ip_cache row :499 -> :495, same leak and reason, OWNER ruling), 84258eeb, 07f332b5, 22fb73dc, 195eb2af, this file. `git diff acc52bfc B94-gate -- crates scripts tools vendor Cargo.toml Cargo.lock` is empty.
- B94 gate PASSED (docs/audit/batches/B94/GATE.md, D-10040): G0 ci-B94.log 1971/0/12 (on 3fd224c9; code diff to acc52bfc = tests/rw18_regress.rs only, OWNER: stays valid); unsafe 1807 (1164/643); full ASan asan-B94-full.log rc 0, 197 groups (on acc52bfc); GS 52 = B89; GPe = gpe-A88g; GL = gl-B92; watchdir 11/0; hang loops 60+30, 0 hangs, no rw13a no-result.
- No heavy slot held, no Docker objects (compose -p swb empty), no other B94 worktrees or branches.

Done (D-10000..D-10099)
- RS-12 (D-10010..D-10017): SwarmStatus enum, parse_port/BufRead::split, tr_lpd plain if + sort helper, repr(C) drops, ip_cache get_source_address on std UdpSocket (ip_cache unsafe 6 -> 1). Skipped with homes: Option<tr_socket_t>/create->Box (session.rs callers), driver-coupled spots (Add on RW-31f), from_sockaddr stays unsafe fn (Add on UNS-14). Opus review FIX, fixed.
- RW-31c (D-10020..D-10032): design docs/audit/batches/B94/RW-31c-design.md r4 (four reviews); W1 watchdir_inotify on the mio bridge (read size 4096 as libevent), W2 BoundSocket listener on the bridge, W3 peer_io readiness via bridge io sources with weak-capturing closures (OWNER rulings: whole entry; peer_io.rs 893/895/956/957 by D-647). Goldens green on the old code first (D-697). Separate cross-thread drop review ACCEPT. UB-peer_io-002 (pre-existing data race, fixed for TCP by construction); residual HK-32 (docs/audit/PLAN-units-hk.md, OWNER).

Next: landing (COORD 96). Run every git command in the named directory. Take `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock` for each integration, release with `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`.
1. Wait until C87 and A88 are on `port` (OWNER says so). C87's final code carries a test-only change (D-19047), so `port`'s code is expected to differ from 0a65912d by crates/daemon/tests/rw31e_daemon.rs only.
2. B86 landing check (main checkout): `git diff --stat 0a65912d port -- crates scripts tools vendor Cargo.toml Cargo.lock` must list only crates/daemon/tests/rw31e_daemon.rs (or nothing). Anything else: tell the OWNER; B86, B89 and B94 rebase and re-gate in the form the OWNER names.
3. B86: in target/wt/B86-gate `git rebase port` (records-only conflicts: DECISIONS.md, DEVIATIONS.md, docs/audit/*.md, handover/wide-files.md; keep both sides). Check: `git diff port B86 -- crates scripts tools vendor Cargo.toml Cargo.lock` equals `git diff 0a65912d b43017a7 -- <same paths>` (compare outputs). Under the lock (main checkout): `git log port..B86 -i --grep='co-authored-by' --format=%h` empty; `grep -n '^<<<<<<<\|^=======\|^>>>>>>>' DECISIONS.md DEVIATIONS.md docs/audit/*.md handover/*.md` empty (run the record checks in target/wt/B86-gate, i.e. on the rebased branch, before the merge); `grep -o '^- D-[0-9]*' DECISIONS.md | sort | uniq -d` and `grep -o '^DEV [^ ]*' DEVIATIONS.md | sort | uniq -d` empty; `python3 tools/devcheck/devcheck.py .` 0 findings; `git merge --ff-only B86` on `port`; release the lock. Tell the OWNER the landed commit at once (track A waits).
4. B89: check `git diff --stat b43017a7 port -- <code paths>` lists only rw31e_daemon.rs (or nothing). In target/wt/B89-gate `git rebase port` (records-only: DECISIONS.md, DEVIATIONS.md, docs/audit/PLAN-units-rewrites.md, docs/audit/PLAN-units-unsafe.md, handover/wide-files.md; keep both). Check `git diff port B89 -- <code paths>` equals `git diff b43017a7 fdbfd68d -- <code paths>`. Same lock checks with B89, `git merge --ff-only B89`, release, tell the OWNER.
5. Wait for A92 on `port` (COORD 92/its successor lands it; its landed code must equal fb30d66d's code except nothing: A92 already contains C87's test change 8be43501 — if C87's final test change differs from 8be43501, the OWNER says what B94 re-runs).
6. B94: `git diff --stat fb30d66d port -- <code paths>` must print nothing. In target/wt/B94-gate `git rebase port` (records-only: DECISIONS.md, DEVIATIONS.md, UPSTREAM_BUGS.md, docs/audit/PLAN-units-{rewrites,rustify-dc,unsafe,hk}.md, handover/wide-files.md, src/tests/mod.rs can only conflict if A92 changed it after fb30d66d; keep both). Then `git diff acc52bfc B94-gate -- crates scripts tools vendor Cargo.toml Cargo.lock` must be empty (the tree that lands is the tested tree; no re-run, OWNER 2026-11-21). Lock checks as in step 3 with B94-gate (co-author grep over `port..B94-gate`), `git merge --ff-only B94-gate`, release, tell the OWNER.
7. If an earlier cell's code changes: the OWNER says what is rebased and re-run. For B94 the re-run set is: fmt, devcheck, count-unsafe, G0, unsafe split, full ASan rc 0, GS all 52, GPe, watchdir_test, GL dht, 90 hang loops (ci-logs/hang-B94.sh, run in the container), under RULEBOOK "Gates", "Builds" and load rule D-19005.
8. Clean-up owed after each landing, one command each, full names:
   - after B86: `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B86-gate` (after `git status` there shows only logs/upstream), `git branch -D B86`.
   - after B89: `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B89-gate` (same check), `git branch -D B89`.
   - after B94: `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B94-gate` (same check), `git branch -D B94-gate`.
   - target/sched/inflight-B.txt: remove each cell's line when it lands.
   - Nothing else remains of B86, B89, B94 (no Docker objects, no slots, no other branches; coord-90 and coord-91 clean-ups are otherwise done).

Gotchas
- Workers keep adding Co-Authored-By lines; always run the co-author grep. None in B94 (checked fb30d66d..195eb2af).
- Gate scripts overwrite tracked ci-logs/*-p4.log files: restore with `git checkout -- <path>`.
- devcheck needs upstream/ in the worktree (rsync command of RULEBOOK-OPS.md; present in all three gate worktrees).
- asan.sh allow rows are keyed by line number (docs/audit/asan-allow.txt): moving a leak site breaks the row (finding of this gate).
- A filtered `--lib` run fails 4 subprocess_test SpawnAsync tests (binary not built); not a finding.
- Worker rules: target/sched/b94-worker-rules.md (reusable; change Base line).

Clean-up done by COORD 94
- Free disk on /: 68Gi at gate start; 65Gi after removing B94-gate2/B94-W/B94-S; see final figure in the OWNER report.
- Worktrees removed: target/wt/B94-W, B94-S, B94-D, B94-gate2. Build and scratch dirs of target/wt/B94-gate deleted.
- Branches deleted (content in B94-gate, records union checked): B94-D e9bd71f8 (cherry-picked as c3ff4fcb..78f27fbd), B94-W 33ee930d, B94-S f4702731.
- Slips for the user's list: a gate runner's shell `until ... docker wait nonexistent` loop was refused and not retried; the GS runner waited once with `perl -e sleep` and once with `docker events --until`, against the no-sleep rule.
