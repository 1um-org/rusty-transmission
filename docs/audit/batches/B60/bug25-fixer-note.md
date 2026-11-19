# bug25 test isolation (B60)

Test `announcer_udp::bug25_tests::bug25_unspec_request_fails_only_when_no_other_family_is_up` failed under `cargo test -p libtransmission --lib announcer_udp -- --test-threads=N` (N>1; 16 of 16 runs before, `ci-logs/gr-B60-bug25-before.log`, panic at announcer_udp.rs:2034).

Cause: `.cargo/config.toml` forces `RUST_TEST_THREADS=1` through the environment only; a `--test-threads=4` argument (the toolkit's way to run tests, and the CI-style runs) overrides it. The test builds `connection_expiration_time = tr_time() + 60` from the cached global clock (an atomic, 0 until something updates it) and then `on_connection_response` compares against `tr_time()` again. The `AnnouncerUdpTest` fixture tests (tests/announcer_udp_test.rs, `SetUp` -> `tr_timeUpdate(shim::time_now())`) run on other threads and jump the clock to the wall time in between, so the "connected" IPv4 family looks expired and the UNSPEC request fails.

Fix: both bug25 tests hold `shim::gtest::global_state_lock()` (the lock the fixture takes in `__new`) for their body, so they never overlap a fixture test. No retry, no sleep. C58 union-read lines untouched. The file is src/announcer_udp.rs (module `bug25_tests`), 4 added lines.

Evidence: `ci-logs/gr-B60-bug25-after.log`: 30 consecutive passes of `announcer_udp` (25 passed each) with `--test-threads=4`, plus one default run (threads=1) ok.
Unsafe: unchanged. Open: other tests that call `tr_timeUpdate` without the lock (not seen failing).
