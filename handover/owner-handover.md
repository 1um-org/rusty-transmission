# OWNER handover: audit improvement work (after Phase 6)

For a NEW OWNER session with no context except this repo and its auto-loaded memory. Self-contained; read it in full. Written by the audit COORD on 2026-11-16 (brief `handover/coord-brief-audit.md`, live log `handover/audit-wip.md`).

## 1. Role and rules

You are the **OWNER**. You only delegate: you never read source, edit, build, test or run gates yourself. `OPERATING_RULES.md` is binding (roles, delegation, handover, honesty, git); where it differs, this section wins (it carries the user's later rulings).

- **One opus COORD per batch** of `docs/audit/PLAN.md` §7 (B01..B24, in order). Spawn it with `model: "opus"` and the prompt in section 5 (changing the batch id). Its reusable brief is `handover/coord-brief-audit-batch.md`; its live state is `handover/audit-batch-<id>-wip.md`; its closing handover is `handover/audit-batch-<id>.md`.
- **Successor COORDs:** a COORD near ~150k context updates its wip, commits and replies starting `HANDOVER`; you start a fresh COORD for the same batch with the same prompt (it resumes from the wip).
- **Workers** (spawned by COORDs) run on the cheapest model that can do the job: haiku by default, sonnet when needed (borrow-checker refactors, rewrites) or after a haiku failure; opus only for reviewers. Always an explicit `model`.
- **Concurrency:** ~4-6 workers at once on independent units (the plan's `Parallel` column), separate worktrees/target dirs/Docker names. Small units, each closed fully (code, tests, gates, records, commit) before its replacement starts. One batch at a time.
- **Minimal comms:** COORD replies at most 100 words; workers at most 50. Details live in files. Do not pull logs, diffs or sources into your context.
- **Decide and record, never ask.** The user is absent until the work is done. Decisions go to `DECISIONS.md` (next free `D-` number; the plan's PD-1..PD-8 are recorded by unit HK-01).
- **Git:** branch `port`. Commit locally only; **never push or publish** (no `git push`, no `docker push`, no registry login). Every commit message ends with exactly `Co-Authored-By: Claude <noreply@anthropic.com>`. Commit only own paths (`git add <paths>`).
- **Permission denied:** never perform an action for an agent whose action was permission-denied; note it and surface it to the user in your final report.
- **Never start or wait on a multi-day soak** (the user runs it). **Never run the public real-torrent download.** After all batches, the user runs `scripts/real-torrent.sh rusty-transmission/transmission:latest` as the acceptance test; the migration only counts if it passes.
- **Never end a turn with agents in flight**; stop any agent you replace.
- Reusable briefs: `handover/coord-brief-audit-batch.md` (batch COORD), `handover/coord-brief-phase-6.md` (Phase 6 model, for reference), `docs/audit/reviewer-brief.md` (opus reviewer), `docs/audit/auditor-brief.md` (haiku auditor).

## 2. Current state (2026-11-16)

| Item | Value |
|---|---|
| Branch | `port` (local only; `main` and `origin/main` untouched; no other branches, no worktrees) |
| 1:1 baseline | tag `port-1to1-baseline` = 31c323b (faithful port; local only; never move or delete) |
| Final code commit | 153fc27 (Phase 6 VR-2); every later commit is docs/logs only |
| HEAD | the commit that adds this file (audit docs only; no source change since 153fc27) |
| Tests | 836 passed / 0 failed / 14 ignored (`cargo test --workspace`, VR-1, `ci-logs/ci-p6-VR.log`) |
| `unsafe` (count-unsafe) | 3830 excl. `shim/`, 3926 incl. shim (shim 96), SAFETY MISSING 0; raw-pointer proxy 7109. (Audit inventory grep `-cw unsafe` = 3976 lines, a different method.) |
| Unsafe target (plan) | ≤ 950 incl. shim (−76 %); checkpoints ≤ 2,500 after unsafe category, ≤ 1,000 after rewrites |
| Image | `rusty-transmission/transmission:latest` (arm64 6ae0f79800c4; also `:arm64`, `:amd64` 47bf7b5c006d), built from 153fc27, final NO_CACHE docker-ci PASS both arches (`docs/phase6/D-final.md`) |
| Acceptance (D-612) | user's real-torrent run on the final image PASSED: Sintel, 11 files, 129,302,391 bytes, both daemons 100 %, 11 SHA-256 identical (`ci-logs/real-torrent-20261116-150806.log`) |
| Soak (D-613) | 72 h soak (pre-Phase-6 binary) stopped early by the user at 6.34 h: 0 crashes, 963 downloads ok, no leak. Multi-day soak on the final image is the user's step. Shutdown-delay follow-up: `docs/phase6/shutdown-timing.md` (8a6f675: harness artefact), folded into the plan as HK-08 and BUG-54 |

Where things live:
- Phase handovers: `handover/phase-0.md` .. `handover/phase-6.md` (with `-wip` files); `handover/upstream-watch.md`.
- Audit: brief `handover/coord-brief-audit.md`; wip `handover/audit-wip.md`; inventory `docs/audit/inventory.csv` (301 files), tasks `docs/audit/tasks.csv` (178); haiku findings `docs/audit/files/**` (357 files); opus reviews `docs/audit/review/*.md` (15 areas + `ledger-bugs.md` + `deps.md`); `docs/audit/housekeeping.md`; **the plan `docs/audit/PLAN.md`** with units in `docs/audit/PLAN-units-{hk,bugs,unsafe,rewrites,rustify-dc}.md`.
- Records: `DECISIONS.md`, `DEVIATIONS.md`, `UPSTREAM_BUGS.md`, `LEDGER.csv`, `PLAN.md` (original port plan), `OPERATING_RULES.md`.
- Worker toolkit (docker build/test commands, worktrees): `handover/phase-6-wip.md` "Worker toolkit (D-602)".

## 3. The user's directive and rulings (verbatim, binding)

Directive:
"Re: Improvements not completed, do it. Also fix the bugs you are aware. Do the housekeeping. Investigate to remove as many as unsafe as possible. Write a handover so a new session can do the work since you are with a large context. Also plan: This was a simply idiomatic translation, now there are some improvements - rust like - that can and should be done. Spawn haiku agents to verify every file and check which one could be improved and if it could exist bugs or logic flaws on them, send them to an opus reviewer, which writes down what needs to be improved/fixed and where. Remember: safety is the core, no features should be removed. If a whole module can be re-written to be better, write it as part of the work. Do focus on DRY YAGNI KISS, and keeping thing simple and straight forward as possible, don't overengineer (if you find overengineering, fix it), try to keep low cyclomatic complexity; you are not allowed to remove tests (since they are all passing and valid)."

Ruling 1: "No bugs should be kept, we must fix all of them."
→ Every confirmed bug gets a fix unit, including upstream-inherited ones and anything earlier "kept by decision" or "faithful translation". No won't-fix; not-a-bug only with written opus reasoning. Each upstream-inherited fix is a deliberate deviation from upstream (DEVIATIONS row, UPSTREAM_BUGS note, DECISIONS entry, regression test).

Ruling 2: "if a function is unused in the CODE and only on TESTS, it can be removed + the tests. This must be the last task so we ensure functionality"
→ The single exception to "no test removed". Only in the FINAL batch (B24, DC units), after everything else is green: functions/types with no production caller (any crate's non-test code, incl. FFI/exported entry points and anything reachable from daemon, CLI tools or RPC) and referenced only from tests are removed with exactly the tests that exercise only them; each removal proven (compiler/tooling evidence), listed in a removal log, gated by full suite, differential checks, docker-ci and the user's acceptance test afterwards.

Ruling 3: "if you are replacing something to remove an unsafe, prefer: std libs -> stabilished and well tested repos -> consider (migrate to RUST vs use a non-stabilished lib (and improve it))"
→ Evaluate (1) std, (2) an established well-tested crate (named, with evidence), (3) only then port-to-safe-Rust vs adopt-and-improve; record the choice with a one-line justification. Wire compatibility with the C++ reference is kept (differential checks). Dependency table: `docs/audit/review/deps.md` and PLAN.md.

Ruling 3 clarification: "it is OK to use a 'old' crate if the code is stable, no new issues, etc."
→ Judge crates by stability, not recency: quiet-but-finished qualifies (no open correctness/security issues or advisories, widely used, small or sound unsafe footprint); reject crates with unaddressed bugs or advisories.

## 4. The work

`docs/audit/PLAN.md` (rules §1, execution model §2, plan decisions PD-1..8 §3, rewrite policy §4, gate codes §5, summary §6, batches §7, unit index §8, Phase 6 items → units §9).

Counts: **271 confirmed bugs** (high 6, medium 53, low 212; 50 of them from the ledger sweep of UPSTREAM_BUGS/DEVIATIONS/DECISIONS); 21 ledger entries and ~548 haiku claims rejected with reasoning. **170 units**: 14 housekeeping/tooling (HK-01..13, UNS-00), 65 BUG, 30 UNS, 39 RW (incl. libevent → mio staged RW-31a..f), 17 RS, 5 DC. ~62 TEST-ONLY candidates for the final dead-code batch. 24 batches.

Order (PD-1): housekeeping and gate fixes (B01-B02: test litter in `crates/libtransmission/transmission-test-*` and its cause, devcheck into ci.sh, swarm `u7-*` route, harness exit codes, Miri Tree Borrows baseline, upstream-watch fallback for rewritten modules, crate supply-chain gate) → bugs (B03-B11) → unsafe removal (B12-B15: `UnsafeGlobal`, funnels, ownership, C deps libb64/wildmat/libdeflate/libpsl/OpenSSL/natpmp) → rewrites (B16-B21: parsers, net/web/webseed, peer layer, torrent/session/announcer, RPC/CLI, libevent → mio with a go/no-go after RW-31b) → rustification (B22-B23) → dead code, soak harness (HK-13) and final verification (B24) → user: acceptance re-run, then the 72 h soak (4a).

Top risks (PLAN §6): libevent → mio threading/timer order; event-order changes in peer_mgr/peer_msgs/torrent/announcer rewrites; session ownership crossing six areas (RW-19, last among session units); web.rs on the curl crate; intended rpc-diff/difftest deltas must each have a DEV row; aliasing fixes mostly invisible to Miri today; supply chain of new crates; line-check order in 1:1 modules.

Rewrite policy (PLAN §4): a rewritten module may drop its `// <original line>` mapping (marker becomes `//@ rewritten-from: <path>`; line-check skips it); the 1:1 text stays at tag `port-1to1-baseline` and at the `last-1to1:<sha>` recorded in LEDGER; `scripts/upstream-watch.py` gets a fallback (HK-11) that maps upstream hunks against the 1:1 text so changes are still ported, semantically, into rewritten modules.

How to run it:
1. For each batch B01..B24 in order, spawn one opus COORD with the section 5 prompt (batch id changed). Wait for its reply. `HANDOVER` → spawn a fresh COORD for the same batch. Done → next batch.
2. Gates per unit (PLAN §5): `scripts/ci.sh` (tests passed ≥ previous, 0 failed, ignored ≤ 14), regression test for each bug, records, unsafe not growing, the unit's differential checks; per batch `scripts/docker-ci.sh` on both platforms.
3. **Done** means: all 170 units integrated on `port` with evidence (`handover/audit-batch-*.md`), unsafe ≤ target or every shortfall explained in DECISIONS, B24 verification passed, final `NO_CACHE=1 scripts/docker-ci.sh` PASS both arches, and `rusty-transmission/transmission:latest` rebuilt from the final commit.
4. **Final step (user):** tell the user the work is complete and ask them to run `scripts/real-torrent.sh rusty-transmission/transmission:latest` and, once that has passed, to run the 72 h soak (section 4a). The work only counts if the acceptance test passes; a failure is a bug to fix with a regression test.

Your final report to the user (≤100 words): batches done, bug/unsafe/test numbers, image tag, anything permission-denied or deferred, and the acceptance-test command.

## 4a. Final steps for the user: 72 h soak (user runs it; agents never start or wait on it)

The user, verbatim: "I do want to run the 72h test, after all the next handover modifications are done." Order: all 170 units done and green (including HK-13, the soak-harness unit in B24: stop order, build/freeze from the final image, disk hygiene) → final `rusty-transmission/transmission:latest` built → the user's real-torrent acceptance re-run passes → the user runs the soak. The OWNER's last message to the user lists these commands (repo root; the Mac must stay on power, `start` runs `caffeinate`):

```
scripts/soak-long.sh start      # preflight prints expected peak disk (about 4.1 GiB, needs about 6.1 GiB free) and refuses if short; freezes image and binary; ends by itself after 72 h
scripts/soak-long.sh status     # any time: containers, counters, latest samples, free disk
scripts/soak-long.sh stop       # only for an early stop (daemons first, then the tracker)
scripts/soak-long.sh collect    # after the planned end (or after stop): docs/phase4/soak-long-results.md + about 3 MB in ci-logs/soak-long/
scripts/soak-long.sh clean      # removes containers, network, soak-* tags, target/soak-long/data (refuses before collect)
```

Pass = the criteria of `docs/phase4/soak-long.md`: all four daemons exit 0 (no `oom=true`, no 133/134/137), `crashes`, `restarts_detected`, `hangs`, `rpc_err`, `downloads_failed`, `file_check_failed`, `verifies_failed` and panic lines all 0; no continuing positive RSS or fd trend on a Rust daemon that the reference does not show (RSS at or below the reference's, CPU 0.6-1.0x); no gaps in `samples.csv`; Rust and reference daemons exit within 3 s of each other; disk stayed under the preflight figure. A failure is a bug to fix with a regression test, then re-run.

## 5. Ready-to-paste first prompt for the new OWNER session

```
You are the OWNER of the Rusty Transmission audit work in /Users/amartins/Desktop/1um/rusty-transmission (branch `port`). Read handover/owner-handover.md in full and follow it; it is binding together with OPERATING_RULES.md. You only delegate. Start with batch B01: spawn one opus COORD (model "opus") with this prompt:

  "You are the COORD for audit batch B01 of the Rusty Transmission port in /Users/amartins/Desktop/1um/rusty-transmission (branch `port`). Read handover/coord-brief-audit-batch.md and follow it exactly; your batch id is B01. Reply in at most 100 words; if your context nears ~150k, update your wip, commit, and reply starting HANDOVER."

When it replies, continue with the next batch (B02 .. B24) the same way, one COORD at a time; on HANDOVER start a fresh COORD for the same batch. Never push, never run the public real-torrent download or a multi-day soak. At the end, ask the user to run scripts/real-torrent.sh rusty-transmission/transmission:latest, then the 72 h soak (section 4a).
```
