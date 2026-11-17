**D-628 (supersedes lock text below): locks are empty dirs only (`mkdir <full path>` / standalone `rmdir <full path>`, no owner files). Gate locks: target/gk.lock, target/gpe2.lock, target/gdc.lock. No heavy slot locks: the COORD counts slots (quota 2). Never touch target/gpe.lock or target/heavyB2.lock.**

# B03 unit worker brief (track B; COORD 9, revised from COORD 6)

Binding: `RULEBOOK-OPS.md` (read its "Waiting" section first). Context: `docs/audit/PLAN.md` §1, §5; your unit in `docs/audit/PLAN-units-bugs.md`; the review rows it cites (`grep -n <row-id> docs/audit/review/*.md`; read only those rows); a fix plan `docs/audit/batches/B03/plan-$U.md` if it exists (its "COORD rulings" are binding).

Setup: MAIN=/Users/amartins/Desktop/1um/rusty-transmission, unit U (e.g. BUG-27), WT=$MAIN/target/wt/B03-$U, branch B03-$U. If WT does not exist: `git -C $MAIN worktree add $WT -b B03-$U B03` (from the batch branch `B03`, D-1207). If `$WT/upstream` is empty (devcheck needs it): `cp -cR $MAIN/upstream/. $WT/upstream/`; never run `git submodule update` (it fetches from the network). Edit only files inside WT, plus your log files under $MAIN/ci-logs/.

Waiting (binding): never use a background shell or `&`; never end your turn while a job you started runs. Every command in the foreground (Bash timeout up to 600000 ms). A job longer than ~9 min: `nohup sh -c '<cmd>; echo $? > <log>.rc' > <log> 2>&1 &` then block on it with foreground calls (`perl -e 'for(1..53){exit 0 if -e $ARGV[0]; sleep 10} exit 1' <log>.rc`, repeated) until `<log>.rc` exists; report only after it finished.

Heavy lock (track B quota 2, D-1207): every docker or cargo run holds one of `$MAIN/target/heavyB.lock` or `$MAIN/target/heavyB2.lock`. Acquire: `perl -e 'for(1..53){for(@ARGV){if(mkdir $_){print "$_\n";exit 0}} sleep 10} exit 1' $MAIN/target/heavyB.lock $MAIN/target/heavyB2.lock` (prints the lock you got; exit 1 = repeat the call; waits of 30-90 min are normal, never give up). Then `echo "B03-$U $(date)" > <lock>/owner`. Release right after the run: `rm <lock>/owner; rmdir <lock>`. Never edit while holding it.

Build/test only through docker (`docs/phase6/U0-baseline.md` §3):
```
run_b() { perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 docker run --rm -i --name B03-$U-build \
  -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/usr/local/cargo/registry \
  -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 rusty-transmission/dev:latest "$@"; }
run_b cargo test -p libtransmission <filter>        # inner loop
```
Host has no `timeout` command (use the perl alarm form). If a timed-out run leaves container B03-$U-build, `docker rm -f B03-$U-build` only.

Procedure:
1. Read the unit and its review rows. Implement exactly the unit's "What" with the smallest change (KISS). Keep `//|` line mapping: add new lines, do not reorder mapped lines; mark each changed spot with `// [deviation: <module>.<NNN>]` (next free NNN for that module in `$WT/DEVIATIONS.md`).
2. GR: add regression test(s) in the module's existing test file. Run them by name BEFORE the fix (fix stashed or not yet applied) and save the output to `$MAIN/ci-logs/gr-B03-$U-before.log` (must show each new test FAILED or panicked); after the fix, to `$MAIN/ci-logs/gr-B03-$U-after.log` (must show each new test name with `... ok`; a log with "0 passed ... filtered out" is invalid: fix the filter). If a test cannot fail before the fix on this platform, say so; do not invent one.
3. No test removed or weakened. No new `unsafe`.
4. No G0, no ci.sh, no differential gates (user ruling D-626: gates run per batch). Run the tests of every module you touched by name (`run_b cargo test -p libtransmission <module>_test`) -> append to the after log; all pass. Run devcheck on the host in WT (`cd $WT && python3 tools/devcheck/devcheck.py`): 0 findings. Run `run_b cargo clippy -p libtransmission --all-targets -- -D warnings` and `run_b cargo fmt --check` once at the end (same heavy lock).
5. Write `$WT/docs/audit/batches/B03/$U.md`: what changed (file:line), test names, before/after evidence paths, module test counts, and the record rows to append at integration, written out in full: DEV rows (format in DEVIATIONS.md; category `p6-fix`, per D-1200), UPSTREAM_BUGS note for each upstream-inherited bug (one line, style of the last lines of UPSTREAM_BUGS.md), one DECISIONS line `- D-12NN (audit, 2026-11-17, COORD 9): ...` (NN given in your task). Per D-625 (OWNER) also write all record rows on your branch BEFORE G0 (ci-inner runs devcheck, which fails on `[deviation:]` tags without a row): append DEV rows to `$WT/DEVIATIONS.md`, the UPSTREAM_BUGS note(s) to `$WT/UPSTREAM_BUGS.md` (section `## Fixed in audit` at the end; create the heading if missing), a LEDGER.csv row only if the unit doc requires one, and your DECISIONS line(s) to `$WT/DECISIONS.md` with the D-number(s) your task gives (end of file). Commit them with your fix.
6. Commit on B03-$U in WT: `git add <your paths>` (never `-A`/`.`), message `B03 $U: <summary>`, no co-author line, no signature. Never push.

Report (max 5 lines): status; commit sha + diff stat; test names; evidence (before/after log paths with the failing assertion line, module test result lines, devcheck line, clippy/fmt result); blockers. No evidence = rejected.
