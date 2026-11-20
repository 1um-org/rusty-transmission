# ASan full, C77 step 2 run 2 (branch C77-S2, ff9aa88b) vs C77r4 baseline

- Baseline: ci-logs/asan-C77r4-full.log (rc 0, 164 groups)
- Run: ci-logs/asan-C77s2b-full.log (rc 0, 165 groups)
- Only new group: tests::bug84_regress, rc=0, clean.
- Verdict counts: base 69 clean / 90 LEAK-EXIT+LEAK(harness) / 1 harness-test:1 / 1 harness-test:10 / 1 harness-test:23 / 1 harness(harness-test:1) / 1 rust-project; new identical except 70 clean (+bug84_regress).
- Per-group name and verdict otherwise identical. Known allowed rust-project leak (ip_cache.rs:498) unchanged.
