# A11 FU: run evidence for B02 "code-checked only" items (BUG-61, BUG-59 B25)

## BUG-59 B25 (tools/depgraph/depgraph.py)
- `assign()` moved from a closure inside `graph()` to module level (explicit `plan, names, mods`); the two call sites pass them.
- Real bug found by the fixture: the memoised test-wave walk returned a cycle member cached while its partner was still open, so waves depended on name order (`t_y` got 2 or 4 depending on entry). Fixed: test waves are the least fixpoint `wave = max(waves of deps)` (order-independent, also across test cycles).
- Fixtures: `tools/depgraph/fixtures/test-chain-dag.json`, `tools/depgraph/fixtures/test-cycle-cached.json`; runner `tools/depgraph/test_assign.py` (all permutations of names; exit 1 on mismatch). Before fix: cycle fixture 2 distinct results; after: 1.
- Scratch `graph` run in `target/depgraph-check` (temp copy; real LEDGER.csv/DEPGRAPH.md/docs/depgraph.dot not written): DEPGRAPH.md and docs/depgraph.dot identical to port's.
- Evidence: `ci-logs/fu-A11-BUG-59.log`.
- Note: the port's LEDGER.csv wave column differs from a fresh `graph` run (about 30 rows), with the port's unmodified depgraph.py giving the same fresh output. Not touched here; the owner should decide whether the committed LEDGER needs regenerating.

## BUG-61 (tools/difftest)
- Rust `difftest-lib` / `difftest-peer` with fd 1 closed: found that Rust's runtime re-opens a closed fd 1 as /dev/null before main, so records were silently dropped with exit 0. Fixed: both bins refuse when `/proc/self/fd/1` is `/dev/null` (exit 2, message). Fd-1-to-file and pipe still work.
- C++ `cpp-driver` HARNESS path: NOT exercised. The reference image `rusty-transmission/reference:4.1.4` is absent, so the driver cannot be rebuilt from `tools/difftest/cpp/`. The prebuilt `target/difftest/cpp-driver` predates `harness_common.h` (missing input segfaults instead of exit 2). `driver_peer_session.inc` aborts remain code-checked only.
- Evidence: `ci-logs/fu-A11-BUG-61.log` (run 1 pre-fix, run 2 post-fix with exit codes).

## Gates
- `python3 -I tools/depgraph/test_assign.py`: exit 0.
- `cargo build -p difftest` in docker: ok (rc 0). `unsafe` counts: difftest-lib.rs 1, difftest-peer.rs 6 (unchanged; guard adds none).
