# RW-15a fixer note (B64, worker k=1)

Decision: peer_mgr.rs stays 1:1 (not declared rewritten). No `//|` or `//@` line changed (line-check empty); only code lines changed.

## What changed
- `tr_peerMgr` owns the swarms: `swarms_: HashMap<tr_torrent_id_t, SwarmBox>` plus `doomed_swarms_`. `SwarmBox` holds the `Box::into_raw` pointer of `tr_swarm::new` and frees it with `Box::from_raw` on drop. It is not a `Box<tr_swarm>` on purpose: moving a Box into the map would retag it and invalidate the raw swarm pointers the observers and `tr_peer::swarm` hold (Stacked Borrows); the address is stable either way.
- `tr_torrent::swarm` (raw field) is gone. `tr_torrent::swarm_ptr()` (in peer_mgr.rs) finds the swarm by `self.id()` through `session.peer_mgr_`; null if no session/manager/swarm. Same pointer as before for every reader (peer_msgs' `tr_peer::swarm` back-pointer still works; `tr_peer::new` copies `tor.swarm_ptr()`; peer_common.rs untouched).
- `tr_peerMgrAddTorrent` -> `add_swarm(id, tr_swarm::new(..))`. `on_torrent_doomed` -> `detach_swarm(id)` (moves the entry from the lookup to `doomed_swarms_`, replacing `tor->swarm = nullptr`; the swarm stays alive through the doomed_ emit, BUG-01). `freeTorrent` (torrent.rs) -> `remove_swarm(id)` after the emit (PM-B1 shape kept); no-op when the session's manager is already gone. `get_existing_swarm` reads the manager's table.
- BUG-11c rest in peer_mgr.rs: `tr_swarm__WishlistMediator` is a short-lived view `<'a>{ &tr_torrent, &peers, &webseeds }` built from the swarm's fields (`tr_swarm::tor_ref`); no `*mut tr_torrent`, no `*mut tr_swarm`, no stored mediator field, `new` is no longer `unsafe fn`, the seven torrent reads lost their `unsafe`.
- The swarm still holds `tor` and `manager` raw pointers (used all over peer_mgr and by peer_msgs through `tr_peer::swarm`): left for RW-15b/c.
- Call-shape edits: tests/c40_regress.rs:156 and tests/peer_mgr_wishlist_test.rs:1533,1535 `(*tor).swarm` -> `(*tor).swarm_ptr()`; torrent.rs test `bug01_swarm_alive_during_doomed_emit` same. torrent.rs :493 and :5480 use `swarm_ptr()`. Facade `tr_peerMgr*` signatures unchanged; no file outside the list touched. tests/mod.rs: `pub mod rw15a_regress;` placed before `rw27_regress` (rustfmt orders the mods).

## Unsafe (scripts/count-unsafe.sh; baseline total 2116 without the new test file)
| module | before | after | removed | only moved |
|---|---|---|---|---|
| peer_mgr.rs | 215 | 209 | 10 (mediator: 8 torrent reads, `new`, swarm_ deref; torrent.rs Box::from_raw counterpart sits in torrent.rs) | 1 (torrent deref now in `tor_ref`) ; 4 added: SwarmBox drop (Box::from_raw, moved from torrent.rs), 2 in `swarm_ptr` (session/manager deref, new access path), 1 `tor_ref` |
| torrent.rs | 170 | 171 | 1 (Box::from_raw) | +2 added in freeTorrent (session/manager deref for `remove_swarm`) |
| tests/rw15a_regress.rs (new) | - | 9 | - | - |
Net non-test: 2116 -> 2111 (-5). Really removed: the `*mut tr_torrent`/`*mut tr_swarm` mediator pointers (10 sites). Moved: Box::from_raw into SwarmBox, torrent deref into `tor_ref`. Added: the id lookup path (`swarm_ptr`, freeTorrent), which reaches the manager through the session raw pointer until RW-15c/RW-19.

## Tests
- Golden `tests/rw15a_regress.rs` (4 tests: empty swarm of a new torrent; two swarms independent + doomed removal; swarm after removal starts empty; wishlist mediator answers via `tr_peerMgrGetNextRequests` with a webseed torrent, fake peer, numwant, sequential): before `ci-logs/gr-B64-RW15A-before.log` 4 ok, after `ci-logs/gr-B64-RW15A-after.log` 4 ok.
- Module run (container, `ci-logs/test-B64-RW15A-modules.log`): filters peer_mgr, tr_peer_info, torrents_test, PeerMgr, Torrents, c40_, rw27, rw10, bug01, rw15a, SessionTest, TorrentsTest: 156 passed, 0 failed (includes bug01_swarm_alive_during_doomed_emit, c40, wishlist tests, rw27, rw10_webseed_golden).
- `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`: clean (logs check-/clippy-/fmt-B64-RW15A.log). All run in the container (native build needs upstream/).
- Not run: GS, GRPC, trace-log diff (COORD batch gate).

## Behaviour changes needing a DEV row
None observable. Deviation tag peer_mgr.602 text updated in its code comment (mediator now a borrowed view); no `[deviation: x.N]` tag removed.

## Fix round (review)
- torrent.rs unsafe 171 -> 170 (back to baseline): `freeTorrent` reads `tor.id()` while the `Box<tr_torrent>` is still owned (safe), before `Box::into_raw`; the unsafe `(*tor).id()` read after the release is really removed (1 site removed, not moved). The two unsafe derefs for `remove_swarm` (session, manager) stay: no safe path exists until RW-15c/RW-19 (session still hands the manager out as a raw pointer). torrent.rs net vs original: 170 -> 170 (Box::from_raw -1, session/manager +2, tor_id -1).
- `tor_ref<'a>` (safe pub fn, unbounded lifetime) replaced by private `tr_swarm::tor_of(&*mut tr_torrent) -> &tr_torrent` (lifetime tied to the borrow of the field, disjoint from `wishlist`); used in `tr_swarm__WishlistMediator::new` and `wishlist_notify`.
- Aliasing: `tr_peerMgrGetNextRequests` and `on_torrent_started` build the mediator view from disjoint field borrows (peers, webseeds, tor) instead of a shared borrow of the whole swarm while `&mut` into `wishlist` is live.
- 8 stale `// SAFETY:` comments above now-safe mediator code deleted; SAFETY now directly above the unsafe at `on_torrent_doomed` (names tor and manager) and `get_existing_swarm`. `swarm_ptr()` hoisted once in `tr_peerMgrGetWebseedView`-style site (:4899); other doubled calls left.
- Unsafe (scripts/count-unsafe.sh, `ci-logs/unsafe-B64-RW15A-fix.log`): peer_mgr.rs 209 (unchanged, 0 moved by this round), torrent.rs 170; TOTAL 2119 incl. 9 in the new test file (non-test 2110).
- Tests: container run `ci-logs/test-B64-RW15A-fix.log`: 156 passed, 0 failed (same filters as above); check/clippy -D warnings/fmt clean. Line-check on `//|`/`//@` empty.
