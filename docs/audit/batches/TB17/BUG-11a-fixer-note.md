# BUG-11a fixer note (TB17-T)

## Change
- torrent.rs: `left_until_done`, `size_when_done`, `stats` take `&self` (completion.rs getters are already `&self` since p6). The `cast_mut` in the seed-ratio check (was 3296) and the `as *mut` cast in peer_mgr.rs (was 4853, `available.has_all()` branch) are gone.
- torrent.rs: `error_c_` (the NUL-terminated errorString copy refreshed by `stats`) became `Mutex<CStrTemp>` so `stats(&self)` can refresh it; the pointer stays valid until the next stats call, as before.
- torrent_queue.rs: no `mediator_` field, no transmute. `new()` takes no mediator; `to_file(&mut self, &dyn Mediator)` and `from_file(&mut self, &dyn Mediator)` take it per call. unsafe count 4 -> 0 in torrent_queue.rs.
- session.rs: callers pass `&(*this).torrent_queue_mediator_` (to_file x2, from_file x1); `tr_torrent_queue::new()` x2.
- tests/torrent_queue_test.rs: only the API calls adapted (`new()`, `to_file(&med)`, `from_file(&med)`); `//|` line of `queue.to_file();` kept; same assertions.

## Tests
- tb17Bug11aQueueMediatorIsPassedPerCall, SessionTest_tb17Bug11aTorrentStatsThroughSharedRef (tests/tb17_regress.rs). The fix is type-level: on the parent they do not compile (E0061 wrong arg count, E0596 `&mut` through `&`), see ci-logs/gr-TB17-BUG-11a-before.log. After: ci-logs/gr-TB17-BUG-11a-after.log, 2 passed. They also pin the semantics (two mediators on one queue write/read two files; stats/left/size through `&tr_torrent` agree).
- Module tests (completion, torrents_test, file_piece_map, torrent_queue, peer_mgr, session_test, tb17): 118 passed, 0 failed. clippy -D warnings, fmt, line-check clean.
- unsafe counts (parent -> branch): torrent.rs 324 -> 324, peer_mgr.rs 258 -> 258, session.rs 328 -> 328, torrent_queue.rs 4 -> 0.

## DEV rows for paperwork
- Withdraw: torrent.010, torrent.202, peer_mgr.656, torrent_queue.001, and torrent.350 (stats `&mut self` receiver; same cause, also gone).
- Add: torrent_queue.002 (compile; torrent-queue.h:72): mediator not stored; passed to `to_file`/`from_file` per call. Anchor in torrent_queue.rs `new` and torrent_queue_test.rs.
- Edit in place: torrent.352 (error_c_ is now `Mutex<CStrTemp>`; field line moved).
