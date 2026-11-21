# COORD 91 handover (track B: cell B86 landing owed, cell B89 gated, NOT landed), 2026-11-21

State
- Nothing landed. OWNER (2026-11-21): C87 has an open finding (1 daemon test failure in 390 loop runs), so the chain C87 -> A88 -> B86 -> B89 waits; COORD 94 lands B86 and B89 and runs the next cell on top.
- Branch `B86` head f3c2ce21, worktree target/wt/B86-gate (upstream/ copy, no build dir). Gated code b43017a7, stacked on A88 landing code 0a65912d (which contains C87 code 8f34bfb3). Gate: docs/audit/batches/B86/GATE.md (D-9690). Its own landing steps: handover/coord-90.md on branch B86.
- Branch `B89` head = the commit that adds this file; worktree target/wt/B89-gate (upstream/ copy, no build dir). Gated code fdbfd68d, stacked on B86 f3c2ce21 (B89 = f3c2ce21 + UNS-06b 3 commits + RW-29 9 commits + gate record 1c022e10 + this handover). `git diff fdbfd68d B89 -- crates scripts tools vendor Cargo.toml Cargo.lock` is empty.
- B89 gate PASSED (docs/audit/batches/B89/GATE.md, D-9790): G0 ci-logs/ci-B89.log 1923/0/12 summed (B86 1903 + uns06b 4 + rw29 16), test-names missing 0; unsafe ci-logs/unsafe-B89.log 1771 (production 1187, tests 584) vs B86 1809 (1194/615); full ASan ci-logs/asan-B89-full.log rc 0, 191 groups (B86 189); GRPC equal to grpc-B86 (2944 requests, 254 differing, 29 classes); GS 52 scenarios equal to A88g (gs-A88g-summary.log at 83063808, B86 ran no GS). Loads in ci-logs/B89-load.txt.
- No heavy slot held, no Docker objects (compose -p swb empty), no other worktrees or branches of B89.

Done (D-9700..D-9799)
- UNS-06b done (D-9710): (a) `tr_web::create` Box and (b) FetchResponse without user_data were already done by UNS-06; (c) `tr_webGetResponseStr` returns `&'static CStr` (web_utils.rs; callers announcer_http.rs, rpc_server.rs, rpcimpl.rs base lines 51, 1290-1294, 1343-1347, 1439-1467, crates/utils/src/show.rs), production unsafe -7; tests/uns06b_regress.rs (4). (d) webseed task raw pointer homed to RW-19b (OWNER ruling, D-9702; Add line in PLAN-units-rewrites.md). Notes docs/audit/batches/B89/UNS-06b-notes.md.
- RW-29 done: design r2 docs/audit/batches/B89/RW-29-design.md (r1 reviewed REVISE, r2 per review), test-change list RW-29-test-changes.md, handover/wide-files.md RW-29 section; test_fixtures.rs unsafe 41 -> 13, session_test.rs 118 -> 115; `sync()` keeps libc::sync (D-9701); DEV test_fixtures.001/.007/.008 withdrawn, .016/.017 new; tests/rw29_regress.rs (16). Opus code review ACCEPT.
- OWNER rulings: tests/session_test.rs and tests/test_fixtures.rs held by B89 until it lands (RW-19b leaves them alone); COORD 92 (RW-19b wave 1, UNS-07b) is stacked on f3c2ce21 too, touches other lines of session.rs and rpcimpl.rs, lands after B89 and rebases onto it.

Next: landing (COORD 94). Run every git command below in the named directory; all checks must print nothing unless stated.
1. Wait until C87 and A88 are on `port` (OWNER says so).
2. B86 landing check (main checkout): `git diff --stat 0a65912d port -- crates scripts tools vendor Cargo.toml Cargo.lock` prints nothing.
   - If it prints nothing: follow handover/coord-90.md steps 2 and 4 on branch B86 (records-only `git rebase port` in target/wt/B86-gate, keep both sides of record conflicts; then `git diff <port> B86 -- <code paths>` must equal `git diff 0a65912d b43017a7 -- <code paths>`; under `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`: `git log port..B86 -i --grep='co-authored-by' --format=%h` empty, conflict-marker grep empty (`grep -n '^<<<<<<<\|^=======\|^>>>>>>>' DECISIONS.md DEVIATIONS.md docs/audit/*.md handover/*.md`), duplicate checks `grep -o '^- D-[0-9]*' DECISIONS.md | sort | uniq -d` and `grep -o '^DEV [^ ]*' DEVIATIONS.md | sort | uniq -d` empty, devcheck 0 findings, `git merge --ff-only B86` on `port` in the main checkout, `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`). No re-run (D-19034, D-19044).
   - If it prints anything (C87 or A88 code changed): B86 and B89 both rebase and re-gate. The OWNER names the form: B86 alone and then B89, or one combined run on the final B89 head (D-19028). Re-gate = fmt, devcheck, count-unsafe (rc 0) first, then G0 scripts/ci.sh, unsafe split, full `scripts/asan.sh test` rc 0, GRPC, GS (and GP, GL for B86), against the new base, under RULEBOOK "Gates", "Builds" and load rule D-19005; tell the OWNER before starting.
3. B89 landing check, after B86 is on `port` (main checkout): `git diff --stat b43017a7 port -- crates scripts tools vendor Cargo.toml Cargo.lock` prints nothing (port's code equals the gated B86 code that B89 stacked on). If it prints anything, B89 rebases and re-gates (OWNER told first).
4. B89 records-only rebase in target/wt/B89-gate: `git rebase port`. Only record files can conflict: DECISIONS.md, DEVIATIONS.md, docs/audit/PLAN-units-rewrites.md, docs/audit/PLAN-units-unsafe.md, handover/wide-files.md; keep both sides. Then `git diff port B89 -- crates scripts tools vendor Cargo.toml Cargo.lock` must equal `git diff b43017a7 fdbfd68d -- <same paths>` (compare the two outputs).
5. Integrate B89 under the lock, same checks as step 2 with B86 replaced by B89 (co-author grep `git log port..B89 -i --grep='co-authored-by' --format=%h`, conflict markers, duplicate D- and DEV numbers, devcheck 0), `git merge --ff-only B89`, release the lock.
6. Clean-up owed after landing, one command each:
   - `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B86-gate` (after `git status` there shows nothing but logs/upstream); `git branch -D B86` (f3c2ce21 or its rebased head).
   - `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B89-gate` (same check); `git branch -D B89`.
   - target/sched/inflight-B.txt: remove the B86 and B89 lines.
   - No Docker objects, heavy slots or other branches remain from B86 or B89.

Gotchas
- Workers keep adding Co-Authored-By lines despite the rule (three in B86): always run the co-author grep before integrating; none in B89 (checked on 1c022e10).
- Gate scripts overwrite tracked ci-logs/*-p4.log files: restore with `git checkout -- <path>`.
- GRPC needs BUILD=1 in a fresh worktree. GS base for B89 was A88's (gs-A88g-summary.log, driver ci-logs/A88g-gs-driver.sh untracked in the main checkout).
- A filtered `--lib` run fails 4 subprocess_test SpawnAsync tests because the subprocess-test binary is not built in that run; they pass in the full suite (not a finding).
- test-names.py reports 3 NOT-OK unresolved (shim strings write_tests x2, SessionTest_honorsSettings) identical in B86 against itself: ordering artefacts.
- Worker rules file for track B: target/sched/b89-worker-rules.md.

Clean-up done by COORD 91
- Free disk on /: 71Gi at start, 94Gi before this clean-up (after the gate), see below after.
- Worktrees removed: target/wt/B89-U6, target/wt/B89-RW29. Build dir target/wt/B89-gate/target deleted by the gate runner. `docker compose -p swb down -v` run (nothing left).
- Branches deleted (commits contained in B89; B89-U6 is an ancestor of B89, B89-RW29 code equal to fdbfd68d): B89-U6 38e6e45b, B89-RW29 226360f8.
- Heavy slots target/heavyB4.lock and target/heavyB5.lock released. Free disk after: 98Gi.
