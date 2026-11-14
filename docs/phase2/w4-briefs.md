# Phase 2 Wave 4: brief additions (read after docs/phase1/briefs.md, docs/phase2/w1-briefs.md, w2-briefs.md, w3-briefs.md)

All earlier brief files stay binding (roles T, TT, B, R; scratch dir, host line checker, OVERLOADS.tsv, re-exports R4.26/D-037, split parts §1.4/D-051, pathspec commits, shared-log rule D-061/D-066, cargo lock D-064, 50-word replies D-055). Decisions: `DECISIONS.md` D-073 onward. Rulebook: `RULEBOOK.md` 1.4 core + `docs/rulebook/` topic files; the rulings D-068(a)-(d) and D-072(1)-(2) are binding as well (not yet folded into the rulebook).

- **Paths:** translator/test-translator notes `docs/phase2/w4-notes/<task id>.md`; build-fix and evidence reports `docs/phase2/w4-build/<task id>.md`; review and verification reports `docs/phase2/w4-reviews/<task id>.md`; logs `ci-logs/<ci-run|cargo-test|pass-compare>-p2w4-<task id>.log` (commit them).
- **Foreground only:** run every long command (cargo, `scripts/ci.sh`, `scripts/dev.sh`) in the foreground. Never start background jobs. Do not hand back before your commit exists (`git log -1` shows it).
- **Wave 4 plan:** `DECISIONS.md` D-073.. and `handover/phase-2-wave-4-wip.md`. Reach analysis: `docs/phase2/w4-plan.md`.
- **Stubs superseded:** when a sub-wave translates a module that has a forward stub (`crates/libtransmission/src/stubs/<m>.rs`), the build-fix of that sub-wave deletes the stub file, points users at the real module, and moves any stub items that belong to a still-untranslated module into that module's stub (D-022/D-037).
- **Threading/aliasing fixes** (cross-thread or re-entrant `&mut` overlap, Stacked Borrows) are done on sonnet/low (D-070); use the raw-pointer / field place-expression pattern of D-070..D-072.
- **Evidence:** `scripts/ci.sh` (must print `CI PASSED`), `cargo test --workspace` totals (sum of all `test result` lines), `tools/pass-compare` against `reference/pass-list.txt` (expected / passed / failed / missing / extra), `scripts/count-unsafe.sh`, `scripts/count-stubs.sh`.
