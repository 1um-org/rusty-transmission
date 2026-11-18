# A38 BUG-69 LOG fixer note

Changes
- tests/torrents_test.rs (invalidArgsAreLogged) and rpc_server.rs (set_password_does_not_log_the_salted_hash): take `shim::gtest::global_state_lock()` for the body.
- tests/port_forwarding_natpmp_test.rs: `bind_gateway()` for both 127.0.0.1:5351 binders (Mock::start, exchange): retries AddrInUse up to 10 s. Every binder is already under the file's SERIAL; the other tests of the lib never bind 5351 (grep), so the AddrInUse source could not be found by inspection and the retry is the mitigation. natpmp_mock_gateway_transcript already holds the log lock; the missing locks above were the log-line losers.
- log.rs: production unchanged (level/queue are atomic/locked since P6 U1). New test `log_state_lock_guard_tests::every_log_state_test_holds_the_global_state_lock` scans the listed test sources and fails on any test that sets log level/queue without global_state_lock.

Tests: before (2 lock lines removed) FAILED, listing invalidArgsAreLogged + set_password...: ci-logs/gr-A38-BUG-69-LOG-before.log. After: 12 passed (guard, natpmp, torrents_test, set_password): ci-logs/gr-A38-BUG-69-LOG-after.log. A six-fold run of the racing group before the fix passed 6/6 (race not reproducible on demand), so the guard is the deterministic regression.
Gates: ci-logs/a38-log-gates.log (fmt, clippy -D warnings, line-check, devcheck). Unsafe TOTAL 3442 before/after (no unsafe touched).

DEFERRED
- session.rs bug14_tests (LOG_TURN mutex only, log_begin at ~8396 sets level/queue without global_state_lock), corrupt_settings.
- tests/announcer_udp_test.rs.
- tests/test_fixtures.rs:1084 (TearDown frees the log queue without the lock; track B file).
- tests/c30 bug16b level 5: checked, c30_tor_regress/c30_ses_regress already locked.
No DEV/LEDGER rows needed (no behaviour change).
