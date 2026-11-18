# BUG-13 fixer note (C40): torrent "C-API" takes references

Branch C40-BUG13 (base C37 28a2680a). Commits: BUG-13 (part 1..3) and the final one. Behaviour change: none intended; the only observable differences are listed under "Behaviour".

## Changes
- torrent.rs: ~75 `tr_torrent*` / helper fns take `&tr_torrent` / `&mut tr_torrent` (names kept): `tr_isTorrent`, `tr_torrentName..HasMetadata`, `renameArgsAreValid/renameFindAffectedFiles/renamePath/renameTorrentFileString`, `buildTrackersString`, `torrentCallScript`, `torrentShouldQueue`, `IsStalled`, `did_files_disappear`, `set_local_error_if_files_disappeared`, ... Lookups `tr_torrentFindFromId/Metainfo/MagnetLink` take `&tr_session` and return `Option<&mut tr_torrent>` (magnet link `Option<&[u8]>`, metainfo `&tr_torrent_metainfo`).
- Out-params became returns: `tr_torrentGetSeedRatio -> Option<f64>`, `tr_torrentPeers -> Box<[tr_peer_stat]>` (`tr_torrentPeersFree(Box<[..]>)`), `buildSearchPathArray` fills `&mut [_; 4]`.
- Pointer+length became slices: `tr_torrentsQueueMove{Top,Up,Down,Bottom}(&[*mut tr_torrent])`, `tr_torrentSetFileDLs/SetFilePriorities(&[tr_file_index_t])`, `tr_torrentAvailability(&mut [i8])`, `tr_torrentAmountFinished(&mut [f32])`, `tr_torrent{FilenameToBuf,GetTrackerListToBuf,FindFileToBuf}(&mut [u8])`, `load_checked_pieces(.., &[i64])`, `tr_torrentRenamePath(.., &[u8], &[u8], ..)`. C strings: `Option<&CStr>` (`tr_torrentSetLocation`, `SetDownloadDir`, `SetTrackerList`), `&CStr` (`SetMetainfoFromFile`).
- `tr_torrentSetLocation`/`set_location*` take `Option<&'static AtomicI32>` (type `tr_torrent__LocationState`) instead of `int volatile*`.
- `freeTorrent(Box<tr_torrent>)` (releases to a raw pointer for the doomed_ emit, BUG-01 order kept); `tr_ctorNew(&tr_session) -> Box<tr_ctor>`, `tr_ctorFree(Box<tr_ctor>)`, `tr_ctor::new(&tr_session)`; `tr_torrents::remove(&tr_torrent, ..)`; `on_tracker_response[_queued](&tr_tracker_event)`.
- `tr_torrentSetFileDLs` and `tr_torrentSetFilePriorities` now only QUEUE their signals (their `&mut` is live for the whole call, BUG-11c rule); the caller drains with `tr_torrent::emit_pending_signals`. Only tests call them (c37_regress.rs got the explicit drain lines; assertions unchanged).
- `#![deny(clippy::not_unsafe_ptr_arg_deref)]` at line 1 of torrent.rs, torrent_ctor.rs, torrents.rs, completion.rs.
- Callers: rpcimpl.rs (`torrent_mut`/`torrent_ref` = the torrent.rs bridges, `Vec<*mut tr_torrent>` from getTorrents kept), session.rs, resume.rs, announcer.rs, peer_mgr.rs (call-site lines only), webseed.rs, inout.rs, crates/daemon/src/daemon.rs, tools/difftest session_modes.rs, tests.

## Tests
- New: tests/c40_regress.rs (3 tests): unknown id/metainfo/magnet lookups are `None`; real-torrent lookups find it; the reference API (ratio return, limits, buffer slices, peers slice, bins slice) behaves as the pointer API. Before: compile failure of the new file against the old API (signatures changed; no before-log kept).
- torrents_test `invalidArgsAreLogged`: a null torrent cannot be passed; it probes with a torrent that belongs to no session (`tr_torrent::new(tr_torrent_metainfo::new())`), which fails `tr_isTorrent` the same way, so every call logs once and the 59 assertions (incl. the log count) are unchanged; string/slice null args are `None`/empty. The unknown-id probes are the `None` lookups in c40_regress.
- c30 `c30Bug12AmountFinishedNegativeTabsWritesNothing`: the `-1` count is unrepresentable with a slice; both no-write cases pass an empty slice, the `4` case is unchanged.
- Run: `ci-logs/gr-C40-BUG-13-after.log` (c40_: 3 passed), `gr-C40-BUG-13-modules.log` (torrent completion rpc c37_ c40_ rename move_test c30 resume bug54 announcer_test peer_msgs: 202 passed, 0 failed, 2 ignored), `gr-C40-BUG-13-crates.log` (daemon, utils: all passed). `c40-BUG-13-build-clippy.log` (build --workspace --all-targets, clippy -D warnings: rc 0), `c40-BUG-13-fmt*.log`, `c40-BUG-13-lc.log` (line-check OK on every changed upstream-mapped file, devcheck 0 findings).

## Unsafe (scripts/count-unsafe.sh)
TOTAL 3365 -> 3263 (SAFETY 3433 -> 3332). Per module: torrent.rs 332 -> 258, torrent_ctor.rs 5 -> 3, torrents.rs 5 -> 4, rpcimpl.rs 113 -> 113, daemon.rs 100 -> 96, test_fixtures 53 -> 48, rename_test 7 -> 4, resume_test 28 -> 25, c30_tor_regress 20 -> 16, move_test 12 -> 10, torrent_metainfo_test 7 -> 5, bug54_regress 3 -> 1; no module grew. The two MISSING-SAFETY lines (peer_mgr.rs:6662, peer_msgs_test.rs:390) are pre-existing.

## DEFERRED (raw wrappers kept, with `#[allow(clippy::not_unsafe_ptr_arg_deref)]` on the first three only)
- `tr_torrent::emit_pending_signals(*mut tr_torrent)`: must run with no `&mut` live; callers cast after the last use.
- `tr_isTorrent_ptr`, `torrent_from_ptr`, `torrent_from_ptr_mut` (torrent.rs): raw bridges for peer_mgr.rs (BUG-55b wishlist mediator), announcer.rs, resume.rs, session.rs, rpcimpl.rs.
- `tr_torrentRemoveInSessionThread`, `tr_torrentFreeInSessionThread` (now `pub(crate)`): session-thread trampolines that free the torrent.
- `tr_torrent::CompareQueuePosition::operator_call` (`pub(crate)`, raw pointers) and the queue-move slices `&[*mut tr_torrent]` (set_queue_position re-enters the session and edits other torrents); `CompareTorrentByHash` (private) and `tr_torrents::get*` (still `*mut`; only the `tr_torrentFindFrom*` lookups return `Option`).
- `tr_torrentNew(.., setme_duplicate_of: Option<&mut *mut tr_torrent>) -> *mut tr_torrent`, `run_for_torrent` callbacks (`*mut`), `unsafe fn` torrent methods (`set_queue_position`, `start_in_session_thread`, `stop_now`, `stop_if_seed_limit_reached`, `unique_lock`), the observable signal payloads `*mut tr_torrent` (got_bad_piece_, piece_completed_, files_wanted_changed_, ...).
- Out of scope files with remaining `tr_peerMgr*` raw `*const tr_torrent` signatures (peer_mgr.rs, BUG-55b).

## Behaviour (for DEV/LEDGER paperwork)
- A null torrent/session/ctor can no longer be passed; the "invalid argument" log lines for those remain only for a torrent without a session. DEV rows suggested: `torrent.581` (references instead of nullptr checks, anchors in torrent.rs `BUG-13:` comments), `torrent_ctor.102/104` (owned ctor), `torrent.554` (atomic state), `torrent.586` (bins slice). No `[deviation:]` anchor was added for new ids; paperwork adds the anchors with the rows.
- Hunks outside the unit's own list (call sites only): announcer.rs, peer_mgr.rs, resume.rs, session.rs, webseed.rs, inout.rs, daemon.rs, session_modes.rs, tests/{announcer_test,c30_tor_regress,c37_regress,move_test,peer_mgr_wishlist_test,peer_msgs_test,rename_test,resume_test,rpc_test,session_test,tb17_regress,torrent_metainfo_test,torrent_test,torrents_test,bug54_regress,test_fixtures}.rs.
