# BUG-10 rest (C30-TOR): verify_state_ written on the session thread

Fix commit: e4812df7 (code, test, gr logs, fixer note). Records: "BUG-12, BUG-10: records" commit on C30-TOR.

## Change
See docs/audit/batches/C30/BUG-10-fixer-note.md. on_verify_started and on_verify_done in tr_torrent__VerifyMediator post the verify_state_ write to the session thread (post_verify_state, run_for_torrent by id), FIFO with on_piece_checked's post (D-2301). verify.rs untouched.

## Rows
- DEVIATIONS.md: torrent.589 (added by the fix commit; not repeated).
- UPSTREAM_BUGS.md "Fixed in audit (BUG-10 rest)": TORRENT-XTHREAD residual (review: upstream-inherited).
- DECISIONS.md: D-3621.
- LEDGER.csv: none.

## Tests
SessionTest_c30Bug10VerifyStateIsWrittenOnSessionThread (in tests/c30_tor_regress.rs): fails before (state written early twice, progress 0.030303031), passes after.

## Evidence
- ci-logs/gr-C30-BUG-10-before.log, ci-logs/gr-C30-BUG-10-after.log (in the fix commit).
- c30 tests 9 pass; module filters torrent 55, completion 20, verify 4, tb17_regress 7, Rename 6, Move 6, bug15a 3 pass; fmt, clippy -D warnings, line-check pass.
- Unsafe: torrent.rs 332 to 332, verify.rs 6, completion.rs 0; new test file 20 unsafe, all with SAFETY notes.

## Deferred
none.
