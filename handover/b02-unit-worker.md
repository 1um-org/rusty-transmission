# B02 unit worker brief (track A, COORD 8)

Binding: `RULEBOOK-OPS.md` (read it; its "Waiting" section especially). Context: `docs/audit/PLAN.md` §1 (gate codes G*), your unit in `docs/audit/PLAN-units-hk.md` or `docs/audit/PLAN-units-bugs.md`; the review rows it cites (`grep -n '<row-id>' docs/audit/review/*.md`; read only those rows).

Setup: MAIN=/Users/amartins/Desktop/1um/rusty-transmission, unit U (given in your task). Create the worktree yourself: `git -C $MAIN worktree add $MAIN/target/wt/B02-$U -b B02-$U port`, then WT=$MAIN/target/wt/B02-$U. Edit only files inside WT (your unit's files), plus your own log files `$MAIN/ci-logs/*-B02-$U*.log`.

## Waiting (binding, D-624)
Never use a background shell (`run_in_background`) and never end your turn while a job you started runs. Foreground Bash calls only, timeout up to 600000 ms. A job longer than ~9 min: start it detached, `nohup sh -c '<cmd>; echo $? > <log>.rc' > <log> 2>&1 &`, then block in repeated foreground calls `perl -e 'for(1..16){exit 0 if -e "<log>.rc"; sleep 30} exit 1'` until `<log>.rc` exists. Report only after it finished.

## Heavy slots (cargo/docker/miri/soak runs)
Track A has 2 slots: dirs `$MAIN/target/heavyA1.lock`, `$MAIN/target/heavyA2.lock`. Before every heavy run take one (repeat this call until it prints a slot; the COORD may hold both for a while):
```
perl -e 'for(1..16){for $s ("heavyA1","heavyA2"){ if(mkdir "'$MAIN'/target/$s.lock"){print "$s\n"; exit 0} } sleep 30} print "none\n"; exit 1'
```
Release it right after the run: `rmdir $MAIN/target/heavyA1.lock` (or A2, the one you took). Never touch other locks (`gdc.lock`, `heavyC.lock`, ...). `scripts/disk-compat.sh` only while holding `$MAIN/target/gk.lock`, `scripts/difftest-peer.sh` only while holding `$MAIN/target/gpe2.lock` (D-628; `target/gpe.lock` is stale: leave it alone). Locks are empty dirs only: `mkdir <full path>` to take, a standalone `rmdir <full path>` command to release, no files inside, no other lock names (RULEBOOK-OPS.md "Gate locks"). docker-ci only while holding `$MAIN/target/gdc.lock`. swarm: `PROJ=swA`.

## Build/test (docker only; host has no `timeout`, use perl alarm)
```
run_b() { perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 docker run --rm -i --name B02-$U-build \
  -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/usr/local/cargo/registry \
  -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 rusty-transmission/dev:latest "$@"; }
run_b bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-B02-$U.log 2>&1   # G0; last line must be "CI PASSED"
```
A timed-out run leaving container B02-$U-build: `docker rm -f B02-$U-build` only. Other docker names you create start with `B02-$U-`.

## Procedure
1. Implement exactly the unit's "What", smallest change (KISS). Scripts/tools are not upstream ports: no `//|` mapping rules apply to them (D-1406).
2. Evidence that each fixed defect is fixed: the unit's acceptance check; for each bug row a before/after check (test or script run) saved to `$MAIN/ci-logs/gr-B02-$U-before.log` / `-after.log`.
3. No test removed or weakened. No new `unsafe`.
4. Gates (user ruling D-626, RULEBOOK-OPS "Gates"): run ONLY your unit's own tests/self-checks (regression check failing before / passing after; the tests of the crate or tool you touched, e.g. `run_b cargo test -p <crate>`, `python3 -m py_compile`, `bash -n`, `python3 tools/devcheck/devcheck.py`). NO ci.sh/ci-inner, NO differential gates (difftest-*, rpc-diff, disk-compat, swarm, soak, u11, miri), NO docker-ci: the COORD runs them once for the whole batch. Write in your unit doc which batch gates your unit names, with the exact commands.
5. Records (OWNER ruling D-625: devcheck is part of G0): BEFORE G0, append on your branch in WT your DECISIONS line (`- D-14NN (audit, 2026-11-17, COORD 8): ...`, number given in your task) to `$WT/DECISIONS.md`, plus any DEVIATIONS/UPSTREAM_BUGS/LEDGER rows your unit needs (tool/script bug rows need none, D-1406, unless the fix changes a product crate's behaviour). Write `$WT/docs/audit/batches/B02/$U.md`: changes (file:line), evidence paths with the key lines, G0 numbers, and the record rows you added.
6. Commit on B02-$U in WT: `git add <your paths>` (never `-A`/`.`), message `B02 $U: <summary>`, no co-author line, no signature. Never push.

## Integration: superseded by D-626 (do not integrate). Make ONE commit for your unit on your branch (squash your fix-ups: `git reset --soft <base>` is not allowed; use `git commit --amend` or ask the COORD). The COORD cherry-picks unit commits onto the batch branch `B02` and gates the batch. Old text kept for reference only:
1. In WT: `git rebase port`; rerun G0 (step 4) if port moved since your G0.
2. `mkdir $MAIN/target/port.lock` (fails = retry every 30 s; older than 30 min = report, do not remove). In MAIN: `git cherry-pick <your commits>` (record files come with them; on an append conflict keep both sides, `git add` those files, continue, then re-run devcheck: `python3 tools/devcheck/devcheck.py` must report 0 findings). Copy logs only if your unit doc cites them under `ci-logs/` and they are yours. `rmdir $MAIN/target/port.lock`.
3. Remove your build dir by explicit path only if asked.

Report (max 5 lines): status; commit sha(s) + diff stat; evidence (log paths + key lines, G0 last line + passed/failed/ignored + unsafe total); blockers. No evidence = rejected.
