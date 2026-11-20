# A73 gate 4: GS on A73-B82 e4514bb0 (port af7eb711 + BUG-82)
Release build: ci-logs/build-A73B82-release.log (rc 0). Runner target/sched/a73-gate4-run.sh (PROJ=swa, scripts/swarm.sh per scenario, list target/sched/a73-scen.txt = the 51 of gs-A73-summary.log).
GS start 21:44 load 10.1/13.4/34.0 (first scenario ~21:47); GS end 23:12 load ~16/16/20.
Result: 50/51 PASS, u8-queue FAIL (ALLDONE in ci-logs/gs-A73B82-summary.log).
u7-ws-control, u7-ws-ref, u7-ws-rs: PASS (loads 19.8/25.8/28.5, 18.2/24.4/27.8, 17.6/23.6/27.3 at start).
u8-queue run1 (start load 31/26/27): FAIL A.completion_order rs1 [Q1,Q2,Q3] vs ref1 [Q2,Q1,Q3]; A.statuses_initial rs1 [download,download_wait,download_wait] vs ref1 [download_wait,download,download_wait]. HK-21 start-order (the reference picks the other torrent first).
u8-queue re-run (start load 16.4/16.1/19.9, end 14.6/14.5/17.6): FAIL again, 2 of 3 rounds: D.both_downloading_after_start_now rs1 false vs ref1 true; D.max_downloading_at_once rs1 1 vs ref1 2; D.statuses_before rs1 [download_wait,download] vs ref1 [download,download_wait]. Also start-order/queue-timing differences against ref1, not a crash; no webseed involvement. Log ci-logs/swarm-A73B82-u8-queue-rerun.log. In the A73 gate the same scenario passed on re-run at load 11.7; this re-run did not (load 16). Not a BUG-82 effect (A73 base failed the same family of checks).
Logs: ci-logs/swarm-A73B82-<scenario>.log, gs-A73B82-summary.log, gs-A73B82-progress.txt.
