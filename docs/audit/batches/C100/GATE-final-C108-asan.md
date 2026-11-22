# C100 final head 4d2fb2ff: full ASan re-run (gate worker 108-G2, COORD 108)

| Run | Command | Result | Log | Load start/end | Disk free (df before build / end) |
|---|---|---|---|---|---|
| Full ASan | `scripts/asan.sh test` (IN_CONTAINER=1, CARGO_TARGET_DIR=/w/target/linux-asan, ASAN_JOBS=4, ASAN_TEST_TIMEOUT=500; `docker run -d --name swc-c108g-asan`, dev.sh mounts/env, `docker wait` rc 0) | rc 0; 218 groups; 105 clean + 113 LEAK-EXIT (same as base 15212a09 / C104g) | ci-logs/asan-C108g.log, .rc | 19.82 / 20.15 (1-min; ci-logs/C108g-load-asan.txt) | 84 GiB / 69 GiB |

Comparison with ci-logs/asan-C104g-full.log (15212a09, C100-g): group name, rc and class identical for all 218 groups (diff of name/rc/kind empty). Only difference: tests::rw31f_golden 69 passed (base 68). No leak or error in rw31f_* groups (rw31f_golden, rw31f_migrated rc=0 clean). session_thread LEAK(harness) = HK-37 gtest::begin class, as in base. No failure, no re-run.
asan-C108g.log is the section of ci-logs/asan-p4.log written by this run (the tracked asan-p4.log was restored with git checkout).
