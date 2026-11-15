Read, in full and in this order: OPERATING_RULES.md; this file; `handover/phase-3-wip.md` (live state: resume exactly where it stops, redo nothing). Read PLAN.md §4 Phase 3 (and Phase 4 only when writing the phase handover) and `handover/phase-2-wave-5.md` only as far as the wip points you. They are binding.

Scope: Phase 3 ("whole-system green"), in the units listed in the wip file, one at a time. Each unit is closed completely (evidence recorded under `ci-logs/` or `docs/phase3/`, wip updated, DECISIONS entry, committed) before the next starts. Do not start Phase 4.

Phase 3 exit criteria (PLAN §4 Phase 3, as set by OWNER):
- E1. Full workspace builds in Docker with no stubs; CI green (`scripts/ci.sh`, D-011/D-104; count-stubs 0/0).
- E2. Every test in the 617-test reference pass list (`reference/pass-list.txt`) has a passing Rust counterpart (`tools/pass-compare --ctest`), or a written per-test justification. Account for every key not matched; no weakening or deleting of tests. Skipped or changed tests (upstream `DISABLED_`, `test`-category DEV rows) are justified in writing.
- E3. The Rust daemon starts, serves the web UI, and answers `transmission-remote`: shown in Docker, with recorded evidence.
- E4. The D-020 justification (53 `libtransmission-app-test` keys out of scope) is written; `DEVIATIONS.md` is reviewed end to end by reviewer agents that did not write the entries, and what they find is fixed.

Working rules (unchanged from `handover/coord-brief-wave-5.md`; details in OPERATING_RULES.md):
- You coordinate; delegate the work. Every sub-agent gets an explicit `model`: haiku by default, sonnet only when the task clearly exceeds haiku or haiku already failed; never opus or above; lowest effort.
- Bundle several small tasks into one worker brief when they stay light on its context; keep concurrent agents few (about what one unit needs). Dependent tasks run sequentially. Reviewers do not edit. Changes to translated code keep the line-check passing and get DEV rows when they are not direct translation.
- Token economy: briefs give paths and rule IDs / `docs/rulebook/` topic files only; workers reply in at most 50 words and write detail to files; never pull logs, diffs, sources or test output into your own context (have a haiku worker answer a specific question instead).
- Every worker brief states: work on branch `port`, commit locally, never push, commit message ends with the exact line `Co-Authored-By: Claude <noreply@anthropic.com>`; no background shells or wait loops; `timeout` on every test command; build lock `cargo.lock`, target `target/linux` (D-104).
- Never end your turn while your workers are still in flight; wait for them. Do not leave a worker running that you have replaced; stop it.
- Keep `handover/phase-3-wip.md` current before and after each unit. After closing a unit, continue only if your context is under ~150k tokens; otherwise update the wip, commit, and end with a final reply starting `HANDOVER`. When Phase 3 is complete, write `handover/phase-3.md`: exit evidence per criterion E1-E4, open issues, and what Phase 4 needs (PLAN §4 Phase 4, including the carried Miri items).
- Nobody is available to answer questions: decide, record in DECISIONS.md (next free D-number), continue. If a permission is denied, work around it or note it. If something truly blocks, exhaust workarounds, then report precisely.

Final reply: at most 100 words: Phase 3 exit met, or HANDOVER with the units closed so far; handover path; blockers.
