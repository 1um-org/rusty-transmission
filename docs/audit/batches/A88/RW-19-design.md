# RW-19 design r1 (A88, worker 88-D1 opus; no code)

Base: `port` b04c6882 (branch A88-RW19). Rust lines are of that base, `crates/libtransmission/src/` unless named.
Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-19" with all its Adds (A75/D-8131, A78/D-19013, A82/D-8811,
A82/D-8821, D-19027, A86/D-9210), the RW-18 status line (A75) and the RW-27 A85 status line that home items here, and
the rests named in `handover/coord-82.md`, `coord-83.md` "Next" and `coord-86.md`. Form: `../A86/RW-15f-design.md`.
Unsafe base (scripts/count-unsafe.sh, D-19037): total 1801, production 1238, tests 563; session.rs 273, peer_mgr.rs
181, torrent.rs 193, announcer.rs 68, rpcimpl.rs 31, announcer_udp.rs 13.

## 0. Verdict
- 25 items (sec. 2). 10 are planned in 6 code stages (1-6) after golden stage 0; 15 are LEFT with reason and home.
- The core of the entry (subsystems get the session per call, notifications queued so the DEV session.553/.100/.101
  raw members become `&mut self`) is LEFT: every such member runs a user or subsystem callback that re-enters the
  session synchronously at the upstream point. Queueing moves that point (behaviour change, GRPC/GS would differ), and
  a `&mut` across it is UB. The raw receiver is the sound form while re-entry stays (D-19032, D-690).
- New finding (item 8): `tr_session::setSettings(&mut self)` (:5287) and `initImpl(&mut self)` (:5207, call :5245)
  keep a protected `&mut tr_session` across `setSettings__2`, whose blocklist emit reaches the peer_mgr observer
  `on_blocklists_changed` (peer_mgr.rs:3807), which reads the session's torrent table through the manager's own
  pointer `torrents_` (:3813): a foreign read under a protected `&mut` (Stacked Borrows UB, no upstream bug). Fixing
  only `set_blocklist_enabled` (the D-19008 add) is not enough; stage 3 fixes the chain.
- Budget: expected production unsafe -3 +1 +0 +0 +2 = **0 net (range -2..+1)**. The order-preserving fixes
  (stages 3, 4, 6) need raw receivers; stage 1 pays for them. The OWNER rule "production must go down" is NOT met by
  the sound plan: blocker B1 (sec. 7). No stage forces a LEFT item to buy a removal.
- Behaviour change: none. Every stage keeps the same calls in the same order and keeps inline (same-thread) runs inline.

## 1. Shared constraints
- C1 (re-entry). No `&mut tr_session`, `&mut tr_torrent` or `&mut tr_peerMgr` may be live (as a receiver or
  parameter, which are protected for the whole call) across a call that can reach that object through another pointer:
  the session pointer stored in every mediator/subsystem, the torrent table pointer (`torrents().get(id)`), the
  manager's `torrents_`/`blocklists_` pointers (peer_mgr.rs:3657, :3877), `tr_swarm.tor`/`.manager` (:3377-3378).
- C2 (inline runs). `run_in_session_thread`/`run_for_torrent(_with)` (torrent.rs:4333) run the closure inline when
  the caller is on the session thread (RPC handlers, timers, callbacks). A `&mut tr_torrent` parameter of a C-API fn
  that schedules work is therefore live across the work whenever the caller is on the session thread.
- C3 (provenance). A pointer kept past the call (verify worker, closures) is the table pointer (session root
  `torrents().get(id)`), never one derived from a `&mut` parameter (it dies with the next table access).
- C4 (order). Same calls, same order; queued signals (BUG-11c) still drained at the same points.
- C5 (D-685). Unsafe moved into a helper, macro or Drop counts as added there. Block merges count as written.

## 2. Items
Legend: S = stage; Δp/Δt = production/test unsafe estimate; L = LEFT.

| # | item (source) | S | Δp | Δt |
|---|---|---|---|---|
| 1 | Mediators keep `*mut tr_session` (web :599-660, ip_cache :769-870, port_forwarding :446-550, lpd :668-765, dht :349-445, alt_speeds :234-275, queue :552-598); "context per call", one SessionPtr (entry design) | L | | |
| 2 | DEV session.553 raw members: onIdleLimitHit :2504, onRatioLimitHit :2538, onMetadataCompleted :2572, onTorrentCompletenessChanged :2606, rpcNotify :2953, on_now_timer :4949, on_queue_timer :5117, on_save_timer :5172, onAdvertisedPeerPortChanged :6039 | L | | |
| 3 | DEV session.100 fetch :3114, .101 set_global_address :3005, .051 unique_lock :2018, .052 run_in_session_thread :1955 (+ queue_session_thread :1941) | L | | |
| 4 | RW-17 raw `unsafe fn` C-API entries (34, D-6931; session.rs 4454-7631) and BUG-55a `# Safety` markers | L | | |
| 5 | `sess_set!`/`sess_get!` (rpcimpl.rs:303-339, 11 rows :1739-2045) reached with a protected `&mut tr_session` (D-6931, D-19013) | 6 | 0 | 0 |
| 6 | RW-17b Mediator `timer_maker(&self)` (D-6931, D-19021 item 4) | 5 | 0 | 0 |
| 7 | RW-18 raw receivers `setSettings__2` :5415, `tr_sessionSet` :5664, `set_in_session_thread` :5924 | L | | |
| 8 | `setSettings(&mut self)` :5287 and `initImpl(&mut self)` :5207 across setSettings__2 (new finding, sec. 0) | 3 | +1 | 0 |
| 9 | `set_blocklist_enabled` :2279 `&mut` across `changed_.emit` (D-19008); rpcimpl row :1790-1794 | 3, 6 | 0 | 0 |
| 10 | announcer `unsafe fn` upkeep (announcer.rs:3680), onAnnounceDone :2502, onScrapeDone :3088 (D-19011, D-19020) | L | | |
| 11 | unused session field `announcer_udp_mediator_` :3682 (D-19011) | 2, 6 | 0 | 0 |
| 12 | announcer `*mut tr_session` (announcer.rs:613, :1018, :1078, :1711, :1923; UNS-06 rest, D-19027) | L | | |
| 13 | RW-22 Notify kind: `rpcNotify` raw pointer (rpcimpl.rs:397-494, 1189, 1206, 1386, 2109, 2147; D-8420) | L | | |
| 14 | UNS-18 rests: `session_ref`/`session_mut` (rpcimpl.rs:342-352), getTorrents raw pointers (:355) | L (helpers kept, used per expression in S6) | | |
| 15 | BUG-11c rest: `set_metainfo(&mut self)` (torrent.rs:5170) from torrent_magnet.rs:418/:602 via peer_msgs.rs:2392 `(*(*this).tor_).set_metadata_piece` | L | | |
| 16 | `tr_swarm.tor` (peer_mgr.rs:3377) and readers; pump path pumpAllPeers :6445 -> pulse -> GetNextRequests -> `swarm_ptr()` (:3961-3971) (A82 add) | L | | |
| 17 | RW-15f item 9: PeerMgrBox owner (session.rs:3658-3669) | 1 | -3 (with 19) | 0 |
| 18 | leftover `tr_swarm.manager` uses: rechokeSoon :4808 (started_ emit), detach_swarm :2847 (doomed_ emit), PeerStats assert :5262, AddPex :4392 | L | | |
| 19 | `addIncoming(&mut self)` :8386, `addTorrent(&mut self)` :8400 (A86 add) | 1 | (in 17) | 0 |
| 20 | A85 raw receivers (do_idle_work_queued :1888, recheck_completeness_queued :6678, stop_ptr :4596, BUG-86 gone paths) | L (stop_ptr merged in S4) | | |
| 21 | `tr_torrentStop(&mut)` torrent.rs:4569 | 4 | -2 | +0..2 |
| 22 | `tr_torrentSetLocation` :5416 / `set_location(&mut self)` :5385 | 4, 6 | +2 | +0..2 |
| 23 | `tr_torrentVerify(&mut)` :6068 | 6 | +2 | +0..5 |
| 24 | `&mut self` callers of Stop/Verify/set_location/recheck: torrent.rs:4801, 5301, 5327, 6610, 6659, 7433; set_files_wanted__2_queued :2480, compat wrappers :2891ff, tr_torrentSetFileDLs :6718, set_metainfo/use_* (coord-83 "Next") | L | | |
| 25 | `tr_torrent::add_pex(&mut self)` :490 | out of scope: RW-27 add (A86) | | |

## 3. Golden tests (stage 0)
New file `tests/rw19_regress.rs` (+1 line in `tests/mod.rs`); no existing test line changes in stage 0 (D-697). Each
test passes on the base and is killed by the named mutation (applied, run, reverted; log per mutation), as rw15e/f.

| test | pins | stage | mutation on base | expected kill |
|---|---|---|---|---|
| G1 `rw19_blocklist_observer_sees_new_setting` | `set_blocklist_enabled`: settings write, each blocklist's setEnabled, then `changed_` emit (session.rs:2281-2283, blocklist.rs:1228-1235); an observer subscribed to `blocklist().changed_` reads `blocklist_enabled()` == the new value | 3 | M1: in `set_blocklist_enabled`, `self.blocklist().set_enabled(..)` moved above the settings write | observer records false |
| G2 `rw19_init_settings_before_alt_speeds` | `setSettings`: setSettings__2 runs before `alt_speeds_.load` (:5293-5294); a session made with alt-speed-time on and a settings dict: after init, `tr_sessionUsesAltSpeedTime` and the peer port both hold the dict values | 3 | M2: `alt_speeds_.load` moved above the setSettings__2 call (load then swap) | alt-speed field reads the default |
| G3 `rw19_add_torrent_swarm_keyed_by_new_id` | `addTorrent` order init_id -> queue add -> tr_peerMgrAddTorrent (:8401-8409): a new torrent has `swarm_ptr()` non-null and queue position assigned | 1 | M3: tr_peerMgrAddTorrent moved above init_id | `swarm_ptr()` null (swarm keyed under the old id) |
| G4 `rw19_stop_on_session_thread_is_inline` | `tr_torrentStop` called inside `run_in_session_thread`: the torrent is stopped when the call returns (C2) | 4 | M4: `run_for_torrent` replaced by `queue_session_thread` in tr_torrentStop | `is_running()` still true |
| G5 `rw19_set_location_on_session_thread_is_inline` | `tr_torrentSetLocation` on the session thread: `setme_state` == TR_LOC_DONE on return | 4 | M5: the move closure queued instead of run | state still TR_LOC_MOVING |
| G6 `rw19_verify_on_session_thread_is_inline` | `tr_torrentVerify` on the session thread: verify state is queued/checking on return (verify_add ran) | 6 | M6: the verify closure queued | activity still the old one |
| G7 `rw19_rpc_session_set_notifies_after_setters` | RPC `session-set {"blocklist-enabled": true}`: the rpc callback for TR_RPC_SESSION_CHANGED sees the new value; result "success" | 6 | M7: rpcNotify moved above the setter loop in sessionSet (rpcimpl.rs:2099-2109) | callback sees false |

Kills of M2 and M3 are predicted, not yet run: if a mutation survives on the base, stage 0 replaces the test (or names
a stronger mutation) before stage 1 starts; the review checks the logs.
Not pinned, with reason: (a) PeerMgrBox teardown (S1): `peer_mgr_` is reset by the same statement (closeImplPart2
:6753) and the field keeps its declaration position, so no order can move; evidence = full ASan + existing close tests
(bug54_regress, c30_ses_regress). (b) announcer_udp_mediator_ removal (S2): the announcer gets its mediator built from
the same `this` at the same statement (:8324-8325); announcer_udp_test 19 + GS tracker-smoke-utp. (c) RW-17b (S5):
signature only, no call added or moved; timer_test, ip_cache_test, handshake_test, dht_test. (d) setSettings__2 step
order: already pinned by tests::rw18_regress (unchanged). (e) add_incoming: pinned by rw15f test 2 (unchanged).
(f) RPC response bytes for S6: tests::rw22_regress (65 goldens, unchanged) + GRPC.

## 4. Stages
Order: 0 golden, 1-5 track A files only, 6 last (rpcimpl.rs, announcer_udp.rs: track B holds them). No stage edits
crates/daemon/*. One stage = one commit; each stage runs G1-G7 that exist for it plus filters `rw15 rw18 rw19 rw22
rw27 peer_mgr session torrent blocklist` before and after.

### Stage 1: PeerMgrBox (item 17) and session receivers (item 19)
- Files/lines: session.rs 3658-3669 (owner), 3684 (field), 6752-6753 (reset), 8296 (init null), 8330 (New), 8380-8410
  (addIncoming/addTorrent), 4507 (BoundSocket caller); peer_mgr.rs 3961-3971 (swarm_ptr reader), 4004-4027
  (New/Free); torrent.rs 4190-4200 (freeTorrent reader), 4896 (addTorrent caller); tr_utp.rs 185; tests (line change
  `.peer_mgr_.ptr_` -> `.peer_mgr()`, D-697 list): peer_mgr_wishlist_test.rs:4160, rw15c_regress.rs:75,
  bug86_regress.rs:261, rw15f_regress.rs:24, :99, :168, :170, :167 (addIncoming), rw15e_regress.rs:83, :287, :382,
  rw15b_regress.rs:138 (addIncoming).
- Design: `pub struct PeerMgrBox(NonNull<tr_peerMgr>)` with `Drop` = `Box::from_raw` (the body of tr_peerMgrFree);
  field `peer_mgr_: Option<PeerMgrBox>` at the same position; `pub fn peer_mgr(&self) -> *mut tr_peerMgr` (null when
  None; a copy of the root, never derived from a `&mut`). `tr_peerMgrNew` stays `unsafe fn` (it derefs the session for
  timerMaker/torrents/blocklist) and returns `PeerMgrBox`; tr_peerMgrFree is gone (no caller left). closeImplPart2
  `peer_mgr_ = None` at :6753 (same statement). `addIncoming` and `addTorrent` take `this: *mut tr_session` (raw
  receivers): no `&mut tr_session` is live across `add_incoming` (handshake constructor, timer_maker) or AddTorrent
  (swarm and webseed construction reads the session through stored pointers, RW-15f B1). Callers pass the raw pointer
  they already hold (session.rs:4507, tr_utp.rs:185, torrent.rs:4896 `(*session).addTorrent` -> `tr_session::addTorrent(session, ..)`).
- Sound: owner frees exactly once (Option take/Drop); readers keep raw derefs as before; no new `&mut`.
- Unsafe: -1 owner Drop block, -2 tr_peerMgrFree (fn + block), +1 PeerMgrBox Drop, +1 addIncoming `unsafe fn`,
  -2 addTorrent (four blocks merged into two under the raw receiver) = **Δp -3**, Δt 0 (sites stay in existing blocks).

### Stage 2: drop `announcer_udp_mediator_` (item 11, session part)
- Files/lines: session.rs 3682 (field), 8298 (init), 8324-8325 (create with
  `Box::new(tr_session__AnnouncerUdpMediator::new(this)) as Box<dyn tr_announcer_udp__Mediator>`, the existing Box impl,
  announcer_udp.rs:1749, no edit there now).
- Sound: the announcer already owns its own mediator copy (UNS-17a); nothing reads the field (grep: 3 sites, all here).
  The `&mut tr_session__AnnouncerUdpMediator` IntoMediator impl (announcer_udp.rs:1754) becomes dead; removed in S6.
- Unsafe: Δp 0, Δt 0. DEVIATIONS: update DEV session.581 note (field gone).

### Stage 3: setSettings/initImpl chain and set_blocklist_enabled (items 8, 9 session part)
- Files/lines: session.rs 2269-2286 (`set_blocklist_enabled` -> `set_blocklist_enabled_quiet(&mut self)` (settings
  write + `Blocklists::set_enabled_quiet`) and `emit_blocklists_changed(&self)`), 5207-5260 (initImpl split into
  `initImpl_head(&mut self)` up to :5244 and `initImpl_tail(&mut self)` after :5245), 4928 (caller: head, raw
  `tr_session::setSettings(session, ..)`, tail, in the existing block), 5287-5295 (`setSettings` -> `unsafe fn
  setSettings(this: *mut tr_session, ..)`, alt_speeds load in the same block), 5506-5508 and 7477-7486 (callers: two
  statements in the existing block), 5684 (tr_sessionSet closure caller); blocklist.rs 1225-1236 (`set_enabled` =
  `set_enabled_quiet` + emit; the `&mut self` form stays for blocklist_test callers, it has no outer `&mut` session);
  tests: session_test.rs:382 (two calls), rw18_regress.rs:95 (`tr_session::setSettings(sp.get(), ..)`) (D-697 list).
- Sound: the emit runs with only `&tr_session`/`&Blocklists` live; the observer only reads session/blocklist memory
  (torrent table iter, `is_blocklisted(&*blocklists_)`) and writes peer infos and peers (other allocations) and
  forms `&mut tr_torrent` (torrent allocation, no session `&mut` covers it). No `&mut tr_session` is live across
  setSettings__2 in init or in tr_sessionSet. Order unchanged (G1, G2, rw18_regress).
- Unsafe: +1 `unsafe fn setSettings`, 0 for the split callers (existing blocks) = **Δp +1**, Δt 0.

### Stage 4: tr_torrentStop and tr_torrentSetLocation as raw C-API (items 21, 22 C-API part, stop_ptr of item 20)
- Files/lines: torrent.rs 4569-4614 (`pub unsafe fn tr_torrentStop(tor: *mut tr_torrent)` = the stop_ptr body;
  stop_ptr removed, its caller :1914 calls tr_torrentStop), 5385-5427 (`set_location` body moves to a safe
  `set_location_by_id(session, id, ..)` (run_for_torrent_with already takes the raw session); `set_location(&mut self)`
  keeps calling it until S6; `pub unsafe fn tr_torrentSetLocation(tor: *mut tr_torrent, ..)` reads session/id in one
  block, then calls it); tests (D-697 list): c37_regress.rs:205, rw15e_regress.rs:252, :327, rw27_regress.rs:408
  (`torr_mut(p)` -> `p`), move_test.rs and torrents_test.rs tr_torrentSetLocation sites.
- Sound: C2: no `&mut tr_torrent` parameter is live while the inline closure writes the torrent through the table
  pointer. Internal `&mut self` callers (torrent.rs:5301 tr_torrentStop(self), :6659 set_location) are item 24: LEFT
  (they pass `self as *mut` after this stage, which is no worse than now; sec. 5).
- Unsafe: Stop: 6 sites (Stop 2 + stop_ptr 4) -> 4 = -2; SetLocation: +1 fn, +1 block = **Δp 0**; Δt +0..2 (test
  callers already inside `unsafe` where they deref `p`; else one block each).

### Stage 5: RW-17b `timer_maker(&self)` (item 6)
- Files: timer.rs 149-155 (`TimerMaker::create(&self)`, `create__2(&self)`), timer_ev.rs 62-66 (+ EvTimerMaker::create),
  handshake.rs 54 (trait) + :224 use, ip_cache.rs 90, port_forwarding.rs 63, 676, tr_dht.rs 259, session.rs 391, 431,
  490, 537, 823, 847 (mediators; `timerMaker(&self) -> &dyn TimerMaker`), peer_mgr.rs 1533, 1586; tests dht_test.rs 756,
  handshake_test.rs 1272, ip_cache_test.rs 150, 165, 274, 393, 447, 554, 639; tools/difftest/src/lib_dht.rs 106,
  tools/difftest/src/bin/difftest_peer/session_modes.rs (its timer_maker impl).
- Sound: removes the transient `&mut tr_session`/`&mut` maker formed by every mediator call (`(*self.session_).timerMaker()`).
  Precondition checked first in the code step: EvTimerMaker::create and the mocks mutate no maker state; if one does,
  the stage stops and item 6 is LEFT to RW-31b (timers on mio).
- Unsafe: Δp 0 (`as_mut` -> `as_ref` stays one block each), Δt 0. Cross-track files: timer_ev.rs, handshake.rs (C84
  history), tools/difftest: blocker B2 if another track holds them at code time.

### Stage 6 (LAST; rpcimpl.rs, announcer_udp.rs): RPC setters, Verify, set_location method (items 5, 9 rpc part, 11 rest, 22 rest, 23)
- Files/lines: rpcimpl.rs 303-339 (sess_set!/sess_get! take the raw pointer as is), 1706-1720 (`session_rows!` setter
  type `fn(*mut tr_session, &tr_variant)`; safe rows use `session_mut(tgt)` per expression, raw rows pass `tgt`),
  1739-2045 (11 sess_set! rows, :1792 blocklist row -> `tr_session::set_blocklist_enabled_quiet` + emit through
  `session_ref`, :1817 setDefaultTrackers__raw), 2096-2111 (sessionSet calls `setter(session, val)`), 492 (verify:
  `tr_torrentVerify(tor)`), 1204 (`set_location_by_id`); torrent.rs 6068-6100 (`pub unsafe fn tr_torrentVerify(tor:
  *mut tr_torrent)`; the closure uses the table pointer `torrents().get(tor_id)` (C3), not `SessionPtr::new(tor)`),
  5385 (`set_location(&mut self)` removed; :6659 caller -> `set_location_by_id`), 4801, 5327, 6610, 7433 (internal
  Verify callers pass `self as *mut` in an existing or new block: item 24 stays LEFT for their own `&mut self`);
  announcer_udp.rs 1754-1758 (dead IntoMediator impl removed); tests (D-697 list): rw27_regress.rs:490, :570,
  tb17_regress.rs:148, test_fixtures.rs:1006, torrents_test.rs:248 (`&mut orphan as *mut _`).
- Sound: no `&mut tr_session` is live across a raw re-entrant setter (the protected setter argument is gone); no
  `&mut tr_torrent` parameter across the inline verify closure; the verify worker keeps the table pointer.
- Unsafe: rpcimpl 0 (casts are not unsafe; `session_mut` exists); Verify +1 fn +1 block; internal Verify callers 0..+1;
  announcer_udp 0 = **Δp +2** (range +2..+3), Δt +0..5.

## 5. LEFT items (reason, home)
- 1 mediators: called from libevent timers/sockets with no caller context to pass; per-call context needs the driver to
  own the session -> RW-31f. 2, 13: user callbacks re-enter at the upstream point; queueing changes order (GRPC/GS) ->
  new RW-19b (proposed; needs an OWNER ruling on order). 3: run/queue/lock across threads; the raw guard and runner are
  the sound forms -> RW-31f. 4: cross-thread callers and crates/daemon callers (track C) -> RW-25 rest / RW-19b.
  7: inline re-entrant steps at upstream positions (RW-18) -> sound as is, RW-19b. 10: inline UDP completion re-entry
  (D-19011 accepted) -> RW-19b (a deferred transport tick is a behaviour change). 12: stored for timer callbacks and
  tier lookups -> RW-31f. 14: getTorrents pointers are re-resolved after callbacks (BUG-86b form) -> RW-19b.
  15, 24: the `&mut self` chains (peer_msgs metadata path, set_files_wanted/compat wrappers, set_metainfo/use_*,
  internal Stop/Verify/recheck callers) each need a per-callback trace of the removal paths before a raw form is
  chosen; not traced in r1 -> RW-19b. 16, 18: every reader is inside a peer event, started_ or doomed_ emit; replacing
  the back-pointers by a session lookup moves unsafe (D-685) and the pump path needs the swarm by context ->
  RW-19b. 20: the sound form while the re-entry stays -> RW-19b. 25: RW-27.

## 6. Full file list (for the in-flight file; re-check with `cargo check` at code time)
- S0: crates/libtransmission/src/tests/rw19_regress.rs (new), tests/mod.rs.
- S1: session.rs, peer_mgr.rs, torrent.rs, tr_utp.rs, tests/peer_mgr_wishlist_test.rs, tests/rw15c_regress.rs,
  tests/bug86_regress.rs, tests/rw15f_regress.rs, tests/rw15e_regress.rs, tests/rw15b_regress.rs.
- S2: session.rs.
- S3: session.rs, blocklist.rs, tests/session_test.rs, tests/rw18_regress.rs.
- S4: torrent.rs, tests/c37_regress.rs, tests/rw15e_regress.rs, tests/rw27_regress.rs, tests/move_test.rs,
  tests/torrents_test.rs.
- S5: timer.rs, timer_ev.rs, handshake.rs, ip_cache.rs, port_forwarding.rs, tr_dht.rs, session.rs, peer_mgr.rs,
  tests/dht_test.rs, tests/handshake_test.rs, tests/ip_cache_test.rs, tools/difftest/src/lib_dht.rs,
  tools/difftest/src/bin/difftest_peer/session_modes.rs.
- S6: rpcimpl.rs, announcer_udp.rs, torrent.rs, tests/rw27_regress.rs, tests/tb17_regress.rs, tests/test_fixtures.rs,
  tests/torrents_test.rs.
- Records (every stage): DEVIATIONS.md (session.581, torrent.557, peer_mgr owner row, rpcimpl setter row),
  DECISIONS.md, LEDGER.csv; docs/audit/batches/A88/.
- All paths under crates/libtransmission/src/ unless named.

## 7. UNS-03 overlap and blockers
- UNS-03 wide list vs RW-19: peer_mgr.rs (S1, S5) and rpcimpl.rs (S6). No overlap with shim/iter.rs, shim/fmt.rs,
  net, web_utils, webseed, announcer_http, show.rs, remote.rs, utils.rs. If both run at once, UNS-03 takes peer_mgr.rs
  after S5 commits (or RW-19 S1/S5 first), rpcimpl.rs is sequenced with S6 (both need track B's hand-over).
- B1 (budget): the sound plan is Δp 0 (-2..+1), not below 0. OWNER choice: accept under D-690 as for A85
  (D-19032), or cut stages 3/4/6 (they leave UB in place; not recommended).
- B2: S5 edits timer_ev.rs, handshake.rs and tools/difftest; S6 needs rpcimpl.rs and announcer_udp.rs from track B.
  No stage edits crates/daemon/*.
- Golden mutations M1-M7 must be run on the base before stage 1 (stage 0 evidence), each with its log.
