# B02 BUG-59: gate tools (HK12-B23, B24, B25, B26, B27, B41)

## Changes
- `tools/devcheck/devcheck.py:90`: `length()` counts with `splitlines()` (B23).
- `tools/depgraph/depgraph.py` `graph()` (top): refuses to rewrite `LEDGER.csv` when any row has a progress column `yes`, unless `--force` (B24). `assign()`: test waves memoised over test-to-test deps (B25).
- `tools/pass-compare/pass_compare.py:96`: no whole-log fallback (B26). Lines 83 and 107: `all(x == "ok" for x in st)` (B27).
- `tools/u10d/check.py`: exit 1 when 0 cases (B41).

## Evidence
- `ci-logs/gr-B02-BUG-59-before.log` / `-after.log`: devcheck real tree 0 findings both; B23 fixture 0 -> 1 finding; B26 fixture rc 0 -> 1; B27 fixture rc 0 -> 1 ([ok, ignored]); pass_compare on `ci-logs/ci-B01-final.log` identical totals (596 expected, 543 passed, 0 failed, 53 missing, 26 extra); B41 empty stdin rc 0 -> 1; B24 scratch-copy ledger 229 yes -> 0 before, refused after, `--force` resets; DEPGRAPH.md unchanged.
- B25: no fixture built; real-tree DEPGRAPH.md unchanged. Order-dependence fixture not run.

## Gates
- G0 devcheck: run on a scratch dir with symlinks to the worktree's tools/DEVIATIONS.md and to `/Users/amartins/Desktop/1um/rusty-transmission/upstream` (the worktree's `upstream` submodule is empty). Command: `python3 -I tools/devcheck/devcheck.py <scratch>`. 0 findings before and after.
- Unit tests: `python3 -I tools/pass-compare/pass_compare.py --self-test` (OK). `python3 -m py_compile` on all four files (OK).
- Batch gates (COORD runs): `u10d-wide emit 1000 1 | python3 -I tools/u10d/check.py` needs a heavy-slot docker build (not run by worker; batch gate). Full G0 (ci-inner.sh) is batch-level per D-626.

## Records
- DECISIONS.md: D-1413.
