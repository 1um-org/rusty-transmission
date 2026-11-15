# BF5h build-fix report (file-test)

Method: registered `file_test` with `python3 -I tools/gen-mods/gen_mods.py`; gen-mods dropped the hand-added torrents_test `#[path]` line again (D-111(j)), restored by hand. `cargo check --tests` and the first test build gave no errors: the reassembled tests/file_test.rs compiled unchanged (no test-side change, no `//|`/`//@` line or assertion touched). All cargo runs in the container (`scripts/dev.sh`, D-064 lock, `timeout`).

## Changes
- tests/mod.rs: `pub mod file_test;` registered (5 lines, gen-mods block); torrents_test `#[path]` line kept.
- session.rs `struct tr_session`: fields declared in reverse of the C++ order, tag `// [gap: drop order]` on the struct line (R4.7). Classification: code translation error (D-093(a)), no DEV row. Reason: `tr_sessionClose` drops the boxed session; Rust dropped `session_thread_` (owns the event base and its lock) before `ip_cache_` / timers / `web_`, whose destructors call `event_del` on that base: the test thread blocked forever on a freed `RecursiveMutex` (gdb: `event_del` -> `lock_lock` -> `RecursiveMutex::acquire`, inside `~tr_session`). Every `SessionTest` fixture hit it at TearDown (FileTest is the first test to build a real session). Field lines only moved (line count unchanged); struct literal in `tr_session::new` untouched (evaluated in written order).
- DEVIATIONS.md: locators only, for rows whose struct-field site moved: session.302 (3641 -> 3686), session.400 (3637 -> 3690), session.401 (3639 -> 3688). No row deleted or renumbered.

## Failures and fixes
1. All 19 FileTest cases hung at TearDown (no timeout output; killed): code translation error, fixed as above. After the fix 19/19 pass. No other failure, no GTEST_SKIP path hit, no environment issue.

## Evidence
- cargo test --workspace: 637 passed / 0 failed / 9 ignored (libtransmission: 588 = 569 + FileTest 19).
- ci-logs/ci-run-p2w5-BF5h.log: CI PASSED (fmt, build, clippy -D warnings, tests, line-check, count-unsafe).
- ci-logs/cargo-test-p2w5-BF5h.log (libtransmission, test-threads=1); ci-logs/pass-compare-p2w5-BF5h.log: 461 expected, 460 passed, 0 failed, 1 missing (TorrentsPieceSpanTest.exposesFilePieceSpan, D-110), 7 extra; file-test.cc 19/19.
- count-unsafe: MISSING 0 (3645 unsafe, 3638 SAFETY lines); count-stubs: 0 files, 0 items.
- devcheck (file file_posix test_fixtures session): checked 84, 1 mismatch (session_id.005, withdrawn, pre-existing, expected); 0 in rows touched.
