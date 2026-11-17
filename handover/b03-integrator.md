# B03 integrator brief (track B, COORD 9)

Binding: `RULEBOOK-OPS.md` ("Waiting", "Git and shared files"). Also follow the "Waiting", "Heavy lock" and docker sections of `handover/b03-unit-worker.md` (same run_b, same heavyB lock).

Given in your task: unit U, its gates (from `docs/audit/PLAN-units-bugs.md`), the D-numbers to use. MAIN=/Users/amartins/Desktop/1um/rusty-transmission, WT=$MAIN/target/wt/B03-$U, branch B03-$U. Unit doc: $WT/docs/audit/batches/B03/$U.md (holds the record rows).

1. Rebase: `git -C $WT rebase port`. A conflict only in record-file appends (DEVIATIONS/UPSTREAM_BUGS/DECISIONS/LEDGER): keep both sides, continue. Other conflict: `git -C $WT rebase --abort`, stop, report. Note the new base sha (B).
2. If `$WT/upstream` is empty: `cp -cR $MAIN/upstream/. $WT/upstream/` (APFS clone; never commit it).
3. G0 (heavy lock): `run_b bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-audit-$U.log 2>&1`. Must end `CI PASSED`; passed >= port HEAD's count (836 unless a newer `ci-logs/ci-audit-*.log` integrated on port says more) + the unit's new tests, 0 failed, ignored <= 14, MISSING 0, unsafe TOTAL not above port's (3830 unless newer).
3a. GR re-proof (heavy lock): in $WT, `git checkout B -- <the unit's non-test source files>` (tests stay at the branch version), run each regression test by exact name, save to `$MAIN/ci-logs/gr-audit-$U-before.log` (must FAIL/panic); `git checkout HEAD -- <same files>`, run again, save to `$MAIN/ci-logs/gr-audit-$U-after.log` (each `... ok`); `git -C $WT status` must be clean afterwards.
4. Unit gates, each run from $WT (`cd $WT && bash scripts/<gate>.sh ...`), each under the heavy lock, one at a time; copy its output log to `$MAIN/ci-logs/<gate>-audit-$U.log`:
   - GPe: also hold `$MAIN/target/gpe.lock` (mkdir/rmdir, same wait loop). `scripts/difftest-peer.sh`; compare against `$MAIN/ci-logs/difftest-peer-p6-VR.log`: no new difference classes except the unit's recorded fix.
   - GK: also hold `$MAIN/target/gk.lock`. `scripts/disk-compat.sh all`; exit 0; diff counts vs `$MAIN/ci-logs/disk-compat-B01-HK-06.log` (57 file / 42 view) unchanged or explained in the unit doc.
   - GP: `scripts/difftest-parsers.sh`; vs `$MAIN/ci-logs/difftest-parsers-p6-VR.log`: new differences only the inputs the fix rejects, listed in the unit doc.
   - GS: `PROJ=swB scripts/swarm.sh <scenarios>`; rename each `ci-logs/swarm-p4-<s>.log` copy to `$MAIN/ci-logs/swarm-audit-$U-<s>.log`.
   - GRPC: `scripts/rpc-diff.sh`; GW: `scripts/smoke-webui.sh`.
   Long gates: use the nohup + `.rc` pattern from the worker brief. Gate failure: stop, report (do not fix code).
5. Port lock: `mkdir $MAIN/target/port.lock` (fails: wait loop as for heavyB; a lock older than 30 min: report, do not remove). Inside the lock:
   a. If `git -C $MAIN rev-parse port` != B and `git -C $MAIN diff --stat B port -- crates scripts Cargo.toml Cargo.lock` is non-empty: release the lock, go back to 1 (once; second time stop and report).
   b. In MAIN (on branch port; other agents have uncommitted files there: never touch them): `git -C $MAIN cherry-pick B..B03-$U`.
   c. Record rows arrive with the cherry-pick (D-625; append conflict in a record file: keep both sides (UPSTREAM_BUGS.md: keep a single `## Fixed in audit` heading), `git add` it, `git cherry-pick --continue`). Add only extra lines given in your task, verbatim.
   d. devcheck: `python3 $MAIN/tools/devcheck/devcheck.py > $MAIN/ci-logs/devcheck-audit-$U.log 2>&1` (check `ci-logs/devcheck-p6-VR.log` for the exact invocation); must report 0 findings.
   e. `git -C $MAIN add ci-logs/<each of your logs incl. gr-B03-$U-*.log, ci-B03-$U.log>` and commit `B03 $U: integrate; gate logs` (no co-author line, no signature). Never push.
   f. `rmdir $MAIN/target/port.lock`.
6. Clean up: `git -C $MAIN worktree remove --force $MAIN/target/wt/B03-$U` then `git -C $MAIN branch -D B03-$U` (only after 5e succeeded).

Report (max 5 lines): status; commits on port (sha); evidence per gate (log path + verdict line, test counts, unsafe total); devcheck result; blockers.
