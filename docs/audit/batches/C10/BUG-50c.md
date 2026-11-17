# BUG-50c (test infrastructure, SHIM-B14, B15, B16, B17, B19)

Changes (crates/libtransmission/src/shim/gtest.rs, tests/test_fixtures.rs, tests/p6_ue_regress.rs; pub API unchanged, `spawn` added):
- B14: `gtest::spawn` records the spawning test id; helper failures are kept per test id and reported only by that test. Unowned helper threads keep the old fallback (D-1620).
- B15: per-fixture `SetUpTestSuite` outcome in `OnceLock<Result<(), String>>`; re-reported by every test (D-1621).
- B16: sessionInit, quietSettings, blockingTorrentVerify check pointers before dereference (D-1622). U9 unsafe removal not done.
- B17: verify wait timeout, sandbox temp dir, fixture open/write checked (D-1622). The `getDefaultParentDir` `tr_sys_dir_get_current` check is in a dead (commented) branch, unchanged.
- B19: RAII scratch cleanup; case-insensitive skip printed (D-1623).

Rows added: DECISIONS D-1620..D-1624.
Tests: `shim::gtest::helper_attribution_tests::helper_failure_is_reported_by_its_own_test_only` (GR; before = FAILED, after = ok; logs in this dir).
Full `cargo test -p libtransmission --lib`: 760 passed, 4 failed (subprocess SpawnAsync*, missing `subprocess-test` bin in a lib-only run; pre-existing, D-1624).
