# BUG-112 run plan (written, not run). Container only (project swa), one heavy slot; never on the host.

Branch A106-D112. Test: `tests::bug112_regress` (needs `use crate::log::*;`, RC112 MUST-1; rustfmt-clean).
Logs: docs/audit/batches/A106/BUG-112-*.log. Delete the worktree's target dir afterwards.

## Uncommitted patches (apply with `git apply` at the repo root before EVERY build, in this order; none is committed; revert them before any commit)
The patches touch disjoint test files (checked: each `git apply --check` clean on the head).
1. docs/audit/batches/A106/BUG-95-locked-lines.patch
2. docs/audit/batches/A106/S4-locked-lines.patch
3. docs/audit/batches/A106/RW-19d-locked-lines.patch (as needed; skip only if its files are already on the checked-out tree)
4. docs/audit/batches/A106/HK-46-locked-lines.patch (from d4bb8952; test_fixtures.rs)
Without them the lib test binary does not compile against the Send-bound timers and the HK-46 lock change.

## Runs
1. Build the test binary once (`cargo test -p libtransmission --lib --no-run`) after the patches; one build per target dir at a time.
2. Base fail: base production = A106-J3 3acd1eec `session.rs` with the head test and hook. Take the head, then
   `git checkout 3acd1eec -- crates/libtransmission/src/session.rs` (uncommitted; the head's `tr_rpc_server::new` = new_unstarted + start with the hook inside `start`, so the hook runs before the old store at session.rs:8507).
   `cargo test -p libtransmission --lib tests::bug112_regress -- --nocapture --test-threads=1 > BUG-112-base-fail.log 2>&1`
   Expected: rc != 0; `panicked at crates/libtransmission/src/session.rs:8051` ("called `Option::unwrap()` on a `None` value", on S) and the assert "no reply to session-get ...". Restore: `git checkout A106-D112 -- crates/libtransmission/src/session.rs`.
3. Head pass: same command at the head 4afcb7bd+ (this unit's final commit). Expected rc 0, 1 passed (status 200, `"anti-brute-force-enabled":false`, then tr_sessionClose; first close of a session that never ran initImpl: a hang or panic there is the thing to look at, RC112 S8). Log BUG-112-head.log.
4. M1 mutation: `git apply docs/audit/batches/A106/BUG-112-M1.patch` on the head, same command -> BUG-112-M1.log. Expected rc != 0 for the base reason (hook runs while the field is None). `git apply -R` afterwards.
5. Module tests at the head: `rpc_server::` and `session::` filters (also tests::rw31d_web_listener, tests::rw18_regress, tests::bug101_h1_regress, tests::bug102_regress); unchanged vs base.
6. Repeat: `sh docs/audit/batches/A106/bug112-repeat.sh` in the container from the repo root: "bug112_regress: 20 of 20 passed" (per-run logs under target/bug112-repeat-N.log).
7. ASan, container, `scripts/asan.sh` filtered to bug112_regress: rc 0.
8. Hook absent from non-test builds: `git grep -n -B2 start_hooks crates/libtransmission/src/rpc_server.rs` (all under cfg(test)); release build + `grep -a -c start_hooks` on the rlib: 0.
9. `scripts/count-unsafe.sh`: production unsafe delta 0.
