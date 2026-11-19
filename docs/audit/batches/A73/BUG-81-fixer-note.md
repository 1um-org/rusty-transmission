# BUG-81 fixer note (A73-WS)

Cause: `rw10_webseed_golden.rs` parks the webseed in the session-thread thread-local `WS` and clears it only as the last statement of each test. When an assert fails first, the webseed outlives `tr_sessionClose`; its idle timer then reads the freed torrent (ASan heap-use-after-free `webseed.rs:303/424` -> `torrent.rs:1619`, D-6941 item 2).

Fix (test code only): `WsGuard(*mut tr_session)` with a `Drop` that clears `WS` on the session thread (never panics, so it is safe during unwind). Each test creates it right after the webseed is parked, as a local of the test body, so it drops before the fixture closes the session. No assertion, expectation, timing value or test name changed; no production code changed; no test removed.

Changed lines of existing tests: none changed or deleted. Added lines only (all in `rw10_webseed_golden.rs`):
- new `struct WsGuard` + `impl Drop` (above `struct Srv`): the guard.
- `let _ws_guard = WsGuard(this.session_);` after `start_webseed` in the five tests using it (Fetches..., TaskSpans..., Rejection..., BanWhile..., DropWhile...): release the webseed on every exit path.
- `let _ws_guard = WsGuard(session);` after `let session = this.session_;` in RequestBlocksDefersTheInlineFailureOfABadUrl (it parks inline in `on_session`): same reason. The guard is created before the inline park; clearing an empty `WS` is a no-op.
The existing explicit clears stay (the Ban/Drop tests clear mid-test on purpose).

Evidence (main checkout `ci-logs/`):
- before, injected panic before the first test's final clear: `asan-A73-BUG81-before.log`, `asan-A73-BUG81-before.out.log` -> ERROR: AddressSanitizer heap-use-after-free, `torrent.rs:1619` via `webseed.rs on_idle`.
- after, same injection: `asan-A73-BUG81-after-inject.log`, `.out.log` -> no AddressSanitizer error; only the injected panic fails (5 passed, 1 failed) plus the known harness leak (`shim/gtest.rs` begin).
- injection removed: module under ASan `asan-A73-BUG81-after.log` (6 passed); 10 parallel ASan runs of the module `asan-A73-BUG81-par10.log` (10/10 pass, 0 ASan errors); normal run `test-A73-BUG81.log` (6 passed); `clippy-A73-BUG81.log` clean (workspace, all targets, -D warnings, in docker); `cargo fmt --check` clean.
- Worktree needed `upstream/` copied in (empty submodule dir); untracked, not committed.
