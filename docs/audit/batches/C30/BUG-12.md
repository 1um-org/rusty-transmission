# BUG-12 (C30-TOR): torrent misc, A03-B5..B9, A03-B12, X-DEBUG-ASSERTS

Fix commit: f0142950 (code, tests, gr logs, fixer note). Records: "BUG-12, BUG-10: records" commit on C30-TOR.

## Change
See docs/audit/batches/C30/BUG-12-fixer-note.md for file:line detail. Summary: run_for_torrent by id (A03-B5), clamp of the verify rate duration (B6), trackers string comma (B7), u16 clamp for idle and peer limits (B8), exact amount_done bins and n_tabs < 1 guard (B9), create_empty_files error logging (B12), TR_ASSERT dropped in set_idle_limit_mode and set_seed_ratio_mode (X-DEBUG-ASSERTS).

## Rows
- DEVIATIONS.md: torrent.582, torrent.583, torrent.584, torrent.585, torrent.586, torrent.587, torrent.588, completion.021, torrent_ctor.105 (added by the fix commit; not repeated).
- UPSTREAM_BUGS.md "Fixed in audit (BUG-12)": A03-B5, B6, B7, B8, B9, B12 (review flags them upstream-inherited). X-DEBUG-ASSERTS is a Rust-only assert, so no upstream row.
- DECISIONS.md: D-3620.
- LEDGER.csv: none (no note asks for it).

## Tests (crates/libtransmission/src/tests/c30_tor_regress.rs)
8 regression tests, each failing before and passing after: SessionTest_c30Bug12QueuedRenameAfterRemoveIsDropped, c30Bug12VerifyRateSurvivesClockStepBack, SessionTest_c30Bug12TrackersStringHasNoTrailingComma, SessionTest_c30Bug12LimitsAboveU16AreClamped, c30Bug12AmountDoneBinsCoverAllBlocks, SessionTest_c30Bug12AmountFinishedNegativeTabsWritesNothing, SessionTest_c30Bug12CreateEmptyFilesLogsFailure, SessionTest_c30Bug12InvalidModesAreRejectedWithoutAbort.

## Evidence
- ci-logs/gr-C30-BUG-12-before.log, ci-logs/gr-C30-BUG-12-after.log (in the fix commit).
- Module filters pass (torrent 55, completion 20, verify 4, tb17_regress 7, Rename 6, Move 6, bug15a 3); full lib 982 pass, 4 subprocess_test failures from a missing helper binary in the container (untouched code).
- Unsafe: torrent.rs 334 to 332, completion.rs 1 to 0, torrent_ctor.rs 5, verify.rs 6. New test file 14 unsafe, all with SAFETY notes.
- Records check: devcheck result in the report of this commit.

## Deferred
none.
