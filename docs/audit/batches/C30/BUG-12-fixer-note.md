# BUG-12 fixer note (C30-TOR): torrent misc A03-B5..B9, A03-B12, X-DEBUG-ASSERTS

Base `port` b187a0ab. Branch C30-TOR.

## Changes
- torrent.rs `run_for_torrent_with` / `run_for_torrent` (before `start_in_session_thread`, anchor torrent.582): captures `(id, SessionPtr)`, re-resolves the torrent on the session thread, drops the task when it is gone (or is_deleting_). Used by start (`start`), stop (`tr_torrentStop`), remove (`tr_torrentRemove`, run even when deleting; a second remove finds nothing), `set_location` (reports TR_LOC_ERROR via setme_state when gone), `rename_path` (callback not called when gone). Choice: the closure gets the raw `*mut tr_torrent`, not `&mut tr_torrent` (D-111(a): start/stop/remove re-enter and free the torrent, a live `&mut` would be UB).
- A03-B6 `verify_bytes_per_second` (torrent.583): `duration_secs.max(0)`.
- A03-B7 `buildTrackersString` (torrent.584): `if i + 1 < n`. `script_helpers` and the fn are now `pub(crate)` for the test.
- A03-B8 (torrent.585, torrent_ctor.105): `u16::try_from(..).unwrap_or(u16::MAX)` for idle limit and peer limit.
- A03-B9 completion.rs `amount_done(&mut [f32])` (completion.021, exact bins, empty bin = block at its start as 0/1, keeps completion.008 no-NaN); `amount_done_bins` (torrent.586): null tab or `n_tabs < 1` returns, else one `from_raw_parts_mut`. The C-API `tr_torrentAmountFinished` keeps its pointer+int signature (BUG-13 owns that).
- A03-B12 `create_empty_files` (torrent.587): errors of dir create, open and close are collected; a failed open logs a warning naming the path (a failed close too).
- X-DEBUG-ASSERTS (torrent.588): TR_ASSERT(is_valid) dropped in `set_idle_limit_mode` and `set_seed_ratio_mode`; the existing `is_valid` check rejects the mode in every build. (The two lines named 1703/1789 in the plan.)
- Compiler-forced: tests/completion_test.rs (6 call sites of `amount_done`, same assertions; the bad-input case is `&mut bins[..0]`) and the thread test in completion.rs.
- DEV rows added (devcheck needs them): torrent.582-588, completion.021, torrent_ctor.105 (DEVIATIONS.md). No UPSTREAM_BUGS/LEDGER/DECISIONS rows: paperwork worker.

## Tests (tests/c30_tor_regress.rs; 8, all fail before, pass after)
SessionTest_c30Bug12QueuedRenameAfterRemoveIsDropped (before: SIGSEGV, use-after-free), c30Bug12VerifyRateSurvivesClockStepBack (panic, divide by zero), SessionTest_c30Bug12TrackersStringHasNoTrailingComma, SessionTest_c30Bug12LimitsAboveU16AreClamped, c30Bug12AmountDoneBinsCoverAllBlocks, SessionTest_c30Bug12AmountFinishedNegativeTabsWritesNothing (before: SIGSEGV), SessionTest_c30Bug12CreateEmptyFilesLogsFailure, SessionTest_c30Bug12InvalidModesAreRejectedWithoutAbort (before: SIGABRT).
Before log: helpers `verify_bytes_per_second`, `pub(crate)` buildTrackersString were first extracted with the old behaviour, and the test used the old `amount_done` ptr signature, so the tests compile; each test was run alone (--exact).
Logs: ci-logs/gr-C30-BUG-12-before.log, ci-logs/gr-C30-BUG-12-after.log (also: module filters torrent 55, completion 20, verify 4, tb17_regress 7, Rename 6, Move 6, bug15a 3 pass; full lib 982 pass, 4 `subprocess_test` fail: "Child process setup failed: No such file or directory", missing helper binary in the container, code untouched here).
fmt, clippy -D warnings (libtransmission, all targets), line-check (torrent, torrent_ctor, completion, verify, completion_test), devcheck 0 findings.

## Unsafe (scripts/count-unsafe.sh, word count `unsafe`)
torrent.rs 334 -> 332, completion.rs 1 -> 0, torrent_ctor.rs 5 -> 5, verify.rs 6 -> 6. TOTAL 3571 (without the new test file) -> 3568; with the new tests/c30_tor_regress.rs (14, all with SAFETY notes) 3582.

## DEFERRED
none (callers in rpcimpl.rs, peer_mgr.rs, torrent_magnet.rs, torrent_queue.rs, daemon, utils compile unchanged).
