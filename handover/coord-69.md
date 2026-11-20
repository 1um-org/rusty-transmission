# COORD 69 handover (track C, cell C69): DONE, verdict to OWNER

State: branch C61 now at 4b66b811 (= b402ec30 + one commit: note §5, D-7500, 240 ci-logs/C69-* files). Not integrated, not rebased; worktrees target/wt/C61* and branches C61* untouched. D-block D-7500..D-7599: used D-7500 only.

Done:
- Hang experiment (harness target/sched/c69-hang.sh, c69-launch.sh, c69-gdb.Dockerfile). Hangs/runs st+par: pre 3abf24d0 2/40, base 1ed564b9 2/40, head 37f5c399 5/60, port af7eb711 0/30 (par). All 9 in rw10 RequestBlocksDefersTheInlineFailureOfABadUrl, all 9 stacks = one teardown deadlock (session_thread.rs drop holds is_looping_mutex_ across loopexit+join, :522/:529; session thread toggle_looping :670->:635), triggered by BUG-81; no bridge frame. Base used: 1ed564b9 (742688e5 has no rw10 tests).
- rw13a: 0 in 100 bridge-build runs (<3%/run at 95%). Old log ci-C61r-hung1.log ends on `rw13a_send_ut_metadata_data_and_reject_bytes ... ` with no result: serial-run form, so that test (or its teardown) hung. No stacks.
- Timer lateness (C69-timer-compare.txt): equal, 0 calls >100 ms late in 200x2.
- Soak-like 30 min, project swc (C69-soak-compare.txt): 5/5 PASS HEAD and BASE.
- Reviews: R1/R2 (opus) on stacks; R2: TimerTest_RW31_repeatingAndSingleShotInterleave 1/30 par failure on head = test timing (40 ms margin).

Next (OWNER): rule on RW-31a/b integration; widen the RW31 interleave test margin on C61 before integrating; BUG-82 fix (track A) bounds the teardown-hang class, rw13a included if it is the same mechanism.

Gotchas:
- 4 Subprocess_SubprocessTest_SpawnAsync* tests fail in every bare-binary harness run (harness artifact).
- One worker command (docker rm -f + rm -f glob in one line) was denied by the auto-mode classifier; not worked around.
- target/sched/c69-*.sh and c69-timer-print.patch left (small scripts). c69-timer.sh histogram awk has a mawk syntax error (histograms recomputed in the logs).
- Disk: 83 GiB free at wave start, 103 GiB at end. Removed: worktrees C69-pre/base/head/port/hbase/thead, target/c69-out, image swc-c69-gdb:latest; no swc containers.
