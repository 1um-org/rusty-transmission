# BUG-10 torrent cross-thread state (TORRENT-XTHREAD, A03-B10, A07-B11)

Record: D-2301. Fixer note: docs/audit/batches/TB17/BUG-10-fixer-note.md (commit 4a959de).

## Change
- torrent.rs on_piece_checked (6040-6074): runs on the verify worker; posts the bookkeeping to the session thread (choice in D-2301). DEV torrent.580.
- completion.rs status() (204-238): one guard for has_metainfo, has_all, size_now_. DEV completion.020.
- tests/torrent_magnet_test.rs setMetadataPiece: reads on the session thread via read_on_session, same assertions. DEV torrent_magnet_test.020.
- Left open: on_verify_started/on_verify_done still set verify_state_ on the worker thread (TORRENT-XTHREAD is partly fixed; UPSTREAM_BUGS.md says so).

## Tests (crates/libtransmission/src/tests/tb17_regress.rs)
- SessionTest_tb17Bug10PieceCheckedIsAppliedOnSessionThread (GR): fails on the parent, passes after.
- SessionTest_tb17Bug10RecheckWhileStatIsPolled (stress): passes before and after (it needs TSan to bite). Its pass is not evidence of the fix; GA at the cell gate covers it.
- Logs: ci-logs/gr-TB17-BUG-10-before.log (1 passed, 1 failed), ci-logs/gr-TB17-BUG-10-after.log (2 passed).

## Records
- DEVIATIONS: torrent.580, completion.020, torrent_magnet_test.020 (new rows, no existing row for these lines).
- UPSTREAM_BUGS: "Fixed in audit (BUG-10)" note (TORRENT-XTHREAD partly, A03-B10, A07-B11): these are upstream-inherited per docs/audit/review/torrent.md and metainfo.md.
- DECISIONS: D-2301.
