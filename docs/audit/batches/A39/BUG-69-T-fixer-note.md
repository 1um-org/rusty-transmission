# BUG-69 part, test_fixtures TearDown (A39-T)
- test_fixtures.rs:~1084 closeSession: `tr_logFreeQueue(tr_logGetQueue())` now runs under `shim::gtest::global_state_lock()` (guard scoped to that statement; no deadlock: test bodies drop their guard before TearDown, session_test.rs:884 releasesTheConfigDirWhenItCloses calls closeSession without the lock).
- Regression evidence: the race (queue freed while a locked test uses it) is not deterministically reproducible in one thread; the existing guard log_state_lock_guard_tests scans test files, not the fixture, so no failing-before test. After: gr-A39-BUG-69-after.log: SessionTest_ 58 passed, log_state_lock_guard 1, TorrentsPieceSpan 1, bug16b 3, all ok.
- Unsafe: no change (test_fixtures.rs 53/53, TOTAL 3365).
- Suggested DEV row for test_fixtures.rs closeSession (lock added to TearDown path).
