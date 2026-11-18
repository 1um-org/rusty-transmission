# A38 ASan full run: base vs head

Base 28be2fb8: rc=123, 8 failing tests (5 failing groups). Logs: asan-A38-base-full.log(.rc), asan-A38-base-full-summary.log.
Head d1a464e9: NOT RUN. Stopped at start: df showed 12 GiB free (< 20 GiB required); own base build dir (4.4 GiB) freed would still leave < 20 GiB. Needs the OWNER/disk fix, then rerun.

## Base failing tests (name, one-line reason)
1. shim::gtest::tests::helper_thread_failure_fails_the_test: gtest.rs:1045 Failure, "kaboom" panic in helper thread
2. shim::gtest::tests::panic_in_body_propagates_original: gtest.rs:975/976 panic propagation, assertion left == right failed
3. tests::announce_list_test::AnnounceListTest_SingleAnnounce: announce_list_test.rs:217 Failure (gtest assert)
4. tests::announce_list_test::AnnounceListTest_canNotAddDuplicateAnnounce: announce_list_test.rs:436 Failure
5. tests::announce_list_test::AnnounceListTest_canSetExceptInvalid: announce_list_test.rs:798 Failure
6. tests::torrents_test::TorrentsTest_invalidArgsAreLogged: torrents_test.rs:328 Failure
7. tests::variant_test::VariantTest_bencParseAndReencode: variant_test.rs:639 Failure
8. session::bug14_tests::corrupt_settings_json_is_logged_and_kept_as_bad (libtransmission:non-lib): session.rs:8516 panic, bind port 51413 "Address already in use"

Base classes (for head comparison): gtest (1-7), session bug14 (8).
Head failure classes: pending.

## Head run d1a464e9 (asan-A38-full.log, rc=123)
Logs: asan-A38-full.log(.rc), asan-A38-full-summary.log (copy of full log), asan-A38-full-tests__torrents_test.out.log, asan-A38-full-libtransmission_non-lib.out.log.
Head failing tests: 2 (base 8). Groups: torrents_test (1 test), libtransmission:non-lib (1 test). Other groups with rc=1 show "LEAK-EXIT" with 0 failed tests (leak-harness exit, same as base).

Head failures by class:
- log-state: tests::torrents_test::TorrentsTest_invalidArgsAreLogged: torrents_test.rs:329 Failure, log size 46 vs expected 51 (shim gtest assert).
- session bug14: session::bug14_tests::corrupt_settings_json_is_logged_and_kept_as_bad: session.rs:8516 panic (log-capture list empty "[]").
- gtest (base 1-7): not failing in head. announce_list (base 3-5): not failing in head. variant (base 7): not failing in head. shim gtest helper/panic tests (base 1-2): not failing in head.
- getopt, natpmp, announcer_udp, variant/quark, other: none.
