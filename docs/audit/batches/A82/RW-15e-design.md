# RW-15e design (A82; round 1 worker 82-1, round 2 worker 82-2 opus; no production change)

Base: `port` 14f52d22. Branch A82-RW15e. Rust lines are of that base (`crates/libtransmission/src/`); C++ lines are of
`upstream/libtransmission/peer-mgr.cc` unless another file is named. Review: `RW-15e-design-review.md` (FIX, 3 BLOCKER,
5 HIGH, 3 LOW). COORD rulings for round 2: D-8801 (freed torrent split; prefer a smaller safe unit; pin any unpinned order).

## 0. Verdict (round 2)
- The unit is narrowed to what can be argued line by line: **rechoke_pulse** (P phase by `&mut tr_swarm` built from the
  swarm root with no manager reference live; `rechokeUploads`/`updateInterest` become safe fns) and **id snapshots with
  re-resolve** in the rechoke and bandwidth loops (the peer_mgr part of the freed-torrent bug). Order: unchanged in every
  execution where upstream is defined; pinned by five golden tests (sec. 3).
- No method in this unit takes `&mut tr_peerMgr`. Everything that would need one across a handshake, torrent or swarm
  creation (B1, H5, H6), the facade rest, the callback type and the back-pointers move to a proposed unit **RW-15f**
  (entry text in sec. 6.1). The torrent.rs use-after-free sites go to a proposed **BUG-86** (sec. 6.2); the torrent.rs
  `&mut tr_torrent` receivers kept across re-entry (B3) go to an **RW-27 add** (sec. 6.3).

## 1. Round 1 -> 2 changes
| review item | answer | where |
|---|---|---|
| B1 mediator inside the manager, `tr_handshake::new` derefs it at once (handshake.rs:224 `mediator_mut().timer_maker()`, :312 `mediator().torrent()`, `allows_dht`; field peer_mgr.rs:3862, built :3653; uses :4315, :6814) | Moved out. No `make_new_peer_connections(&mut self)` and no `add_incoming(&mut self)` in RW-15e: both stay raw as on the base (no `&mut tr_peerMgr` ever live, so the mediator deref is not under a protector). The round-1 `root_` field is dropped. RW-15f converts them only after the mediator is its own `Box::into_raw` heap object (NonNull field, freed in the manager's drop after `incoming_handshakes` and every swarm's outgoing handshakes) and after a check that no mediator method reads manager memory | sec. 6.1 items 1-2 |
| B2 rechokeUploads reads the manager via the back-pointer (peer_mgr.rs:5495; also :2842) inside a planned `&mut` phase | Fixed. The P phase takes `s: &mut tr_swarm` made in `rechoke_pulse` (a raw `*const Self` sequencer, unchanged) from `(*tor).swarm_ptr()`, which returns `swarms_[id].0.as_ptr()`, the `Box::into_raw` root (:3895). `swarm_mut` (`&mut self` of the manager) is not used. No `&tr_peerMgr`/`&mut tr_peerMgr` is live in the pulse (the lock is `RecursiveRawGuard` = `Guard<Arc<RecursiveMutex>>`, shim/conc.rs:248, no borrow), so :5495 `(*(*s).manager).session` is a raw read with no protector over manager memory: kept 1:1, no deviation. Full `manager` use list in sec. 2 C1 b; :2842 (`on_torrent_doomed` -> `detach_swarm`) is reached only from R steps, where no manager reference is live | sec. 4.1 |
| B3 R phases hold `&mut tr_torrent` across re-entry (torrent.rs:1886/1901, :6464/:6548, :4497) | Listed in the call tables (sec. 4.1, 4.2); moved out to an RW-27 add (entry text sec. 6.3): torrent.rs is not in this unit's files. The R-step SAFETY lines say "no peer-manager, swarm or torrent-table reference is live" and name the torrent receivers' own `&mut` as open (RW-27 add), never "no reference live" | sec. 2 C4, 6.3 |
| H4 item-4 fix incomplete | Split per D-8801 (1). IN: snapshot + re-resolve at peer_mgr.rs:5706, :5723 (rechoke) and :6412, :6415, :6417 (bandwidth: re-resolve before idle work and again between idle work and emit; this also keeps the freed pointer away from torrent.rs:2824 for this caller). OUT: torrent.rs:3916, :6549ff, :2824 (other callers) as proposed BUG-86 with lines and an UPSTREAM_BUGS row text | sec. 4, 6.2 |
| H5 `add_torrent(&mut self, tor: &mut tr_torrent)` provenance | Moved out (AddTorrent stays as on the base). RW-15f rule: the stored `tor` (swarm.tor, 12 observer closures peer_mgr.rs:2145-2190) is the session table's `*mut tr_torrent` (session.rs:8409), never derived from a `&mut tr_torrent` argument | sec. 6.1 item 3 |
| H6 provenance of `PeerSink::Swarm` and pump handles | Callback type moved out to RW-15f with the rule: the swarm pointer is a copy of `swarms_[id].0` (:3895) or of a stored peer pointer (`get_unsized`), never derived from a `swarm_mut` reference. Pump handles: pumpAllPeers is unchanged (raw `get_unsized` copies, :6355) | sec. 2 C2, 6.1 item 6 |
| H7 Ctx lifetime across R phases | No `Ctx` and no `&tr_torrents` is held across any R step: the snapshot is an owned `Vec<tr_torrent_id_t>` built in one statement at the loop head; each use re-resolves through `(*torrents_).get(id)` (torrents.rs:64, a call-scoped `&self`). This also ends the base's live `iter()` borrow of the table across the callbacks (:5706, :6412) | sec. 2 C3 |
| H8 per-torrent interleave of rechoke not pinned | New golden test `rw15e_rechoke_per_torrent_interleave` (passes on base; killed by M5 = loop split). Reconnect's per-torrent interleave of remove_all_peers/close_bad_peers: reconnect_pulse is not changed by RW-15e, so no pin is needed now; RW-15f must add one before it splits that loop. Removal-in-callback behaviour: a container-ASan regression test belongs to BUG-86 (it cannot pass while torrent.rs:3916 stays, sec. 6.2) | sec. 3, 6.1, 6.2 |
| L9 allocate entry incomplete | Corrected: `phase_one(TR_DOWN)` -> flush -> try_read runs handshake `can_read` -> on_done -> on_handshake_done (writes `incoming_handshakes`, creates peers in a swarm) and peer message handlers (GotBlock -> completion, signals). Stays R, unchanged | sec. 4.2 |
| L10 `swarm_ptr` location and lines | Fixed: `tr_torrent::swarm_ptr` is defined at peer_mgr.rs:3920-3930 (reads `(*session).peer_mgr_.ptr_` -> `swarm_of`, :3894); rechoke's second `is_running` is :5723 | sec. 2 C1 a, 4.1 |
| L11 `tr_peerMgrGetNextRequests(.., &dyn ..)` from webseed.rs:312 | Moved out with the facade rest; RW-15f rule: the webseed argument stays raw unless no `core.with_peer` on another thread can overlap the call (shown in the RW-15f design) | sec. 6.1 item 5 |
| Item 5 (unsafe-to-convert parts) | Accepted as reviewed: peer-pulse loop and upkeep stay raw; `tr_swarm.tor` to RW-19; whole-pulse `&mut` rejected (M1b, M3, M4, M5) | sec. 5 |

## 2. Shared constraints (revised)
- C1 (aliasing). While a `&mut T` argument is live, nothing may touch `T`'s memory through another pointer. Routes into
  manager memory reachable from the pulses: (a) `tr_torrent::swarm_ptr()` (peer_mgr.rs:3920-3930) -> `(*session).peer_mgr_.ptr_`
  -> `swarm_of` (:3894) reads `swarms_`; (b) the `tr_swarm.manager` back-pointer, all uses: :2842 (`on_torrent_doomed`
  -> `detach_swarm`, a `&mut tr_peerMgr` write, reached from freeTorrent), :4315 (incoming handshake mediator), :4342
  (AddPex lock), :4759 (`rechokeSoon` in on_torrent_started), :5209, :5495 (rechokeUploads session), :6814 (outgoing
  handshake mediator); (c) torrent removal from a client callback (tr_torrentRemove -> synchronous freeTorrent ->
  `detach_swarm`/`remove_swarm`, `torrents().remove`, torrents.rs:431-443); (d) tr_torrentStop from a callback ->
  stop_now -> swarm stop -> remove_all_peers; (e) the session lock (`Arc<RecursiveMutex>`): no borrow.
  **RW-15e rule:** no function of this unit holds `&tr_peerMgr`, `&mut tr_peerMgr` or `&tr_torrents` across a call;
  the only new long-lived reference is the rechoke P phase's `&mut tr_swarm`, and nothing it calls leaves the swarm's
  own code (sec. 4.1, call table).
- C2 (provenance). A pointer kept past a call is a copy of an allocation root, never derived from a reference: swarm
  = `swarms_[id].0` (SwarmBox, from `Box::into_raw` in tr_swarm::new) or `swarm_ptr()`; peer = `get_unsized()` of the
  stored peer; torrent = the session table's `*mut tr_torrent`; manager = the `Box::into_raw` result (:3669). In this
  unit the `&mut tr_swarm` of the P phase is made from `swarm_ptr()` and dropped before the next R step; no pointer is
  derived from it and stored (the `optimistic` field gets a `msgs_` copy of a stored peer pointer, as today).
- C3 (list mutation). Each pulse loop iterates an owned id snapshot taken at the point where upstream's range-for
  begins (`let ids: Vec<tr_torrent_id_t> = (*torrents_).iter().map(|&t| (*t).id()).collect();`, by_hash_ order as the
  base, torrents.rs:258), and re-resolves `tor = (*torrents_).get(id)` (null after removal, torrents.rs:441; ids are
  never reused, torrents.cc:74-75) before each use after a possible callback. Same order as upstream in every defined
  execution (upstream's range-for over `torrents_` is invalidated by a removal, torrents.cc:86-87, or an insertion);
  differs only in the UB case, which skips the removed torrent. Deviation row (sec. 8) and UPSTREAM_BUGS row (sec. 6.2).
- C4 (event delivery stays synchronous; R-step wording). No deferred queue. R-step SAFETY lines read: "no peer-manager,
  swarm or torrent-table reference is live; the torrent's own receiver may hold `&mut tr_torrent` across this
  re-entry (torrent.rs:1886, :6464, :4497: open, RW-27 add)".

## 3. Golden tests (bc2a12e3; round 2 adds test 5)
`crates/libtransmission/src/tests/rw15e_regress.rs` (child module of rw15b_regress.rs). D-697: no existing test line
changed in either round; round 2 appends 101 lines (test 5, its statics and its callback).
| test | pins (upstream) | mutation (peer_mgr.rs, reverted) | result |
|---|---|---|---|
| 1 `rw15e_bandwidth_done_signal_before_reconnect_close` | `done_` emitted in do_idle_work with the seed still connected; reconnect closes it in the same pulse (2568, 2571) | M1, M1b | killed (round 1) |
| 2 `rw15e_bandwidth_upkeep_per_torrent_in_list_order` | idle work + emit per torrent, list order (2565-2569) | M2, M1b | killed (round 1) |
| 3 `rw15e_reconnect_close_before_new_connections` | close_bad_peers before make_new_peer_connections (2415, 2432) | M3 | killed (round 1) |
| 4 `rw15e_rechoke_seed_limit_stop_before_choke` | per torrent stop_if_seed_limit_reached + callback before rechokeUploads; second is_running (2212-2219) | M4 | killed (round 1) |
| 5 `rw15e_rechoke_per_torrent_interleave` (new) | one pass per torrent in list order (2207-2223): the first torrent's rechokeUploads has unchoked its interested leecher B before the second torrent's ratio-limit callback runs (callback records `Some(true)`) | M5: loop split, every torrent's stop step first, then every rechoke | killed: `[Some(true)] vs [Some(false)]` |
Logs: `ci-logs/test-A82-RW15e-r2-before.log` (base fd5deb42 + test 5; filters `rw15 peer_mgr peer_msgs torrent
webseed`: 175/175, rw15e 5/5, rc 0; load 56 -> 21, no timeout), `ci-logs/test-A82-RW15e-mutation-M5.log` (diff + run,
rc 101, only test 5 fails), `ci-logs/test-A82-RW15e-r2-checks.log` (M5 reverted; rustfmt applied to the new lines
only, `--check` rc 0; clippy -p libtransmission --all-targets -D warnings rc 0; rw15e 5/5 after rustfmt). M5 ran on
the file before rustfmt (layout only). Round-1 logs unchanged.
The code phase changes no test line (reconnect_pulse keeps its signature, so `run_reconnect_pulse`, :81-84, stays).

## 4. In scope: call by call
Legend: P = phase holding `s: &mut tr_swarm` (made from the root, sec. 2 C2); R = raw step (C4 wording).
### 4.1 rechoke_pulse (peer_mgr.rs:5692-5745; C++ 2199-2226; torrent.cc:464-492)
Shape: stays `pub unsafe fn rechoke_pulse(this: *const Self)` (called by `rechoke_pulse_marshall`, :3784-3790); body:
| step | C++ | re-enters / frees? | plan |
|---|---|---|---|
| `lock`, `now` | 2203-2204 | no | unchanged |
| snapshot (replaces `for tor in (*torrents_).iter()` :5706) | 2207 | no | `ids: Vec<id>` (C3) |
| per id: `tor = get(id)`; null -> continue | - | no | new (C3) |
| `is_running` -> `stop_if_seed_limit_reached(tor)` (:5716; torrent.rs:3870) | 2209-2212 | yes: onRatioLimitHit/onIdleLimitHit client callback may tr_torrentStop (stop_now -> remove_all_peers: test 4) or tr_torrentRemove (frees tor, detaches the swarm via :2842); inside, torrent.rs:3916 re-borrows the torrent after the callback (BUG-86) | R, unchanged call |
| re-resolve `tor = get(id)`; null -> continue | - | no | new: the peer_mgr part of the UAF (:5723 read of a freed torrent) |
| second `is_running` (:5723), `swarm = swarm_ptr()`, `stats.borrow().peer_count > 0` (:5727-5729) | 2215-2217 | no | unchanged reads |
| `let s = &mut *swarm;` then `rechokeUploads(s, now)`, `updateInterest(s)` (:5732, :5734) | 2219-2220 | no (below) | P; `s` dropped at the end of the block, before the next id |
P phase body, every call checked: rechokeUploads (5480ff) reads `s.tor` (torrent: shared reads only, `client_can_upload`,
`bandwidth().is_maxed_out`), `(*(*s).manager).session` (:5495, raw read, no manager reference live), session
`uploadSlotsPerTorrent` (read), peers by `get_unsized` (stored peer pointers): `base_peer_msgs*` reads,
`set_choke` (peer_msgs.rs:1371: fibrillation check, `set_peer_choked`, `protocol_send_choke` -> `protocol_send_message`
:2516 -> `tr_peerIo::write` peer_io.rs:278 -> `write_bytes` :1881 buffers and calls `flush_outbuf_soon` (deferred),
`reject_all_requests` :1614 (buffered rejects), `update_active__2` :1547 -> `set_active` :306 (field)), the salter and
`optimistic` fields (swarm-local), `tr_swarm::unique_lock(s)` (:2127, reads `s.tor` -> session mutex `Arc`; becomes
the existing safe `s.session_lock()`, UNS-02), `tr_rand_int`, sort. updateInterest (5299ff) reads `s.tor` (`is_done`, `client_can_download`,
`piece_is_wanted`, `has_piece`, `piece_count`), peers (`is_seed`, `isPeerInteresting`) and calls `set_interested` (peer_msgs.rs:1434: buffered send, `update_active__2`). No
path publishes a peer event, reaches `swarm_ptr`, the manager by `&`, or a torrent/session callback. Signatures:
`pub fn updateInterest(s: &mut tr_swarm)`, `pub fn rechokeUploads(s: &mut tr_swarm, now: u64)` (lose `unsafe fn`; the
torrent becomes one `let tor: &tr_torrent = unsafe { &*s.tor };` per fn; peer derefs stay, one block per loop body).
Order: identical to the base per torrent (pinned by tests 4 and 5).

### 4.2 bandwidth_pulse (peer_mgr.rs:6390-6423; C++ 2553-2572)
Shape: stays `pub unsafe fn bandwidth_pulse(this: *mut Self)`.
| step | C++ | re-enters / frees? | plan |
|---|---|---|---|
| `lock` | 2557 | no | unchanged |
| pumpAllPeers (6344-6385): list, shuffle, `tr_peerMsgsImpl::pulse` | 2533-2549 | yes: maybe_send_block_requests -> tr_peerMgrGetNextRequests -> swarm_ptr (C1 a); SentRequest/SentCancel -> swarm; io errors -> disconnect_soon (flag) | R, unchanged |
| `top_bandwidth_.allocate` (:6406) | 2567 | yes (L9): phase_one(TR_DOWN) -> flush -> try_read -> handshake can_read -> on_done -> on_handshake_done (writes `incoming_handshakes`, creates peers in a swarm); peer message handlers (GotBlock -> completion, queued signals) | R, unchanged |
| snapshot (replaces :6412) | 2565 | no | `ids` (C3), taken after allocate, where upstream's loop begins |
| per id: `tor = get(id)`; null -> continue | - | no | new (an earlier torrent's callback may have removed it) |
| `(*tor).do_idle_work_queued()` (:6415; torrent.rs:1886) | 2566 | yes: recheck_completeness_queued (torrent.rs:6464) -> onTorrentCompletenessChanged (:6548) client callback (stop/remove); `is_stopping_` -> tr_torrentStop(self) (:1901, :4497) -> stop_now -> remove_all_peers. B3: `&mut self` live across both (RW-27 add); torrent.rs:6549ff reads a freed torrent after a removal (BUG-86) | R, unchanged call |
| re-resolve `tor = get(id)`; null -> continue | - | no | new: keeps a freed pointer from `emit_pending_signals` (torrent.rs:2824 reads `(*tor).session` first) |
| `tr_torrent::emit_pending_signals(tor)` (:6417) | (2566, inline emits) | yes: observers (swarm strikes, wishlist, client); it re-looks itself up after each emit (torrent.rs:2818-2826) | R, unchanged call |
| `reconnect_pulse(this)` (:6422) | 2571 | sec. 4.3 | unchanged, after the loop (test 1) |
### 4.3 reconnect_pulse (6077-6137): unchanged in RW-15e. Its live `iter()` loops (:6093, :6121) call no client
callback (peer destructors only), so C3 is not needed there; the decide/close split is RW-15f (sec. 6.1 item 7).

## 5. Not convertible without an order change (unchanged from round 1, review item 5 accepted)
Whole-pulse `&mut self` (M1b, M3, M4, M5 kill it); peer-pulse loop and upkeep stay raw until C1 a is gone (RW-19, with
RW-27); `tr_swarm.tor` -> RW-19 (event arms have no torrent in hand); on_handshake_done waits for BUG-83.
**RW-19 add (entry text; review r2 LOW 1, filed by D-8821):** "Adds (A82, D-8821): RW-15e leaves two peer_mgr items
that need the swarm lookup off the session. (a) The back-pointer `tr_swarm.tor` (peer_mgr.rs:3372) and its readers: the
peer event arms (`tor_of(&self.tor)` in `tr_swarm::handle`, the raw arms of peer_callback_bt), `tr_swarm::unique_lock`
(:2127) and `session_lock`, and `s.tor` in rechokeUploads/updateInterest (shared reads after RW-15e). (b) The peer-pulse
loop and upkeep stay raw: pumpAllPeers (:6344-6385) -> `tr_peerMsgsImpl::pulse` -> maybe_send_block_requests
(peer_msgs.rs:4538) -> tr_peerMgrGetNextRequests -> `swarm_ptr()` (peer_mgr.rs:4017), which reads the manager through
`(*session).peer_mgr_` (C1 a). Precondition: C1 a is gone, i.e. the swarm lookup no longer reads through
`session->peer_mgr_` (the torrent or the pulse gets its swarm handle by context), with RW-27 for the torrent receivers.
Tests: rw15 golden tests (rw15a-e), GPe, full ASan."

## 6. Moved out (homes, entry texts for the COORD/OWNER)
### 6.1 Proposed unit RW-15f "peer_mgr facade rest and handshake creation by `&mut`" (track A, opus, after RW-15e)
- Design: (1) `handshake_mediator_` (peer_mgr.rs:3862, built :3653) becomes its own `Box::into_raw` object held by a
  NonNull field, freed in the manager's drop after `incoming_handshakes` and all swarms; first prove that no
  `HandshakeMediator` method reads manager memory (handshake.rs:224 `timer_maker`, :312 `torrent`, `allows_dht`,
  `torrent_from_obfuscated`, `is_peer_known_seed`); then (2) `make_new_peer_connections` (6835; uses :6814) and
  `tr_peerMgrAddIncoming` (4269; uses :4315) by `&mut self`, the on_done closures capturing the manager root (:3669),
  never `self as *mut`. (3) `tr_peerMgrAddTorrent` (4783) as `add_torrent(&mut self, tor: *mut tr_torrent)` with the
  session table's pointer (session.rs:8409) stored in `swarm.tor` and the observer closures (2145-2190), never one
  derived from a `&mut tr_torrent` (review H5). (4) `tr_peerMgrAddPex` (4335) to `fn(&tr_torrent, ..)`, lock via
  :4342. (5) `tr_peerMgrGetNextRequests` (4010) to `(&tr_torrent, peer, n)`; the webseed argument (webseed.rs:312)
  stays raw unless no `core.with_peer` on another thread can overlap the call (review L11). (6) callback type
  `PeerSink { Swarm(NonNull<tr_swarm>), Raw(fn, *mut c_void) }` (peer_msgs.rs:77, :1994, :5078; peer_mgr.rs:4067,
  :3019; webseed.rs constructor); `create_for_swarm`, no line in session_modes.rs; the swarm pointer is a copy of
  `swarms_[id].0` (:3895) or `swarm_ptr()`, never from `swarm_mut` (review H6). (7) reconnect_pulse decide/close split
  and enforceSessionPeerLimit list without `swarm_ptr`; first a golden test pinning the per-torrent interleave of
  remove_all_peers/close_bad_peers (review H8 LOW part). (8) `tr_swarmGetStats(&tr_swarm)` (4870; changes test lines
  c40_regress.rs:156, peer_mgr_wishlist_test.rs:4159, :4161: list under D-697). (9) New/Free owner newtype (3968/3980;
  unsafe moves into Drop, D-685). (10) `tr_swarm.manager` uses after (1)-(3): :4342, :4759, :5209, :6814, :4315, :5495 (rechokeUploads
  session read, stays a raw read after RW-15e) and :2842 (on_torrent_doomed -> `detach_swarm`, a `&mut tr_peerMgr` made
  inside any callback that reaches freeTorrent); rule: no RW-15f `&mut tr_peerMgr` method may be live across a path that
  reaches freeTorrent, or the B2 problem comes back (review r2 LOW 3).
- Where: peer_mgr.rs 2145-2190, 3019, 3640-3700, 3862, 3968-4060, 4067, 4269-4380, 4783-4800, 4870-4890, 5209,
  5839-6137, 6800-6880; handshake.rs (read only, unless the mediator type moves); peer_msgs.rs 77, 1994, 5078,
  GetNextRequests/AddPex call sites; webseed.rs; session.rs 8409 and New/Free sites; resume.rs AddPex sites;
  tests c40_regress.rs:156, peer_mgr_wishlist_test.rs:4159-4161.
- High · rw15 golden tests, peer_mgr/peer_msgs/webseed tests, GPe, full ASan · RW-15e, BUG-83 (before item 2's
  on_done path is touched) · n · opus · L
### 6.2 Proposed unit BUG-86 "torrent read after a client callback removed it" (OWNER to rule; D-8801 (1))
- Bug: a client callback run synchronously on the session thread (ratio/idle limit, completeness) may call
  tr_torrentRemove, which frees the torrent at once (torrent.cc:780-789 -> session-thread.cc:214-222 ->
  freeTorrent, torrent.cc:584-602); the caller then reads the freed torrent. Sites outside RW-15e: torrent.rs:3916
  (`stop_if_seed_limit_reached`: `&mut *this` and `is_stopping_` after onRatioLimitHit/onIdleLimitHit, :3908;
  upstream torrent.cc:488); torrent.rs:6549-6553ff (`recheck_completeness_queued` tail after
  onTorrentCompletenessChanged :6548: `set_dirty`, `mark_changed`, ...; upstream torrent.cc:1857ff); torrent.rs:2824
  (`emit_pending_signals` reads `(*tor).session` before its own registered check, for callers other than
  bandwidth_pulse: e.g. peer_mgr.rs:3155). RW-15e closes peer_mgr.rs:5723 and :6417 (re-resolve by id).
- Fix sketch: each site re-resolves the torrent by id (`session.torrents().get(id)`) after the callback and returns
  when it is gone (the callers' raw receivers already allow it).
- Test: `bug86_ratio_callback_removes_torrent` (ratio callback calls tr_torrentRemove inside rechoke_pulse) and a
  completeness-callback variant, run only by `scripts/asan.sh` in the Linux container (no host crash): heap-use-after-free
  before, clean after. It needs RW-15e's peer_mgr part too.
- Where: torrent.rs 2818-2830, 3870-3925, 6464-6560. High · torrent tests, ASan · RW-15e · n · sonnet · S.
- UPSTREAM_BUGS row text (COORD files it): `| UB-xx | libtransmission/torrent.cc:488, :1857ff; peer-mgr.cc:2215,
  2565-2569 | A ratio/idle-limit or completeness callback that calls tr_torrentRemove frees the torrent synchronously
  (run_in_session_thread runs inline on the session thread, session-thread.cc:214-222); torrent.cc then reads
  is_stopping_ / sets dirty on the freed torrent, peer-mgr.cc reads tor->is_running() and keeps iterating torrents_
  whose by_hash_ vector was erased from (torrents.cc:86-87): use after free and iterator invalidation | Port re-resolves
  the torrent by id after each callback and walks an id snapshot (RW-15e peer_mgr part, BUG-86 torrent part) | open |`
### 6.3 RW-27 add (B3; OWNER to rule): `&mut tr_torrent` live across synchronous re-entry
- `do_idle_work_queued(&mut self)` (torrent.rs:1886) across `tr_torrentStop(self)` (:1901) -> stop_now (swarm stop,
  remove_all_peers, wishlist reading the torrent by raw pointer); `recheck_completeness_queued(&mut self)` (:6464)
  across onTorrentCompletenessChanged (:6548); `tr_torrentStop(tor: &mut tr_torrent)` (:4497) across the synchronous
  `stop_now` (run_for_torrent_with :4267, session_thread.rs:584-587). Fix: raw receivers (as stop_if_seed_limit_reached,
  DEV torrent.557) or end the borrow before the run. Stacked Borrows only; no upstream bug. Callers in peer_mgr.rs
  (:6415) need no change.

## 7. Files and lines the code phase touches (base 14f52d22)
- peer_mgr.rs: 5294-5352 (updateInterest: signature :5299, body derefs), 5480-5690 (rechokeUploads: signature :5480,
  :5495 kept, `(*s).` -> `s.`, tor/peer blocks), 5692-5745 (rechoke_pulse: snapshot :5706, re-resolve after :5716,
  `&mut` swarm at :5727-5734, SAFETY lines), 6408-6420 (bandwidth upkeep: snapshot :6412, re-resolve before :6415
  and before :6417, SAFETY lines with the C4 wording).
- No other file. Tests: none changed. Records (unit branch): DEVIATIONS peer_mgr.604 update (sequencer shape: P phase
  by `&mut tr_swarm` inside the raw pulse) and a new peer_mgr.6xx (id snapshot + re-resolve); UPSTREAM_BUGS row (sec.
  6.2, filed by the COORD); DECISIONS lines for the narrowing and the homes.

## 8. Unsafe plan (scripts/count-unsafe.sh)
- Before: port 14f52d22 TOTAL 1820 (production 1324, tests 496). With round-1 tests 1830; with test 5: **1833**
  (rw15e_regress.rs 13; `ci-logs/unsafe-A82-RW15e-r2.log`; production 1324, tests 509), peer_mgr.rs 204.
- Code phase estimate, peer_mgr.rs production: updateInterest 3 -> 2, rechokeUploads 14 -> 7-8 (`unsafe fn` gone;
  `(*s)` derefs gone; `unique_lock` -> `session_lock`; manager read, tor, peer, `(*c)` and session blocks stay), rechoke_pulse 7 -> 7 (`&mut *swarm` and
  re-resolve `get` replace live-iter and swarm derefs), bandwidth upkeep 3 -> 4-5 (re-resolve `get` calls). Net about
  -5 to -7 (peer_mgr.rs 204 -> ~198). Nothing moved into a macro or helper (D-685: any such move is not counted as
  removed). Tests: +0 in the code phase.
