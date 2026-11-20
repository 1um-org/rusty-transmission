# RW-15f design review (A86, reviewer 86-2 opus, read-only)

Reviewed: `RW-15f-design.md` (27477cd3) and golden tests `tests/rw15f_regress.rs` (3c0558db), against the base code of
this worktree (`crates/libtransmission/src/` peer_mgr.rs, peer_msgs.rs, webseed.rs, torrent.rs, session.rs,
handshake.rs, peer_io.rs; lines of fc926ba8) and branch C84. Logs checked: `ci-logs/test-A86-RW15f-golden.log`
(113/113, rw15f 4/4), `...-golden-M1..M4.log` (each rc 101, the named test fails, 3 others pass),
`ci-logs/unsafe-A86-RW15f-golden.log` (peer_mgr.rs 202, TOTAL 1806), `ci-logs/check-A86-RW15f-sigstub.log`
(30 distinct error sites, all in the design's file table). No cargo run by the reviewer.

## Verdict: FIX (1 BLOCKER, 0 HIGH, 6 LOW)

Items 1, 2, 4-8 and 10 are sound as designed, apart from the text points in the LOW findings. Item 3 is not sound:
its `&mut tr_peerMgr` receiver would be live while webseed construction reads the manager (B1). The design must fix
item 3 before code starts on it. The other unblocked items can start now. Re-review only B1's revised text; the COORD
can check the LOW findings on the code commit.

## Findings

B1 (BLOCKER, item 3; design lines 158-166, peer_mgr.rs:4783-4789, :2196, :2679-2699, webseed.rs:339-357, :37-38,
peer_mgr.rs:3943, :3920-3931). The design says `tr_swarm::new` and `rebuild_webseeds` do not call `swarm_ptr()` and
that `tr_peer::new` is not reached. Both claims are false. For a torrent with webseeds, `tr_swarm::new` (:2196) calls
`rebuild_webseeds`, which calls `tr_webseed::create` (:2697). That reaches `tr_webseed_impl::new` (webseed.rs:357
`tr_webseed::new(tor)`), then `tr_peer::new(tor_in)` (webseed.rs:38), then `swarm: tor.swarm_ptr()` (peer_mgr.rs:3943).
`swarm_ptr` reads `(*session).peer_mgr_.ptr_` and calls `(*mgr).swarm_of(id)`, which forms `&tr_peerMgr` and reads
`swarms_`. Under the proposed `add_torrent(&mut self)`, that read happens while the protected `&mut tr_peerMgr` receiver
is live. Under Stacked Borrows this is a foreign read that pops a protected Unique, so it is UB. Under Tree Borrows,
the later `add_swarm` write to the conflicted protected reference is UB. This is exactly C1 (a), and the unit would
introduce it new.
The base forms the `&mut` only at the `add_swarm` call: the method autoref is two-phase, and the protector applies at
function entry, after `tr_swarm::new` has returned.
Required:
- Item 3 keeps every `&mut tr_peerMgr` out of `tr_swarm::new`. Form: the swarm is built first, with only the raw root
  live (`let sw = tr_swarm::new(root, tor);`). A separate statement then calls `(*root).add_swarm(id, sw)`. Keep the
  entry an `unsafe fn` with a raw receiver (`tr_peerMgrAddTorrent` or `add_torrent(this: *mut Self, ..)`). The
  `TR_ASSERT` uses `(*root).swarm_of(id)` in its own statement.
- Add `tr_peer::new` through webseed creation (`tr_swarm::new` -> `rebuild_webseeds`, also from `on_got_metainfo`) to
  the C1 (a) list.
- Recompute item 3's Δ and the sec. 9 totals.
- The behaviour is unchanged either way: the webseed's `base.swarm` is null at construction, because the swarm is not
  in `swarms_` yet, as in upstream, where `tor->swarm` is assigned after `new tr_swarm`. Say so in the note.

L1 (LOW, D-697 list, design sec. 7 table). Once the calls are safe, these test lines must also change, or clippy
`-D warnings` fails with `unused_unsafe` (the signature stub cannot show this, because type errors stop the build first):
- rw15a_regress.rs:130, :131, :134: the SAFETY comment, `unsafe {` and `}` around :132-:133, whose only unsafe calls
  are the two AddPex calls.
- rw15a_regress.rs:163, :164, :168: the same around :165.
- rw15a_regress.rs:146 and :183: the SAFETY comments of the removed blocks at :147 and :184.
- rw15a_regress.rs:88: the SAFETY comment over :89, which becomes a safe call.

Required: list them with their reason, or keep them and say why.

L2 (LOW, unsafe accounting, item 1 at design lines 120-121 and sec. 9). Until item 2 lands, `initiate_connection` still
reaches the mediator through the manager: `mgr` stays raw, so the pointer is read as `(*mgr).handshake_mediator_.0`
(peer_mgr.rs:6865). Item 1's -1 is therefore only a block merge with :6818, not a removed deref. Item 2's "session/
torrents reads merge" (design line 151) is a merge too. Required: book item 1 as +1 and move the -1 to item 2, or mark
each merge as a merge, so that removals and merges show separately (D-685 spirit).

L3 (LOW, item 4 soundness, design lines 180-183). The text covers only the `&tr_torrent` parameter. It omits the
`&mut tr_torrent` receiver of `tr_torrent::add_pex(&mut self)` (torrent.rs:490-494; callers resume.rs:185,
torrent.rs:7073, the announcer). That receiver is live across AddPex while `ensure_info_exists` reads the torrent through
the swarm's raw `tor` (peer_mgr.rs:2409-2413). This is pre-existing and not made worse. Required: name it and give it a
home (RW-27 add, with `tr_torrentStop(&mut)`).

L4 (LOW, item 5 webseed, design lines 200-212). The design keeps the webseed peer raw. The reason given is that a
curl-thread step under the inline test mediator can overlap `on_idle`. Yet it forms `&tr_torrent` on the same path
(`&*(core.tor as *const tr_torrent)`). The same overlap argument applies to torrent memory that a curl-thread publish
(`peer_callback_webseed` -> swarm handler) may write. Required: either `tr_peerMgrGetNextRequests_raw` also takes the
torrent raw (Δ unchanged, since the wrapper is `unsafe` anyway), or show that no curl-thread step writes the torrent.

L5 (LOW, item 2 block text, design lines 13-15 and 311). "C84 changes timer_ev.rs only" is inexact. Since the merge
base 25902279, C84 also changes net.rs (+2869) and sys_net.rs (+2816), plus tests. None of these is on RW-15f's file
list. `tr_net_open_peer_socket` (net.rs:1776, on item 2's `initiate_connection` -> `tr_peerIo::new_outgoing` path) has
no hunk, and handshake.rs and peer_io.rs are unchanged. Required: correct the sentence.

L6 (LOW, golden test 3, rw15f_regress.rs:233). The test names `tr_peerMgrAddPex`, whose signature item 4 changes, so
a golden line changes in the code step (it is listed under D-697). Recommended: route the call through a local helper,
as `run_reconnect_pulse` (:22) does, or through `(*tor).add_pex` (kept by the design). The pin then passes unchanged
before and after.

## Check (a): soundness
- Mediator (item 1): the methods read the torrent table and torrents (`torrent__2`, `torrent_from_obfuscated`), the
  session (`allows_dht`), the timer maker, or nothing (`pad`). Only `set_utp_failed` (:6942-6957) reads the manager,
  through `swarm_ptr()`. It runs from `handle_error` (handshake.rs:766-768), an io error callback. The constructor
  (handshake.rs:198-244) runs `set_callbacks` (a plain field store, peer_io.rs:160-170) and only buffers writes
  (`write_bytes` -> `flush_outbuf_soon`, peer_io.rs:1877-1898). So neither on_error nor on_done runs inside an RW-15f
  `&mut` method. Confirmed.
- Drop order: `HandshakeMediator` holds three NonNull fields and has no Drop side effect (:1563-1567). Freeing it after
  `incoming_handshakes` and the swarms (handshake Drop only calls `maybe_recycle_dh`, handshake.rs:161-165) changes
  nothing observable. Upstream destroys `handshake_mediator_` before `incoming_handshakes`; the code step should update
  the `[gap: drop order]` note at :3854.
- Item 2: checked inside `&mut self`:
  - blocklists: raw.
  - `tr_peerIo::new_incoming/new_outgoing`: session memory. `tr_net_open_peer_socket(&mut tr_session)` does not cover
    the manager.
  - `limit_reached`: reads only.
  - `tr_handshake::new`: no manager read.
  - `get_peer_candidates`: with `swarm_of`, not `swarm_ptr` (:6717).

  No `swarm_ptr` route exists in peer_io.rs, net.rs, peer_socket.rs or handshake.rs (grep). No freeTorrent path.
  `root_` is a copy of the `Box::into_raw` result (:3644). Confirmed.
- Items 4, 5, 8: no `&mut tr_peerMgr` is live in any caller (session mediators, peer_msgs raw `run_steps` /
  `maybe_send_block_requests`, the webseed timer, `stat`). L3 and L4 are text points.
- Item 6: the sink holds a root copy; `self_root` fixes the `self as *mut Self` provenance at :2696. Confirmed.
- Item 7: the peer close runs `remove_peer` (swarm allocation, :2267-2290), then peer Drop: `set_active`, `io.clear()`
  (peer_msgs.rs:1181-1189) and `set_connected` on the peer info (:5033-5043). No manager memory, no `swarm_ptr`, no
  signal, no callback. Loop 2 reads `a.base.swarm`/`tor` (other allocations). Confirmed.
- Item 10 :5497: `tor.session` equals `(*s.manager).session`, and both statements are pure reads. Confirmed.

## Check (b): behaviour
Same calls in the same order, per torrent in list order:
- Item 4: the `s.session_lock()` mutex equals `(*manager).unique_lock()`; both are the session mutex.
- Item 7: `get_peers_to_close` already collects before it closes (:5942-5986), so the split is the base's shape.
- Item 1: the drop-order change has no side effect.

GPe equal, GRPC identical and GS pass are expected; the cell gate checks them.

## Check (c): unsafe accounting
Before: peer_mgr.rs 202 (production 202; log line 23). Item 1's Drop is counted +1 (D-685). Production unsafe goes down
(202 -> about 187-189 unblocked), once B1 (item 3 Δ) and L2 (merges booked separately) are applied.

## Check (d): golden tests
- M1-M4 are real code mutations, applied and reverted. Each kills exactly its test (diff and failure in each log).
- Test 2 goes through `(*s).addIncoming` and test 4 through `tr_torrentStat`, so they survive item 2 and item 8.
- The two unpinned orders are justified:
  - The per-torrent interleave of loop 1 decides on per-swarm state only. Its only trace is the process-global log
    queue, and `remove_all_peers` runs only for a stopped swarm, which `stop()` has already emptied.
  - `enforceSessionPeerLimit` reads the process-global `tr_peerMsgs::size()` atomic, which parallel tests race on.

  Both orders are kept by construction.
- Item 3 and item 6 (webseed sink) rely on rw15a and rw10, which is acceptable for an order-free change.

## Check (e): scope
- session.rs:4184 (`DhtMediator::add_pex`), :4241 (LPD mediator), :8388 (`addIncoming`) and :8409 (`addTorrent`) are
  call-site argument edits inside existing blocks, not session construction. The session receivers are left to RW-19
  (sec. 6).
- No edit is planned to rpcimpl.rs, rpc_server.rs, api_compat.rs, announcer*.rs, transmission.rs, net.rs, sys_net.rs or
  timer_ev.rs (sec. 6-7).

## Check (f): item 2 and C84
Item 2 needs no handshake.rs or timer_ev.rs edit. It edits peer_mgr.rs only, plus the one call line session.rs:8388.
The BUG-83 hazard (the handshake timeout closure frees its own timer through on_done -> `on_handshake_done` ->
`incoming_handshakes.remove`) is already on `port`. Item 2 leaves that path unchanged: the `on_handshake_done` body is
the same, and only the closure's captured pointer changes, from a raw `manager` to the `root_` copy, with the same value.
C84's code delta (timer_ev.rs, net.rs, sys_net.rs) touches no function on item 2's path, apart from the timer fix
itself. Waiting for C84 is therefore an ordering choice, not a code dependency. The COORD decides.

## Check (g): changed test lines
The table in sec. 7 matches every error site of the signature stub: c40 :154-156 and :168, wishlist :4155, :4159 and
:4161, rw15a :89, :132, :133, :147, :165 and :184, rw15e :212-213, rw15f :233. It is incomplete by the block and
SAFETY lines in L1. rw15b_regress.rs gets 4 appended lines only.
