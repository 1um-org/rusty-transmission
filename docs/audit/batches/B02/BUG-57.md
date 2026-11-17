# B02 BUG-57: soak and stall measurement tools

Scope: tools/soak (analyse, driver, sampler, panic_pattern), tools/u10c/measure.py, tools/u11/stall.py, plus one line in scripts/soak.sh (copies panic_pattern.py into soak-bin/tools). Product code unchanged. Record: DECISIONS.md D-1415.

## Changes (file:line, see D-1415)
- tools/soak/analyse.py: COUNTER_FOR keys by action, events `<ACTION>-FAILED` map to it (B7); `read(path, required=True)` returns None and section 7 prints MISSING (B8); section 7 uses PANIC_RE (B9).
- tools/soak/panic_pattern.py (new): PANIC_RE, shared by driver.py `log_panic_lines` and analyse.py section 7 (B9).
- tools/soak/driver.py: catalogue slice (B10); `sync_hold()` in `act_remove` and `act_readd` finally blocks (B11).
- tools/soak/sampler.py: `seen` read before `sample(rpc)` (B12).
- tools/u10c/measure.py: `start_new_session=True`, `os.killpg` TERM then KILL after 10 s, "[workload cut]" (B28).
- tools/u11/stall.py: maxgap updated before the completion break (B29); `undo()` helper, chaos_flap / chaos_ops / chaos_noise undo steps in finally (B30).
- scripts/soak.sh: cp of panic_pattern.py (needed by B9 in the frozen soak-bin).

## Evidence (unit level, no soak or u11 run)
- `ci-logs/gr-B02-BUG-57-before.log` / `-after.log`, produced by `scratchpad/bug57/checks.sh` (script kept out of the repo):
  - analyse.py on ci-logs/soak-p4: identical before and after (no VERIFY/LIMITS-FAILED events; no panic-pattern lines; the ABORTED lines are not panics). Expected change: none on this fixture.
  - small analyse fixture (VERIFY-FAILED, LIMITS-FAILED events, rs1.log removed, "announce aborted" plus "panicked at" in ref1.log): before reference column `n/a` x2, rs1 row `0 0 0 0`, ref1 panic count 2; after `2 (both reference daemons)`, `5 (both reference daemons)`, `MISSING`, ref1 panic count 1.
  - maxgap fixture (fake daemon, 30 s without progress then completion): `maxgap=0.0s` before, `maxgap=30.0s` after.
  - small-n catalogue, n in 0..40: mismatches before `(0,20) (1,21) (33..39 -> 32..34)`; after none.
  - py_compile OK for all six Python files; `bash -n scripts/soak.sh` OK.
- Not exercised by a fixture: B12 (sampler), B28 (measure cut, needs docker), B30 (chaos undo). Checked by py_compile and reading only.
- devcheck: `ci-logs/devcheck-B02-BUG-57.log`, findings 0 (run with upstream/ linked from MAIN, the worktree submodule is empty).

## G0 numbers
Not run by this worker (D-626): the COORD runs the batch G0.

## Batch gate commands (COORD runs once for the batch; hold one heavy slot)
```
MAIN=/Users/amartins/Desktop/1um/rusty-transmission
cd $MAIN/target/wt/B02-BUG-57 && ln -s $MAIN/target/linux target/linux   # release binary; target/ is git-ignored
U11_SECONDS=600 U11_LEECHERS=2 U11_MIB=16 U11_PIECE_KIB=512 U11_CHAOS=alt,seedlim,flap,noise U11_STALL_S=25 scripts/u11.sh up u11b57 $MAIN/target/linux/release && <wait for the run to finish, max 780 s> && scripts/u11.sh status u11b57 && scripts/u11.sh down u11b57
```
Accept: u11 run completes; RUN-OK lines carry maxgap; the summarize gap column is consistent with maxgap; no CHAOS-RESIDUE line unless a chaos undo failed (then report it); `down` collects ci-logs/u11-p4-u11b57*.log.

Review fix: scripts/soak-long.sh now copies tools/soak/panic_pattern.py into $BIN_DIR/tools (driver.py imports it). Proof: ci-logs/gr-B02-BUG-57-fix.log. u11/stall.py and u10c/measure.py do not import panic_pattern (no change needed).
