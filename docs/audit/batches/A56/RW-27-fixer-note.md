# A56 RW-27 fixer note (torrent object model remainder, BUG-11c rest)

Tests: `tests/rw27_regress.rs` (6 golden tests: magnet to metainfo signal trace, init outcomes, queue positions, start/stop/verify trace, verify-done callback order, seed-ratio-limit trace). Pass on the unchanged base (`ci-logs/gr-A56-RW27-golden-before.log`) and after (`ci-logs/gr-A56-RW27-after.log`). Torrent module tests (`torrent_test`, `c37_regress`, `tb17_regress`, `c30_tor_regress`, `move_test`, `rename_test`, `remove_test`, `torrent_magnet_test`, `resume_test`): all pass (`ci-logs/torrent-A56-RW27-modtests.log`). Workspace build, clippy `-D warnings`, fmt, line-check on torrent.rs pass (`ci-logs/lint-A56-RW27.log`).

Unsafe count, torrent.rs (scripts/count-unsafe.sh): 234 -> 205 (grep -c unsafe: 236 -> 207); workspace TOTAL 3284 -> 3255. Other modules unchanged. No new unsafe without SAFETY.

## Converted
- `set_queue_position`: raw `*mut` receiver -> `&mut self`. The queue loop marks other torrents through the session; its own id is compared with `self` and marked through `self`. Callers: `tr_torrentSetQueuePosition` (no unsafe now) and the four multi-torrent queue moves (raw entries from the vector, one call-scoped deref each).
- `set_metainfo`: three steps (`set_metainfo_install_` queues `got_metainfo_`; `set_metainfo_session_` runs `onMetadataCompleted`; `set_metainfo_finish_` does dirty/edited/announce list). New raw entry `set_metainfo_raw(*mut, tm)` drains the queue between the steps with no `&mut` live; `set_metainfo(&mut self)` delegates to it. Same order as before.
- `tr_torrent::init`: four steps with the same order of side effects: `init_dirs_` (session, lock, dirs, bandwidth, labels, addTorrent, sequential), `init_load_resume_`, `init_announcer_register_` (.torrent/.magnet copy, announcer addTorrent), `init_start_decision_`; `init` calls them in that order and holds the lock guard.
- `verify_done_callback_`: no inline `&mut` field juggling at the call site: `take_verify_done_callback_` / `restore_verify_done_callback_` helpers, plain call of the owned callback between them (DEV torrent.558 behaviour kept).
- `stop_if_seed_limit_reached`, `start_in_session_thread`, `stop_now`, `rename_path_in_session_thread`: torrent state read/written through call-scoped `&mut` reborrows (one `unsafe` per segment instead of one per statement); the raw pointer is used only for the session/announcer/observer/callback calls. 29 unsafe sites removed.

## Deferred (recorded, not forced)
- `start_in_session_thread`, `stop_now`, `stop_if_seed_limit_reached`, `rename_path_in_session_thread` keep the raw `this: *mut tr_torrent` receiver: `announcer_->startTorrent/stopTorrent(this)` and the session callbacks (`onRatioLimitHit`, `onIdleLimitHit`, rename callback) take or store the raw pointer and can re-enter the torrent; becoming `&mut self` needs RW-19/RW-20 (announcer and session context). `stop_if_seed_limit_reached` is also called from peer_mgr.rs (track B), which keeps its raw call.
- `set_metainfo(&mut self)` still drains `got_metainfo_` under the caller's `&mut` (callers `torrent_magnet.rs` set_metadata_piece x2 hold `&mut self`; torrent_magnet.rs is ordered after UNS-11). They should call `set_metainfo_raw` once their receivers are raw or deferred.
- `init` keeps `&mut self` and `set_sequential_download`/`set_labels` drain inside it (the torrent is not yet observable by id except through `addTorrent`); `self as *mut` for `addTorrent` and the announcer closure stay.
- wishlist-mediator `*mut tr_torrent` (peer_mgr.rs): untouched (track B).
