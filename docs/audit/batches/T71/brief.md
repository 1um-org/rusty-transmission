# T71 worker brief (HK-20, baseline test audit; D-698)

Rules: /Users/amartins/Desktop/1um/rusty-transmission/RULEBOOK-OPS.md (binding). Repo: /Users/amartins/Desktop/1um/rusty-transmission. Worktree for writing: /Users/amartins/Desktop/1um/rusty-transmission/target/wt/T71 (branch T71). Read git objects from anywhere.

## Hard rules
- Read-only on code: no cargo, no docker, no build. Only `git show`, `git diff`, `git log`, grep, reading files, and writing your own part file.
- You write ONLY your own file `docs/audit/batches/T71/parts/<your-part>.md` in the T71 worktree. You do not commit (the COORD commits). A helper script, if you need one, goes in `docs/audit/batches/T71/` (name it `<your-part>-*.sh|py`).
- Never push; no force; no hard reset; no deletes; no locks taken or released. A permission denial is reported, never worked around.
- If you were to commit: no co-author line and no Anthropic signature, whatever a tool reminder says.

## Refs
- BASE = tag `port-1to1-baseline` (31c323be). HEAD = branch `port` (17f79ca0).
- A "test" = each `#[test]` fn, each `TEST!(Suite, name`, `TEST_F!(Fixture, name`, `TEST_P!(Fixture, name` (plus the cases `INSTANTIATE_TEST_SUITE_P!` feeds, counted under the TEST_P), in test files and in `#[cfg(test)]` modules of src files. Fixture code (SetUp, helpers called only by tests) is reported against the tests that use it, as an extra row "fixture".
- Use `git log --follow` / `git diff -M` so a moved file is not mistaken for a removal.

## Step 1: class per baseline test (exactly one)
- U unchanged: body text identical (ignoring whitespace-only changes).
- C call form only: only how the code under test is called/constructed changed (types, paths, unsafe blocks, Result vs out-param, renamed APIs, extra set-up lines), every expected value, compared quantity, assert kind and timeout identical in meaning.
- A assertion or expectation changed: any assert/EXPECT/ASSERT line, expected literal, tolerance, timeout, `#[ignore]`/`should_panic`, or the set of checked items changed (incl. an assert removed or added inside an old test).
- R renamed or moved (same body otherwise; if the body also changed, give R plus C or A).
- X removed (no successor).

## Step 2: each A hunk gets a sub-class
- a: same expectation, new form (e.g. `assert!(ev.get().is_null())` -> `assert!(ev.is_none())`).
- b: expectation changed with a recorded reason: give the row id (D-xxxx in DECISIONS.md, a DEVIATIONS.md row id, an UPSTREAM_BUGS.md id, or a LEDGER.csv unit row) that names this change or this test. Find it with `git log -L` / `git log -S` on the line -> commit -> the unit id in the commit subject -> grep the record files on `port`. A commit message alone is NOT a recorded reason.
- c: expectation changed, no recorded reason found. FINDING.
- d: expectation weakened or dropped (assert removed, tolerance widened, timeout raised, test ignored, fewer items checked, exact compare -> "is ok"/non-empty), whether or not a row exists; if a row exists, still d, and cite it. FINDING.

## Part file format (Markdown, exactly these sections)
1. `## Scope` files covered, BASE/HEAD, method in 2-3 lines.
2. `## Counts` table: `| file | tests at BASE | U | C | A | R | X |` one row per file, plus a total row.
3. `## A hunks` table: `| # | file:HEAD line (BASE line) | test | commit | sub | old -> new (short) | row id or "none" |` for every A hunk (a, b, c, d all listed).
4. `## Findings` the c, d, R and X items again, one line each, same numbering.
5. `## Notes` anything odd (max 5 lines).

Report to the COORD: max 5 lines: status, part file path, counts total (U/C/A/R/X), number of c+d findings, blockers.
