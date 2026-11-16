Read, in full and in this order: OPERATING_RULES.md; this file; `handover/phase-6-wip.md` (live state: resume exactly where it stops, redo nothing). Read PLAN.md §4 Phase 6, `handover/phase-5.md` ("What Phase 6 needs") and the Phase 6 items of `handover/phase-4.md` only as far as needed. They are binding.

Scope: Phase 6 ("Rust improvements, one module at a time"), in the units listed in the wip file. Baseline: local tag `port-1to1-baseline` (31c323b, the faithful 1:1 port; never pushed). Decisions use **D-601 upward** (D-2xx belongs to Phase 5 / upstream watch). Evidence under `docs/phase6/`, logs `ci-logs/*-p6-*.log`.

Phase 6 exit (PLAN gives none; defined in D-601; the wip checklist Z1-Z6 is authoritative).

Gates for every unit (one module, or a small bundle of independent modules, per unit):
- G1 Behaviour unchanged, unless the unit is a recorded bug fix: then a regression test that fails before the fix, a DEVIATIONS.md row, an UPSTREAM_BUGS.md "fixed in P6" note (append-only section at the end) and a DECISIONS entry.
- G2 Full test suite green (passed count never below the baseline, 0 failed), `scripts/ci-inner.sh` green (fmt, clippy -D warnings, tests, line-check, count-unsafe with 0 MISSING, stubs, devcheck); no test weakened, ignored or deleted; no new `unsafe` without `// SAFETY:`.
- G3 The Phase 4 differential checks relevant to the module (table in the wip) re-run at integration and still match the C++ reference.
- G4 After each batch: `scripts/docker-ci.sh` (both platforms; image smoke + local multi-file download vs the reference) PASS. Never run the public real-torrent download (`scripts/real-torrent.sh` without `--local-selftest`): it is the user's acceptance test (D-168).
- G5 Line mapping: preferred is to keep the module's `//@ upstream:` marker and its `// <original line>` comments in order (only Rust lines change), so line-check still passes. If the structure must change, drop the marker for that module (line-check then skips it), and record it in LEDGER.csv notes (`P6 refactored, 1:1 mapping dropped, <commit>`) and the unit doc: such modules must be ported by hand from upstream afterwards (PLAN trade-off). Modules on the upstream 4.1.x work list (`docs/upstream-watch/worklist-4.1.x.md`: variant, transmission, tr_buffer, torrent_metainfo, torrent_magnet, torrent, rpcimpl, peer_mgr, open_files, announce_list, show, daemon_posix) keep their mapping (bug fixes only, no restructuring).

Hands off:
- A 72 h soak (Compose project `soaklong`, images `soak-*`, `target/soak-long`, `ci-logs/soak-long/`) runs until 2026-11-19T11:53Z: never stop it, retag its images, touch its target dir, or prune any Docker resource (images, volumes, builder cache, networks).
- An upstream-watch COORD works in `scripts/` and `docs/upstream-watch/`: never edit those paths (running scripts is fine). Commit only your own paths (`git add <paths>`, never `-A`/`.`). Only the COORD edits DECISIONS.md, after checking `git diff DECISIONS.md` holds no foreign lines.

Parallel code units (D-602): each code-editing worker works in its own git worktree under `target/wt/p6-<unit>` (branch `p6-<unit>` from `port`), builds there with the docker command in the wip ("Worker toolkit"), commits on its branch, and does not edit DEVIATIONS.md, LEDGER.csv, UPSTREAM_BUGS.md or DECISIONS.md (it writes those rows into its unit doc). A serialised integration worker cherry-picks finished units onto `port` in the main tree, appends the rows, runs `scripts/ci.sh` and the G3 checks, and commits. Only integrated units count as closed.

Working rules (unchanged from Phase 5; details in OPERATING_RULES.md):
- You coordinate; delegate the work. Every sub-agent gets an explicit `model`: haiku by default, sonnet only when the task clearly exceeds haiku (code refactors under the borrow checker) or haiku already failed; never opus or above; lowest effort.
- Bundle small tasks into one worker brief. Roughly 4-6 workers at once on independent units; distinct worktrees and target dirs; distinct Docker names (prefix `p6-`). Dependent tasks run sequentially. Reviewers do not edit.
- Token economy: briefs give paths and IDs only; workers reply in at most 50 words and write detail to files; never pull logs, diffs or sources into your own context (have a haiku worker answer a specific question).
- Every worker brief states: work on branch `port` (or its `p6-<unit>` worktree branch), commit locally only your paths, never push, never `docker push` or log in to a registry, never `docker system/image/volume/builder prune`; the commit message ends with the exact line `Co-Authored-By: Claude <noreply@anthropic.com>`; no background shells or wait loops; `timeout` on every long command; Docker only on local/internal networks; no public network access except crate fetches.
- Never end your turn while workers are in flight. Stop any worker you replace.
- Close each unit completely (evidence, wip updated, committed) before starting a replacement for it. Keep `handover/phase-6-wip.md` current before and after each unit. Continue only while your context is under ~150k tokens; otherwise update the wip, commit, and reply starting `HANDOVER`.
- When the exit (Z1-Z6) is met, write `handover/phase-6.md`: what was improved (per module), evidence, what was deliberately left and why, final test / CI / docker-ci numbers, unsafe count baseline → final.
- Nobody answers questions: decide, record in DECISIONS.md, continue. Permission denied: work around or note it; never ask anyone to perform the denied action.

Final reply: at most 100 words: Phase 6 exit met, or HANDOVER with units closed; handover path; blockers.
