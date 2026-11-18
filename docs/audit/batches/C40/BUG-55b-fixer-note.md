# BUG-55b fixer note (C40): peer_mgr facade soundness, step 1 (PM-B9)

Branch C40-BUG55b (base 3b34673d). Behaviour change: none (an empty availability slice now returns early instead of reaching `from_raw_parts_mut(null, 0)`).

## Changes
- peer_mgr.rs: 26 raw-pointer `pub fn`s became `pub unsafe fn` with `/// # Safety` and a `// SAFETY:` line above: HandshakeMediator::new, tr_swarm::new, tr_swarm__WishlistMediator::new, tr_peerMgr::new, add_strike, maybe_send_cancel_request, cancel_all_requests_for_block, peer_callback_common, on_client_got_piece_data, on_got_port, on_got_port_duplicate_connection, tr_peerMgrNew/Free/GetNextRequests/AddIncoming/AddPex/AddTorrent, on_handshake_done, tr_swarmGetStats, get_peer_stats, isPeerInteresting, updateInterest, close_bad_peers, enforceSwarmPeerLimit, pumpAllPeers, initiate_connection.
- Slice/reference now: `tr_peerMgrTorrentAvailability(&tr_torrent, &mut [i8])` (empty slice returns early), `tr_peerMgrAddPex(*mut tr_torrent, from, &[tr_pex])` (unsafe fn: the torrent stays a raw pointer because the call re-enters it through the swarm, BUG-11c rule), `tr_peerMgrPieceAvailability/GetDesiredAvailable/Webseed/GetPeers(&tr_torrent, ..)`, `tr_peerMgrPeerStats(&tr_torrent) -> Box<[tr_peer_stat]>` (no out-count, no leaked pointer). Bodies keep their raw form via `let tor: *const tr_torrent = tor;`.
- Callers (call-site lines only): peer_msgs.rs, resume.rs, session.rs, torrent.rs, rpcimpl.rs untouched, tests/peer_mgr_wishlist_test.rs, tools/difftest session_modes.rs.
- Tests: tests/c40_regress.rs, 3 new: `c40_bug55b_availability_slice_matches_per_piece` (seed = -1 in every bin), `c40_bug55b_availability_slice_empty_and_zero` (bins equal the per-piece values, empty slice safe), `c40_bug55b_add_pex_slice_adds_the_peers` (3 peers added, empty slice 0, INCOMING 0).

## Evidence
- ci-logs/gr-C40-BUG-55b-after.log: c40_ peer_mgr peer_msgs webseed c37_ torrent rpc a11_: 169 passed, 0 failed, 2 ignored. Before: compile failure against the old signatures (ci-logs/gr-C40-BUG-55b-before.log).
- build --workspace --all-targets rc 0; fmt clean; clippy --workspace --all-targets -D warnings rc 0 (c40-BUG-55b-clippy.log); line-check OK on 5 files, devcheck 0 findings (c40-BUG-55b-lc.log).

## Unsafe (scripts/count-unsafe.sh)
TOTAL 3263 -> 3297 (+34; SAFETY 3334 -> 3368). peer_mgr.rs 252 -> 278 (+26, all `unsafe fn` markers, PD-8 exception); caller `unsafe {}` blocks for the new markers: session.rs 333 -> 338 (+5), resume.rs 81 -> 82 (+1), torrent.rs 258 -> 259 (+2 blocks, -1 removed from_raw in tr_torrentPeers), tests/c40_regress.rs 0 -> 1 (+1, test calling the unsafe AddPex). session_modes.rs (tools, not counted) +1 `&*tor`. Markers 26 + caller blocks 8 = +34.

## DEFERRED
- `peer_callback_bt`, `peer_callback_webseed`: stay safe `pub fn` (they are stored as safe fn-pointer callbacks).
- `peer_mgr::peer_stat` constructor `new(msgs: *mut dyn tr_peerMsgs__virtual, ..)` (rechoke Peer struct, ~line 5255): not in PM-B9; left.
- The ~15 `observe_*` (raw pointers only inside observer payload types), `get_existing_swarm`, `tr_isTorrent_ptr`/`torrent_from_ptr[_mut]` bridges (wishlist mediator): left.
- Step 2 (RW-15): `&mut tr_torrent` for AddPex, `&mut tr_swarm`/`&tr_peerMgr` instead of pointers for the rest.
