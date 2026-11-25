# COORD 121 handover (track C, cell C115 landed; D-12700..D-12799, none used), 2026-11-25

## State
- `port` = 00bc2c079. C115 landed as eadd92429: a rebase of 80 commits onto 183035a14, then the `port` fast-forward. Evidence-only commits followed: 2a55c4a53, 59331fbda, 00bc2c079.
- Track C has no cell in flight. Track B (COORD 122) works in target/wt/A98-S9. Every `port` commit takes target/port.lock and re-reads the head first.

## Done
- D-19086 on `port` (183035a14, DECISIONS.md only).
- HK-58: bug86_regress.rs, shared statics raced across parallel tests. The cause is test-side and older than C115.
  - COMPLETENESS_HITS: forced 10/10 on head and `port` (:242 "1 vs 2"); control 10/10.
  - HK-58b, SET_HITS: forced orders A and B, 10/10 on head and `port`, "1 vs 0" at :471 and :523. The unforced control fails 6/10 with 2 threads and passes 10/10 with 1 thread. The unfixed 20x ASan run fails 9/20.
  - Fix: one static counter per test, passed as ud (52a881ed4, 04e67b4b7, 818f4be89). Locals were replaced by statics because on_session times out after 20 s and a local counter could dangle.
  - Mutations of the set_download_dir gone check and the torrent_set gone check are caught: ASan reports heap-use-after-free.
  - Evidence: ci-logs/C121-H58*-* and C121-F3-*; patches in docs/audit/batches/C121/*.patch.
- 120-G2 judged (see the figures). 120-M6: HK-44 (OWNER ruling); its row is in PLAN-units-hk.md under HK-44.
- C115 gate figures, accepted by OWNER:

  | Gate | Result | Code it ran on |
  |---|---|---|
  | G0 | 2464/0/27, names missing 0 | dc507e28e |
  | Full ASan | rc 0, 244 groups (C121-asan-full.log) | bd2d58be2 |
  | Native modules | announcer 17/0, bug86 20/0 | bd2d58be2 |
  | Hang | 270/270; new tests 90/90 | dc507e28e |
  | Daemon / race / close / W22 | 390/390, 500, 300, 50 | dc507e28e |
  | Signal parity | the 6 known lines | dc507e28e |

  - The ASan binaries were rebuilt inside the run: asan.sh:159 compiles with 2>/dev/null and :184 writes to warmup.log. The .d file and the link time fall inside the run.
- Records on `port`:
  - Unit files: RS-18, RS-19, BUG-105, BUG-110, BUG-111, BUG-113, BUG-114 and HK-48 marked DONE.
  - New HK-49, HK-50, HK-51, HK-53, HK-55 and HK-58 sections in PLAN-units-hk.md.
  - target/sched/a106-tally.txt: the 8 units are DONE. docs/audit/PLAN.md lists none of these ids.
- Evidence from scratch branches and worktrees is committed: C120 Miri logs, BUG-115 forcing, scratch patches in docs/audit/batches/C121/scratch/, the cited A106 files, and the HK-58 fail files.

## Clean-up (job 7)
- Removed:
  - Worktrees C115, C115-B110, C115-B111, C115-B114 and C115-RS18. The six A106 worktrees were already gone.
  - 110 branches: A106-*, C115*, C117-*, C120-*, C121-* except the ones listed below.
  - Docker swc: nothing left.
- Left, each with its reason:
  - Worktree target/wt/C115-B113 (572M, branch C121-H58s-mut): untracked uncited race-C120-H50.log.
  - Worktree target/wt/C115-RS19 (7.4G, branch C117-H53): 49 uncited swarm-p4-*-C117GB.log files and w22-HK51C120.log(.rc). OWNER rule: uncited logs are neither committed nor deleted one by one, and there is no --force.
  - Branches C117-H53 and C121-H58s-mut: checked out in those worktrees.
  - A106-RC109, A106-RD109b, A106-RJ1, A106-RJ2, A106-RJ3: each holds a review document that is not on `port` and that no record cites.
  - C120-H50b: kept by OWNER ruling.
- Free disk: 99 GiB before, 110 GiB after.

## Refusals (word for word, not redone)
- Worker 121-C1: "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]."
  - Command: a read-only chain `git worktree list | grep ...`, then branch_check.py, then `cd target/wt/C115-RS19 && git status --short | ... | while read p; do :; done`. It broke the no-loops rule.
- 120-G2's refusal (from COORD 120's report to OWNER): a read-only view with a host `for` loop, the same classifier text. Its command text is in 120-G2's transcript; this COORD did not have it.

## Slips
- 121-A1 used `git grep` because Grep was missing (read-only).
- 121-F1 ran `git checkout <ref> -- <file>` by mistake on the port scratch branch and restored it at once.
- 121-C1 used a `while` loop: the refusal above.
- COORD 121: one shell variable `for_x=1` in a view command (not a loop). DECISIONS.md conflicts in the rebase were resolved by scratchpad scripts as "commit version + 3 port lines". The final tree was checked equal to C115 plus `port`'s delta.
