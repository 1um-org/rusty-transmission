# HK-37 gtest shim `begin()` leak and miri.sh clean mark

Source: D-11004 (C100-D). Branch B103-hk37 (from 3a751201). Edited only; not built or run by the fixer.

## The three allocations (gtest.rs `begin()`, before)
`Box::leak(Box::new(TestInfo { suite: CString, name: CString }))` per test run (run_test, run_test_f, run_test_p all call `begin`): 1 the Box<TestInfo>, 2 the suite CString, 3 the name CString. Added in c935086b so `current_test_info()` could return `&'static TestInfo` and `State.info` could be a plain reference.

## Fix
- `State.info: Arc<TestInfo>`; `begin` builds `Arc::new(TestInfo{..})`; `current_test_info() -> Arc<TestInfo>` (clone); `finish` pops the State (drops its Arc), `test_id(&st.info)`; `spawn` passes `&st.info`.
- Nothing else changes: the only external caller is `tests/test_fixtures.rs` `SandboxedTest::currentTestName` (`let i = current_test_info(); i.test_suite_name()/i.name()`), which works through Arc deref unchanged; no test body changed. The in-file test `current_info_and_tempdir` uses `i.suite_str()/i.name()`, also unchanged.

## Why it is sound
- The `'static` borrow was only needed for convenience, not for any consumer that outlives the test: the three readers (`current_test_info` callers, `finish`, `spawn`) all use the value within the test thread's run. `spawn` copies `test_id` into a `String` (owner) before the helper thread starts, so helper threads, and session-thread callbacks, hold no reference to the TestInfo; they only see the String.
- A caller that kept the old `&'static TestInfo` past the test end would now hold an Arc clone instead (still valid, freed when it drops); no such caller exists in the tree (grep: 2 uses).
- TestInfo is Send+Sync (two CStrings); the Arc adds no shared mutation. State is thread-local, so the strong count changes on the test thread only (clones may move, which is fine).
- Nested run_test (runner self-tests) pushes a second State with its own Arc; each popped by its own `finish`.

## Allow rows and classifier excuses
- docs/audit/asan-allow.txt: no row ever existed for this site (harness class needs none). Only the comment on line 7 ("No rows yet: ... all harness (shim/gtest.rs TestInfo)") was updated to say the leak was removed.
- scripts/asan-leaks.py `FIXTURE_FILE` (line 53) matches `/src/shim/gtest.rs`, but is kept: the same regex also covers test_fixtures.rs, tests/fixtures/ and tests/mod.rs, and any other allocation made inside gtest.rs (the shim holds ScopedTrace, failure Strings, helper maps; those are freed, but the file-level rule is the general harness rule, not this site's). Nothing in asan.sh keys on this site alone.
- scripts/tests/asan-leaks-fixture.txt:6 names `gtest::begin` as a synthetic classifier input; it tests the classifier, not the runtime, and is left unchanged.
- Net: 0 rows removed, 1 comment line reworded, 0 classifier excuses removable.

## miri.sh (b)
In `run_one`, the order was: timeout, `clean` (on "1 passed"), UB, ... Now: timeout, `leak` (Miri's "memory leaked" / "the evaluated program leaked memory", reported after "test result: ok"), then `clean` only with rc 0 and "1 passed". `leak*` joins UB/other/test-failed/timeout in the full-output dump and in the failing-row filter, so an unlisted leak fails the run (miri-allow.txt can list it with class column `leak`). A "passed" run with rc != 0 and no leak text is now `other (rc=N)` instead of `clean`.

## Expected effect
Groups that end `harness`-only because of this site become `clean`, i.e. no LEAK line at all for them: any group whose only leaks were the 3 per test, e.g. bug88, bug91, rw19c, a91_r3 and tests::buffer_test (the runner confirms the list from the `.leaks` files; a group with another harness, c-library or harness-test leak stays as that class).

## Unsafe delta
0 (gtest.rs has no unsafe; none added).

## Evidence the runner must give
1. Full ASan (scripts/asan.sh): the groups above show verdict `clean` (no `harness` class from `begin`); no new class anywhere; a before/after diff of the `.leaks` files showing the `gtest::begin` frames gone.
2. Miri (scripts/miri.sh) on the session-less default modules: announcer_udp_test dht_test announcer_test completion_test lpd_test handshake_test buffer_test clients_test session_alt_speeds_test torrent_metainfo_test makemeta_test api_compat_test peer_mgr_wishlist_test peer_msgs_test torrents_test rpc_test torrent_test torrent_queue_test torrent_files_test move_test open_files_test web_test ip_cache_test watchdir_test session_test settings_test rename_test resume_test (the session-using ones will mostly hit timeout/ffi as before; the ones that finish, e.g. buffer_test, must be `clean`, none `leak`). Also a gtest self-test: `cargo test -p libtransmission --lib shim::gtest` and a build with `-D warnings`/clippy for the Arc change.
3. Optionally one Miri run of a leaking dummy to show the new `leak` class fires (not required).
