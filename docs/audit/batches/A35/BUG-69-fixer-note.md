# BUG-69 fixer note (A35-BUG69)

## Closed
- Locale race: `shim/locale.rs` `std_locale::global` installs the locale per thread (`uselocale`) in the lib test build only (`#[cfg(test)]`, thread_local `THREAD_LOCALE`); production keeps `setlocale`. json_test no longer changes errno text / decimal format on other threads. Regression: `shim::locale::tests::locale_switch_is_thread_scoped` (fr_FR.utf8 on one thread, `%.1f` on another). Before: FAILED (`1,5` seen on the other thread), `ci-logs/gr-A35-BUG-69-before.log`; after: pass, `ci-logs/gr-A35-BUG-69-after.log`.
- Log level / log queue (partial): `shim/gtest.rs` `global_state_lock()` (poison-tolerant); held by `tests/torrents_test.rs` simpleTests (queue) and the two `tests/c30_ses_regress.rs` tests that set the level.
- timer_test leak: `tests/timer_test.rs` BUG16a_failedEventAddKeepsTimerStopped now reclaims the root. A plain `Box::from_raw` drop SIGSEGVs (event_free -> event_del on a null base, observed), so the test-only hook `EvTimer::take_event_for_test` (timer_ev.rs, cfg(test), safe code) detaches the event, the Box is dropped and the event is `libc::free`d inside the test's existing unsafe block. The ASan leak check was not run (scripts/asan.sh is a COORD gate).

## Not closed / DEFERRED
- DEFERRED: session.rs:8388 bug14_tests `log_begin` must take `crate::shim::gtest::global_state_lock()`; session.rs bug14 test using port 51413 needs a lock or an ephemeral port.
- CLOSED (follow-up commit): tests/torrent_files_test.rs (bug30_move_trace_names_destination), tests/c30_tor_regress.rs (log-queue test), tests/port_forwarding_natpmp_test.rs (natpmp_mock_gateway_transcript, takes global_state_lock after its SERIAL), tests/announcer_test.rs (phase6_announcer_scrape_error_null_message), tests/torrent_metainfo_test.rs (parseBencFailures: also restores the previous log level after the loop, it never did) now hold `global_state_lock()` for the part that changes/restores log state. Same assertions. After: `ci-logs/gr-A35-BUG-69-after2.log` 146 passed, 0 failed, 2 ignored; fmt and clippy -D warnings OK.
- DEFERRED (still open): the full fix for the global log queue is a per-thread queue or the lock inside log.rs (log.rs is held by another track); any test emitting log messages while a lock-holding test has the queue enabled still adds to it.
- DEFERRED: tests/announcer_udp_test.rs (UDP announce mismatches under load) and tests/utils_test.rs: not touched.
- announce_list_test: the ASan failure (`AnnounceListTest_save`, tr_file_read of the Android-x86 asset: ENOENT) is not a race in this test (no chdir/global state); the asset exists in upstream/. Looks environmental in that run (asset mount); not reproduced, no change.

## Evidence
- Tests: `cargo test -p libtransmission --lib -- locale json_test timer_test torrents_test c30_ses_regress announce_list_test`: 87 passed, 0 failed, 2 ignored (pre-existing DISABLED_ timer tests).
- fmt OK, clippy -D warnings OK, line-check timer_ev.rs OK, devcheck 0 findings.
- Unsafe (count-unsafe.sh, non-shim): c30_ses_regress 2, timer_test 16, torrents_test 12, timer_ev 9: unchanged; TOTAL 3631. shim/ is not counted (locale.rs gains cfg(test) unsafe blocks with SAFETY comments).
- No DEV/LEDGER rows needed (test-only behaviour).
