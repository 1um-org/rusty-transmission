# scripts/miri.sh
lines: 65 | unsafe: 0

## BUG?
- scripts/miri.sh:64-65 — the script exits 0 whatever the per-test classification is (UB, test-failed, other), so a caller can only detect failures by reading the log.
- scripts/miri.sh:37,65 — the results file is appended across runs (L37), so the summary at L65 aggregates stale results together with the current run.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/miri.sh:17-21 — the default module list is a hard-coded copy of docs/phase4/miri-list.md and can drift from it.

## COMPLEXITY
- scripts/miri.sh:47-57 — `run_one` classification elif chain, about 8 branch points, nesting depth 1-2.

## REWRITE?
no — Shell driver; the exit status and the cross-run summary are the fixes needed.
