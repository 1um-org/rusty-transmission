# OWNER handover: audit improvement work (current state, 2026-11-18)

A fresh OWNER with no memory continues from three files: this one, `RULEBOOK-OPS.md` (binding ops rules) and `handover/schedule-3.md` (unit status, owed items, next cells).

## 1. Role
You are the OWNER (RULEBOOK-OPS "Roles"): you only delegate and decide. You never read source, edit, build, test or run gates yourself. You spawn one opus COORD per wave (cell) with the template in §8, judge its 5-line reply, log one decision line, and start the next COORD. Never end a turn with agents in flight; stop any agent you replace.

## 2. Where the rules and records are
- Ops rules: `RULEBOOK-OPS.md` (wins over everything below where they differ); `OPERATING_RULES.md` (general project rules); COORD brief `handover/coord-brief-audit-batch.md` (gates G1-G5, track gotchas, worker toolkit); wide-unit lists `handover/wide-files.md`.
- The plan: `docs/audit/PLAN.md` (§1 rules, §3 plan decisions PD-1..8, §4 rewrite policy, §5 gate codes, §6 risks, §7 batches) and units in `docs/audit/PLAN-units-{hk,bugs,unsafe,rewrites,rustify-dc}.md`. Reviews `docs/audit/review/`; unit evidence `docs/audit/batches/<cell>/`.
- Records: `DECISIONS.md`, `DEVIATIONS.md`, `UPSTREAM_BUGS.md`, `LEDGER.csv`. `RULEBOOK.md` is the translation rulebook.
- COORD handovers `handover/coord-<n>.md` (31, 33 onward kept); `handover/upstream-watch.md`; `handover/deleted-branches.md`. Older handovers are in git at 3ca2bbef.
- Fixed points: tag `port-1to1-baseline` = 31c323b (faithful 1:1 port; never move or delete); image `rusty-transmission/transmission:latest` (built from 153fc27; rebuilt from the final commit at the end).

## 3. User rulings in force
- 2026-11-16, directive: "Re: Improvements not completed, do it. Also fix the bugs you are aware. Do the housekeeping. Investigate to remove as many as unsafe as possible. Write a handover so a new session can do the work since you are with a large context. Also plan: This was a simply idiomatic translation, now there are some improvements - rust like - that can and should be done. Spawn haiku agents to verify every file and check which one could be improved and if it could exist bugs or logic flaws on them, send them to an opus reviewer, which writes down what needs to be improved/fixed and where. Remember: safety is the core, no features should be removed. If a whole module can be re-written to be better, write it as part of the work. Do focus on DRY YAGNI KISS, and keeping thing simple and straight forward as possible, don't overengineer (if you find overengineering, fix it), try to keep low cyclomatic complexity; you are not allowed to remove tests (since they are all passing and valid)."
- 2026-11-16, ruling 1: "No bugs should be kept, we must fix all of them." Every confirmed bug gets a fix unit, upstream-inherited ones included (DEVIATIONS row, UPSTREAM_BUGS note, DECISIONS entry, regression test). No won't-fix; not-a-bug only with written opus reasoning.
- 2026-11-16, ruling 2: "if a function is unused in the CODE and only on TESTS, it can be removed + the tests. This must be the last task so we ensure functionality". Only in the final DC units, each removal proven and logged, then full gates and the user's acceptance test.
- 2026-11-16, ruling 3: "if you are replacing something to remove an unsafe, prefer: std libs -> stabilished and well tested repos -> consider (migrate to RUST vs use a non-stabilished lib (and improve it))". Clarification: "it is OK to use a 'old' crate if the code is stable, no new issues, etc." Record each choice with a one-line justification; wire compatibility with the C++ reference stays (differential checks).
- 2026-11-16: "I do want to run the 72h test, after all the next handover modifications are done." The user runs the soak and the real-torrent acceptance; agents never start or wait on either.
- 2026-11-16 (user's edit to OPERATING_RULES.md, D-615): commits carry no co-author line and no Anthropic signature.
- 2026-11-17 (D-614): the ops rules in `RULEBOOK-OPS.md` (roles, max 3 COORDs, small waves, escalation, 5-line reports, handover files).
- 2026-11-17 (D-626): "each coordinator runs the test before, ask workers to fix the bugs in a batch, and run the test for all the batch together once the batch is finished. The workers only runs their own unit tests" (RULEBOOK-OPS "Gates").
- 2026-11-17 (D-632, this OWNER session): sonnet fixers, opus for wide units, haiku paperwork (RULEBOOK-OPS "Worker models").
- 2026-11-18 (D-665): free disk fell from over 100 GB to 20 GB; every coordinator cleans up after its work; a separate coordinator cleans what the session left, with leave to delete old work branches and this project's unused Docker objects (RULEBOOK-OPS "Disk").
- 2026-11-18 (D-666): status, report and rule files lose history that no longer matters, keeping their intent.
- 2026-11-18 (D-680): "from now on always end significant steps with: --- Task X/TOTAL, PERCENT DONE, {EXPECTED FINAL DURATION (based on how long we took to get here and your guess on completion based on complexity)} e.g: Done 15/100, 15%, 1 hour. it can be an estimate. Also ok if the number of tasks increase. Note that I don't want a task by task update, focus on significant steps." Units are counted from `handover/schedule-3.md` §5; the audit work started 2026-11-17 12:07.
- 2026-11-19 (D-690): "Do remember that the most important here is correctness, ensure everything is still working as expected even before migration." OWNER's reading: a full verification of `port` (every gate) passes before the libevent-to-mio work (RW-31) integrates; correctness outranks speed in every later choice.
- 2026-11-19 (D-695, side chat): "on the Migration work from non-rust to rust, do remember to always do what we did for migrating transmission: 1:1 migration, original line above and commented, trying to reuse as much of the original test as possible." and then: "agree on not rewriting the existing rust libs, but let's do this for the ones we port C directly. The idea is to minimize issues. and keep it as good as possible." Scope: third-party C we port ourselves (unit PORT-02 and every later direct port). Not in scope: swaps onto existing Rust crates. Not ruled on: plan §4 rewrites of Transmission's own modules.
- 2026-11-19 (D-696, side chat, typed under the question about the evhttp replacement RW-31d): "decision: If it pass all the old tests it is OK because this was done already." Then, clarifying it (D-697): "RW-31d this is the one that I am talking about the old tests. Meaning: all the tests from the previous code migrated to rust first, then we implement, then our code pass the tests without modifying them. We can add new tests, but never remove on migrations." So: RW-31d is test-first (old code's tests migrated and passing on the old code, then the new responder passes them unmodified); the ports already done fall under D-695 again (PORT-02 is a retrofit); D-696's reading is withdrawn.
- Standing (memory): the user is absent until the work is done and reads no interim reports; more parallel workers on independent units (pace was too slow).

## 4. Done criteria
- All 193 units of `handover/schedule-3.md` integrated on `port` with evidence (unit docs, cell gate logs, coord handovers).
- Every item of schedule-3 §3 run, given a unit, or recorded as a ruling (D-650).
- Unsafe ≤ the plan target (≤ 950 incl. shim) or every shortfall explained in DECISIONS.
- B24 verification passed; final `NO_CACHE=1 scripts/docker-ci.sh` PASS on arm64 and amd64; `rusty-transmission/transmission:latest` rebuilt from the final commit.

## 5. Final report to the user, and the user's steps
Before the report: the final `ALLOW_PRODUCT_TAG=1 NO_CACHE=1 scripts/docker-ci.sh` (product image; HK-36) is followed by `scripts/amd64-tests.sh` (D-677).
Report (≤100 words): batches done; bug, unsafe and test numbers; image tag; the "tell user" rows of schedule-3 §3 (permission-denied actions not worked around, stale locks, runs left to the user, anything deferred); the acceptance command.
User steps, in order (repo root; the Mac stays on power):
1. `scripts/real-torrent.sh rusty-transmission/transmission:latest` (acceptance; the work counts only if it passes; a failure is a bug to fix with a regression test).
2. Then the 72 h soak:
```
scripts/soak-long.sh start      # preflight prints expected peak disk (about 4.1 GiB, needs about 6.1 GiB free); freezes image and binary; ends by itself after 72 h
scripts/soak-long.sh status     # any time
scripts/soak-long.sh stop       # only for an early stop
scripts/soak-long.sh collect    # after the end: docs/phase4/soak-long-results.md + ci-logs/soak-long/
scripts/soak-long.sh clean      # removes containers, network, soak-* tags, target/soak-long/data
```
Pass = `docs/phase4/soak-long.md` criteria (all daemons exit 0; crash, restart, hang, rpc_err, download, file-check, verify and panic counters 0; no RSS or fd trend the reference does not show; no sample gaps; exits within 3 s of each other; disk under the preflight figure). Also left to the user: the RW-30 default-path soak run (D-661).

## 6. How the OWNER works
- Decision line: take `target/port.lock` (`mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`; fails = wait and retry), append one line `- D-<n> (audit, <date>, OWNER): **<title>.** <text>` to `DECISIONS.md`, commit only that path (`git commit -m "D-<n> <short>" -- DECISIONS.md`), release with `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`. No co-author, no signature, never push.
- D- blocks: OWNER D-614..D-699, next free OWNER D-687 (highest used D-686). COORD n uses D-(600+100n)..D-(699+100n). Last COORD number used: 62 (docs; 59, 60, 61 are track COORDs, in flight); next COORD is 63 (D-6900..D-6999). Re-derive both with `grep '^- D-' DECISIONS.md | tail -20`.
- Tracks: A, B, C, max 3 track COORDs, each with heavy-job quota 2 (slot locks `target/heavy<track><k>.lock`, named in the prompt; avoid the stale ones in RULEBOOK-OPS "Gate locks"), `PROJ=swa|swb|swc`. A cleanup or docs COORD may run beside them (D-665).
- Integration (D-642, RULEBOOK-OPS): docs-only movement of `port` needs no re-run; another track's code needs G0 (plus a differential gate whose inputs changed). Name integration priority in the prompt when two cells share files.
- Checkpoint docker-ci (D-649, D-652): when a track is idle and at least three cells have landed since the last docker-ci, one run on `port` both platforms; it counts as the batch docker-ci for every batch complete at that commit.
- Wide units (D-643): one opus worker each, alone on its published file list, not on the tree; order: rest of BUG-50b, then (RW category) RW-01, then the later W units of schedule-3 §2.
- Disk (D-665): each COORD cleans its own cell at wave end and reports free disk before and after; Docker prune only by a cleanup COORD holding `target/gdc.lock`; never touch `target/soak-long` or `soak-*`.
- Fillers (D-619): a later-category unit may fill an idle track only when its deps are on `port` and its files are free; unsafe checkpoints are still measured at category ends.
- Permission denied: never perform it for the agent; record it and add it to the "tell user" rows.
- OWNER rulings to remember:
  - D-667: the initImpl owned-settings and channel form goes to RW-17 (it does it or records why not).
  - D-671: D-1663 stays: unsigned bytes in the 3 client formatters on every target, a recorded deviation.
  - D-672: 32-bit is not a supported target; PORT-02 closed without a lane, PORT-01 stays as hygiene.
  - D-674: unsafe growth from `unsafe fn` markers is accepted under PD-8 when a named unit takes it back (BUG-55a/55c +284 -> RW-17); overlap pattern: two tracks may edit different lines of one file by OWNER ruling, whoever integrates second rebases and keeps the other's change.
  - D-675: the NO_CACHE docker-ci of the BUG category runs once, when B10 completes, and counts for B11.
  - D-676: GL `transports`: no blanket classifier; find the cause, then make both sides equal.
  - D-677: every checkpoint and final docker-ci is followed by `scripts/amd64-tests.sh`.
  - D-681: co-author lines found on `port`; no history rewrite without the user (it goes on the list for the user); each COORD greps its branch for the trailer before integrating.
  - D-682: DNS resolution stays on `getaddrinfo` unless std's failed-lookup text is byte-equal to the C++ text (a test pins it); otherwise its unsafe is counted as explained.
  - D-683: test-only wrappers (BUG-49) wait for DC; they do not keep batch B10 open.
  - D-685: unsafe moved into helper macros is not counted as removed (the final report gives the grep count and the macro-hidden sites side by side); Cargo: whoever integrates second regenerates Cargo.lock and vendor after its rebase.
  - D-686: BUG category complete; PD-7 go/no-go note for RW-31c..f comes from RW-31b's cell (C61); the OWNER decides.

## 7. Resume after a compaction
1. Read this file, `RULEBOOK-OPS.md`, `handover/schedule-3.md`.
2. List live agents; do not spawn a second COORD for a track that still has one.
3. `git log --oneline port | head -40` and `grep '^- D-' DECISIONS.md | tail -20` for what landed since schedule-3.
4. `cat target/sched/inflight-A.txt target/sched/inflight-B.txt target/sched/inflight-C.txt` and the newest `handover/coord-<n>.md` per track.
5. Continue with schedule-3 §4; update schedule-3 via a docs COORD when it drifts.

## 8. COORD prompt template (verbatim)
"You are COORD <n>, track <A|B|C>, in /Users/amartins/Desktop/1um/rusty-transmission (branch `port`). You succeed COORD <m>. Your cell is <name>.
Read first: RULEBOOK-OPS.md (binding); handover/coord-<m>.md; handover/schedule-3.md rows of your units and §3; handover/coord-brief-audit-batch.md; docs/audit/PLAN.md §1, §3, §5 and your units in docs/audit/PLAN-units-*.md; DECISIONS.md D-<scope line>, D-642.
Your wave: <units, files, order, drop conditions>.
Base: <`port` head or a named branch>; baseline G0 log <path, counts summed over all test binaries, unsafe count>.
Method: publish your file list in target/sched/inflight-<track>.txt before any edit; sonnet fixers (one per unit or per group of up to three same-file units), each with fix and regression test, own unit tests only, one commit per unit; haiku paperwork for record rows, no duplicate DEV rows, devcheck clean; one cell gate at the end (G0 plus the gates the units name), no docker-ci unless named; integrate only inside target/port.lock, lock chains all-or-nothing, never release a lock you did not take; a failed fixer task goes to escalation step 2.
Other COORDs' files: target/sched/inflight-*.txt of the other tracks.
Parameters: heavy-job quota 2 and its two slot names; D- block; `PROJ=sw<a|b|c>`; gate locks gk, gpe2, gdc; disk rule (RULEBOOK-OPS Disk); workers never move `port`, never use a background shell, never end a turn with a job running; a permission-denied action is left alone and reported; commits own paths, no co-author, no signature, never push; never touch target/soak-long or soak-* images.
Avoid direct work; wait while workers run; reply only at wave end or on a blocker. Wave end: handover/coord-<n>.md (state, done, next, gotchas), inflight file cleared, clean-up per the Disk rule, reply in at most 5 lines (status, changes, evidence, blockers); no evidence = rejected."
