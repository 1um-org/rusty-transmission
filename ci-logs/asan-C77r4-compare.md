# C77 round 4: full ASan vs A78f baseline

Head bb2528db (branch C61 on port 14f52d22). Run: scripts/asan.sh test, rc=0 (ci-logs/asan-C77r4-full.log.rc).
Baseline: $MAIN/ci-logs/asan-A78f-full.log (rc 0, 164 groups).

- Groups: 164 in both logs; group names identical, no group added or missing.
- Per-group rc and verdict (columns group, rc, verdict): identical for all 164 groups (diff of the two sorted tables is empty).
- Verdict counts (C77r4): clean 69, LEAK-EXIT+LEAK 95 (the same 95 groups as A78f; leak verdicts are classified by scripts/asan-leaks.py and are accepted by the script rc 0).
- Script rc: 0 (same as baseline).
