# C77: rebase of C61 onto port

- Base: `port` 35e0e9e1 (C77: start record (D-8300)), merge-base 7ef247e7.
- Old head: C61 58d562a9 (35 commits). Rebased head before this record: dc8fc247 (35 commits, same order, no commit dropped or squashed).
- Done in `target/wt/C61` only (`git rebase port`); `port` not touched.

## Conflicts (5 files, D-683: both sides' intent kept)

| File | Commit | Resolution |
|---|---|---|
| DECISIONS.md | 0a7a9cbb RW-31a/b records | append conflict: port's rows, then C61's rows; no duplicate lines; diff vs port is additions only. |
| crates/daemon/src/daemon.rs | 245e86d5 RW-25 rewrite | took the RW-25 rewritten file and carried port's RW-17 change (5cb3cb11) into it by intent (list below). |
| DEVIATIONS.md | 7f28b94e RW-25 records | append conflict: port's bitfield.005/006 and global.002/003 rows kept, C61's daemon.257 appended; C61's in-place row updates (tr_lpd.017, daemon.109/156/200, timer_ev.001-004, tr_udp.116) applied unchanged; no duplicate lines. |
| UPSTREAM_BUGS.md | 7f28b94e RW-25 records | append conflict: port's BUG-73 section and UB-rpc_server-001 kept; C61's daemon.cc ev_base_ line placed in the "fixed in audit" list right after the BUG-72 line (where C61 put it), not after port's new sections; no duplicates. |
| docs/audit/batches/P02/c61-test-changes.md | c3688206 C77 | add/add: port's file (8acfa674, unchanged since) equals the base copy C61 started from, so C61's version was taken; the later C77 commits then applied cleanly. Result = port's content with row 7 replaced by C61's corrected rows 7a-7e, plus rows 8 and 9, the +1 timer_test count (RW31_timerArmedInCallbackUsesCurrentTime) and the corrected summary; no row lost. |

rpc_server.rs, session.rs, session_modes.rs, LEDGER.csv and docs/audit/PLAN-units-rewrites.md merged without conflicts.

Tree check: every file that differs between 58d562a9 and the rebased head was changed by port since 7ef247e7; every file that differs between port and the rebased head was changed by C61. Record files: lines removed vs port = lines C61 removed vs base (DEVIATIONS 8, LEDGER 3, others 0), lines added equal C61's additions.

## daemon.rs: port fixes carried into the RW-25 code

`git log 7ef247e7..port -- crates/daemon/src/daemon.rs` gives one commit:

- 5cb3cb11 A63 RW-17 (session C-API takes references, D-6930/D-6931): three call sites.
  - `tr_sessionGetRawSpeed_KBps(session, dir)` now takes `Option<&tr_session>`: in `raw_speed_on_session_thread` the call is `tr_sessionGetRawSpeed_KBps((session_p.get() as *const tr_session).as_ref(), dir)`, as on port.
  - `tr_sessionSaveSettings` now takes `(&tr_session, &[u8], &tr_variant)` and is safe: both 1:1 call sites (start and stop) are one `SessionRef::save_settings` helper in the rewrite; it now passes `config_dir` bytes directly (no `c_str`), with no `unsafe` block.
  - Tests: RW-17 added no daemon test; its daemon checks were the daemon crate tests, re-run below.

## Cargo.lock and vendor

`cargo metadata --offline --locked` rc 0 and `cargo update -w --offline` ("Locking 0 packages"): Cargo.lock unchanged. `git diff 58d562a9 HEAD -- Cargo.lock vendor Cargo.toml */Cargo.toml` is empty, so Cargo.lock and vendor/ are identical to C61's pre-rebase versions; mio stays 1.2.5. `cargo vendor` was not re-run: .cargo/config.toml asks for it only after a Cargo.lock change, and port changed no Cargo or vendor file since 7ef247e7.

## Test names

`ci-logs/C77-rebase-testnames.txt` (source scan of crates/ and tools/):
`port=1369 old_c61=1324 rebased=1394 missing=0`. Two path moves, test present on the rebased head: `sigfd_is_closed_once` (daemon.rs -> daemon_posix.rs, RW-25) and `unrun_done_closure_dropped_off_thread_leaves_counts` (tests/ip_cache_test.rs -> ip_cache.rs, moved on port by A68 BUG-75). `cargo test -- --list` across three revisions was not run (it needs three builds).

## Build, clippy, fmt, module tests

- `scripts/dev.sh`: `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings` (ci-inner.sh line), `cargo fmt --all --check`: all pass, rc 0 (`ci-logs/C77-rebase-build.log`).
- Module tests (`ci-logs/C77-rebase-modtests.log`): rc 0. `cargo test -p daemon`: 16 passed, 0 failed (5 + 2 + 7 + 2 over its binaries). `cargo test -p libtransmission --lib -- rpc_server:: session:: tests::session_test tests::session_alt_speeds_test tests::timer_test`: 70 passed, 0 failed, 2 ignored (TimerTest_DISABLED_*, ignored upstream as well); per module rpc_server 13, session 4, session_test 20, session_alt_speeds_test 6, timer_test 27. ci.sh not run (batch gate is the COORD's).

