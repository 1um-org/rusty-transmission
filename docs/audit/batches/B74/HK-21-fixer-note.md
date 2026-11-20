# HK-21 fixer note: swarm u8-queue settle wait (B74-C)

## Cause
`body_queue` (tools/swarm/scen_u8.py) reads the download-queue state a fixed 0 to 1 s after adding or starting torrents (queue size 1).
Under machine load the daemon applies queue positions / starts the first torrent later, so the read caught a state that was
not yet settled and the first-start order in `D.statuses_before` (and the derived `D.both_downloading_after_start_now`,
`D.max_downloading_at_once`) flipped between rs1 and ref1. The C++ reference flips too (V66 Flakes row): a harness timing
problem, not a Rust regression. Evidence of the failure: ci-logs/swarm-V66-u8-queue-rep1.log (rs1 `["download","download_wait"]` vs
ref1 `["download_wait","download"]`).

## Before (unfixed code, base b6458e0c)
5 runs, all PASS (ci-logs/swarm-B74-C-before-1..5.txt): the failure did NOT reproduce. Load 1-min at start of each run:
21.7, 16.6, 6.0, 10.4, 5.8 (end: 15.1, 6.0, 10.4, 5.8, 4.3); only runs 1 and 2 were at the 15 mark, and the load fell during the
batch. The V66 failures happened at load 40+. Cause rests on the V66 logs plus the code reading above.

## What the runs showed (the first idea was not enough)
A settle wait alone (stable status list for 5 polls) was written first. With it, 1 PASS, 1 PASS, then FAIL (ci-logs/swarm-B74-C-settleonly-1..3.txt,
swarm-p4-u8-queue-B74-C-settleonly-3.log, load 40 to 76): rs1 `A.statuses_initial = [download_wait, download, download_wait]`, a STABLE state,
the C++ reference the other way round. So the order is not a transient: under load the verification of the later-added torrent
finishes first and it takes the only download slot. A read-side wait cannot undo a stable wrong order; the race has to be removed
where the torrents enter the queue. Second round (v2 logs, ci-logs/swarm-B74-C-v2-1..7.txt): adding torrents one at a time behind a
verification wait fixed A and D; run 7 failed in B (start-all racing the verifications; `B.statuses_after_start`) and once in C
(`C.max_downloading_at_once` rs1 1, ref1 2, one run in 17: see Residual).

## Change
1. `settle_queue(c, d, ihs, polls=5, deadline=30)`: before each queue read (A, B, C, D) wait until the status list is identical for 5
   polls (0.2 s) and exactly one torrent is `download`, the rest `download_wait`. Not settled in 30 s: logged, state read as it is.
2. `wait_checked(d, ih, deadline=30)`: wait until torrent ih left `check_wait`/`check`. A, C, D add the torrents one at a time, each
   behind this wait, so queue entry follows add order. The first-added torrent is still expected to start first.
3. B: the paused torrents are verified (`torrent_verify`, they stay stopped) and waited for before the unchanged `torrent_start` of all.

Why none of this can mask a wrong order: the waits only make the starting state deterministic or stable. Every observation and
check is unchanged and still compared rs1 == ref1; a daemon that starts the wrong torrent first, or never settles, still shows the
wrong value (stable wrong order is read and fails; no settle within 30 s is logged and read as is). Nothing removed, no tolerance widened.

## D-697 changed-line table (existing scenario lines)
| file:line | old | new | reason |
|---|---|---|---|
| scen_u8.py C block (`ihs = [...]`) | `ihs = [d.add(metainfo=P.metainfo) for P in Ps]` | `ihs = []` + `for P in Ps:` `ihs.append(d.add(metainfo=P.metainfo))` + `wait_checked(d, ihs[-1])` | add one at a time behind the verification wait (same adds, same order) |
| scen_u8.py D block (`ihs = [...]`) | `ihs = [d.add(metainfo=Ps[i].metainfo) for i in (0, 1)]` | `ihs = []` + `for i in (0, 1):` `ihs.append(d.add(metainfo=Ps[i].metainfo))` + `wait_checked(d, ihs[-1])` | same |
| all other existing lines | unchanged | unchanged | added only: `settle_queue`, `wait_checked` (helpers before `body_queue`), 4 settle calls (A, B, C, D), the A add-loop wait, the B verify/wait block (6 lines + comment) |

## Runs (uptime in each log; load generator container B74-C-load, 6 `yes` loops, removed by name after each run; host also busy with other workers)
- Before (unfixed, base): 5 of 5 PASS, no reproduction (ci-logs/swarm-B74-C-before-1..5.txt, load at start 21.7, 16.6, 6.0, 10.4, 5.8).
- After (final code): 10 of 10 PASS (ci-logs/swarm-B74-C-after-1..10.txt, swarm-p4-u8-queue-B74-C-after-*.log). 1-min load at start of each run:
  6.9, 62.7, 26.9, 17.8, 25.7, 24.5, 16.9, 14.4, 13.4, 37.8; at end: 51.6, 31.7, 19.8, 31.8, 29.9, 15.7, 13.4, 12.3, 39.4, 28.4;
  mid-run (per minute) samples run 9 to 80. Load was at or above 15 for most of every run but dipped to 11 to 14 in runs 1, 4, 5, 7, 8, 9
  at the low points (stated plainly; not every minute of every run was >= 15).
- Other u8 scenarios: none shares the touched code (`settle_queue`, `wait_checked` are used only by `body_queue`; `monitor` is untouched).

## Residual
`C.max_downloading_at_once` rs1 1 vs ref1 2 (1 run in 17, v2-7): the reference counted two torrents `download` in one 0.2 s poll
(most likely the completion hand-over of one torrent to the next). It is reference-side and in `monitor`, a shared helper whose counted
value I did not change (it would alter what is compared). Not seen in the 10 final runs.
