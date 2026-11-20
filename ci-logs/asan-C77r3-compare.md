# ASan full compare: C77r3 vs B74 baseline (/ci-logs/asan-B74m-full.log)
rc: C77r3=0 (asan-C77r3-full.log.rc), B74 baseline rc 0 (exit code 0 line)
groups: C77r3=158, B74=158; group name sets identical (sorted diff empty)
verdicts (sorted, name+rc+verdict identical for all 158):
    86 LEAK-EXIT+LEAK(harness)
     1 LEAK-EXIT+LEAK(harness,harness-test:1)
     1 LEAK-EXIT+LEAK(harness,harness-test:10)
     1 LEAK-EXIT+LEAK(harness,harness-test:23)
     1 LEAK-EXIT+LEAK(harness-test:1)
     1 LEAK-EXIT+LEAK(rust-project)
    67 clean
differences: none in group set or per-group verdict. Only group order differs (parallel run order).
