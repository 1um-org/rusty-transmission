# BUG-10 fixer note (TB17-T)

Choice: post the bookkeeping to the session thread (not `Arc<VerifyShared>`). It keeps ordering: the session queue is FIFO and
`on_verify_done` posts its closure after the worker's last `on_piece_checked`, so every piece is applied before the verify-done step
(`recheck_completeness`, `verify_done_callback_`, start). No new shared type, no new atomics.

## Changes
- `torrent.rs` `tr_torrent__VerifyMediator::on_piece_checked` (~6040): runs on the verify worker thread; it now only reads the torrent id and
  session, and posts a closure (keyed by id, skipped when the torrent is gone or deleting, like `on_verify_done`'s) that does the upstream
  body (`set_has_piece`, `set_dirty`, `checked_pieces_.set`, `mark_changed`, `verify_progress_`) on the session thread. One `unsafe` block with one
  SAFETY comment replaces seven. Anchor `[deviation: torrent.580]`.
- `completion.rs` `status()` (~204): `has_metainfo`, `has_all`, `size_now_` read from one guard of the state; `size_when_done()` (locks itself) after.
  Anchor `[deviation: completion.020]`.
- `tests/torrent_magnet_test.rs`: `setMetadataPiece` reads `has_metainfo`/`info_dict_size`/`get_metadata_percent` on the session thread through
  `read_on_session` (same assertions). Anchor `[deviation: torrent_magnet_test.020]`.
- Not changed (stays as upstream): on_verify_started/on_verify_done still set `verify_state_` on the worker thread (outside this unit's text).

## Tests (crates/libtransmission/src/tests/tb17_regress.rs)
- `SessionTest_tb17Bug10PieceCheckedIsAppliedOnSessionThread`: session thread held on a gate, `on_piece_checked(0,false)` from another thread;
  the torrent must still have piece 0 (before the fix it was dropped at once on the worker thread), and have lost it after the gate opens.
  FAILS on the parent, PASSES after.
- `SessionTest_tb17Bug10RecheckWhileStatIsPolled`: 5 rechecks while another thread polls `tr_torrentStat` (stress; passes before and after, it needs TSan to bite).
- Logs: `ci-logs/gr-TB17-BUG-10-before.log` (parent: 1 failed, 1 passed), `ci-logs/gr-TB17-BUG-10-after.log` (2 passed).
- Module tests (completion, torrent, verify, torrent_magnet) 77 passed; move/rename/remove/resume/session_test 62 passed.

## unsafe counts (grep -c unsafe, port vs branch)
torrent.rs 327 -> 324 (after BUG-64 too), completion.rs 5 -> 5, torrent_magnet_test.rs 10 -> 7.

## DEV rows needed
torrent.580 (torrent.rs on_piece_checked), completion.020 (completion.rs status), torrent_magnet_test.020 (test reads on the session thread).
