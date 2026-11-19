# BUG-72 fixer note (B64)

Cause: `tr_webseed_impl::drop` (`stop()`, clear of `Core::peer`, bandwidth take) ran without the session lock. The curl-thread data callback `on_data_received` runs under the session lock, passes `task_live`, then `Core::publish` calls the peer callback with the stored webseed address. Drop on the session thread could finish (address cleared, object freed) while that callback was inside `publish`: use-after-free window. Inherited from upstream: `~tr_webseed_impl` (libtransmission/webseed.cc) also runs `stop()`/frees without `tr_session::session_mutex_`, while `on_data_received` holds `session->session_mutex_` and calls `publish(this)`. For the UPSTREAM_BUGS note.

Fix (smallest): `Drop` takes `RecursiveRawGuard::new(core.session_mutex.clone())` first (recursive, so a caller already holding the lock is fine; lock order session lock then `Core::shared`, same as the curl thread, no inversion). One statement, no unsafe added or removed.

Fetch step: `run_steps` Fetch does not re-check liveness, but that is not this race (no free: it only starts a request through the session pointer, which outlives tasks; result callbacks find nothing via `with_peer`/`task_live`). Left as a wasted request after ban/drop; not fixed here.

Evidence: tests/bug72_regress.rs (`bug72WebseedDropWaitsForACallbackThatIsPublishing`): curl-side callback on another thread sleeps inside publish via a test callback; Drop on the session thread must not finish meanwhile. Seam: `#[cfg(test)] bug72_create` in webseed.rs. Before (unfixed, Linux container): FAILED "webseed was freed while a curl callback was still publishing" (ci-logs/gr-B64-BUG72-before.log); after: ok (-after.log). Also `webseed rw10 peer_mgr` filter: 54 passed (gr-B64-BUG72-webseed.log); clippy -D warnings (libtransmission) clean, fmt clean (gr-B64-BUG72-lint.log).

Unsafe: webseed.rs 0 before/after changes (0 removed, 0 moved). Test file adds 4 `unsafe` sites (each with SAFETY), test-only.
