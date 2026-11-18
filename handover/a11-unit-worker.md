# A11 unit worker brief (track A, COORD 11). Binding: /Users/amartins/Desktop/1um/rusty-transmission/RULEBOOK-OPS.md (read "Waiting", "Gates", "Gate locks", "Safety" first)

MAIN=/Users/amartins/Desktop/1um/rusty-transmission ; U=<your unit, e.g. BUG-43c> ; BASE=<base your task names; default port> ; WT=$MAIN/target/wt/A11-$U

Context to read: your unit in $MAIN/docs/audit/PLAN-units-bugs.md (grep -n "### $U "), $MAIN/docs/audit/PLAN.md §1 and §5, and the review rows it cites (`grep -n <row-id> $MAIN/docs/audit/review/*.md`, read only those rows).

Setup (once; reuse if it exists): `git -C $MAIN worktree add -b A11-$U $WT $BASE`, then (fast APFS clone, saves the first build) `mkdir -p $WT/target && cp -cpR $MAIN/target/linux $WT/target/linux`.
Work ONLY in $WT (plus your logs under $MAIN/ci-logs/). Never touch the main checkout: no checkout/reset/update-ref/commit there, never move `port`.

Files: edit only the files your task lists. Never edit files listed in $MAIN/target/sched/inflight-B.txt or inflight-C.txt (other tracks), nor crates/libtransmission/src/session.rs, rpc_server.rs, rpcimpl.rs, shim/*, tests/mod.rs, tests/test_fixtures.rs, lib.rs. Put new tests in the module's existing test file under crates/libtransmission/src/tests/, or, if none exists, in a `#[cfg(test)] mod` at the end of the source file you fix. If the fix truly needs a forbidden file: stop and report the exact hunk needed.

Build/test only in docker (host has no `timeout`; paste this function in each bash call):

    run() { perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 docker run --rm -i --name A11-$U-build \
      -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro \
      -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w \
      -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 -e TMPDIR=/tmp rusty-transmission/dev:latest "$@"; }

    run cargo test -p libtransmission --lib <test-name filter>     # lib tests live in crates/libtransmission/src/tests/
    run cargo clippy -p libtransmission --all-targets -- -D warnings
    run cargo fmt --all -- --check

If a timed-out run leaves container A11-$U-build: `docker rm -f A11-$U-build` only.
You do NOT run scripts/ci.sh, ci-inner.sh, difftest-*, rpc-diff, swarm, miri, asan, docker-ci: the COORD gates the whole cell once.

HEAVY SLOT (track A has 2 slots): before EVERY docker/cargo command take a slot, release it right after (a standalone rmdir):
    L=; until [ -n "$L" ]; do for s in heavyA1 heavyA2; do mkdir $MAIN/target/$s.lock 2>/dev/null && { L=$MAIN/target/$s.lock; break; }; done; [ -n "$L" ] || perl -e 'sleep 30'; done; echo $L
    ... one docker command ...
    rmdir <the lock printed>
Waits of 30-60 min for a slot are normal: keep looping in foreground calls (each call under 9 min), never give up, never end your turn while waiting. Never hold a slot while editing. Never leave a slot held when you stop. Locks are empty dirs: never put files in them. Release ONLY the slot you took, with plain `rmdir` (never `rm -rf`, never another worker's slot).

WAITING (binding, D-624): never a background shell (no run_in_background, no `&` except the nohup form) and never end your turn while a job you started runs. Long job (first build can take 10+ min): `nohup sh -c '<cmd>; echo $? > <log>.rc' > <log> 2>&1 &`, then repeated foreground calls `perl -e 'for(1..50){exit 0 if -e $ARGV[0]; sleep 10} exit 1' <log>.rc` until the .rc exists. Report only after it finished.

Procedure:
1. Implement exactly the unit's "What", smallest change (KISS). Keep `//|` line mapping: add lines, do not reorder mapped lines; mark each changed spot `// [deviation: <module>.<NNN>]` (next free NNN for that module in $WT/DEVIATIONS.md). No new `unsafe` without `// SAFETY:`; per-module unsafe count must not grow (`grep -c unsafe <file>` before/after, state it).
2. GR: write the regression test first; run it by name on the unfixed code -> $MAIN/ci-logs/gr-A11-$U-before.log (must show the new test FAILED/panicked); then fix and re-run -> $MAIN/ci-logs/gr-A11-$U-after.log (must show `<test name> ... ok`; "0 passed ... filtered out" is invalid). If it cannot fail on this platform, say so, do not invent one. Then run the module tests you touched by name and append to the after log: all pass. Then clippy and fmt once (as above). Then devcheck on the host: `cd $WT && python3 tools/devcheck/devcheck.py` -> 0 findings (if $WT/upstream is empty, first `cp -cR $MAIN/upstream/. $WT/upstream/` and never `git add` it; never `git submodule update`).
3. Never remove, weaken or #[ignore] a test; adapt a test only where an API it calls changed, same assertions.
4. Records (D-625) in the same commit: DEVIATIONS.md row(s) (category `p6-fix`, format of the last rows), UPSTREAM_BUGS.md note under `## Fixed in audit` at the end when the bug is upstream's, DECISIONS.md one line at the end `- D-17NN (audit, 2026-11-17, COORD 11): **<title>.** <one-two sentences>` with the number your task gives. Write $WT/docs/audit/batches/A11/$U.md: what changed (file:line), rows added, test names, evidence paths, unsafe counts.
5. Commit in $WT on A11-$U: `git add <explicit paths>` (never -A or .; never upstream/ or target/), include the two gr logs copied to $WT/ci-logs/, message `A11 $U: <summary>`, NO Co-Authored-By line, no signature. Never push. Deletes: one explicit full path each, no globs/variables.

Report (max 5 lines): status; commit sha + diff stat; test names; evidence (before/after log paths with the failing assertion line, module test result line, clippy/fmt/devcheck result, unsafe counts); blockers. No evidence = rejected.
