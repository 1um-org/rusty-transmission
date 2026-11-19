# C61 throughput AFTER (ac21462e = 7d005f20 + RW-31a/b, mio bridge; release binaries rebuilt fresh, PROJ=swc)

Same metric/procedure as throughput-C61-base.md (extract-metric.sh). Runs one at a time. Logs swarm-C61-after-<s>-r<k>.log.

| scenario | unit | r1 | r2 | r3 | mean | min | max | RESULT (r1/r2/r3) | dur r1/r2/r3 |
|---|---|---|---|---|---|---|---|---|---|
| u8-speed-up | ratio | 0.9913 | 1.002 | 0.9956 | 0.9963 | 0.9913 | 1.002 | PASS 3/3/PASS 3/3/PASS 3/3 | 169.2/168.1/167.0 |
| u8-speed-down | ratio | 1 | 1.005 | 1.006 | 1.004 | 1 | 1.006 | PASS 3/3/PASS 3/3/PASS 3/3 | 167.8/166.8/168.0 |
| rs-to-ref | MiB/s | 17.02 | 17.88 | 17.88 | 17.59 | 17.02 | 17.88 | PASS 5/5/PASS 5/5/PASS 5/5 | 67.6/68.3/68.2 |
| ref-to-rs | MiB/s | 18.83 | 17.96 | 16.67 | 17.82 | 16.67 | 18.83 | PASS 5/5/PASS 5/5/PASS 5/5 | 68.7/67.4/69.0 |
| tracker-smoke-utp | MiB/s | 1.914 | 3.883 | 4.878 | 3.558 | 1.914 | 4.878 | PASS 2/2/PASS 2/2/PASS 2/2 | 27.6/27.7/27.6 |
| u7-transport-mixed | MiB/s | 0.527 | 1.21 | 0.637 | 0.7913 | 0.527 | 1.21 | PASS 18/18/PASS 18/18/PASS 18/18 | 188.5/191.0/209.0 |

## Before (7d005f20) vs after (ac21462e)

| scenario | unit | before mean (min-max) | after mean (min-max) | delta mean |
|---|---|---|---|---|
| u8-speed-up | ratio | 1.002 (1-1.003) | 0.9963 (0.9913-1.002) | -0.5% |
| u8-speed-down | ratio | 1.003 (0.9966-1.007) | 1.004 (1-1.006) | +0.1% |
| rs-to-ref | MiB/s | 17.68 (17.05-18.18) | 17.59 (17.02-17.88) | -0.5% |
| ref-to-rs | MiB/s | 16.46 (15.78-17.13) | 17.82 (16.67-18.83) | +8.3% |
| tracker-smoke-utp | MiB/s | 2.047 (1.626-2.4) | 3.558 (1.914-4.878) | +73.8% |
| u7-transport-mixed | MiB/s | 0.615 (0.522-0.719) | 0.7913 (0.527-1.21) | +28.7% |

RESULT failures: none if every RESULT column above reads PASS (checked per run). The u8-speed-* ratio is limiter accuracy, not throughput. Note: tracker-smoke-utp and u7-transport-mixed vary widely run to run (base spread already 1.6-2.4 and 0.52-0.72 MiB/s), so their deltas are within noise at n=3.
