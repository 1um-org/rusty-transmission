# BUG-55c rest (C49 fixer)
- What: `tr_metadata_download::set_metadata_piece(piece, &[u8])` (was ptr+len; len = data.len(), copy via `copy_from_slice`); new `tr_torrent::set_metadata_piece_slice(piece, &[u8])`. The ptr+len `tr_torrent::set_metadata_piece` stays as a thin wrapper only because its caller peer_msgs.rs is held by A47 UNS04b; remove it with that caller.
- Behaviour change: none (wrong-length piece still rejected before any copy).
- Test: TorrentMagnetTest_setMetadataPiece now calls the slice API, first with a wrong-length slice (ignored), then the real piece. Before: compile error E0599 (`ci-logs/gr-C49-BUG-55c-before.log`); after: ok (`-after.log`).
- Unsafe: torrent_magnet.rs 6 -> 5 (two removed in the copy, one added in the wrapper); tests/torrent_magnet_test.rs 9 -> 9. New marker `[deviation: torrent_magnet.110]` needs its DEV row (paperwork).
- Skipped: UNS-17a (A47 UNS04b holds session.rs mediator sites); BUG-69 (already fixed: line 152 holds global_state_lock, covered by log_state_lock_guard_tests).
