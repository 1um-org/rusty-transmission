# RW-15f design (A86, worker 86-1 opus; no production change)

Base: `port` fc926ba8. Branch A86-RW15f. Rust lines are of that base (`crates/libtransmission/src/`; the plan entry's
lines are of 14f52d22 and are shifted by 0-3 lines at most); C++ lines are of `upstream/libtransmission/peer-mgr.cc`
unless another file is named. Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-15f" items 1-10 (A82, D-8821), plus the
UNS-09b rest (`docs/audit/PLAN-units-unsafe.md`, status D-5801) on the same lines. Form: `../A82/RW-15e-design.md`.
Golden tests: commit 3c0558db (`tests/rw15f_regress.rs`, sec. 3).

## 0. Verdict
- Unblocked now (code may start on `port` as it is): items 1, 3, 4, 5, 6, 7, 8, 10 (part). Each argued line by line
  below; none needs a handshake.rs or timer_ev.rs edit.
- BLOCKED until C84 (BUG-83, track C) is on `port`: item 2 (AddIncoming and make_new_peer_connections by `&mut self`,
  the on_done closures). Designed against `git show C84:crates/libtransmission/src/handshake.rs`, which is byte-equal to
  the base's handshake.rs (`git diff fc926ba8 C84 -- crates/libtransmission/src/handshake.rs` is empty; C84 changes
  timer_ev.rs only). The block is the timer path: a handshake's timeout closure runs on_done -> on_handshake_done ->
  `incoming_handshakes.remove` / `destroy_handshake_of`, which frees the running timer closure (BUG-83, fixed in C84
  timer_ev.rs handleTimer :337-406). Code waits.
- Deferred (homes in sec. 6): item 9 (owner newtype) -> RW-19 (the owner lives in session.rs `tr_session__peer_mgr_unique_ptr`,
  session construction); the `tr_swarm.manager` uses that stay after items 1-4 (:4759, :2842, :5209) -> RW-19.
- No behaviour change: same calls, same order, per torrent in list order; pinned by golden tests rw15a-f (sec. 3).
- New finding (sec. 2 C5): `HandshakeMediator::set_utp_failed` (:6942-6957) DOES read manager memory (through
  `(*tor).swarm_ptr()` -> `(*session).peer_mgr_.ptr_` -> `swarm_of` -> `swarms_`), against the plan's premise for item 1.
  It is reached only from the handshake's io error path (handshake.rs:766-768), never inside a manager method, so item 1
  stands with a rule: no `&mut tr_peerMgr` method may run a handshake's io callback (sec. 4 item 1).
- New finding (item 6): `tr_swarm::rebuild_webseeds` (:2696) stores `self as *mut Self` (derived from `&mut self`) as the
  webseeds' callback data: the review-H6 provenance problem exists on the base for webseeds. Item 6 fixes it.

## 1. Shared constraints (from RW-15e sec. 2, restated for the new `&mut` receivers)
- C1 (aliasing). While a `&mut tr_peerMgr` is live (protected as a fn receiver), nothing may read or write manager
  memory through another pointer. Routes into manager memory: (a) `tr_torrent::swarm_ptr()` (:3920-3931) ->
  `(*session).peer_mgr_.ptr_` -> `swarm_of` (:3894) reads `swarms_`; callers: get_peer_candidates :6717,
  make_new_peer_connections :6923/:6925, AddPex :4341, GetNextRequests :4017, create_bit_torrent_peer :4061/:4064,
  enforceSessionPeerLimit :6070, reconnect :6127/:6159, on_blocklists_changed :3805/:3814, PeerStats :5209/:5214,
  set_utp_failed :6950, `tr_peer::new` :3943; (b) `tr_swarm.manager` (:3373): :2842, :4342, :4759, :5209, :5497, and the
  mediator built from `&mut (*manager).handshake_mediator_` (:4315, :6865); (c) on_done -> on_handshake_done(manager raw)
  (:4097) writes `incoming_handshakes`; (d) torrent removal from a client callback (freeTorrent -> on_torrent_doomed ->
  `detach_swarm` :2842, then `remove_swarm`). Rule: every new `&mut self` method uses `self.swarm_of(id)` / its own
  fields, never `swarm_ptr()`, and calls nothing that reaches (a)-(d).
- C2 (provenance). A pointer kept past a call is a copy of an allocation root: manager = the `Box::into_raw` result
  (:3644, kept as a new field `root_`, sec. 4 item 2); swarm = `swarms_[id].0` (SwarmBox, :3879/:3895); mediator = its
  own `Box::into_raw` (item 1); torrent = the session table's `*mut tr_torrent` (session.rs:8401 `torrents().add(tor)`,
  the same value passed on at :8409). Never `self as *mut` of a `&mut self`.
- C3 (freeTorrent). No RW-15f `&mut tr_peerMgr` method is live across a path that reaches freeTorrent (review r2
  LOW 3). Checked per method in sec. 4 (no client callback, no torrent signal emit, no torrent removal in any of them).
- C4 (event delivery). Unchanged: synchronous, no deferred queue.
- C5 (mediator). Mediator methods and what they read: `torrent__2` (:1502) and `torrent_from_obfuscated` (:1512):
  the torrent table and torrent fields (session memory and torrents); `allows_dht` (:1521): session; `timer_maker`
  (:1533): the session's timer maker; `pad` (:1543): nothing; `private_key` (trait default, handshake.rs:58): nothing;
  `set_utp_failed` (:6942): torrent table, then `swarm_ptr()` = manager `swarms_` (C1 a) and the peer info (a swarm
  allocation). The plan's `is_peer_known_seed` does not exist in the Rust mediator (nor in the trait). Synchronous
  mediator calls inside `tr_handshake::new` (handshake.rs:198-244): `timer_maker` (:224), and for an outgoing,
  non-plaintext handshake `send_ya` -> `pad` (:297) and `get_dh` -> `private_key` (:275); plaintext: `send_handshake`
  -> `torrent` (:312) and `allows_dht` (:316). `io.set_callbacks` (:231) runs before any io op, and the io ops in the
  constructor only buffer (`write_bytes` -> `flush_outbuf_soon`, deferred), so `set_utp_failed` (on_error path,
  :766-768) and on_done never run inside the constructor.

## 2. Unsafe count method and before
`scripts/count-unsafe.sh` (method of `ci-logs/unsafe-A82-RW15e-before-code.log`). Log `ci-logs/unsafe-A86-RW15f-golden.log`
(base + golden tests): TOTAL 1806; **peer_mgr.rs 202 (production 202, tests 0**: the file has no `#[cfg(test)]` part);
rw15f_regress.rs 7 (tests). Per-function counts on the base (keyword count outside comments): mediator 1445-1600: 5;
tr_peerMgr::new 6; GetNextRequests 7; create_bit_torrent_peer 2; AddIncoming 6; AddPex 4; on_torrent_started 1;
AddTorrent 2; tr_swarmGetStats 2; close_peer..enforceSessionPeerLimit 10; reconnect_pulse 11; get_peer_candidates 11;
initiate_connection 6; make_new_peer_connections 6; set_utp_failed 1.

## 3. Golden tests (commit 3c0558db)
`crates/libtransmission/src/tests/rw15f_regress.rs`, a child module of rw15b_regress.rs (declared at its end, like
rw15c/d/e: it reuses that file's private `Remote` harness, which a sibling declared in tests/mod.rs cannot reach). D-697:
no existing test line changed; rw15b_regress.rs gets 4 appended lines (comment, `#[path]`, `mod`). Each test passes on the
base and is killed by a named mutation of peer_mgr.rs (applied, run, reverted; diff + output in the log).
| test | pins (upstream) | mutation | result / log |
|---|---|---|---|
| 1 `rw15f_reconnect_bad_peers_closed_before_swarm_limit` (item 7) | first loop (close_bad_peers) before the second (enforceSwarmPeerLimit), 2410-2427: seed A closed, leechers B and C kept at limit 2 | M1: second loop moved before the first | killed: `Expected: (2usize) == (after), actual: 2 vs 1`, B gone; `ci-logs/test-A86-RW15f-golden-M1.log` |
| 2 `rw15f_incoming_duplicate_address_keeps_first_handshake` (item 2, AddIncoming) | `incoming_handshakes.count() != 0` -> close the new socket; `try_emplace` keeps the pending handshake (1386-1400); the first then completes | M2: no duplicate check and `HashMap::insert` (replaces) | killed: `r2.wait_eof()` false, r1 BrokenPipe; `...-M2.log` |
| 3 `rw15f_outgoing_handshake_done_adds_peer` (item 2, make_new_peer_connections/initiate_connection) | AddPex(LPD) candidate -> outgoing TCP + plaintext handshake -> on_done -> on_handshake_done adds the peer (2464-2480, 1210ff) | M3: the outgoing on_done returns false without on_handshake_done | killed: `poll(connected == 1)` false; `...-M3.log` |
| 4 `rw15f_swarm_stats_active_by_direction` (item 8, via tr_torrentStat so the test names no changing signature) | active counts per direction (1712-1729): sending-to-us 1, getting-from-us 0, from INCOMING 1 | M4: TR_UP/TR_DOWN swapped | killed: poll on `peersSendingToUs == 1` false; `...-M4.log` |
Base runs: `ci-logs/test-A86-RW15f-golden.log`: filters `rw15 peer_mgr peer_msgs webseed` 113/113 rc 0 (rw15f 4/4), and
rw15f 4/4 again after rustfmt (layout only). Checks: `ci-logs/test-A86-RW15f-golden-checks.log` (rustfmt applied to the
new file only, `--check` rc 0; `cargo fmt --all --check` rc 0; clippy -p libtransmission --all-targets -D warnings rc 0).
Container `rusty-transmission/dev` (scripts/dev.sh), `--test-threads=4`, load 17-29.
Not pinned, with reason:
- Per-torrent interleave of remove_all_peers/close_bad_peers inside the first reconnect loop (review H8 LOW part): not
  observable. Each torrent's decision (`shouldPeerBeClosed` :5795) reads only its own swarm, torrent and peer infos;
  closing a peer (remove_peer :2267, peer Drop peer_msgs.rs:1181: `set_active`, `io.clear()`) changes nothing another
  swarm's decision reads, emits no signal and calls no callback; `remove_all_peers` runs only for a non-running swarm,
  whose peers stop() already removed. The only trace is the trace-level log order, and the log queue is process-global
  (fixtures drain it in SetUp/TearDown of parallel tests), so a log test would be flaky. The design keeps the interleave
  by construction (decide and close inside one per-torrent step, item 7).
- enforceSessionPeerLimit order: it reads `tr_peerMsgs::size()` (peer_msgs.rs:108), a process-global atomic that parallel
  test sessions change; a test would race. Order unchanged by construction (item 7 keeps loop 3 after loop 2).
- Manager drop order (item 1): the handshake Drop (handshake.rs:161-165, `maybe_recycle_dh`) does not use the mediator, so
  freeing the mediator earlier or later is not observable in a test; evidence is the full ASan run of the code step.
- AddPex / GetNextRequests / AddTorrent results: already pinned by c40_regress (AddPex return, pool, INCOMING refused),
  rw15a (wishlist mediator answers through GetNextRequests, two swarms, doomed removal), rw15e test 3 (AddPex return and
  pool count, reconnect close before new connections); no new pin needed.

## 4. Items, call by call
Legend: Δ = planned change of peer_mgr.rs production unsafe (D-685: an unsafe moved into a helper, macro or Drop counts
as added there, not as removed).

### Item 1: handshake mediator as its own heap object (unblocked)
- Current: field `pub handshake_mediator_: HandshakeMediator` (:3862), built in `tr_peerMgr::new` (:3653); handed out as
  `&mut (*manager).handshake_mediator_ as *mut dyn tr_handshake__Mediator` (AddIncoming :4315, initiate_connection :6865).
  Every handshake stores that pointer (handshake.rs:153, :206) and derefs it for the whole handshake life (:246-254).
- Target: `struct MediatorBox(NonNull<HandshakeMediator>)` with `Drop` = `Box::from_raw`; field `handshake_mediator_:
  MediatorBox` declared LAST in `tr_peerMgr` (after `doomed_swarms_`), so field drop order frees it after
  `incoming_handshakes` (cleared in `Drop::drop` :3727 and dropped as a field) and after every swarm (whose peer infos own
  the outgoing handshakes, :519/:529-541). Built in `new` from `Box::into_raw(Box::new(HandshakeMediator::new(..)))`.
  Handed out as `self.handshake_mediator_.0.as_ptr() as *mut dyn tr_handshake__Mediator` (a copy of the root).
  `pub` dropped (no reader outside peer_mgr.rs: grep of crates/ and tools/). `#[repr(C)]` of tr_peerMgr: field order
  changes layout only; nothing reads its layout (grep: no offset or transmute use).
- Soundness: the mediator becomes a separate allocation, so `mediator_mut()` (handshake.rs:251-254, called at :224 and
  :768) forms `&mut HandshakeMediator` that no longer overlaps manager memory, and the stored pointer is not invalidated
  by retags of the manager (C2). The mediator reads no manager memory except `set_utp_failed` (C5). `set_utp_failed`
  runs only from the handshake's on_error (handshake.rs:766-768), an io event callback; io callbacks fire from the event
  loop or from `tr_bandwidth::allocate` -> flush -> try_read in bandwidth_pulse (raw `this`, RW-15e), never inside an
  RW-15f `&mut self` method (C5: the constructor only buffers). It keeps its raw `swarm_ptr()` deref (1:1).
- Drop path: `tr_peerMgr::drop` -> lock, `incoming_handshakes.clear()` (handshake Drop: `maybe_recycle_dh`, timer and io
  drop; no mediator use) -> fields: timers, ..., `swarms_`/`doomed_swarms_` (expected empty: session close frees every
  torrent first) -> `handshake_mediator_` last. No path reaches freeTorrent.
- Unsafe: +1 (MediatorBox Drop `from_raw`), -1 (initiate_connection :6865 block: no deref of the manager to reach the
  mediator). Δ 0.
- Evidence: golden tests 2-3 (incoming and outgoing handshakes complete through the mediator), rw15c
  `incoming_handshake_destroyed_when_done`, rw15b `handshake_done_ok_and_failures`; full ASan in the code step.

### Item 2: tr_peerMgrAddIncoming and make_new_peer_connections by `&mut self` (BLOCKED until C84 on `port`)
- Current: `tr_peerMgrAddIncoming(manager: *mut tr_peerMgr, socket)` (:4269-4328; caller session.rs:8388
  `addIncoming`); `make_new_peer_connections(this: *mut Self)` (:6886-6937; caller reconnect_pulse :6172) ->
  `initiate_connection(mgr, s, peer_info)` (:6810-6875). Both build `tr_handshake::new(mediator, io, mode, on_done)`
  with `on_done = move |r| on_handshake_done(manager, r)` capturing the raw manager.
- Target: `impl tr_peerMgr { pub fn add_incoming(&mut self, socket) }` and `fn make_new_peer_connections(&mut self)`;
  initiate_connection becomes `fn initiate_connection(&self, s: *mut tr_swarm, peer_info)` (s = `self.swarm_of(id)`,
  a root copy). New field `root_: NonNull<tr_peerMgr>` written once in `new` (copy of `this_ptr`, :3644); the on_done
  closures capture `self.root_` (C2), never `self as *mut`. make_new_peer_connections reaches swarms through
  `self.swarm_of(id)` (no `swarm_ptr()`, C1 a); get_peer_candidates (:6655) takes the swarm lookup as an argument
  (`&self.swarms_` view; `&mut self.outbound_candidates_` is a disjoint field borrow); torrent reads stay raw (`*tor`).
  `session.rs:8388` calls `(*self.peer_mgr_.ptr_).add_incoming(socket)` (same unsafe block). tr_peerMgrAddIncoming is
  removed (its only caller is session.rs; no test calls it).
- Soundness (per call inside the `&mut self` scope): blocklists (raw `blocklists_`, session-owned), `incoming_handshakes`
  (own field), `tr_peerIo::new_incoming/new_outgoing` (session memory; `tr_net_open_peer_socket` forms `&mut tr_session`,
  which does not cover the manager: peer_mgr_ holds only a pointer), `tr_peer_socket::limit_reached`, `tr_handshake::new`
  (mediator, a separate allocation after item 1; C5: no manager read, no on_done, no on_error inside the constructor).
  No path reaches freeTorrent (C3): no client callback, no signal emit. The handshake outlives the call and later runs
  on_done through `root_` from an event-loop frame, where no manager reference is live (as today). Blocked part: on_done
  -> on_handshake_done frees the handshake whose timeout closure may be the caller (BUG-83); RW-15d/RW-15e already
  tied every touch of the on_done path to BUG-83, and the fix is in C84 timer_ev.rs (not on `port`).
- Session side, left out: `tr_session::addIncoming(&mut self)` (session.rs:8386) keeps a `&mut tr_session` live while
  the handshake constructor reads the session through the mediator and `(*session).top_bandwidth_` (pre-existing on the
  base, Stacked Borrows only) -> RW-19 (session construction / session receivers), not this unit.
- Unsafe: AddIncoming 6 -> 3 (unsafe fn marker, `(*manager).unique_lock`, `incoming_handshakes` deref go; blocklists,
  session block stay; +1 block inside the on_done closure for the `unsafe fn on_handshake_done` call);
  make_new_peer_connections 6 -> 4-5 (marker goes; session/torrents reads merge); initiate_connection 6 -> 4-5
  (`(*mgr).session` goes; with item 1 the mediator block is already gone). Δ about -5 to -7.
- Evidence: golden tests 2 and 3 (M2, M3 killed), rw15e test 3 (reconnect close before new connections), rw15c, rw15b.

### Item 3: tr_peerMgrAddTorrent as `add_torrent(&mut self, tor: *mut tr_torrent)` (unblocked)
- Current: :4783-4798, `tr_swarm::new(manager, tor)`; caller session.rs:8409 (`addTorrent` :8400, the table pointer `tor`
  stored at :8401).
- Target: `pub fn add_torrent(&mut self, tor: *mut tr_torrent)`; `TR_ASSERT!(self.swarm_of((*tor).id()).is_null())`
  instead of `swarm_ptr()` (C1 a); `tr_swarm::new(self.root_.as_ptr(), tor)` (C2: the swarm's `manager` back-pointer and
  the observer closures, :2145-2192, keep the root; the closures capture the swarm root `this_ptr`, and `tor` is the
  session table's pointer, never derived from a `&mut tr_torrent`). Caller: `(*self.peer_mgr_.ptr_).add_torrent(tor)`.
  `root_` is added by this item if item 2 is not in yet.
- Soundness: inside `&mut self`: `tr_torrent::unique_lock(tor)` (session mutex `Arc`), `tr_swarm::new` (registers 12
  observers on the torrent, `rebuild_webseeds` -> webseed creation: torrent and session memory, timer maker), `add_swarm`
  (own field). No `swarm_ptr()` inside (tr_swarm::new and rebuild_webseeds do not call it; `tr_peer::new` is not reached).
  No torrent signal is emitted, nothing reaches freeTorrent (C3). Left out: `tr_session::addTorrent(&mut self)` keeps
  `&mut tr_session` live across the call while unique_lock reads `(*tor).session` (pre-existing) -> RW-19.
- Unsafe: 2 -> 1 (marker goes; one block for `unique_lock`/`(*tor).id()`/`tr_swarm::new`). Δ -1.
- Evidence: rw15a (`new_torrent_has_empty_swarm`, `two_swarms_independent_and_doomed_removal`,
  `swarm_after_removal_starts_empty`), every rw15b-f test (each adds a torrent).

### Item 4: tr_peerMgrAddPex to `fn(&tr_torrent, ..)` (unblocked)
- Current: `pub unsafe fn tr_peerMgrAddPex(tor: *mut tr_torrent, from, pex: &[tr_pex]) -> usize` (:4335-4368); lock
  via `s.manager` (:4342-4345), blocklists via `(*manager).blocklists_` (:4355).
- Target: `pub fn tr_peerMgrAddPex(tor: &tr_torrent, from, pex) -> usize`; `let s: &mut tr_swarm = unsafe { &mut
  *tor.swarm_ptr() }` (root copy, as today); lock `s.session_lock()` (same session mutex as `s->manager->unique_lock()`:
  both are the session's, UNS-02; RW-15e used the same equivalence); blocklists stay a raw read of the manager field
  `(*(*s.manager).blocklists_)` (:4355; no manager reference is formed; `tr_session::blocklist()` takes `&mut self`,
  session.rs:2269, so reading the blocklists through the session would form a `&mut tr_session`: rejected).
- Soundness: `&tr_torrent` live across `ensure_info_exists` (:2376), which reads `(*self.tor).session` and the session's
  global address and writes only the swarm's pool (a separate allocation): shared reads only on the torrent. No
  `&mut tr_peerMgr` is live in any caller (session.rs DHT/LPD mediators, torrent.rs add_pex, peer_msgs run_steps raw),
  so the `swarm_ptr()` read is fine. No callback, no freeTorrent.
- Callers (cargo-check list, sec. 7): peer_msgs.rs:2378, :2382, :2390 (`&*(*this).tor_`, inside `unsafe fn run_steps`:
  no new keyword); session.rs:4184, :4241 (`&*tor` in the existing blocks); torrent.rs:493 `add_pex` passes `self`
  (block goes: torrent.rs -1); resume.rs:185 and torrent.rs:7073 call `add_pex` (unchanged, `&mut self` wrapper kept as a
  compat shape for announcer/resume callers).
- Unsafe: 4 -> 2 (marker, manager lock go; swarm deref, blocklists raw read stay). Δ -2.
- Evidence: c40_regress (`AddPex` slice form, INCOMING refused, pool), rw15a (pool per swarm), rw15e test 3, golden 3.

### Item 5: tr_peerMgrGetNextRequests to `(&tr_torrent, peer, n)` (unblocked)
- Current: `pub unsafe fn (torrent: *mut tr_torrent, peer: *const dyn tr_peer__virtual, numwant)` (:4010-4042); callers
  peer_msgs.rs:4517 (`maybe_send_block_requests`, raw `this`, reached only from the pulse :4438) and webseed.rs:312
  (`on_idle`).
- Target: private core `fn next_requests(torrent: &tr_torrent, numwant, has_piece: &mut dyn FnMut(tr_piece_index_t) ->
  bool)` (upstream's lambda, 4030) with one `let sw: &mut tr_swarm = unsafe { &mut *swarm }`; `pub fn
  tr_peerMgrGetNextRequests(torrent: &tr_torrent, peer: &dyn tr_peer__virtual, numwant)` (safe; peer_msgs and the rw15a
  test helper); `pub unsafe fn tr_peerMgrGetNextRequests_raw(torrent: &tr_torrent, peer: *const dyn tr_peer__virtual,
  numwant)` for webseed.
- Webseed argument (review L11): stays raw. `Core::with_peer` is documented session-thread only (webseed.rs:252-258), but
  `on_partial_data_fetched` (:587-594) runs on the curl thread under a test web mediator that keeps the inline `run`,
  and takes the session lock; `on_idle` (timer, :302) runs on the session thread without that lock. So a
  `&dyn tr_peer__virtual` of the webseed held across the wishlist walk could overlap a curl-thread `&mut
  tr_webseed_impl` in that test mode. The condition "no `core.with_peer` on another thread can overlap the call" is not
  shown; keep the raw form (`_raw`, 1:1 with today's level).
- Soundness: `&tr_torrent` across the walk: the wishlist mediator reads the torrent (`tor_of`, shared), nothing writes it.
  `&mut tr_swarm` from `swarm_ptr()` (root copy); the mediator borrows `sw.peers`/`sw.webseeds` disjoint from
  `sw.wishlist` (as today); peers are separate allocations; `peer.has_piece` only reads. `swarm_ptr()` reads manager
  memory: no `&mut tr_peerMgr` is live on either caller path (bandwidth_pulse raw -> pumpAllPeers -> peer pulse; webseed
  timer). No callback, no freeTorrent.
- Callers: peer_msgs.rs:4517 `tr_peerMgrGetNextRequests(&*(*this).tor_, &*this, n_wanted)` (inside the existing block);
  webseed.rs:312 `tr_peerMgrGetNextRequests_raw(&*(core.tor as *const tr_torrent), peer, max_blocks)` (existing block).
- Unsafe: 7 -> 3 (core 1, raw wrapper marker + closure deref 2). Δ -4.
- Evidence: rw15a `wishlist_mediator_answers` (GetNextRequests results), rw15b/c/d request tests, golden 4 (requests),
  rw10 webseed golden tests.

### Item 6: callback type PeerSink (unblocked)
- Current: `tr_peer_callback_bt = Option<fn(*mut dyn tr_peerMsgs__virtual, &tr_peer_event, *mut c_void)>`
  (peer_msgs.rs:77), stored with `callback_data_: *mut c_void` (:1974-1975, set :1131), called :1867; created by
  `create(.., callback, callback_data)` (:5055); peer_mgr.rs:4068 passes `Some(tr_swarm::peer_callback_bt)` and the
  swarm (root copy from `tor.swarm_ptr()`). Webseed: `tr_webseed::create(tor, url, callback, callback_data)`
  (webseed.rs:684), `Core.callback/callback_data` (:232-233, publish :265); peer_mgr.rs:2699 passes
  `peer_callback_webseed` and `this_ptr = self as *mut Self` (:2696, derived from `&mut self` in rebuild_webseeds:
  provenance finding, C2).
- Target: `pub enum PeerSink { Swarm(NonNull<tr_swarm>), Raw(tr_peer_callback_bt, *mut c_void) }` in peer_msgs.rs (and the
  webseed equivalent `Raw(tr_peer_callback_webseed, usize)`); `create_for_swarm(tor, info, io, peer_id, swarm:
  NonNull<tr_swarm>)` (peer_mgr.rs:4068 caller, swarm = `self.swarm_of(id)`/`tor.swarm_ptr()` root copy, never from
  `swarm_mut`); `create(.., callback, data)` stays as the `Raw` shape (tests peer_msgs_test.rs:65, :291 and
  tools/difftest session_modes.rs:440 keep their lines). Publish: `Swarm(s) => tr_swarm::peer_callback_bt(msgs, event,
  s.as_ptr().cast())`, `Raw(f, d) => f(msgs, event, d)`. rebuild_webseeds takes the swarm's root: it is called from
  `tr_swarm::new` (:2196, has `this_ptr`) and on_got_metainfo; the root is looked up as `swarm_of(id)` through
  `self.manager` (raw read, item 10 list) or passed down from new; recommended: store the root once in a new
  `self_root: NonNull<tr_swarm>` field set in `tr_swarm::new`.
- Soundness: the sink holds only a root copy; no reference is formed from it until the callback, as today.
- Unsafe: peer_mgr.rs 0 (the casts sit inside existing blocks); peer_msgs.rs, webseed.rs 0. Δ 0 (type safety and the
  webseed provenance fix are the gain).
- Evidence: every peer-event test (rw15b-e), rw10 webseed golden, golden 3-4; GPe.

### Item 7: reconnect_pulse decide/close split, enforceSessionPeerLimit without `swarm_ptr` (unblocked)
- Current: `pub unsafe fn reconnect_pulse(this: *mut Self)` (:6108-6174): loop 1 (:6124-6146) per torrent `swarm_ptr()`
  then remove_all_peers or close_bad_peers (:5976, raw; closes via `close_peer` :5870 -> `peer.base.swarm` back-pointer);
  loop 2 (:6152-6163) enforceSwarmPeerLimit (:5999, raw, sorts with ComparePeerByMostActive which reads
  `(*(*a.base.swarm).tor)` :5909-5910); enforceSessionPeerLimit (:6045, `swarm_ptr` :6070); make_new_peer_connections.
- Target: `reconnect_pulse(this: *mut Self)` stays raw (bandwidth_pulse caller and the rw15e/rw15f test helpers keep their
  lines); body = `(*this).close_and_cull(now_sec)` (new `fn close_and_cull(&mut self, now_sec)`, ended before the next
  call) then `Self::make_new_peer_connections(this)` (raw until item 2; with item 2, `(*this).make_new_peer_connections()`).
  In `close_and_cull`: ids snapshot of `torrents_` (as RW-15e C3; the loops call no client callback, so this is for the
  borrow shape, not for removal); per torrent `swarm = self.swarm_of(id)` (C1 a), then one per-torrent step: not running
  -> `(*swarm).remove_all_peers()`; running -> decide `let bad = get_peers_to_close(&*swarm, now, buf)` (shared borrow
  ended) then close each with `(*swarm).remove_peer(peer)` (the same swarm: `peer.base.swarm == swarm`, asserted as
  peer_callback_bt does :2444) — the "decide/close split" inside one per-torrent step, so the interleave of sec. 3 is
  kept by construction. Loop 2 unchanged (raw enforceSwarmPeerLimit with `self.swarm_of(id)`; no `&mut tr_swarm` is
  live while its sort reads `a.base.swarm`). Loop 3: `enforceSessionPeerLimit(limit, torrents, |id| self.swarm_of(id))`
  (list built in the same torrent order; closes through `close_peer`, raw back-pointers, no swarm reference live).
- Soundness: `&mut self` live across peer closes: remove_peer (swarm allocation: wishlist notify, stats RefCell, peer
  list), peer Drop (`set_active`, `io.clear()`: io and session bandwidth), `session_lock` (Arc), trace logs (torrent name)
  — no manager memory, no `swarm_ptr()`, no client callback, no torrent signal, no freeTorrent (C3). The manager fields
  used (`torrents_`, `session`, `swarms_` via `swarm_of`) are read through `self`.
- Unsafe: reconnect_pulse 11 -> about 7 (marker kept; `swarm_ptr` derefs become `swarm_of` + one deref per use);
  close_bad_peers 3 -> 1 (the peer back-pointer and `&*s` go; display_name deref stays); enforceSessionPeerLimit 1 -> 1.
  Δ about -4 to -6.
- Evidence: golden 1 (M1), rw15e tests 1 and 3, rw15b error-event disconnect.

### Item 8: tr_swarmGetStats(&tr_swarm) (unblocked)
- Current: `pub unsafe fn tr_swarmGetStats(swarm: *const tr_swarm)` (:4870-4900); callers torrent.rs:5598, tests.
- Target: `pub fn tr_swarmGetStats(swarm: &tr_swarm) -> tr_swarm_stats` (stats is a RefCell: interior writes through
  `&`); peer `is_active` reads keep one block. torrent.rs:5598: `tr_swarmGetStats(unsafe { &*self.swarm_ptr() })`
  (existing block). Soundness: `&tr_swarm` across peer reads and `count_active_webseeds` (reads tor, webseeds); stats
  borrow_mut through the RefCell; nothing re-enters.
- Unsafe: 2 -> 1. Δ -1. torrent.rs 0. Test lines: c40_regress.rs:156, peer_mgr_wishlist_test.rs:4159, :4161 (sec. 7).
- Evidence: golden 4 (M4), c40, wishlist test 4159-4161.

### Item 9: New/Free owner newtype (deferred -> RW-19)
- Current: tr_peerMgrNew (:3968) / tr_peerMgrFree (:3980), owner `tr_session__peer_mgr_unique_ptr { pub ptr_ }`
  (session.rs:3658-3670, Drop calls Free). `peer_mgr_.ptr_` is read in session.rs (4), torrent.rs (1), peer_mgr.rs (1)
  and tests (bug86, wishlist, rw15c, rw15e x3, rw15f x4).
- Why deferred: the owner is the session's field (session construction -> RW-19). A newtype inside peer_mgr.rs only
  moves `Box::from_raw` into a Drop (D-685: not removed) and either changes the `ptr_` readers (10 test lines) or keeps a
  second raw copy. RW-19 entry text: "RW-15f item 9: `tr_session__peer_mgr_unique_ptr` holds `PeerMgrBox(NonNull)`;
  readers get `peer_mgr()`; tr_peerMgrFree becomes the Drop". Δ 0 here.

### Item 10: `tr_swarm.manager` uses after items 1-4
| use | after RW-15f | home |
|---|---|---|
| :4342 AddPex lock and blocklists | lock gone (item 4: `session_lock`); blocklists stay a raw field read through `s.manager` (no reference) | RW-19 (blocklists rest) |
| :4315, :6865 mediator | gone (item 1: MediatorBox root) | done |
| :6818 `(*mgr).session` (initiate_connection) | `self.session` (item 2) | BLOCKED with item 2 |
| :5497 rechokeUploads `(*s.manager).session` | `tor.session`: the `let tor: &tr_torrent = unsafe { &*s.tor }` of :5503 moves up above :5497 (both statements are pure reads, no side effect between them); the torrent's session is the manager's session; no behaviour change | done in RW-15f, Δ -1 |
| :4759 on_torrent_started `rechokeSoon` (makes `&mut tr_peerMgr` inside the started_ emit) | stays raw; no RW-15f `&mut self` method emits started_ (add_torrent registers observers only) | RW-19 |
| :2842 on_torrent_doomed -> `detach_swarm` (`&mut tr_peerMgr` inside freeTorrent's doomed_ emit) | stays; C3 holds for every new `&mut self` method | RW-19 |
| :5209 PeerStats `TR_ASSERT(manager != null)` | stays (read only) | RW-19 |
The field itself stays until :4759 and :2842 move (RW-19, with `tr_swarm.tor`).

## 5. UNS-09b rest on the same lines (status D-5801)
- AddPex/GetNextRequests signatures (peer_mgr.rs/torrent.rs): done by items 4 and 5; the peer_msgs.rs call sites
  (:2378, :2382, :2390, :4517) change their argument only, inside the existing raw `unsafe fn`s.
- Constructor `Box::into_raw` / `new_cyclic` (peer_msgs.rs:1099ff, :5055ff; D-088): not moved; item 6 edits the
  parameter list of `new`/`create` only (adds the sink). Stays UNS-09b rest.
- `tor_`/`io_`/session back-pointer derefs of peer_msgs: not moved (RW-19 with `tr_swarm.tor`).
- Back-pointers of the swarm (`manager`, `tor`): item 10 table; `tor` -> RW-19 (A82 add).
- Pex timer `this_ptr`, raw-receiver `unsafe fn` methods: untouched.

## 6. Left out (homes)
- Session construction and the session receivers that keep `&mut tr_session` across manager calls (`addIncoming`
  session.rs:8386, `addTorrent` :8400, `tr_session__peer_mgr_unique_ptr`, item 9) -> RW-19.
- `tr_swarm.tor` and the pump path (pumpAllPeers :6344ff -> peer pulse -> GetNextRequests -> `swarm_ptr`) -> RW-19 add
  (A82, D-8821), unchanged.
- `tr_swarm.manager` rest (:4759, :2842, :5209) -> RW-19.
- Track B files (rpcimpl.rs, rpc_server.rs, api_compat.rs, announcer*.rs, transmission.rs): no edit. The only
  announcer-side entry is `tr_torrent::add_pex(&mut self)` (torrent.rs:490), kept as a compat shape.
- Track C files (net.rs, sys_net.rs, timer_ev.rs): no edit; item 2 waits for C84's timer_ev.rs.
- handshake.rs: no edit (it keeps `*mut dyn tr_handshake__Mediator`; only the pointer's allocation changes).
- tools/difftest session_modes.rs: no edit (`create(.., callback, data)` kept, item 6).

## 7. Files for the code step (re-checked with `cargo check`)
Method: a throw-away stub of the signatures of items 2-5 and 8 on this base, `scripts/dev.sh cargo check --workspace
--all-targets`, then reverted (`ci-logs/check-A86-RW15f-sigstub.log`: the 30 errors and the stub diff). Every error site
is below; items 1, 6, 7, 10 change no public signature (their callers are inside the files listed). grep of crates/ and
tools/ for every changed name found no other caller (daemon, utils, difftest: none).
| file | lines (base fc926ba8) | items |
|---|---|---|
| crates/libtransmission/src/peer_mgr.rs | 1562-1578 (HandshakeMediator type, unchanged body), 2141-2202 (tr_swarm::new: root, self_root), 2690-2700 (rebuild_webseeds sink), 3019-3030 (peer_callback_webseed), 2436-2447 (peer_callback_bt), 3639-3699 (new: MediatorBox, root_), 3722-3729 (Drop), 3856-3871 (fields), 4004-4042 (GetNextRequests), 4057-4088 (create_bit_torrent_peer: create_for_swarm), 4264-4328 (AddIncoming, BLOCKED), 4330-4368 (AddPex), 4778-4798 (AddTorrent), 4865-4900 (swarmGetStats), 5497 (rechokeUploads session), 5868-6097 (close_peer, close_bad_peers, enforce*), 6103-6174 (reconnect_pulse), 6653-6803 (get_peer_candidates lookup), 6805-6875 (initiate_connection), 6881-6937 (make_new_peer_connections, BLOCKED) | 1-8, 10 |
| crates/libtransmission/src/peer_msgs.rs | 77 (PeerSink), 1099/1131 (new: sink), 1867 (publish), 1974-1975 (field), 2378, 2382, 2390 (AddPex arg), 4517 (GetNextRequests arg), 5055-5058 (create + create_for_swarm) | 4, 5, 6 |
| crates/libtransmission/src/webseed.rs | 34, 232-233 (sink), 265 (publish), 312 (GetNextRequests_raw), 339/350 (new), 684-693 (create, bug72_create unchanged shape) | 5, 6 |
| crates/libtransmission/src/torrent.rs | 493 (add_pex: `self`), 5598 (swarmGetStats `&*`) | 4, 8 |
| crates/libtransmission/src/session.rs | 4184, 4241 (AddPex `&*tor`), 8388 (add_incoming, BLOCKED), 8409 (add_torrent) | 2, 3, 4 |
| tests (D-697 lines, below) | c40_regress.rs, peer_mgr_wishlist_test.rs, rw15a_regress.rs, rw15e_regress.rs, rw15f_regress.rs | 4, 5, 8 |
resume.rs: no change (it calls `add_pex`, unchanged). handshake.rs, timer_ev.rs, session_modes.rs: none.

### Existing test lines that change (D-697; every one is an argument form, no expectation changes)
| line | now | after | reason |
|---|---|---|---|
| c40_regress.rs:154, :155, :168 | `tr_peerMgrAddPex(tor, ..)` (raw `tor`, in an unsafe block) | `tr_peerMgrAddPex(&*tor, ..)` | item 4: AddPex takes `&tr_torrent` |
| c40_regress.rs:156 | `tr_swarmGetStats((*tor).swarm_ptr())` | `tr_swarmGetStats(&*(*tor).swarm_ptr())` | item 8 |
| peer_mgr_wishlist_test.rs:4155 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` | item 4 |
| peer_mgr_wishlist_test.rs:4159, :4161 | `tr_swarmGetStats((*tor).swarm_ptr())` | `tr_swarmGetStats(&*(*tor).swarm_ptr())` | item 8 |
| rw15a_regress.rs:89 | `unsafe { tr_peerMgrGetNextRequests(tor, peer as *const dyn tr_peer__virtual, numwant) }` | `tr_peerMgrGetNextRequests(torr(tor), peer, numwant)` | item 5 (safe form, peer by `&dyn`) |
| rw15a_regress.rs:132, :133, :165 | `tr_peerMgrAddPex(a\|b, ..)` in unsafe blocks | `tr_peerMgrAddPex(torr(a\|b), ..)` | item 4 |
| rw15a_regress.rs:147, :184 | `unsafe { tr_peerMgrAddPex(a, ..) };` | `tr_peerMgrAddPex(torr(a), ..);` | item 4 (the unsafe block goes) |
| rw15e_regress.rs:212, :213 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` | item 4 |
| rw15f_regress.rs:233 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` | item 4 |
Unchanged on purpose: rw15e_regress.rs:83 and rw15f_regress.rs:24 (`reconnect_pulse` stays raw, item 7); the
`peer_mgr_.ptr_` readers (item 9 deferred); peer_msgs_test.rs:65, :291, rw10_webseed_golden.rs:194, :418 (`create` kept).

## 8. Order of the code step and gates
1. Unblocked (one commit per item or per group: 1+10, 3, 4, 5, 8, 6, 7). 2. After C84 lands on `port`: item 2 (rebase,
then on_done/root_). Tests per commit: rw15 golden (rw15a-f), filters `rw15 peer_mgr peer_msgs webseed torrent resume`
equal before/after, `scripts/asan.sh test tests::rw15b_regress` in the container; cell gate: GPe equal, GRPC identical,
GS all pass, full ASan (D-690).

## 9. Unsafe plan (peer_mgr.rs production; before 202, tests 0)
| item | Δ |
|---|---|
| 1 mediator box (+1 Drop, -1 initiate_connection block) | 0 |
| 3 add_torrent | -1 |
| 4 AddPex | -2 |
| 5 GetNextRequests (+ _raw) | -4 |
| 6 PeerSink | 0 |
| 7 reconnect split | -4 to -6 |
| 8 swarmGetStats | -1 |
| 9 (RW-19) | 0 |
| 10 :5497 session via `tor` | -1 |
| unblocked subtotal | -13 to -15: **202 -> 187-189** |
| 2 (after C84) | -5 to -7: **-> 180-184** |
Other files: torrent.rs -1 (add_pex block); session.rs, peer_msgs.rs, webseed.rs 0; tests about -2 (rw15a:147, :184
blocks). Nothing moved into a macro or helper except item 1's Drop (counted as +1).
