# COORD 5 handover (track A, B01 end; interrupted before wave end)

## State
HK-06 is integrated on `port` (2bf4bfe, 3a09803, 10ce2c5, 84d225f). An UNS-00 follow-up fix is in d472cab. The docs follow-up for D-621/D-622 is in 459beb6. B01's batch-end gates (ci.sh + docker-ci, both platforms) were still running when COORD 5 was ended. A haiku worker was running them in worktree `target/wt/HK-06` (detached at d472cab), holding `target/gdc.lock` during docker-ci. When it finishes it copies `ci-B01-final.log`, `docker-ci-B01.log`, `docker-build-B01-<arch>.log` and `docker-smoke-B01-<arch>.log` to `ci-logs/` and commits "B01 batch end: ci.sh and docker-ci logs (d472cab)".

## Done
- HK-06: review (haiku) had 2 points. Accepted: a Miri `timeout` row now fails the gate (10ce2c5, D-1101). Overruled: the smoke-webui poll is kept (D-1102). D-1100 covers the Miri known sites and D-1103 the asan leak gating. `docs/audit/asan-allow.txt` has no rows: buffer_test leaks are harness only, so there is **no new BUG unit**. Evidence logs are committed in 84d225f.
- D-1104 (d472cab): `.gitignore` (`debug`, `target`) had hidden 6 vendored files: vendor/syn/tests/debug/{gen,mod}.rs and vendor/cc/src/target/{apple,generated,llvm,parser}.rs. Every fresh checkout failed ci.sh [b] (cargo checksum). The files were restored byte-exact and `!/vendor/**` was added. The OWNER was told that tracks B and C must rebase onto d472cab.
- D-621/D-622 (459beb6): BUG-56..61 are in B02 (PLAN.md §6-§8; schedule.md B02a/B02b), and tasks.csv rows T179-T192 are appended (report.py.md dropped). `check-coverage.py`: `tasks 192 done 192 missing 0`.

## Next
1. Check `git log port` for the batch-end log commit. If it is missing, check that no ci/docker process runs (`ps`) and that `target/gdc.lock` is free (report it if older than 2 h), then re-run the gates as in the step above: ci.sh must show CI PASSED with >=836 passed, 0 failed, <=14 ignored, unsafe 3830, MISSING 0, devcheck 0 and deny ok; docker-ci must end with DOCKER-CI PASS.
2. Then write `handover/audit-batch-B01.md` per `handover/coord-brief-audit-batch.md` (units: HK-01..HK-06, HK-09, HK-11, UNS-00; HK-12 belonged to COORD 3). Set the unit status column in docs/audit/PLAN.md and close the wave 2 table in `handover/audit-batch-B01-wip.md`.
3. Update `docs/audit/PLAN-units-bugs.md` line 359 ("not yet slotted"): BUG-56..61 are now in B02 (D-621).
4. Remove worktree `target/wt/HK-06` (`git worktree remove`, explicit path) and branch `B01-HK-06` (`git branch -d`).
5. Empty `target/sched/inflight-A.txt` after that.

## Gotchas
- docker-ci's per-step logs use fixed `p5` names; copy them to `B01` names.
- Rulebook: commits have no co-author line, which overrides the batch brief.
- Main tree has untracked files from tracks B and C (`ci-logs/gr-*`, `handover/audit-batch-B03-wip.md`, `B04a-wip`, `b03-unit-worker.md`): never add them.
- D- block D-1100..D-1199; used D-1100..D-1104.
