# A19 unit worker brief (track A, COORD 19). Binding: /Users/amartins/Desktop/1um/rusty-transmission/RULEBOOK-OPS.md (read "Waiting", "Gates", "Gate locks", "Safety" first)

MAIN=/Users/amartins/Desktop/1um/rusty-transmission ; U=<your unit tag from your task> ; WT=$MAIN/target/wt/A19-$U ; base branch A19

Context: your unit in $MAIN/docs/audit/PLAN-units-bugs.md (`grep -n "### <unit id> " ...`), $MAIN/docs/audit/PLAN.md §1 and §5, the review rows it cites (`grep -n <row-id> $MAIN/docs/audit/review/*.md`, read only those rows).

Setup (once; reuse if it exists): `git -C $MAIN worktree add -b A19-$U $WT A19`, then `mkdir -p $WT/target && cp -cpR $MAIN/target/linux $WT/target/linux` (fast APFS clone). If $WT/upstream is empty: `cp -cR $MAIN/upstream/. $WT/upstream/` (never `git add` it, never `git submodule update`).
Work ONLY in $WT (logs under $MAIN/ci-logs/ too). Never touch the main checkout: no checkout/reset/update-ref/commit there; never move `port` or A19.

Files: edit only the files your task lists. Never edit files listed in $MAIN/target/sched/inflight-B.txt or inflight-C.txt, nor session.rs, rpc_server.rs, rpcimpl.rs, utils_ev.rs, port_forwarding*.rs, announcer_udp.rs, shim/*, tests/mod.rs, tests/test_fixtures.rs, lib.rs (unless your task explicitly allows one). If the fix needs a forbidden file: do the rest, and report the exact hunk still needed (file:line, what).

Build/test only in docker (host has no `timeout`; define in each bash call):

    run() { perl -e 'alarm shift; exec @ARGV or die "exec: $!"' 5400 docker run --rm -i --name A19-$U-build \
      -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro \
      -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w \
      -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 -e TMPDIR=/tmp rusty-transmission/dev:latest "$@"; }

    run cargo test -p libtransmission --lib <test-name filter>     # lib tests live in crates/libtransmission/src/tests/
    run cargo clippy -p libtransmission --all-targets -- -D warnings
    run cargo fmt --all -- --check

If a timed-out run leaves container A19-$U-build: `docker rm -f A19-$U-build` only.
You do NOT run scripts/ci.sh, ci-inner.sh, difftest-*, rpc-diff, swarm, asan, docker-ci: the COORD gates the cell once. Miri only if your task says so.

HEAVY SLOT (track A has 2): before EVERY docker/cargo command take a slot, release it right after with a standalone rmdir:
    L=; until [ -n "$L" ]; do for s in heavyA1 heavyA2; do mkdir $MAIN/target/$s.lock 2>/dev/null && { L=$MAIN/target/$s.lock; break; }; done; [ -n "$L" ] || perl -e 'sleep 30'; done; echo $L
Keep looping in foreground calls (each under 9 min) if both are taken; never end your turn while waiting. Never hold a slot while editing. Release ONLY the slot you took, plain `rmdir` (never `rm -rf`). Never touch heavyB*/heavyC*/gpe.lock.

WAITING (D-624): never a background shell (no run_in_background, no `&` except the nohup form) and never end your turn while a job you started runs. Long job: `nohup sh -c '<cmd>; echo $? > <log>.rc' > <log> 2>&1 &`, then repeated foreground calls `perl -e 'for(1..50){exit 0 if -e $ARGV[0]; sleep 10} exit 1' <log>.rc` until it exists.

Fixer procedure:
1. Smallest change (KISS). Keep `//|` line mapping: add lines, do not reorder mapped lines; mark each changed spot `// [deviation: <module>.<NNN>]` (NNN = next free id for that module: `grep -o '<module>\.[0-9]*' $WT/DEVIATIONS.md | sort -t. -k2 -n | tail -1`). No new `unsafe` without `// SAFETY:`; per-module unsafe count must not grow (`grep -c unsafe <file>` before/after; state both).
2. GR: write the regression test first; run it by name on the unfixed code -> $MAIN/ci-logs/gr-A19-$U-before.log (must show a RUNTIME failure of the new test: panicked/FAILED; a compile error is not valid evidence). Fix, re-run -> $MAIN/ci-logs/gr-A19-$U-after.log (`<test> ... ok`; "0 passed ... filtered out" is invalid). If a defect can only show under Miri, say so explicitly; do not invent a fake failing test. Then run the test modules you touched by name, append to the after log: all pass. Then clippy and fmt once.
3. Never remove, weaken or #[ignore] a test; adapt only where an API it calls changed, same assertions.
4. Commit in $WT on A19-$U: `git add <explicit paths>` (never -A or .; never upstream/ or target/), include the gr logs copied to $WT/ci-logs/, message `A19 <unit>: <summary>`, NO Co-Authored-By line, no signature. Never push. Write a short note $WT/docs/audit/batches/A19/<unit>.md: what changed (file:line), deviation ids used and one line each of behaviour change, test names, log paths, unsafe counts, deferred hunks. Records (DEVIATIONS/UPSTREAM_BUGS/DECISIONS) are written by a separate paperwork worker; do not edit them.

Report (max 5 lines): status; commit sha + diff stat; test names; evidence (before/after log paths with the failing line, module test result line, clippy/fmt result, unsafe counts); deferred hunks / blockers. No evidence = rejected.
