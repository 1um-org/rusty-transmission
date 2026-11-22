# BUG-101 H1 run plan (worker 109-J3; written, not run). Container, project swa, one heavy slot.

Commits on branch A106-J3: 5936a64e (hook + test, call still on the constructing thread) and 48e6598d (the move).
Test: `tests::bug101_h1_regress::bug101_h1_bandwidth_group_read_runs_on_the_session_thread_under_the_lock`.

1. Base-fail: check out 5936a64e in a worktree (or `git -C <wt> checkout 5936a64e -- crates`), then in the container
   (`COMPOSE_PROJECT_NAME=swa`, the existing dev image, the repo mounted, its own CARGO_TARGET_DIR):
   `cargo test -p libtransmission --lib bug101_h1 -- --test-threads=1 --nocapture`
   Expected: 1 failed (`bandwidthGroupRead ran on the constructing thread` at the first assertion; the record is D, no lock).
2. Head-pass: same command at 48e6598d. Expected: 1 passed.
3. Non-regression at head (same container): `cargo test -p libtransmission --lib session::` and `bug101`, `bug102`, `bug103`,
   `bug104`, `rw19d`, `bandwidth`, `rpc` filters; all unchanged vs base.
3b. One UNFILTERED run of the full lib test binary at head: `cargo test -p libtransmission --lib -- --test-threads=1`; `bug101_h1_regress` must pass in it (guards the reused-address records, M-1).
4. ASan: `scripts/asan.sh test` filtered to the same names, rc 0.
5. Unsafe count: `scripts/count-unsafe.sh` session.rs: -1 vs fdbc0fde (the call block at the old 4661 is gone; the call sits in the
   init closure's existing unsafe block; no new `unsafe`). The test hook adds no unsafe.
Save logs as docs/audit/batches/A106/J3-*.log. Delete the worktree's target dir afterwards.
