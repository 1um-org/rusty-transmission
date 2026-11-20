# ASan round 2 compare (C77r2)

Run: scripts/asan.sh test, rc=0 (asan-C77r2-full.log.rc). Baseline: ci-logs/asan-A75-full.log (rc 0).
- Groups: 157 in the run, 157 in the baseline; group names identical.
- Per-group verdicts: identical to the baseline (every group, same rc and same verdict).
- Verdicts in the run: 65 clean (rc 0); 90 LEAK-EXIT+LEAK(harness); 1 LEAK-EXIT+LEAK(harness,rust-project) (libtransmission:non-lib); 1 LEAK-EXIT+LEAK(rust-project) (ip_cache, tr_ip_cache::new, allowed in asan-allow.txt). Same as baseline.
- Load and disk: asan-C77r2-full.log.load.
