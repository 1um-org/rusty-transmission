# BUG-55c fixer note (C46, step 1: A07-B9, ANNOUNCER-B8 rest; unit decision D-5210, note only)

Changes (crates/libtransmission/src):
- file_piece_map.rs: `tr_file_priorities::set__2(&mut self, fpm, &[tr_file_index_t], pri)`, `tr_files_wanted::set__2(&mut self, &[tr_file_index_t], wanted)` (the unsafe slice_from_raw_parts inside is gone).
- torrent_files.rs: `find(&self, idx, paths: &[&[u8]])`, `has_any_local_data(&self, paths: &[&[u8]])`.
- torrent_magnet.rs: `tr_torrentGetMagnetLink(&tr_torrent)`, `tr_torrentGetMagnetLinkToBuf(&tr_torrent, buf, buflen)`.
- resume.rs: `load(&mut tr_torrent, ..)`, `save(&tr_torrent, ..)` (raw pointer kept only internally for the private helpers).
- announcer.rs: `tr_announcerNextManualAnnounce(&tr_torrent)`. The other ANNOUNCER-B8 fns (start/stop/ManualAnnounce/Completed/ChangeMyPort/AddBytes/CanManualAnnounce/TrackerCount/Tracker/removeTorrent/resetTorrent/new ctors, announce_list `set` (slices), http funnels) were already `unsafe fn`/slices in the base: nothing to do.
- announcer_udp.rs: `tau_tracker::new`, `tr_announcer_udp_impl::new`, `<dyn tr_announcer_udp>::create` are `unsafe fn` with `# Safety`; the internal caller and tests got `unsafe {}` + `// SAFETY:`. session.rs's create() caller already sits in an unsafe block.
- Call sites: torrent.rs (find_file, has_any_local_data, resume load/save, the two `*_queued` setters now build the slice with `unsafe { slice_from_raw_parts }` + `#[allow(clippy::not_unsafe_ptr_arg_deref)]`: BUG-55a owns those signatures), tests/{announcer_test,announcer_udp_test,rename_test,torrent_files_test,file_piece_map_test}.rs (same assertions).
- DEFERRED: `set_metadata_piece(*const c_void, len)` (caller in track B tests/torrent_magnet_test.rs). BUG-43b items untouched.

Tests: `compile_fail` doctests (BUG55C_*_API_DOC at the end of resume, torrent_files, file_piece_map, announcer, announcer_udp) with compiling siblings. Before (unfixed tree + doctests): 10 failed, 3 passed; after: 13 passed. Existing `tr_announcerAddBytes` doctest passes. Lib tests (file_piece_map, torrent_files, announcer, announce_list, rename, torrent_magnet, resume, c40_regress, torrent): 156 passed, 0 failed. Logs: ci-logs/gr-C46-BUG-55c-{before,after}.log.

Unsafe (count-unsafe, before -> after): TOTAL 3259 -> 3277 (+18). announcer_udp.rs 135 -> 143 (+8: 3 unsafe fn markers, 1 caller block, 4 test blocks), tests/announcer_udp_test.rs 33 -> 46 (+13 forced caller blocks), torrent.rs 259 -> 261 (+2, the slice builds moved from file_piece_map), file_piece_map.rs 2 -> 0, torrent_files.rs 3 -> 2, torrent_magnet.rs 7 -> 6, tests/torrent_files_test.rs 2 -> 1. Growth is the PD-8 exception (unsafe fn markers and forced callers).

Behaviour: none changed. No DEV/LEDGER/UPSTREAM_BUGS rows needed.
