# RW-15e design (A82, worker 82-1 opus, phase 1: golden tests + design; no production change)

Base: `port` 14f52d22. Branch A82-RW15e. Rust line numbers below are of that base (`crates/libtransmission/src/`);
C++ lines are of `upstream/libtransmission/peer-mgr.cc` unless another file is named.

## 0. Verdict
- A pulse whose body calls code that re-enters the manager cannot hold `&mut tr_peerMgr` across that call (sec. 1, C1).
  Every one of the three pulses has such a call between its pure steps, so none of them can be a single
  `fn pulse_x(&mut self, ctx)` without moving those calls after the pulse, which reorders side effects that the
  golden tests now pin (M1b, M3, M4 below).
- What is sound and order-preserving: each pulse becomes a thin sequencer (entry keeps the manager root pointer)
  that alternates **pure phases by `&mut self` + `Ctx`** (decisions, lists, swarm-local edits) with **raw callback
  phases** (peer pulse, torrent upkeep and signals, seed-limit stop, peer close), in exactly the upstream order.
  This removes the per-swarm and per-torrent derefs inside the pure parts; the raw phases keep one `unsafe` each.
- Facade rest, callback type and the `manager` back-pointer convert cleanly (sec. 4-6). The `tor` back-pointer and the
  pulse `torrents_` iteration during callbacks need a rule decision (sec. 7).

## 1. Shared constraints (apply to every conversion below)
- C1 (aliasing). While a `&mut tr_peerMgr` is live (a fn argument is protected for the whole call), nothing may read
  or write manager memory through another pointer. Routes that do, and that are reachable from the pulses:
  (a) `tr_torrent::swarm_ptr()` -> `session.peer_mgr_.ptr_` -> `swarm_of(id)` reads `swarms_` (torrent.rs; used by
  tr_peerMgrGetNextRequests, the read facade, pumpAllPeers, enforceSessionPeerLimit, AddPex);
  (b) `tr_swarm.manager` back-pointer (5 uses: on_torrent_started `rechokeSoon` :4759, AddPex lock :4340, peer and
  handshake creation);
  (c) torrent removal from a session callback: tr_torrentRemove -> run_for_torrent_with (synchronous on the session
  thread, torrent.rs:4524-4535) -> freeTorrent -> `remove_swarm`/`detach_swarm` mutate `swarms_`;
  (d) tr_torrentStop from a callback -> `stop_now` -> swarm stop -> `remove_all_peers` (peer destructors) and
  `outbound_candidates_`/rechoke via the manager;
  (e) the session lock `unique_lock()` is a recursive mutex in the session (not manager memory): harmless.
  The swarm itself is a separate heap object (`SwarmBox` NonNull from Box::into_raw), so a `&mut tr_peerMgr` does
  not cover it; a `&mut tr_swarm` from `swarm_mut` does, for its own lifetime.
- C2 (provenance). Pointers into the manager that outlive a call (the handshake mediator `&mut handshake_mediator_`
  stored in each handshake, the `manager` back-pointer in each swarm, timer and blocklist closures) must be derived
  from the `Box::into_raw` root (`this_ptr`, peer_mgr.rs:3669-3687), never from a `&mut self`: a later `&mut` taken
  from the root pops the earlier `&mut` and every pointer derived from it (Stacked Borrows). A `&mut self` method that
  creates handshakes or swarms therefore needs the root: proposed `root_: *mut tr_peerMgr` field set once in
  `tr_peerMgr::new` from `this_ptr` (reading the field is fine; it is dereferenced only after the `&mut` has ended or
  only to form `addr_of_mut!((*root).handshake_mediator_)` which is stored, not dereferenced, during the call).
- C3 (list mutation). The pulses iterate `(*torrents_).iter()` live while callbacks may add or remove torrents
  (C1 c). Upstream iterates `tr_torrents` by range-for in the same situation (iterator invalidation, UB upstream).
  Proposal: iterate a snapshot of ids taken at the same point and re-resolve each id (skip a removed torrent). Same
  order as upstream in every defined case; recorded as a deviation (`peer_mgr.6xx`, list snapshot). If the OWNER
  rules this is an order change, the raw phases keep the live iteration (no unsafe gain lost, only C3 stays open).
- C4 (event delivery stays synchronous): RW-15c table (A75 note) still holds: no peer callback runs under a live
  swarm reference; no deferred queue is introduced.

## 2. Golden tests (commit bc2a12e3, SAFETY line 85f455b7)
`crates/libtransmission/src/tests/rw15e_regress.rs`, child module of `rw15b_regress.rs` (4 appended lines, no existing
line changed; D-697: no existing test line changed). Deterministic: state set in one session-thread closure; the
after-pulse state is read in a closure queued from inside the pulse (runs after the timer callback, before the next pulse).
| test | pins (upstream) | mutation (peer_mgr.rs, reverted) | result |
|---|---|---|---|
| `rw15e_bandwidth_done_signal_before_reconnect_close` | `done_` emitted inside `do_idle_work` with the seed peer still connected; reconnect_pulse after the upkeep closes it in the same pulse (2568, 2571; torrent.h:940-955) | M1 reconnect_pulse before the upkeep loop; M1b signals emitted after reconnect_pulse | M1: after peers=1; M1b: done peers=0 |
| `rw15e_bandwidth_upkeep_per_torrent_in_list_order` | per torrent idle work + emit, list order, before the next torrent (2565-2569) | M2 upkeep loop reversed; (M1b also kills it) | M2: order [1,2] vs [2,1]; M1b: first sees second done |
| `rw15e_reconnect_close_before_new_connections` | close_bad_peers (2415) before make_new_peer_connections (2432): the freed slot is used in the same pulse; tr_peerMgrAddPex returns 1 twice, pool +1 (1473) | M3 make_new_peer_connections first | M3: candidate not attempted |
| `rw15e_rechoke_seed_limit_stop_before_choke` | per torrent stop_if_seed_limit_reached (2212) and its session callback before rechokeUploads (2219); a callback that stops the torrent skips the rechoke (second is_running, 2215) | M4 stop moved after rechokeUploads/updateInterest | M4: callback sees B unchoked |
Logs: `ci-logs/test-A82-RW15e-before.log` (filters `rw15 peer_mgr peer_msgs torrent webseed`: 174/174, rw15 19/19,
rw15e 4/4), `ci-logs/test-A82-RW15e-mutation-M1.log`, `-M1b`, `-M2`, `-M3`, `-M4` (diff + run each),
`ci-logs/test-A82-RW15e-checks.log` (rustfmt --check rc 0 after rustfmt of the new file, clippy -p libtransmission
--all-targets -D warnings rc 0). Mutation runs were on the file before rustfmt (layout only).
The test calls `tr_peerMgr::reconnect_pulse` once, in the helper `run_reconnect_pulse` (rw15e_regress.rs:80-83): the
only test line the code change may touch (D-697: list it).
Not pinned (not distinguishable from outside): pumpAllPeers before `allocate` (2563, 2567); enforceSwarmPeerLimit vs
enforceSessionPeerLimit order. Both stay unchanged by the plan.

## 3. Pulses: call-by-call
Legend: P = pure phase by `&mut self`/`&mut tr_swarm`; R = raw phase (no manager or swarm reference live).
### 3.1 bandwidth_pulse (peer_mgr.rs:6390-6420; C++ 2553-2572)
| call | C++ | re-enters / frees? (chain) | plan |
|---|---|---|---|
| `unique_lock()` | 2557 | no (session recursive mutex) | keep, first |
| pumpAllPeers list (6344-6360) | 2533-2541 | no | P: `fn pump_list(&mut self, ctx) -> Vec<PeerHandle>` (torrents in ctx order, `swarm_mut(id).peers`), shuffle with the same thread-local urbg |
| `tr_peerMsgsImpl::pulse(peer)` (6375) | 2545-2549 | yes: maybe_send_block_requests -> tr_peerMgrGetNextRequests -> swarm_ptr (C1 a) + wishlist; SentRequest/SentCancel -> peer_callback_bt -> swarm; peer io write/error -> Error -> disconnect_soon (flag only, no free) | R: no manager borrow; handles as raw (upstream keeps raw `tr_peerMsgs*` too) |
| `top_bandwidth_.allocate` (6402) | 2567 | session object; io flush may raise io errors -> Error -> disconnect_soon only | R, unchanged |
| `do_idle_work_queued` + `emit_pending_signals` per torrent (6408-6413) | 2565-2569 | yes: completeness -> onTorrentCompletenessChanged (session callback), set_location, announcer; `is_stopping_` -> tr_torrentStop -> stop_now -> remove_all_peers (destructors); `done_`/`piece_completed_`/`got_bad_piece_` observers (swarm strikes, wishlist); a client callback may remove the torrent (C1 c) | R per torrent, idle then emit, list order (C3 snapshot); pinned by tests 1-2 |
| `reconnect_pulse` (6416) | 2571 | see 3.2 | after the upkeep, pinned by test 1 |
Cannot be `&mut self` as a whole: R phases (peer pulse, upkeep) re-enter by C1 a/c/d. Deferring them reorders (M1b).
### 3.2 reconnect_pulse (6077-6137; C++ 2396-2433)
| call | C++ | re-enters / frees? | plan |
|---|---|---|---|
| per torrent `!is_running` -> `remove_all_peers` | 2409-2412 | frees peers: peer destructor (wishlist on_peer_disconnect via mediator: reads torrent and other peers through raw handles; bandwidth unlink; peer_io close; peer_info set_connected) | R per torrent |
| else `get_peers_to_close` (5904-5925, pure on `&tr_swarm`) then `close_peer` each | 2413-2416 | decision pure; close frees (as above) | P decide(t) then R close(t), per torrent interleaved as upstream (deciding all torrents first would be equal today, as shouldPeerBeClosed reads only its own torrent and swarm, but a peer destructor may touch the wishlist/torrent, so keep the upstream interleave) |
| enforceSwarmPeerLimit (5968) per running torrent | 2419-2426 | sort pure; close frees | P sort/pick, R close; per torrent |
| enforceSessionPeerLimit (6014) | 2429 | list via swarm_ptr (C1 a); close frees | P list (via `swarm_mut`, not swarm_ptr), R close |
| make_new_peer_connections (6835) | 2432, 2815-2840 | get_peer_candidates pure (reads torrents, swarms, pool; writes `outbound_candidates_`); initiate_connection: `tr_peerIo::new_outgoing` (socket/uTP connect: no synchronous callback), `start_handshake` (tr_handshake::new writes buffered, never fires on_done: RW-15c note), stores the mediator pointer (C2) | P by `&mut self` with `root_` for the mediator pointer (C2); after the closes, pinned by test 3 |
### 3.3 rechoke_pulse (5692-5730; C++ 2199-2226; torrent.cc:464-492)
| call | C++ | re-enters / frees? | plan |
|---|---|---|---|
| `stop_if_seed_limit_reached(tor)` (5716) | 2212 | yes: stop_soon (flag) then session `onRatioLimitHit`/`onIdleLimitHit` -> client callback: may tr_torrentStop (synchronous stop_now -> remove_all_peers; test 4 does this) or tr_torrentRemove (frees the torrent and detaches its swarm, C1 c) | R per torrent, before the rechoke of that torrent (test 4) |
| second `is_running()` + `swarm.stats.peer_count` | 2215-2217 | no | R read after the callback (re-resolve the torrent by id: FINDING below) |
| rechokeUploads (5480) + updateInterest (5299) | 2219-2220 | swarm-local: peer `set_choke`/`set_interested` -> `protocol_send_*` (buffered write, no publish: peer_msgs.rs:1371-1380); salter, optimistic fields; reads torrent and session upload slots | P: `fn rechoke(&mut tr_swarm, tor: &tr_torrent, now)` by `swarm_mut` (both fns lose `unsafe fn`); code phase re-checks that no `set_choke` path publishes |
- FINDING (not fixed here, upstream shape): a ratio/idle callback that calls tr_torrentRemove frees the torrent
  synchronously; rechoke_pulse then calls `(*tor).is_running()` on it (5721) - use after free, as upstream
  (`tor->is_running()` after the callback). The id re-resolve of C3 closes it. No test exercises it (a removal
  inside the pulse would need ASan in the container to show it); home: this unit's code phase with C3.

## 4. Facade rest
| fn (Rust line; C++) | today | plan | callers to touch |
|---|---|---|---|
| tr_peerMgrGetNextRequests (4010; 1313) | `unsafe fn (*mut tr_torrent, *const dyn tr_peer__virtual, n)` | `fn (tor: &tr_torrent, peer: &dyn tr_peer__virtual, n)`; body keeps one block for the swarm (`swarm_ptr`) and the wishlist `&mut`; re-entry: wishlist mediator reads only (shared) | peer_msgs.rs (maybe_send_block_requests), webseed.rs (request path), tests/peer_mgr_wishlist_test.rs call sites if any |
| tr_swarmGetStats (4870; 1751) | `unsafe fn (*const tr_swarm)` | `fn (&tr_swarm)` (reads the `stats` RefCell only) | torrent.rs stats (callers already hold `&self`) |
| tr_peerMgrAddPex (4335; 1473) | `unsafe fn (*mut tr_torrent, ..)` | `fn (&tr_torrent, from, &[tr_pex])`; ensure_info_exists is swarm-local (pool insert, counts); manager lock through the root | peer_msgs.rs (ut_pex), session.rs/torrent.rs (resume, LPD, DHT, tracker), resume.rs, tests |
| tr_peerMgrAddTorrent (4783; 1710) | `unsafe fn (*mut tr_peerMgr, *mut tr_torrent)` | `fn add_torrent(&mut self, tor: &mut tr_torrent)` creating the swarm with `manager = self.root_` (C2); observer closures capture the swarm NonNull (root-derived, unchanged) | session.rs / torrent.rs init (1 line) |
| tr_peerMgrAddIncoming (4269; 1445) | `unsafe fn (*mut tr_peerMgr, socket)` | `fn add_incoming(&mut self, socket)`: blocklist check, handshake with mediator from `root_` (C2), insert into `incoming_handshakes`; tr_handshake::new never fires on_done during the call (RW-15c) | session.rs `addIncoming` (1 line) |
| tr_peerMgrNew/Free (3968/3980; 1286/1291) | raw root | owning newtype `PeerMgrOwner(NonNull<tr_peerMgr>)` in `tr_session__peer_mgr_unique_ptr`, Drop does `Box::from_raw`; the `unsafe` moves into Drop (D-685: not counted as removed) | session.rs (field and 2 call sites) |
The read facade (GetPeers, availability, PeerStats, Webseed) was done in RW-15d; unchanged.

## 5. Callback type (item 3)
- Today: `tr_peer_callback_bt = Option<fn(*mut dyn tr_peerMsgs__virtual, &tr_peer_event, *mut c_void)>` (peer_msgs.rs:77),
  stored with `callback_data` (field :1994), built by peer_mgr.rs:4067 (`&tr_swarm::peer_callback_bt`, swarm as
  `*mut c_void`) and by tools/difftest/src/bin/difftest_peer/session_modes.rs:450-451 (`Some(peer_callback), ctx_p as *mut c_void`).
- Plan: store `enum PeerSink { Swarm(NonNull<tr_swarm>), Raw(fn(..), *mut c_void) }`; `publish` matches and calls
  `tr_swarm::peer_callback_bt(self_ptr, event, swarm)` directly (typed; the `vs as *mut tr_swarm` cast and its block in
  peer_callback_bt go) or the raw fn. Same call, same place, same order (synchronous, C4).
  `tr_peerMsgs::create` keeps its raw-callback signature for the difftest caller; peer_mgr uses a new
  `create_for_swarm(.., swarm)`: **no forced line in session_modes.rs needed**. Fallback if the reviewer wants a
  single constructor: session_modes.rs:450-451 becomes one line `PeerSink::Raw(peer_callback, ctx_p as *mut c_void),`.
  Webseed (`peer_callback_webseed`, peer_mgr.rs:3019; webseed.rs constructor) gets the same `Swarm` arm.

## 6. Back-pointers (item 6)
- `tr_swarm.manager` (5 uses): replace by `session` + `(*session).peer_mgr_` root lookups is a pointer swap with no
  safety gain; better: keep it but make it the root (C2) and document; the `rechokeSoon` use (on_torrent_started,
  :4759) becomes a call through the root after no `&mut` is live (it is reached from torrent `started_` observers).
- `tr_swarm.tor` (42 uses of `.tor`, every arm reading the torrent): replace by `tor_id` and pass `&tr_torrent`
  from callers. P phases get the torrent from `Ctx`; event arms (peer_callback_bt -> handle) have no torrent in hand
  and would look it up through the session by id each event (GotBlock per block): same unsafe count (one session
  deref instead of one torrent deref), new lookup cost, gain only for doomed swarms (null instead of dangling,
  already guarded by RW-15a detach). Judged not worth it inside RW-15e: home RW-19 (or new unit RW-15f "swarm
  without torrent back-pointer"), after RW-27 settles the torrent receiver forms.

## 7. Parts not convertible without an order change (and homes)
1. A whole-pulse `&mut self` for bandwidth/reconnect/rechoke: needs the R phases deferred after the pulse; M1b, M3,
   M4 show that reorders (signals vs reconnect close; closes vs new connections; seed-limit callback vs choke).
   Not done by design; the sequencer shape (sec. 3) is the RW-15e target. Recorded as a deviation `peer_mgr.604` update.
2. The peer pulse loop and torrent upkeep stay raw until C1 a is gone (swarm lookup not through manager memory, e.g.
   the swarm table in the session or a torrent-held `NonNull<tr_swarm>` as upstream `tor->swarm`): home RW-19
   (ownership rest), with RW-27 for the torrent side.
3. `tr_swarm.tor` removal: RW-19 / RW-15f (sec. 6).
4. on_handshake_done: out of scope (BUG-83 first).

## 8. Files and lines the code phase touches (base 14f52d22)
- peer_mgr.rs: fields/new 3640-3700 (`root_`), 3783-3790 (rechoke marshall), 3968-4000 (New/Free), 4010-4056
  (GetNextRequests), 4067 (create_for_swarm), 4269-4334 (AddIncoming), 4335-4380 (AddPex), 4783-4800 (AddTorrent),
  4870-4880 (GetStats), 5299-5480+ (updateInterest, rechokeUploads to `&mut tr_swarm`), 5692-5730 (rechoke), 5839,
  5945-6060 (close/enforce split), 6077-6137 (reconnect), 6344-6420 (pump, bandwidth), 6835-6875 (make_new),
  2436/3019/3104 (callback entry casts).
- peer_msgs.rs: 77 (type kept), 1122/1994/5078 (sink), call sites of tr_peerMgrGetNextRequests and tr_peerMgrAddPex.
- webseed.rs: constructor sink, tr_peerMgrGetNextRequests call site.
- torrent.rs: tr_swarmGetStats call sites; resume.rs/session.rs: AddPex/AddTorrent/AddIncoming/New/Free call sites.
- tests: rw15e_regress.rs:82 (`run_reconnect_pulse` body, if the pulse signature changes); peer_mgr_wishlist_test.rs
  call-site lines only if a converted fn is called there. session_modes.rs: none (sec. 5).

## 9. Unsafe count (scripts/count-unsafe.sh, ci-logs/unsafe-A82-RW15e-before.log)
- Before (port 14f52d22): TOTAL 1820 (production 1324, tests 496); peer_mgr.rs 204, peer_msgs.rs 37, torrent.rs 171,
  webseed.rs 13, session.rs 273. With the new test file: 1830 (rw15e_regress.rs +10, tests 506).
- Plan (estimate from `unsafe` tokens in the touched ranges of peer_mgr.rs, about 79 today: pulses 32, facade 25,
  rechokeUploads/updateInterest 16, callback entries): production about -30 to -40 in peer_mgr.rs (unsafe fn markers
  of the pulses, facade and rechoke helpers; per-swarm/per-torrent derefs in P phases), +2 to +4 for the root pointer
  and sink dispatch, New/Free unsafe moved into the owner's Drop (not counted as removed, D-685). Call sites in
  peer_msgs/webseed/torrent/session lose their `unsafe {}` around converted facade calls (about -8). Tests: +0 except
  if `run_reconnect_pulse` becomes safe (-1).
