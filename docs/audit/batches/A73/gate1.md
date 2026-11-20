## G0 start 19:28:31 19:28  up 79 days,  6:14, 4 users, load averages: 15.28 8.86 10.86
G0 end 19:38:25 rc=0 19:38  up 79 days,  6:24, 4 users, load averages: 25.93 20.95 16.78
G0 run1 FAILED: rw10WebseedRequestBlocksDefersTheInlineFailureOfABadUrl (rw10_webseed_golden.rs:435, missing Sent event [Rej(0),Rej(1)]); 1300/1/12 summed; load 25.9 at end; log ci-A73.run1.log. FINDING (BUG-82 family). Re-running once.
G0 run2 start 19:39:33 19:39  up 79 days,  6:25, 4 users, load averages: 30.30 24.18 18.36
G0 run2 end 19:48:23 19:48  up 79 days,  6:34, 4 users, load averages: 16.53 18.78 18.33 PASS 1495/0/12 unsafe 1866
GRPC start 19:48:30 19:48  up 79 days,  6:34, 4 users, load averages: 14.76 18.33 18.18
GRPC end 20:06:44 20:06  up 79 days,  6:52, 4 users, load averages: 3.12 6.55 10.81: 2944/2690/254/29, group lines equal to B72, report diff vs rpc-diff-B72.log: see below
GRPC: 2944/2690/254/29, per-group table equal to B72 (ci-logs/rpc-diff-A73.log from worktree ci-logs/rpc-diff-p4.log; full ci-logs/rpc-diff-A73.full.log). end 20:06 load 3.1
GS start 20:07:13 20:07  up 79 days,  6:52, 4 users, load averages: 3.43 6.30 10.58
GS end ~21:36 (load 12 at end; load 24-63 during first 3 h): 50/51 PASS; u8-queue FAIL (order/initial status, HK-21 flake, load 30-60) -> re-run at load 11.7: PASS 3/3 (swarm-A73-u8-queue-rerun.log). Logs ci-logs/swarm-A73-<scenario>.log, ci-logs/gs-A73-summary.log (51 RESULT lines + ALLDONE).
## Summary
G0 run1 FAIL (finding): rw10WebseedRequestBlocksDefersTheInlineFailureOfABadUrl assert at rw10_webseed_golden.rs:435 ([Rej(0),Rej(1)], no Sent event), 1300/1/12, load 25.9, not a hang/timeout, log ci-A73.run1.log. Re-run PASS 1495/0/12 (base 1488/0/12; +7), unsafe 1866 (as expected), ci-A73.log. MISSING none (flush_conflict_retries_at_most_once only looked missing: its "ok" is on a later line due to interleaved stderr).
GRPC 2944/2690/254/29, per-group table equal to B72.
GS 50/51 + u8-queue flake pass on re-run.
Release build for GRPC/GS: ci-logs/build-A73-release.log.
