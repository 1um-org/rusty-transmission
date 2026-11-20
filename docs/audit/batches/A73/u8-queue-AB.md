# A73 u8-queue: P (port af7eb711) vs B (A73-B82 e4514bb0), PROJ=swa, release daemon built per tree (dev.sh cargo build --release -p daemon -p utils), alternated P,B x4
Build logs ci-logs/u8q-A73-build-{P,B}.log; binaries differ (4674952 vs 4675072 bytes), each run used its own tree's target/linux/release. Logs ci-logs/u8q-A73-{P,B}-<n>.log (+ .console).
Start load (1 min) / result / differing checks:
P1 49 FAIL (2/3): A.statuses_initial, D.both_downloading_after_start_now, D.max_downloading_at_once, D.statuses_before
B1 35 FAIL (2/3): C.completion_order, C.statuses, D.both_downloading_after_start_now, D.max_downloading_at_once, D.statuses_before
P2 8  FAIL (2/3): A.completion_order, A.statuses_initial
B2 20 FAIL (2/3): A.statuses_initial, C.completion_order, C.statuses, D.both_..., D.max_downloading_at_once, D.statuses_before
P3 30 FAIL (2/3): A.completion_order, A.statuses_initial
B3 30 PASS (3/3)
P4 28 FAIL (2/3): C.completion_order, C.statuses
B4 33 FAIL (2/3): A.statuses_initial, D.both_..., D.max_downloading_at_once, D.statuses_before
Totals: P 0/4 pass, B 1/4 pass. Failures are the same family on both trees (queue start order / which torrent downloads first, D.* ref-vs-rs ordering), in the ref/rs comparison, load 8-49. Includes P2 at load 8.
Verdict: not BUG-82-caused; u8-queue is flaky (HK-21 start order) on the unpatched port too.
