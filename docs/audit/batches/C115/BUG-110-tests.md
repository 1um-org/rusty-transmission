# BUG-110 test scan (C115-F5)

Scanned: every test that creates a `tr_web` (`tr_web::create`), a `tr_verify_worker`, or the daemon's `tr-signals` thread
(`grep` over `crates/`), for a deliberate panic on the curl, verify or tr-signals thread, or a reliance on today's discard,
hang or blocked-signal behaviour.

Result: none found. No existing test changes.

- `tests/bug99_web_fetch_regress.rs`: its mediator panics in `bind_address_V4/V6` and `proxyUrl`, which `fetch` calls on the
  caller's thread (and the test asserts they are never reached). Not the curl thread.
- `verify.rs` `p6_worker_tests` (4 tests): the mock mediators never panic; `panic!` there is the test's own timeout on the
  test thread. `dropping_the_worker_waits_for_the_running_verify` waits in `on_verify_started` (sleeps), no panic.
- `crates/daemon/tests/rw31e_daemon.rs`: samples `/proc` signal masks of `tr-signals`; the thread never panics.
- Session/torrent tests that start a verify worker use non-panicking mediators.

New tests (child process, Linux container only, `tests/bug110_regress.rs`):
`bug110_curl_thread_panic_aborts`, `bug110_verify_thread_panic_aborts`. No tr-signals case (the sigmask call cannot be made
to fail from a test).
