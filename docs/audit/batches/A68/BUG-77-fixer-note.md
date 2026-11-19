# BUG-77 fixer note (A68, worker 68-3)

Test-only fix; no DEV/UPSTREAM text needed. Unsafe count of announcer_udp.rs unchanged (no unsafe touched).

Cause: `bug25_unspec_request_fails_only_when_no_other_family_is_up` sets `connecting_at[INET] = 1`, then `connect_error` runs `upkeep(true)` -> `timeout_requests(tr_time())`. With the global clock at 0 (nothing updated it) `1 + TTL < 0` is false and the test passes; after an rw21_golden test left `tr_time()` at the real time, the attempt "timed out" and the UNSPEC request failed (assert at ~2038). Both bug25 tests and the rw21 tests already held `global_state_lock` (B60); the lock does not clear state left behind, so the order dependency stayed.
Reproduced first: ci-logs/gr-A68-BUG77-before.log (plain pass in one order, then prebuilt test binary `announcer_udp::` --test-threads=4 x30: 5 of 30 runs FAIL at announcer_udp.rs:2038; an earlier 60-run loop: 15 fails).
Fix (bug25_tests, rw21_golden_tests only): new `bug25_tests::ClockPin` (under the held lock) sets `tr_timeUpdate(time_now())` and restores the value it found on drop; both bug25 tests and the four rw21 tests use it; bug25 sets `connecting_at = tr_time()` instead of 1 (connecting now, nonzero, not timed out). No retry, no assertion changed.
Evidence: ASan prebuilt lib test executable run directly, `--test-threads=4`: filter `announcer_udp` (25 tests, includes the fixture tests) 30/30 pass (ci-logs/gr-A68-BUG77-asan30-full.log; the process exit code is 1 from LeakSanitizer leaks of other fixture tests that asan.sh vets by allow rows, so pass = all tests ok, no panic, no AddressSanitizer error); filter `announcer_udp::bug25_tests` 30/30 (…-asan30-narrow.log); `asan.sh test announcer_udp` rc 0 clean (…-asan-group.log).

Clock-dependent tests in announcer_udp.rs and tests/announcer_udp_test.rs (read only):
- bug25_connect_error_fails_only_the_requests_of_that_family: reads/sets clock-compared fields; was order-safe by luck (connecting_at was cleared before any timeout), now pinned. FIXED (ClockPin).
- bug25_unspec_request_fails_only_when_no_other_family_is_up: the failing one. FIXED.
- four rw21_golden tests: set the clock under the lock and left it set; now restore it. FIXED (hygiene).
- bug43b_tests, bug24_tests (announcer_udp.rs): do not touch the clock. OK.
- tests/announcer_udp_test.rs: the AnnouncerUdpTest fixture takes `global_state_lock` for its whole life and sets `tr_timeUpdate(time_now())` (line ~118); each test runs under it. OK, but it leaves the clock set after the fixture ends; harmless now that every clock-reading test in these modules sets its own. The bug69 fixture-lock tests there (~2425, ~2485) hold the lock. OK.
