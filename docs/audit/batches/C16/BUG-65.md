# BUG-65: flaky SessionTest_cacheTrimErrorGoesToOwningTorrent

Evidence: ci-logs/ci-C14-51b-run1-flaky.log: `cache.rs:347:54 index out of bounds: the len is 1 but the index is 1`, on thread '<unnamed>' (not the test thread), then "panic in a function that cannot unwind" (a session-thread closure). One failure; all other runs pass.

## Cause
Option (b): test race, not reproducible in production. No DEV row, no UPSTREAM_BUGS note, cache.rs unchanged (unsafe count 11 before and after).
- `Cache` is session-thread-only, as upstream (`peer_msgs.rs` and `webseed.rs` call `write_block` on the session thread).
- The test calls `cache.write_block` from the TEST thread. The write for torrent 9999 trims the span of the failing torrent: `write_contiguous` -> `tr_ioWrite` fails -> `set_local_error` + `tr_torrentStop` -> `run_in_session_thread`. Off the session thread this QUEUES `stop_now`; `stop_now` -> `session.rs` flush_torrent (-> `flush_span` -> `write_contiguous` over `blocks_[0..2]`, fails, `discard_torrent`).
- Meanwhile the test thread's `flush_biggest` calls `discard_torrent(owner)` (`blocks_.retain`), so `blocks_` shrinks from 2+ to 1 while the session thread is inside the copy loop of `write_contiguous` (cache.rs:347, `self.blocks_[iter]`, iter = 1, len = 1). A data race on one `Vec`.
- In production the same code is single-threaded: `run()` executes `stop_now` inline inside `tr_ioWrite`, i.e. re-entrantly under `write_contiguous` AFTER its copy loop. flush_biggest then either returns the error (caller is the owner) or calls the idempotent `discard_torrent` (other owner), and never indexes `begin..end` after the error. flush_span returns on error before `drain`. So no stale index is used.

## Change
- New `src/tests/cache_session_thread_test.rs` (registered in `tests/mod.rs`): `SessionTest_cacheTrimErrorOnSessionThreadIsDeterministic` runs the same scenario on the session thread (via `run_in_session_thread` + channel), so stop_now runs inline as in production. 20/20 passes; asserts all three writes return 0 and the torrent got the local error.
- A failing-before test is impossible: the original is a thread race (60 stress runs before: no reproduction of the panic; 1 unrelated "verify did not finish in 20 s" under load, run 1).

## Patch to hand to track B (cache_test.rs / BUG-63): applied in C16 after BUG-63 landed (commit "BUG-65: run cacheTrimErrorGoesToOwningTorrent on the session thread"; x20 all pass: ci-logs/gr-C16-BUG-65-cache_test-x20.log)
In `cacheTrimErrorGoesToOwningTorrent` do the cache work on the session thread, as the new test does: replace the body after `refs(...)`/`set_limit` setup by a closure run with `tr_session::run_in_session_thread(session, move || {...}, ())` with the pointers wrapped in `crate::shim::AssertSend`, results returned via `std::sync::mpsc` and `recv_timeout(30 s)`, then assert on the test thread.

## Evidence
- ci-logs/gr-C16-BUG-65-before.log (stress, existing test x60), ci-logs/gr-C16-BUG-65-after.log (`cargo test --lib cache`: 12 passed incl. new test; new test x20 0 failed; fmt OK; clippy -D warnings clean; devcheck 0 findings). line-check not needed (cache.rs unchanged).
