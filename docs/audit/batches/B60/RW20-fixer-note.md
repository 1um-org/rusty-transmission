# RW-20 rest (B60 fixer, sonnet)

Base cc24c5dd (+ B60 bug25 commit). Files: announcer.rs, tests/announcer_test.rs only. No ripple into torrent.rs, peer_mgr.rs, session.rs, rpcimpl.rs, announcer_common.rs, announcer_http.rs or announcer_udp.rs (the torrent-facing API is unchanged). `//|` lines unchanged; no `[deviation: ...]` tag removed (announcer.601 stays on publishMessage); new code lines carry `[gap: Rust-only]`.

## Done
- Deferred event dispatch (design item). `publish_helpers` (publishMessage/ErrorClear/Warning/Error/PeerCounts/PeersPex) no longer take `*mut tr_tier` or call the torrent callback: they are safe fns on `&tr_tier` that push a `tr_tracker_event` on a `Vec`. `onAnnounceDone` collects the events under its tier borrow and `publish_helpers::dispatch(&mut tr_torrent, events)` delivers them, in the same order, after the last tier use; `onScrapeDone` does the same per row (event built, tier no longer used, then delivered, before the next row). The six `tier = &mut *tier_raw` re-derives and their publish blocks in onAnnounceDone are gone; one re-derive stays, after `set_global_address`, the one call that can re-enter the announcer while the tier is live.
- `torrent_announcer_of(&tr_torrent) -> Option<&tr_torrent_announcer>`: the single shared read of the raw field; replaces four per-site derefs (tr_announcerCanManualAnnounce, NextManualAnnounce, trackerCount path, tr_announcerTracker) and `has_callback`. `tr_announcerNextManualAnnounce` now panics (expect) instead of UB on a null field.
- Transport seam: `#[cfg(test)] announce_test_sink` (thread-local); `tr_announcer_impl::announce` hands the request to it instead of HTTP/UDP when a test installed a sink. Test-only code stays.
- `upkeep` already uses `session_lock` (B57); no raw `tr_session::unique_lock` call is left in announcer.rs (grep).

## Behaviour notes
- The events now reach the torrent callback after the rest of onAnnounceDone has updated the tier (isRunning, lastAnnounceSucceeded, scheduled events, etc.), not in the middle. Event order, texts, counts and announce_url are unchanged (golden tests); a callback that re-enters the announcer (manual announce from inside the Warning event) sees the finished tier and its queued event is kept (new golden). The "peer counts" / "tracker gave a list of N peers" debug lines are logged when the event is built, i.e. before the callbacks of the earlier events of the same response (log order only).
- No wire, RPC or log-text change.

## Not done (plainly)
- id-keyed `HashMap<tr_torrent_id_t, TorrentAnnouncer>`: `tr_torrent.torrent_announcer` (raw pointer) and `tr_tier.tor` are read in torrent.rs, rpcimpl.rs, session.rs (track A files); making the state id-keyed means removing that field there. Not forced into this cell.
- raw receivers `this: *mut tr_announcer_impl` of announce/scrape/flushCloseMessages/upkeep/onAnnounceDone/onScrapeDone and `*mut tr_torrent` of add/reset/remove: the UDP and HTTP completions re-enter the announcer through the session while the call is on the stack; turning them into `&mut self` needs the full id-keyed transport-callback redesign. Kept.
- multiscrape/tierAnnounce/scrapeAndAnnounceMore still walk `*mut tr_tier` lists.

## Unsafe (scripts/count-unsafe.sh, base -> after)
announcer.rs 133 -> 102 (-31); tests/announcer_test.rs 4 -> 5 (+1, the new golden tests share one block); total 2627 -> 2597 (-30).
Removed (not moved into macros): 5 `unsafe fn` markers and 13 blocks of publish_helpers, 12 publish/re-derive blocks in onAnnounceDone, 1 in onScrapeDone. Added: `has_callback` 1, `dispatch` 1, `torrent_announcer_of` 1 (it replaces 4 per-site reads: concentrated, net -3 of the -31), 3 call-site blocks (2 in onAnnounceDone/onScrapeDone dispatch plus the tor deref). No macros used; moved-into-macro count 0.

## Tests
- New goldens (tests/announcer_test.rs): `rw20_stop_flush_at_shutdown` (stops queued only for tiers that are running and announced; sent once, STOPPED, on flush; second flush empty; uses the seam, so it cannot run on the base), `rw20_event_order_with_reentrant_callback` (passes on the base announcer.rs too, checked). The four B57 `rw20_*` goldens pass before and after; no test removed or weakened.
- `cargo test -p libtransmission --lib announce -- --test-threads=4`: 87 passed, 0 failed, 1 ignored (79+... incl. 6 rw20); `--doc announcer` 10 passed; `cargo build --workspace --all-targets`, `clippy --workspace --all-targets -D warnings`, `fmt --check` clean (`ci-logs/B60-RW20-checks.log`). Not run: Miri, devcheck copy root, GS/GRPC (COORD gates).

## Open items
- the three items above (id-keyed state, raw receivers, `*mut tr_torrent` of add/reset/remove); RW-20 stays partial, announcer.rs not declared rewritten.
