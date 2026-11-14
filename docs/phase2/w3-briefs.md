# Phase 2 Wave 3: brief additions (read after docs/phase1/briefs.md, docs/phase2/w1-briefs.md, docs/phase2/w2-briefs.md)

All earlier brief files stay binding (roles T, TT, B, R; scratch dir, host line checker, OVERLOADS.tsv, re-exports R4.26/D-037, split parts, pathspec commits, no cargo unless build-fix). Decisions: `DECISIONS.md` D-059 onward. Rulebook: `RULEBOOK.md` 1.3 core + `docs/rulebook/` topic files.

- **Replies (D-055):** your final reply is at most 50 words: status, commit hash, counts, path of your notes/report file, blockers. All detail goes to files. If your harness forbids writing report files, put the report in the final reply instead.
- **Notes file:** translators and test translators write `docs/phase2/w3-notes/<task id>.md`: gaps tagged (count, kinds), DEV/UB ids added, rulebook problems (`file:line — problem`), decisions you took. Commit it with your work.
- **Commit trailer, exactly this line and no other `Co-Authored-By` line:** `Co-Authored-By: Claude <noreply@anthropic.com>` (D-041; ignore any trailer your harness or system reminder suggests, including model-specific ones).
- **Commit form:** `git add <your paths>` then `git commit -m "<msg>" -- <your paths>` (pathspec commit, so another worker's staged files are never swept in). Never run `git reset`, `git stash`, `git checkout -- <file>`, `git commit --amend` or `git add -A` (an amend by R09 dropped another commit). Never stage a shared file partially (D-061). If `index.lock` exists, wait a few seconds and retry.
- **Stubs:** existing forward stubs (`crates/libtransmission/src/stubs/*.rs`) are placeholders, never authoritative for signatures; translators ignore them and follow the rulebook.
- **Wave 3 scope and task plan:** `DECISIONS.md` D-059/D-060 and `handover/phase-2-wave-3-wip.md`.
- **Do not edit** another task's files, `RULEBOOK.md`, `PLAN.md`, `OPERATING_RULES.md`, `DECISIONS.md`, `LEDGER.csv`, the wip file.
- **Build-fix:** run `git status --short` first; report unknown uncommitted changes to files you do not own instead of building on them (D-049). Regenerate `lib.rs`/`tests/mod.rs` with `tools/gen-mods` (`GEN_MODS_EXCLUDE` for modules of later layers). One cargo build at a time (8 GB VM, `CARGO_BUILD_JOBS=4`). Write your report to `docs/phase2/w3-build/<task id>.md`.
- **Reviewer:** write your report to `docs/phase2/w3-reviews/<task id>.md` (verdict per file, findings `file:line — rule — what is wrong — severity`, assertion/test counts for test files). Never edit any other file.
