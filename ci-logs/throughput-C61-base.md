# C61 throughput BEFORE (base 7d005f20, pre-bridge, release binaries, PROJ=swc, profile=release)

Metric (extract-metric.sh in this dir, run per log: `bash extract-metric.sh swarm-C61-base-<s>-r<k>.log`):
- Scenarios with TIMING lines (rs-to-ref, ref-to-rs, tracker-smoke-utp, u7-transport-mixed): aggregate transfer rate = sum(bytes)/sum(xfer_s) over all ` TIMING scenario=` lines (xfer_s>0 only), in MiB/s. xfer_s is the driver's time from first byte to completion.
- u8-speed-up / u8-speed-down (rate-limited, no TIMING lines): mean of `(ratio X)` (measured/limit) over the `[rs1]` lines = limiter accuracy (not a throughput; ~1.0 expected).
- Also dur = driver `duration=` in the RESULT line (s). RESULT is the last `RESULT scenario=` line of the log.

| scenario | unit | r1 | r2 | r3 | mean | min | max | RESULT (r1/r2/r3) | dur r1/r2/r3 |
|---|---|---|---|---|---|---|---|---|---|
| u8-speed-up | ratio | 1.002 | 1.003 | 1 | 1.002 | 1 | 1.003 | PASS 3/3/PASS 3/3/PASS 3/3 | 168.0/168.6/167.6 |
| u8-speed-down | ratio | 1.005 | 0.9966 | 1.007 | 1.003 | 0.9966 | 1.007 | PASS 3/3/PASS 3/3/PASS 3/3 | 167.4/168.4/167.4 |
| rs-to-ref | MiB/s | 17.05 | 18.18 | 17.79 | 17.68 | 17.05 | 18.18 | PASS 5/5/PASS 5/5/PASS 5/5 | 67.3/67.7/67.2 |
| ref-to-rs | MiB/s | 17.13 | 16.45 | 15.78 | 16.46 | 15.78 | 17.13 | PASS 5/5/PASS 5/5/PASS 5/5 | 68.3/67.4/67.9 |
| tracker-smoke-utp | MiB/s | 2.116 | 2.4 | 1.626 | 2.047 | 1.626 | 2.4 | PASS 2/2/PASS 2/2/PASS 2/2 | 28.6/28.0/28.5 |
| u7-transport-mixed | MiB/s | 0.719 | 0.522 | 0.604 | 0.615 | 0.522 | 0.719 | PASS 18/18/PASS 18/18/PASS 18/18 | 209.4/168.9/208.9 |

All 18 runs PASS. Logs: swarm-C61-base-<scenario>-r<k>.log (copies of $CR/ci-logs). CR=/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C61-gate at 7d005f20dbd732734c4dcc2d067625c0b6cb5511; release binaries in $CR/target/linux/release (build log ci-logs/build-C61-base.log). Note: the first attempt of ref-to-rs r1/r2/r3, tracker-smoke-utp r2/r3 and u7-transport-mixed r1-3 was invalidated by my own overlapping invocation (same compose project) and redone sequentially; the logs here are the valid reruns.
