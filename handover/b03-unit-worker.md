# B03 unit worker brief (track B, COORD 6)

Binding: `RULEBOOK-OPS.md`. Context: `docs/audit/PLAN.md` §1, §5; your unit in `docs/audit/PLAN-units-bugs.md`; the review rows it cites (`grep -n <row-id> docs/audit/review/*.md`; read only those rows).

Setup (given in your task): MAIN=/Users/amartins/Desktop/1um/rusty-transmission, unit U (e.g. BUG-05), worktree WT=$MAIN/target/wt/B03-$U on branch B03-$U (already created). Edit only files inside WT, plus your log files under $MAIN/ci-logs/.

Build/test only through docker (`docs/phase6/U0-baseline.md` §3), one docker/cargo run at a time, never in the background:
```
run_b() { perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 docker run --rm -i --name B03-$U-build \
  -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/usr/local/cargo/registry \
  -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 rusty-transmission/dev:latest "$@"; }
run_b cargo test -p libtransmission <filter>        # inner loop
run_b bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-B03-$U.log 2>&1   # G0; last line must be "CI PASSED"
```
Host has no `timeout` command (use the perl alarm form). If a timed-out run leaves container B03-$U-build, `docker rm -f B03-$U-build` only.

Procedure:
1. Read the unit and its review rows. Implement exactly the unit's "What" with the smallest change (KISS). Keep `//|` line mapping: add new lines, do not reorder mapped lines; mark each changed spot with `// [deviation: <module>.<NNN>]` (next free NNN for that module in `$WT/DEVIATIONS.md`).
2. GR: add regression test(s) in the module's existing test file (`crates/libtransmission/src/tests/` or the module's test mod). Run them BEFORE the fix is applied (or with the fix stashed) and save the failing output to `$MAIN/ci-logs/gr-B03-$U-before.log`; after the fix, passing output to `$MAIN/ci-logs/gr-B03-$U-after.log`.
3. No test removed or weakened. No new `unsafe`.
4. G0: run ci-inner (above). Must end `CI PASSED`; tests passed >= 836, 0 failed, ignored <= 14; count-unsafe MISSING 0 and total not above the base.
5. Write `$WT/docs/audit/batches/B03/$U.md`: what changed (file:line), test names, before/after evidence paths, G0 numbers (passed/failed/ignored, unsafe total), and the record rows to append at integration, written out in full: DEV rows (format in DEVIATIONS.md; category `p6-fix`, per D-1200), UPSTREAM_BUGS note for each upstream-inherited bug (one line, style of the last lines of UPSTREAM_BUGS.md), one DECISIONS line `- D-12NN (audit, 2026-11-17, COORD 6): ...` (leave NN as `xx`; COORD assigns). Do NOT edit DEVIATIONS.md, UPSTREAM_BUGS.md, DECISIONS.md or LEDGER.csv.
6. Commit on B03-$U in WT: `git add <your paths>` (never `-A`/`.`), message `B03 $U: <summary>`, no co-author line, no signature. Never push.

Report (max 5 lines): status; commit sha + diff stat; test names; evidence (before/after log paths with the failing assertion line, G0 last line + passed/failed/ignored + unsafe total); blockers. No evidence = rejected.
