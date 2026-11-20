# RW-15f design (A86, worker 86-1 opus; no production change)

Base: `port` fc926ba8. Branch A86-RW15f. Rust lines are of that base (`crates/libtransmission/src/`; the plan entry's
lines are of 14f52d22 and are shifted by 0-3 lines at most); C++ lines are of `upstream/libtransmission/peer-mgr.cc`
unless another file is named. Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-15f" items 1-10 (A82, D-8821), plus the
UNS-09b rest (`docs/audit/PLAN-units-unsafe.md`, status D-5801) on the same lines. Form: `../A82/RW-15e-design.md`.
Golden tests: commit 3c0558db (`tests/rw15f_regress.rs`, sec. 3); round 2 routes golden test 3's AddPex call through a
helper (sec. 3). Round 2 (worker 86-3) answers the review `RW-15f-design-review.md` (FIX: B1, L1-L6) and the COORD ruling
D-9201 (item 2 unblocked); the changes are listed in sec. 10.

## 0. Verdict
- In the code step now (code may start on `port` as it is): items 1, 2, 3, 4, 5, 6, 7, 8, 10 (part). Each argued line
  by line below; none needs a handshake.rs, timer_ev.rs, net.rs or sys_net.rs edit.
- Item 2 is NOT blocked (COORD ruling D-9201, review check (f)). It edits peer_mgr.rs only, plus the one call line
  session.rs:8388; no handshake.rs or timer_ev.rs edit. The BUG-83 hazard (a handshake's timeout closure runs on_done ->
  on_handshake_done -> `incoming_handshakes.remove`, which frees the running timer closure) is already on `port` and item
  2 leaves that path as it is: the `on_handshake_done` body is unchanged, and only the closure's captured pointer changes,
  from the raw `manager` to the `root_` copy, which has the same value. C84 (BUG-83, track C) changes, since the merge base
  25902279, timer_ev.rs (58 lines), net.rs (+2869), sys_net.rs (+2816), tools/difftest lib_dht.rs, and tests (bug83_regress,
  port02c_*, timer_test, tests/mod.rs). None of these files is on RW-15f's list, and no C84 hunk is on item 2's path:
  `tr_net_open_peer_socket` (net.rs:1776, reached by `initiate_connection` -> `tr_peerIo::new_outgoing`) has no hunk, and
  handshake.rs and peer_io.rs are unchanged by C84. Waiting for C84 was an ordering choice, not a code dependency.
- Item 3 (review B1) keeps a raw receiver: the swarm is built while only the raw manager root is live, and is added in a
  separate statement (sec. 4 item 3). Δ 0.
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
  set_utp_failed :6950, `tr_peer::new` :3943, which is also reached through webseed creation: `tr_swarm::new` (:2196) ->
  `rebuild_webseeds` -> `tr_webseed::create` (:2697) -> `tr_webseed_impl::new` (webseed.rs:357) -> `tr_webseed::new` ->
  `tr_peer::new(tor_in)` (webseed.rs:38) -> `swarm: tor.swarm_ptr()`; `rebuild_webseeds` also runs from `on_got_metainfo`
  (a torrent signal, no manager reference live there) (review B1); (b) `tr_swarm.manager` (:3373): :2842, :4342, :4759, :5209, :5497, and the
  mediator built from `&mut (*manager).handshake_mediator_` (:4315, :6865); (c) on_done -> on_handshake_done(manager raw)
  (:4097) writes `incoming_handshakes`; (d) torrent removal from a client callback (freeTorrent -> on_torrent_doomed ->
  `detach_swarm` :2842, then `remove_swarm`). Rule: every new `&mut self` method uses `self.swarm_of(id)` / its own
  fields, never `swarm_ptr()`, and calls nothing that reaches (a)-(d). `tr_swarm::new` reaches (a) for a torrent with
  webseeds, so no `&mut tr_peerMgr` may be live across it (item 3).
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
Round 2 (review L6): golden test 3 calls AddPex through a new helper `add_pex(tor, from, pex)` (rw15f_regress.rs:27-34,
the `run_reconnect_pulse` pattern; the call is now at :242), so item 4 changes only the helper's body line (:33) and no
golden test line. Log `ci-logs/test-A86-RW15f-golden-r2.log`: rw15f 4/4 rc 0; `cargo fmt --all --check` rc 0; clippy
-p libtransmission --all-targets -D warnings rc 0; with M3 applied, test 3 fails (`rw15f_regress.rs:257`, `poll(connected
== 1)` false), the other 3 pass, rc 101; M3 reverted (peer_mgr.rs diff empty). Load 7.3 -> 5.4. rw15f_regress.rs unsafe
7 -> 9 (helper marker and block).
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

### Item 1: handshake mediator as its own heap object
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
  torrent first) -> `handshake_mediator_` last. No path reaches freeTorrent. Upstream destroys `handshake_mediator_`
  before `incoming_handshakes`; the code step updates the `[gap: drop order]` note at peer_mgr.rs:3854 to say the
  mediator is now freed last, with no observable effect (review check (a)).
- Unsafe (review L2): +1 added (MediatorBox Drop `from_raw`). Nothing is removed by item 1 alone: until item 2 lands in
  the same code step, initiate_connection still reaches the mediator through the raw manager, as the read
  `(*mgr).handshake_mediator_.0.as_ptr()` (:6865), which keeps its block. That block goes with item 2 (booked there as a
  removal). Δ +1.
- Evidence: golden tests 2-3 (incoming and outgoing handshakes complete through the mediator), rw15c
  `incoming_handshake_destroyed_when_done`, rw15b `handshake_done_ok_and_failures`; full ASan in the code step.

### Item 2: tr_peerMgrAddIncoming and make_new_peer_connections by `&mut self` (unblocked, D-9201)
- Current: `tr_peerMgrAddIncoming(manager: *mut tr_peerMgr, socket)` (:4269-4328; caller session.rs:8388
  `addIncoming`); `make_new_peer_connections(this: *mut Self)` (:6886-6937; caller reconnect_pulse :6172) ->
  `initiate_connection(mgr, s, peer_info)` (:6810-6875). Both build `tr_handshake::new(mediator, io, mode, on_done)`
  with `on_done = move |r| on_handshake_done(manager, r)` capturing the raw manager.
- Target: `impl tr_peerMgr { pub fn add_incoming(&mut self, socket) }` and `fn make_new_peer_connections(&mut self)`;
  initiate_connection stays a connect_helpers free function (as upstream) with the manager by shared reference:
  `unsafe fn initiate_connection(mgr: &tr_peerMgr, s: *mut tr_swarm, peer_info)` (s = `self.swarm_of(id)`, a root
  copy; the marker stays for the raw `s`). New field `root_: NonNull<tr_peerMgr>` written once in `new` (copy of
  `this_ptr`, :3644, by `NonNull::new(..).expect`, no unsafe); the on_done closures capture `root_` (C2), never `self as
  *mut`. make_new_peer_connections reaches swarms through `self.swarm_of(id)` at :6923 and :6925 (no `swarm_ptr()`, C1
  a); get_peer_candidates (:6655) gets the swarm map as a new argument `swarms: &HashMap<tr_torrent_id_t, SwarmBox>`
  and looks up through an associated `tr_peerMgr::swarm_in(swarms, id)` (that `swarm_of` also calls), so :6717 reads
  no manager memory through `swarm_ptr()` (`&self.swarms_` and `&mut self.outbound_candidates_` are disjoint field
  borrows); torrent reads stay raw (`*tor`). reconnect_pulse :6172 calls `(*this).make_new_peer_connections()`.
  `session.rs:8388` calls `(*self.peer_mgr_.ptr_).add_incoming(socket)` (same unsafe block). tr_peerMgrAddIncoming is
  removed (its only caller is session.rs; no test calls it).
- Soundness (per call inside the `&mut self` scope): blocklists (raw `blocklists_`, session-owned), `incoming_handshakes`
  (own field), `tr_peerIo::new_incoming/new_outgoing` (session memory; `tr_net_open_peer_socket` forms `&mut tr_session`,
  which does not cover the manager: peer_mgr_ holds only a pointer), `tr_peer_socket::limit_reached`, `tr_handshake::new`
  (mediator, a separate allocation after item 1; C5: no manager read, no on_done, no on_error inside the constructor).
  No path reaches freeTorrent (C3): no client callback, no signal emit. The handshake outlives the call and later runs
  on_done through `root_` from an event-loop frame, where no manager reference is live (as today). BUG-83 (on_done ->
  on_handshake_done frees the handshake whose timeout closure may be the caller) is a pre-existing timer_ev.rs hazard,
  fixed by C84 in timer_ev.rs; item 2 neither adds nor removes a path to it (sec. 0, D-9201).
- Session side, left out: `tr_session::addIncoming(&mut self)` (session.rs:8386) keeps a `&mut tr_session` live while
  the handshake constructor reads the session through the mediator and `(*session).top_bandwidth_` (pre-existing on the
  base, Stacked Borrows only) -> RW-19 (session construction / session receivers), not this unit.
- Unsafe (removals and merges booked apart, review L2, D-685):
  - AddIncoming 6 -> 2: removed 4 (unsafe fn marker; `(*manager).unique_lock` -> `self.unique_lock()`;
    `incoming_handshakes.contains_key` deref; `(*manager).session` -> `self.session`). Stay: the blocklists raw read
    (session-owned), and the io/handshake block (`new_incoming`, `(*session).top_bandwidth_`, `encryptionMode`); the
    on_done closure is written inside that block, so the `unsafe fn on_handshake_done` call needs no new block.
  - initiate_connection 6 -> 4: removed 2 (`(*mgr).session` -> `mgr.session`; the mediator block, now the safe read
    `mgr.handshake_mediator_.0.as_ptr()`, the block item 1 kept). Stay: marker (raw `s`), limit_reached block,
    new_outgoing block, encryptionMode block.
  - make_new_peer_connections 6 -> 4: removed 1 (marker); merged 1 (the `peerLimit` and `&*torrents_` blocks of the
    get_peer_candidates call become one block). Stay: torrents get, peer-info lookup (now `(*self.swarm_of(id))`),
    initiate_connection call (unsafe fn).
  - get_peer_candidates, reconnect_pulse: 0 (:6717 keeps one block for the `(*tor).id()` read).
  - Δ -8 = 7 removed + 1 merged. session.rs 0 (the :8388 call stays in its existing block).
- Evidence: golden tests 2 and 3 (M2, M3 killed), rw15e test 3 (reconnect close before new connections), rw15c, rw15b;
  `scripts/asan.sh test tests::rw15b_regress` (the rw15c/d/e/f children included) in the container.

### Item 3: tr_peerMgrAddTorrent: swarm built with only the raw root live (round 2, review B1)
- Current: :4783-4798, `(*manager).add_swarm((*tor).id(), tr_swarm::new(manager, tor))` after
  `TR_ASSERT!((*tor).swarm_ptr().is_null())`; caller session.rs:8409 (`addTorrent` :8400, the table pointer `tor` stored
  at :8401; `manager` is `self.peer_mgr_.ptr_`, the `Box::into_raw` root).
- Why not `add_torrent(&mut self, ..)` (round 1, withdrawn): for a torrent with webseeds, `tr_swarm::new` (:2196) runs
  `rebuild_webseeds` -> `tr_webseed::create` (:2697) -> `tr_webseed_impl::new` (webseed.rs:357) -> `tr_peer::new(tor)`
  (webseed.rs:38) -> `swarm: tor.swarm_ptr()` (:3943) -> `(*mgr).swarm_of(id)`, which forms `&tr_peerMgr` and reads
  `swarms_` (C1 a). With a protected `&mut tr_peerMgr` receiver live, that read is UB (Stacked Borrows: a foreign read
  pops the protected Unique; Tree Borrows: the later `add_swarm` write through the conflicted reference). Round 1's claim
  that `tr_peer::new` is not reached was false. The base is sound: the method autoref of `add_swarm` is two-phase, so
  the `&mut` is formed and protected only at `add_swarm`'s entry, after `tr_swarm::new` has returned.
- Target: keep `pub unsafe fn tr_peerMgrAddTorrent(manager: *mut tr_peerMgr, tor: *mut tr_torrent)` (raw receiver, the
  upstream name; session.rs:8409 unchanged). Body, one statement each, in this order: `let lock =
  tr_torrent::unique_lock(tor);`, `let id = (*tor).id();`, `TR_ASSERT!((*manager).swarm_of(id).is_null());` (replaces
  `swarm_ptr()`: no session hop; the `&tr_peerMgr` ends with the statement), `let sw = tr_swarm::new(manager, tor);`
  (only the raw root `manager` is live; no manager reference exists while webseed creation reads `swarms_`), then
  `(*manager).add_swarm(id, sw);` (the `&mut tr_peerMgr` exists only inside `add_swarm`, which touches its own field).
  C2: the swarm's `manager` back-pointer and its observer closures (:2145-2192) keep the root; `tor` is the session
  table's pointer, never derived from a `&mut tr_torrent`.
- Behaviour unchanged: a webseed built here gets `base.swarm == null` at construction, because the swarm is not in
  `swarms_` yet, exactly as upstream, where `tor->swarm` is assigned only after `new tr_swarm{ manager, tor }` returns
  (peer-mgr.cc `tr_peerMgrAddTorrent`); a webseed built later by `on_got_metainfo` sees the swarm, as upstream.
- Soundness: `tr_torrent::unique_lock(tor)` (session mutex `Arc`), the assert (shared, statement-scoped), `tr_swarm::new`
  (12 observers on the torrent; webseed creation: torrent and session memory, timer maker, and the `swarms_` read of
  C1 a, with no manager reference live), `add_swarm` (own field). No torrent signal is emitted, nothing reaches
  freeTorrent (C3). Left out: `tr_session::addTorrent(&mut self)` keeps `&mut tr_session` live across the call while
  unique_lock reads `(*tor).session` (pre-existing) -> RW-19.
- Unsafe: 2 -> 2 (marker and the one block stay; the change is the `swarm_ptr` route out of the assert and the
  explicit two-statement order). Δ 0.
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
- Left out (review L3, pre-existing, not made worse): the `&mut tr_torrent` receiver of `tr_torrent::add_pex(&mut self)`
  (torrent.rs:490-494; callers resume.rs:185, torrent.rs:7073, the announcer) is live across AddPex while
  `ensure_info_exists` reads the torrent through the swarm's raw `tor` (:2409-2413). Today the same `&mut` is live and the
  call passes `self as *mut`; after item 4 it passes `self` reborrowed as `&tr_torrent`, the same reads. Home: RW-27 add
  (torrent object model), with `tr_torrentStop(&mut)`: "RW-15f L3: `tr_torrent::add_pex(&mut self)` keeps `&mut
  tr_torrent` live across tr_peerMgrAddPex while the swarm reads the torrent through `tr_swarm.tor`; becomes `&self` or
  goes with the announcer/resume callers".
- Callers (cargo-check list, sec. 7): peer_msgs.rs:2378, :2382, :2390 (`&*(*this).tor_`, inside `unsafe fn run_steps`:
  no new keyword); session.rs:4184, :4241 (`&*tor` in the existing blocks); torrent.rs:493 `add_pex` passes `self`
  (block goes: torrent.rs -1); resume.rs:185 and torrent.rs:7073 call `add_pex` (unchanged, `&mut self` wrapper kept as a
  compat shape for announcer/resume callers).
- Unsafe: 4 -> 2: removed 2 (marker; manager lock, now `s.session_lock()`); swarm deref and blocklists raw read stay.
  Δ -2 (removals).
- Evidence: c40_regress (`AddPex` slice form, INCOMING refused, pool), rw15a (pool per swarm), rw15e test 3, golden 3.

### Item 5: tr_peerMgrGetNextRequests to `(&tr_torrent, peer, n)` (unblocked)
- Current: `pub unsafe fn (torrent: *mut tr_torrent, peer: *const dyn tr_peer__virtual, numwant)` (:4010-4042); callers
  peer_msgs.rs:4517 (`maybe_send_block_requests`, raw `this`, reached only from the pulse :4438) and webseed.rs:312
  (`on_idle`).
- Target (round 2, review L4): private core `fn next_requests(torrent: *const tr_torrent, numwant, has_piece: &mut dyn
  FnMut(tr_piece_index_t) -> bool)` (upstream's lambda, 4030). The core keeps the torrent raw and forms references to it
  only inside its one block, call-scoped, as today (`(*torrent).is_done()`, `(*torrent).swarm_ptr()`, then `let sw:
  &mut tr_swarm = &mut *swarm` and the wishlist walk). `pub fn tr_peerMgrGetNextRequests(torrent: &tr_torrent, peer:
  &dyn tr_peer__virtual, numwant)` (safe; peer_msgs and the rw15a test helper) passes `torrent as *const _`. `pub unsafe
  fn tr_peerMgrGetNextRequests_raw(torrent: *const tr_torrent, peer: *const dyn tr_peer__virtual, numwant)` for
  webseed: both the torrent and the peer stay raw, so the webseed path forms no `&tr_torrent` or `&dyn tr_peer__virtual`
  that lives across the walk (review L4: a curl-thread publish, `peer_callback_webseed` -> swarm handler, may write
  torrent memory, so the overlap argument below applies to the torrent too).
- Webseed argument (review L11): stays raw. `Core::with_peer` is documented session-thread only (webseed.rs:252-258), but
  `on_partial_data_fetched` (:587-594) runs on the curl thread under a test web mediator that keeps the inline `run`,
  and takes the session lock; `on_idle` (timer, :302) runs on the session thread without that lock. So a
  `&dyn tr_peer__virtual` of the webseed held across the wishlist walk could overlap a curl-thread `&mut
  tr_webseed_impl` in that test mode. The condition "no `core.with_peer` on another thread can overlap the call" is not
  shown; keep the raw form (`_raw`, 1:1 with today's level).
- Soundness: the safe wrapper (peer_msgs path only: session thread, from the peer pulse) holds `&tr_torrent` across the
  walk: the wishlist mediator reads the torrent (`tor_of`, shared), nothing on that path writes it. The webseed path
  (`_raw`) holds no torrent reference across the walk (L4).
  `&mut tr_swarm` from `swarm_ptr()` (root copy); the mediator borrows `sw.peers`/`sw.webseeds` disjoint from
  `sw.wishlist` (as today); peers are separate allocations; `peer.has_piece` only reads. `swarm_ptr()` reads manager
  memory: no `&mut tr_peerMgr` is live on either caller path (bandwidth_pulse raw -> pumpAllPeers -> peer pulse; webseed
  timer). No callback, no freeTorrent.
- Callers: peer_msgs.rs:4517 `tr_peerMgrGetNextRequests(&*(*this).tor_, &*this, n_wanted)` (inside the existing block);
  webseed.rs:312 `tr_peerMgrGetNextRequests_raw(core.tor as *const tr_torrent, peer, max_blocks)` (existing block).
- Unsafe: 7 -> 3: merged 4 (the is_done, swarm_ptr, `wishlist.is_some`, `wishlist.is_none` blocks fold into the core's
  one block, which replaces the `return unsafe {..}` block; all still raw derefs); none removed. Stay: the core block,
  the `_raw` marker (was the fn marker), the `_raw` closure's `(*peer).has_piece` deref. The safe wrapper adds none.
  Δ -4 (merges).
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
  call) then `(*this).make_new_peer_connections()` (item 2, same code step).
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
  Booked apart (review L2, D-685): removed 2 (the loop-1 and loop-2 `(*tor).swarm_ptr()` derefs become the safe
  `self.swarm_of(id)`); merged 2 to 4 (loop 1: the `is_running` and `remove_all_peers` blocks and close_bad_peers' `&*s`
  and back-pointer reads fold into the one per-torrent-step block; loop 2: the `is_running` and `peer_limit` blocks
  fold into one). Δ -4 to -6.
- Evidence: golden 1 (M1), rw15e tests 1 and 3, rw15b error-event disconnect.

### Item 8: tr_swarmGetStats(&tr_swarm) (unblocked)
- Current: `pub unsafe fn tr_swarmGetStats(swarm: *const tr_swarm)` (:4870-4900); callers torrent.rs:5598, tests.
- Target: `pub fn tr_swarmGetStats(swarm: &tr_swarm) -> tr_swarm_stats` (stats is a RefCell: interior writes through
  `&`); peer `is_active` reads keep one block. torrent.rs:5598: `tr_swarmGetStats(unsafe { &*self.swarm_ptr() })`
  (existing block). Soundness: `&tr_swarm` across peer reads and `count_active_webseeds` (reads tor, webseeds); stats
  borrow_mut through the RefCell; nothing re-enters.
- Unsafe: 2 -> 1: removed 1 (marker). Δ -1. torrent.rs 0. Test lines: c40_regress.rs:156, peer_mgr_wishlist_test.rs:4159, :4161 (sec. 7).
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
| :6818 `(*mgr).session` (initiate_connection) | `mgr.session` through `&tr_peerMgr` (item 2) | done in RW-15f (item 2) |
| :5497 rechokeUploads `(*s.manager).session` | `tor.session`: the `let tor: &tr_torrent = unsafe { &*s.tor }` of :5503 moves up above :5497 (both statements are pure reads, no side effect between them); the torrent's session is the manager's session; no behaviour change | done in RW-15f, Δ -1 (removal) |
| :4759 on_torrent_started `rechokeSoon` (makes `&mut tr_peerMgr` inside the started_ emit) | stays raw; no RW-15f `&mut self` method emits started_ (tr_peerMgrAddTorrent registers observers only) | RW-19 |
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
- Track C files (net.rs, sys_net.rs, timer_ev.rs, and C84's tests and tools/difftest lib_dht.rs): no edit. Item 2 does
  not wait for C84 (D-9201; sec. 0).
- `tr_torrent::add_pex(&mut self)` receiver live across AddPex (review L3) -> RW-27 add (sec. 4 item 4).
- handshake.rs: no edit (it keeps `*mut dyn tr_handshake__Mediator`; only the pointer's allocation changes).
- tools/difftest session_modes.rs: no edit (`create(.., callback, data)` kept, item 6).

## 7. Files for the code step (final, round 2; re-checked with `cargo check`)
Method: a throw-away stub of the signatures of items 2-5 and 8 on this base, `scripts/dev.sh cargo check --workspace
--all-targets`, then reverted (`ci-logs/check-A86-RW15f-sigstub.log`: the 30 errors and the stub diff). Every error site
is below; items 1, 6, 7, 10 change no public signature (their callers are inside the files listed). grep of crates/ and
tools/ for every changed name found no other caller (daemon, utils, difftest: none). Round 2: item 3 keeps the name and
signature of `tr_peerMgrAddTorrent`, so session.rs:8409 drops out; item 5's `_raw` takes the torrent raw (webseed.rs:312
argument form); the stub's `unused_unsafe` sites, hidden there by the type errors, are added (L1).
| file | lines (base fc926ba8) | items |
|---|---|---|
| crates/libtransmission/src/peer_mgr.rs | 1562-1578 (HandshakeMediator type, unchanged body), 2141-2202 (tr_swarm::new: self_root), 2690-2700 (rebuild_webseeds sink), 3019-3030 (peer_callback_webseed), 2436-2447 (peer_callback_bt), 3639-3699 (new: MediatorBox, root_), 3722-3729 (Drop), 3854 (`[gap: drop order]` note), 3856-3871 (fields), 3888-3896 (`swarm_in`, used by `swarm_of`), 4004-4042 (GetNextRequests core, safe wrapper, `_raw`), 4057-4088 (create_bit_torrent_peer: create_for_swarm), 4264-4328 (AddIncoming -> `add_incoming(&mut self)`), 4330-4368 (AddPex), 4778-4798 (AddTorrent: assert and two statements, raw receiver kept), 4865-4900 (swarmGetStats), 5497 (rechokeUploads session), 5868-6097 (close_peer, close_bad_peers, enforce*), 6103-6174 (reconnect_pulse, close_and_cull), 6653-6803 (get_peer_candidates: swarms argument, :6717), 6805-6875 (initiate_connection: `&tr_peerMgr`, root_ capture), 6881-6937 (make_new_peer_connections `&mut self`, :6923/:6925 `swarm_of`) | 1-8, 10 |
| crates/libtransmission/src/peer_msgs.rs | 77 (PeerSink), 1099/1131 (new: sink), 1867 (publish), 1974-1975 (field), 2378, 2382, 2390 (AddPex arg), 4517 (GetNextRequests arg), 5055-5058 (create + create_for_swarm) | 4, 5, 6 |
| crates/libtransmission/src/webseed.rs | 34, 232-233 (sink), 265 (publish), 312 (GetNextRequests_raw, torrent raw), 339/350 (new), 684-693 (create, bug72_create unchanged shape) | 5, 6 |
| crates/libtransmission/src/torrent.rs | 493 (add_pex: `self`, block goes), 5598 (swarmGetStats `&*`) | 4, 8 |
| crates/libtransmission/src/session.rs | 4184, 4241 (AddPex `&*tor`), 8388 (`(*self.peer_mgr_.ptr_).add_incoming(socket)`, same block) | 2, 4 |
| crates/libtransmission/src/tests/c40_regress.rs | 154, 155, 156, 168 | 4, 8 |
| crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs | 4155, 4159, 4161 | 4, 8 |
| crates/libtransmission/src/tests/rw15a_regress.rs | 88-89, 130-134, 146-147, 161-167, 183-184 | 4, 5 |
| crates/libtransmission/src/tests/rw15e_regress.rs | 212, 213 | 4 |
| crates/libtransmission/src/tests/rw15f_regress.rs | 33 (helper body only) | 4 |
| record files (DECISIONS.md, DEVIATIONS.md, LEDGER.csv, docs/audit/PLAN-units-*.md status) | the unit's rows, as PLAN.md asks | all |
Not edited: resume.rs (calls `add_pex`, unchanged), handshake.rs, peer_io.rs, net.rs, sys_net.rs, timer_ev.rs,
tests/mod.rs, rw15b_regress.rs, tools/difftest (session_modes.rs keeps `create(.., callback, data)`), every track-B file.

### Existing test lines that change (D-697; argument forms and the unsafe blocks they make unused; no expectation changes)
| line | now | after | reason |
|---|---|---|---|
| c40_regress.rs:154, :155, :168 | `tr_peerMgrAddPex(tor, ..)` (raw `tor`, in an unsafe block) | `tr_peerMgrAddPex(&*tor, ..)` (block stays: `&*tor`) | item 4: AddPex takes `&tr_torrent` |
| c40_regress.rs:156 | `tr_swarmGetStats((*tor).swarm_ptr())` | `tr_swarmGetStats(&*(*tor).swarm_ptr())` | item 8 |
| peer_mgr_wishlist_test.rs:4155 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` (block stays) | item 4 |
| peer_mgr_wishlist_test.rs:4159, :4161 | `tr_swarmGetStats((*tor).swarm_ptr())` | `tr_swarmGetStats(&*(*tor).swarm_ptr())` | item 8 |
| rw15a_regress.rs:88 | `// SAFETY: tor is a live, started torrent ..` | removed | item 5: the block it documents goes (a SAFETY line with no unsafe would be counted by count-unsafe.sh) |
| rw15a_regress.rs:89 | `unsafe { tr_peerMgrGetNextRequests(tor, peer as *const dyn tr_peer__virtual, numwant) }` | `tr_peerMgrGetNextRequests(torr(tor), peer, numwant)` | item 5 (safe form, peer by `&dyn`); else clippy `unused_unsafe` |
| rw15a_regress.rs:130 | `// SAFETY: a and b are live torrents ..` | removed | item 4: block goes (L1) |
| rw15a_regress.rs:131, :134 | `unsafe {` / `}` | removed | item 4: the block's only unsafe calls are the two AddPex calls; else `unused_unsafe` (L1) |
| rw15a_regress.rs:132, :133 | `EXPECT_EQ!(.., tr_peerMgrAddPex(a\|b, ..));` | `EXPECT_EQ!(.., tr_peerMgrAddPex(torr(a\|b), ..));`, one indent level less | item 4 |
| rw15a_regress.rs:146 | `// SAFETY: as above.` | removed | item 4 (L1) |
| rw15a_regress.rs:147 | `unsafe { tr_peerMgrAddPex(a, ..) };` | `tr_peerMgrAddPex(torr(a), ..);` | item 4 (block goes) |
| rw15a_regress.rs:161 | `// SAFETY: b is still live.` | removed | item 4 (L1; the review's :163 is this line) |
| rw15a_regress.rs:162, :167 | `unsafe {` / `};` | removed | item 4: only unsafe call is the AddPex at :165; else `unused_unsafe` (L1; the review's :164/:168) |
| rw15a_regress.rs:163-166 | `EXPECT_EQ!(` `1usize,` `tr_peerMgrAddPex(b, ..)` `)` | the same statement with `torr(b)` and a closing `);`, re-flowed by rustfmt (layout only) | item 4 |
| rw15a_regress.rs:183 | `// SAFETY: a is live.` | removed | item 4 (L1) |
| rw15a_regress.rs:184 | `unsafe { tr_peerMgrAddPex(a, ..) };` | `tr_peerMgrAddPex(torr(a), ..);` | item 4 (block goes) |
| rw15e_regress.rs:212, :213 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` (block stays) | item 4 |
| rw15f_regress.rs:33 (helper `add_pex`, round 2) | `unsafe { tr_peerMgrAddPex(tor, from, pex) }` | `unsafe { tr_peerMgrAddPex(&*tor, from, pex) }` (block stays) | item 4; no golden test line changes (L6) |
Changed in round 2 already (before the code step, not a migration change): rw15f_regress.rs :27-34 (helper added) and
:242 (was :233, `tr_peerMgrAddPex(tor, ..)` -> `add_pex(tor, ..)`), log `ci-logs/test-A86-RW15f-golden-r2.log`.
Unchanged on purpose: rw15e_regress.rs:83 and rw15f_regress.rs:24 (`reconnect_pulse` stays raw, item 7); the
`peer_mgr_.ptr_` readers (item 9 deferred); peer_msgs_test.rs:65, :291, rw10_webseed_golden.rs:194, :418 (`create` kept);
no test calls tr_peerMgrAddIncoming, make_new_peer_connections or tr_peerMgrAddTorrent (items 2, 3: none).

## 8. Order of the code step and gates
One sequence on `port` as it is (no C84 wait): one commit per item or group: 1+10, 2, 3, 4, 5, 8, 6, 7 (item 2 after
item 1, since it removes the mediator block item 1 leaves). Tests per commit: rw15 golden (rw15a-f), filters `rw15
peer_mgr peer_msgs webseed torrent resume` equal before/after, `scripts/asan.sh test tests::rw15b_regress` in the
container; cell gate: GPe equal, GRPC identical, GS all pass, full ASan (D-690).

## 9. Unsafe plan (peer_mgr.rs; before: production 202, tests 0)
Added, removed and merged are booked apart (D-685: a merge folds blocks and leaves every deref in place; a removal leaves
no unsafe operation behind).
| item | added | removed | merged | Δ |
|---|---|---|---|---|
| 1 mediator box (Drop `from_raw`) | +1 | 0 | 0 | +1 |
| 2 add_incoming, initiate_connection, make_new_peer_connections | 0 | -7 (AddIncoming 4, initiate_connection 2, make_new marker 1) | -1 (get_peer_candidates call blocks) | -8 |
| 3 AddTorrent (raw receiver kept, B1) | 0 | 0 | 0 | 0 |
| 4 AddPex | 0 | -2 | 0 | -2 |
| 5 GetNextRequests (core, safe wrapper, `_raw`) | 0 | 0 | -4 | -4 |
| 6 PeerSink | 0 | 0 | 0 | 0 |
| 7 reconnect split | 0 | -2 | -2 to -4 | -4 to -6 |
| 8 swarmGetStats | 0 | -1 | 0 | -1 |
| 9 (RW-19) | 0 | 0 | 0 | 0 |
| 10 :5497 session via `tor` | 0 | -1 | 0 | -1 |
| total | +1 | -13 | -7 to -9 | -19 to -21 |
**peer_mgr.rs after: production 181-183 (202 + 1 - 13 - 7..9), tests 0 -> 0** (the file has no test part).
Other files: torrent.rs -1 (removal: add_pex block); session.rs, peer_msgs.rs, webseed.rs 0. Tests: rw15a_regress.rs -5
(removals: the blocks at :89, :131, :147, :162, :184); rw15f_regress.rs +2 in round 2 (helper marker and block, 7 -> 9),
0 in the code step; c40, wishlist, rw15e 0. Nothing moved into a macro or helper except item 1's Drop (counted +1).

## 10. Round 2 changes (answer to `RW-15f-design-review.md` and D-9201)
| finding | answer | where |
|---|---|---|
| B1 (item 3: `&mut tr_peerMgr` live while webseed creation reads `swarms_`) | `tr_peerMgrAddTorrent` keeps its raw receiver; the swarm is built with only the raw root live (`let sw = tr_swarm::new(manager, tor);`), then `(*manager).add_swarm(id, sw)` in its own statement; the assert uses `(*manager).swarm_of(id)` in its own statement; `tr_peer::new` through webseed creation (also from on_got_metainfo) added to C1 (a); webseed `base.swarm` null at construction as upstream; Δ -1 -> 0, totals recomputed | sec. 0, 1 (C1), 4 item 3, 7, 9 |
| L1 (rw15a `unused_unsafe` lines) | listed with reasons (:88, :130, :131, :134, :146, :161, :162, :167, :183, and the re-flowed :163-166); the review's :163/:164/:168 are :161/:162/:167 on this base | sec. 7 table |
| L2 (merges vs removals) | item 1 booked +1 only; the mediator block removal moved to item 2; every item's Δ split into added/removed/merged | sec. 4 items 1, 2, 4, 5, 7, 8; sec. 9 |
| L3 (`tr_torrent::add_pex(&mut self)` receiver) | named, pre-existing, not made worse; home RW-27 add (with `tr_torrentStop(&mut)`) with entry text | sec. 4 item 4, sec. 6 |
| L4 (webseed path forms `&tr_torrent`) | `_raw` and the core take the torrent raw; references only call-scoped inside the core's block; item 5 Δ unchanged (-4, now all merges) | sec. 4 item 5, sec. 7, 9 |
| L5 (C84 statement) | corrected: C84 also changes net.rs, sys_net.rs, tests, tools/difftest lib_dht.rs; nothing on item 2's path | sec. 0, sec. 6 |
| L6 (golden test 3 names AddPex) | helper `add_pex` in rw15f_regress.rs (:27-34), test 3 calls it (:242); rw15f 4/4, M3 still kills test 3 only, fmt and clippy rc 0 (`ci-logs/test-A86-RW15f-golden-r2.log`); the code step changes only the helper body (:33) | sec. 3, 7 |
| D-9201 (item 2 unblocked) | item 2 in the code step now: peer_mgr.rs plus session.rs:8388 only; get_peer_candidates takes the swarm map (:6717 without `swarm_ptr`); unsafe planned per function; order in sec. 8 | sec. 0, 4 item 2, 7, 8, 9, 10 |
