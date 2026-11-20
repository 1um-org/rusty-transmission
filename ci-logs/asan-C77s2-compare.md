# Full ASan compare: C77-S2 head 3814321e vs round-4 baseline

- New: `ci-logs/...` = `target/wt/C77-B84/ci-logs/asan-C77s2-full.log`, rc 0 (`asan-C77s2-full.log.rc`).
- Baseline: `ci-logs/asan-C77r4-full.log` (rc 0, 164 groups).
- Group count: new 165, baseline 164. Only new group: `tests::bug84_regress` (rc=0, clean), as the brief anticipated.
- Group list: no group missing from the new run.
- Verdicts: identical for the other 164 groups (rc and verdict column compared line by line; the only diff is the added bug84_regress line).
- Verdict counts (new): 70 clean; 95 with `LEAK-EXIT+LEAK(...)` at rc=1. The same 95 groups carry the same LEAK-EXIT verdicts in the baseline, and the harness classifies them as accepted leaks; the script exits 0.
