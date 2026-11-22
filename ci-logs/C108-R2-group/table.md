# C108-R2 group repeat (rw31f lib tests), on f7f1c4f0

| item | value |
|---|---|
| runs | 300 (4 workers x 75 iterations) |
| clean runs | 299 |
| failed runs | 1 |
| failure | `ev_loop_waker_coalesces_cross_thread_activations`, run w1-i72, rw31f_ev_loop_unit.rs:376 "wakes never coalesced: [100, 100, 100, 100, 100]" (k=1) |
| k | k=1 in all 300 runs (no run reached k>1; the k=4 mutation runs cover the scaled bounds) |
| host 1-min load | 15.42 at launch; end load lost to the usage-limit outage |
| container 1-min load | 4.11 at start -> 2.77 at end |
| migrated regress.c tests | 0 failures (4500 passes = 15 tests x 300 runs) |

Sources: summary.txt, k.txt, fail-w1-i72.log, passed-tests.txt, ../C108-R2-group.load.
