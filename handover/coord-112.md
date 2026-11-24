# COORD 112 handover (track C, D-11800..D-11899), ended 2026-11-24

## Done
- D-19066 appended and committed on port (84985ad78).
- Stale heavyC2 (108-E1: container exited 39 h earlier, no process) released. Both C slots free at end; port.lock free.
- DHT Miri finding closed (D-11800): no sandbox collision (80/80 distinct paths, test_fixtures.rs:281). Cause: Miri short fd reads; single read in tr_sys_file_read (file_posix.rs:1199) under tr_file_read (utils.rs:729), same as upstream, not changed by C100. Fast fail = truncated dht.dat parse; slow pinged=0 case = product read 94/188 while the probe read 188/188 (seed 1003, ci-logs/C112-D3-miri/raw-plain-1003.txt:111-112). With -Zmiri-no-short-fd-operations seeds 1001/1003/1005 pass (ci-logs/C112-D1-miri/results.tsv). Native 300x + 300x clean, rc 0 (ci-logs/C112-dht-native).
- OWNER ruling: BUG-114 (single-shot fd read/write assuming a full transfer) for a later cell; plan entry in docs/audit/PLAN-units-bugs.md.
- C100 LANDED: port 84985ad78 -> 05f9ccd4e (96 commits: chain rebased with --onto port 3a2f1ce3, ASan record, C100-D records, evidence, D-11800/D-11801, units RW-31f, HK-38, HK-41..HK-44 marked landed). Checks by COORD on port: code diff vs 4d2fb2ff (crates scripts tools vendor Cargo.*) empty; co-author and Anthropic greps empty; no conflict markers, no duplicate D-number; old port ancestor. devcheck rc 0 (112-L1).
- Records not in the landed chain brought over: ff55d3499 (564 files incl. merged GATE-final.md of C100-g/g2, GATE-checkpoint.md, ci-logs), fbf921276 (3 files).
- Clean-up (D-665): all C100* worktrees and branches removed (list with ids: target/sched/c112-cleanup.txt; C100-X ecb57699a removed by COORD after its evidence landed; its uncommitted miri-p4.log append saved as ci-logs/C112-C100-X-miri-p4-appended.diff). Containers swc-c108e1-miri, swc-c108-r2 removed; no swc images. Disk free 88 GiB -> 96 GiB (C1), more after C100-X.

## Slips (for the user's list; no command was refused)
- 112-N1: native repeat started at 1-min load 33.75.
- 112-D3: two Miri launches at load 23.0 and 24.1 (diagnosis only).
- 112-C1: twice a no-op `for ... do :; done` in a command; force-removed C100-g untracked swarm-p4-* logs without comparing them to port.
- COORD 112: one read-only host shell loop over branches (git diff/cat-file), moved to background by the timeout and stopped with TaskStop.

## Next
- BUG-114 in a later track C cell (plan entry). Nothing of C100 open.
