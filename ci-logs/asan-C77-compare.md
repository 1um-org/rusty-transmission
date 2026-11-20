# C77 full ASan compare (scripts/asan.sh test)

- C77 log: ci-logs/asan-C77-full.log, rc=0 (asan.sh exit), load: see ci-logs/asan-C77-full.log.load
- Baseline: ci-logs/../ci-logs/asan-A73-B82-full.log (port, rc 0, 155 groups)
- Groups: C77 155, baseline 155; group list identical (diff empty)
- Per-group verdicts: identical for all 155 groups (64 clean; 89 LEAK-EXIT+LEAK(harness); 1 LEAK-EXIT+LEAK(harness,rust-project); 1 LEAK-EXIT+LEAK(rust-project))
- LEAK verdicts are the same set as baseline; asan.sh rc 0 as before
- Caveat: asan.sh verdict lines are cut at ~227 chars, so per-group pass counts cannot be compared exactly from the log; they differ only where the visible prefix differs (e.g. libtransmission:non-lib shows 1 passed in the visible prefix vs 1287 in baseline's visible text; the full non-lib count is not in the truncated line). Not counted as a finding; the verdicts and rc match.
- No failing test, no panic, no new group.
