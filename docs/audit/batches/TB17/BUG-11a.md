# BUG-11a torrent read accessors and queue mediator passed per call

Record: D-2307. Fixer note: docs/audit/batches/TB17/BUG-11a-fixer-note.md (commit 2e705bb).

## Change
- torrent.rs: `left_until_done`, `size_when_done`, `stats` take `&self`; the `cast_mut` in the seed-ratio check and the `*mut` cast in peer_mgr.rs (`available.has_all()` branch) are gone.
- torrent.rs: `error_c_` is `Mutex<CStrTemp>` so `stats(&self)` can refresh it. DEV torrent.352 edited.
- torrent_queue.rs: no mediator field and no transmute; `new()` takes no mediator; `to_file` and `from_file` take `&dyn Mediator` per call. unsafe count 4 -> 0 in torrent_queue.rs. DEV torrent_queue.002 added, torrent_queue.001 withdrawn.
- session.rs: callers pass the mediator per call.
- tests/torrent_queue_test.rs: API calls adapted only; same assertions.

## DEV rows
- WITHDRAWN: torrent.010, torrent.202, torrent.350, peer_mgr.656, torrent_queue.001.
- ADDED: torrent_queue.002.
- EDITED: torrent.352 (error_c_ is a Mutex; line 2812 -> 2803).
- UPSTREAM_BUGS: none (the fixer note does not mark the bug as upstream-inherited).

## Tests
- tb17Bug11aQueueMediatorIsPassedPerCall, SessionTest_tb17Bug11aTorrentStatsThroughSharedRef (crates/libtransmission/src/tests/tb17_regress.rs).
- GR before: ci-logs/gr-TB17-BUG-11a-before.log (compile errors: E0061, E0596; the fix is type-level).
- GR after: ci-logs/gr-TB17-BUG-11a-after.log (2 passed, 0 failed).
- GM (torrent_queue_test) deferred: scripts/miri.sh is under repair by track C (HK-14).
