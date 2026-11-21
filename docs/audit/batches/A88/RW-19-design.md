# RW-19 design r2 (A88, worker 88-D2 opus; no code)

Base: `port` b04c6882 (branch A88-RW19). Rust lines are of that base, `crates/libtransmission/src/` unless named.
r1: 3b474c72 (worker 88-D1). Review r1: `RW-19-design-review.md` def6f222 (FIX: B1, H1-H4, M1-M7, L1-L4); every
finding was re-checked on the code for r2 (sec. 9 maps each finding to its change).
Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-19" with all its Adds (A75/D-8131, A78/D-19013, A82/D-8811,
A82/D-8821, D-19027, A86/D-9210), the RW-18 status line (A75) and the RW-27 A85/A86 lines that home items here, and
the rests named in `handover/coord-82.md`, `coord-83.md` "Next" and `coord-86.md` (incl. the UNS-09b peer_msgs
session `&mut` rest, A86 UNS-09b-fixer-note.md:21). Form: `../A86/RW-15f-design.md`.
Unsafe base (scripts/count-unsafe.sh, D-19037): total 1801, production 1238, tests 563; session.rs 273, peer_mgr.rs
181, torrent.rs 193, announcer.rs 68, rpcimpl.rs 31, announcer_udp.rs 13, session_alt_speeds.rs 7.

## 0. Verdict
- 34 items (sec. 2): 14 planned in 6 code stages (1-6) after golden stage 0; 20 LEFT with reason and home (sec. 5).
- Budget (sec. 4, per stage): production **-5** (range -5..-3), tests **+5..+22** (the new golden file is most of
  it). Production goes DOWN. Counting rule: real removals only. No block merges anywhere in the plan; unsafe moved into
  a helper is booked as moved (0), never as removed (D-685). Every new unsafe at every caller is counted.
- The core of the entry (context per call; notifications queued so the DEV session.553/.100/.101 raw members become
  `&mut self`) is LEFT: those members run user or subsystem callbacks that re-enter the session synchronously at the
  upstream point; queueing moves that point (behaviour change, D-690), and `&mut` across it is UB. Rulings asked
  (sec. 8) for the "accepted as recorded" closes and for a narrow RW-19b.
- Behaviour change: none. Same calls, same order, inline (same-thread) runs stay inline.

## 1. Shared constraints
- C1 (re-entry). No `&mut tr_session`, `&mut tr_torrent`, `&mut tr_peerMgr`, `&mut tr_session_alt_speeds` or `&mut
  Cache` may be live (as a receiver or parameter, protected for the whole call) across a call that can reach that
  object through another pointer: the session pointer stored in every mediator/subsystem, the torrent table pointer,
  the manager's `torrents_`/`blocklists_` pointers (peer_mgr.rs:3877-3878, HandshakeMediator :3661), `tr_swarm.tor`
  /`.manager` (:3377-3378).
- C2 (inline runs). `run_in_session_thread`/`run_for_torrent(_with)` (torrent.rs:4333, :4356) run the closure inline
  when the caller is on the session thread (RPC handlers, timers, callbacks, cache writes). A `&mut tr_torrent`
  parameter of a fn that schedules work is therefore live across the work whenever the caller is on that thread.
- C3 (provenance, corrected per H3). Stored pointers must be taken without a reference: `addr_of_mut!` on the root
  (the session's `this` from Box::into_raw, session.rs:8270-8330). The torrent table pointer is NOT a root: it is
  `self as *mut Self` taken in `init_dirs_(&mut self)` (torrent.rs:4896) under `init(&mut self)` (:5113, called at
  :5240 on the Box::into_raw root), so the next use of `init`'s `self` or of the root pops it (item 30, LEFT). r2
  therefore claims no provenance gain from swapping one torrent pointer for another: the by-id helpers (S4, S6) look
  the torrent up exactly as `run_for_torrent` does today (same provenance as every other session-thread task).
- C4 (order). Same calls, same order; queued signals (BUG-11c) still drained at the same points.
- C5 (D-685). Unsafe moved into a helper, macro or Drop counts as added there. No block merges. New derefs placed in
  an existing block add no keyword and are named as such.
- C6 (track files). Stages touching rpcimpl.rs, rpc_server.rs, api_compat.rs, announcer_udp*.rs run last (S6 only;
  rpc_server.rs and api_compat.rs are not touched at all). Nothing in crates/daemon/* (grep: no daemon caller of any
  changed fn; daemon.rs:825 builds its own EvTimerMaker and is source-compatible with S5).

## 2. Items
S = stage; L = LEFT (sec. 5). Δp/Δt = production/test unsafe keyword delta (sec. 4 derives each).

| # | item (source) | S | Δp | Δt |
|---|---|---|---|---|
| 1 | mediators keep `*mut tr_session` (web, ip_cache, port_forwarding, lpd, dht, alt_speeds, queue); context per call | L | | |
| 2 | DEV session.553 raw members (onIdleLimitHit :2504 .. onAdvertisedPeerPortChanged :6039) | L | | |
| 3 | DEV session.100 fetch :3114, .101 :3005, .051 unique_lock :2018, .052 run_in_session_thread :1955/:1941 | L | | |
| 4 | RW-17 raw C-API fns (D-6931): rest after 33/34 (per-fn table, sec. 5) | L | | |
| 5 | `sess_set!` with a protected `&mut tr_session` setter param (rpcimpl.rs:303-322, 11 rows) | 6 | 0 | 0 |
| 6 | RW-17b `timerMaker(&self)`/`TimerMaker::create(&self)` (D-6931, D-19021) | 5 | 0 | 0 |
| 7 | RW-18 raw receivers `setSettings__2` :5415, `tr_sessionSet` :5664, `set_in_session_thread` :5924 | L | | |
| 8 | `setSettings(&mut self)` :5287 / `initImpl(&mut self)` :5207 across setSettings__2 (A75 Add, chain traced in r1) | 3 | +1 | 0 |
| 9 | `set_blocklist_enabled` `&mut` across `changed_.emit` (D-19008; rpcimpl row :1790-1794) | 3, 6 | 0 | 0 |
| 10 | announcer `unsafe fn` upkeep :3680, onAnnounceDone :2502, onScrapeDone :3088 (D-19011, D-19020) | L | | |
| 11 | unused field `announcer_udp_mediator_` :3682 + dead IntoMediator impl (announcer_udp.rs:1754) | 2, 6 | 0 | 0 |
| 12 | announcer `*mut tr_session` (UNS-06 rest, D-19027) | L | | |
| 13 | RW-22 Notify kind: `rpcNotify` raw pointer (D-8420) | L | | |
| 14 | UNS-18 rests: `session_ref`/`session_mut`, getTorrents raw pointers | L | | |
| 15 | BUG-11c rest: `set_metainfo(&mut self)` from peer_msgs.rs:2392 metadata path | L | | |
| 16 | `tr_swarm.tor` and readers; pump path (A82 add) | L | | |
| 17 | RW-15f item 9: PeerMgrBox owner (session.rs:3658-3669) + tr_peerMgrFree | 1 | -2 | 0 |
| 18 | `tr_swarm.manager` uses: rechokeSoon :4808, detach_swarm :2847, PeerStats :5262, AddPex :4392 | L | | |
| 19 | `addIncoming(&mut self)` :8386, `addTorrent(&mut self)` :8400 (A86 add) | 1 | +1 | 0 |
| 20 | A85 raw receivers (do_idle_work_queued :1888, recheck_completeness_queued :6678, stop_ptr :4596) | L (stop_ptr folded in S4) | | |
| 21 | `tr_torrentStop(&mut)` torrent.rs:4569 (+ stop_ptr) | 4 | -1 | +0..4 |
| 22 | `tr_torrentSetLocation(&mut)` :5416 / `set_location(&mut self)` :5385 | 4, 6 | +2 | +0..2 |
| 23 | `tr_torrentVerify(&mut)` :6068 (closure keeps `SessionPtr::new(tor)` from the `&mut`) | 6 | +2 | +0..5 |
| 24 | `&mut self` callers of Stop/Verify/set_location/recheck (torrent.rs:4801, 5301, 5327, 6610, 6659, 7433; set_files_wanted__2_queued :2480, compat :2891ff, :6718, set_metainfo/use_*) | L (call by-id helpers, 0 new unsafe) | | |
| 25 | `tr_torrent::add_pex(&mut self)` :490 | out of scope: RW-27 (A86) | | |
| 26 | H1a: peer_msgs `&mut tr_session` across cache/DHT: :2642 timerMaker, :3952 maybe_add_dht_node, :4207 write_block_in, :4762 read_block_slice (UNS-09b rest, coord-86) | L | | |
| 27 | H1b: `Cache::write_block_in(&mut self, &tr_torrents)` (cache.rs:271) and write_contiguous across tr_ioWrite -> inline stop_now -> `close_torrent_files` -> `self.cache.as_deref_mut()` (session.rs:8031): the protected `&mut Cache` is re-entered (D-6930 "cache trim/io") | L | | |
| 28 | H1c: `tr_ioWrite(tor: &mut tr_torrent)` (inout.rs:531) -> :545 `tr_torrentStop` inline (tests/cache_session_thread_test.rs:4-9) | L (S4 adapts the call, 0 unsafe) | | |
| 29 | H2: tr_peerMgrNew stores `torrents()`/`blocklist()` pointers made from transient `&mut tr_session` (peer_mgr.rs:4012, session.rs:1976, :2269) | 1 | 0 | 0 |
| 30 | H3: torrent table pointer derived from `init_dirs_(&mut self)` under `init(&mut self)` (torrent.rs:4896, :5113, :5240) | L | | |
| 31 | H4a: `alt_speeds_.load(&mut self)` (session_alt_speeds.rs:552) forced `set_active__2` -> mediator -> inline `update_bandwidth` (`&mut tr_session` over the inline field :3692) | 3 | +1 | 0 |
| 32 | H4b: the rest of that class: `update_scheduler`/`check_scheduler`/`set_active` (`&mut self`, :605, :618, :455) and the four schedule setters (:343, :364, :384, :404); reached from load, tr_sessionUseAltSpeed, the alt-speed C-API setters and on_now_timer :4961 | L | | |
| 33 | R1a: raw getters with no gain: `tr_sessionIsIncompleteDirEnabled` :5905, `tr_sessionGetPaused` :6540, `tr_sessionIsUTPEnabled` :7162 -> `fn(&tr_session)` | 2 | -6 | -1 |
| 34 | R1b: `tr_blocklistGetRuleCount` :7452 -> `fn(&tr_session)`; `sess_get!` (rpcimpl.rs:325-339) dead | 6 | -3 | 0 |

## 3. Golden tests (stage 0)
New file `tests/rw19_regress.rs` (+1 line in `tests/mod.rs`); no existing test line changes in stage 0 (D-697). Each
test passes on the base and is killed by its mutation (applied, run, reverted; one log per mutation, as rw15e/f).
If a mutation survives on the base, stage 0 replaces the test or names a stronger mutation before stage 1; the review
checks the logs.

| test | pins | stage | mutation on base | expected kill |
|---|---|---|---|---|
| G1 `rw19_blocklist_observer_sees_new_state` | `set_blocklist_enabled` order: settings write, each blocklist's setEnabled, then `changed_` emit (session.rs:2281-2283, blocklist.rs:1228-1235). Fixture: a loaded rule set containing address A, blocklist off. An observer on `blocklists_.changed_` records `blocklist_enabled()` and `blocklists_.contains(&A)` (blocklist.rs:1072, gated by `is_enabled_`). Expect (true, true) after enabling | 3 | M1: settings write moved below the `set_enabled` call. M1b: in `Blocklists::set_enabled`, emit moved above the setEnabled loop | M1: enabled false; M1b: contains false |
| G2 `rw19_session_set_alt_callback_sees_new_limit_old_rpc` (replaces r1 G2, per M1) | setSettings order: setSettings__2 -> alt_speeds load -> rpc_server load (:5290-5304). Register `tr_sessionSetAltSpeedFunc` (:6441); call `tr_sessionSet` with a new `speed-limit-up`, an alt-speed key and a new `rpc-port`. load fires the callback (force=true). In it record `tr_sessionGetSpeedLimit_KBps(TR_UP)` (:6240) and `tr_sessionGetRPCPort` (:7618) | 3 | M2: alt load moved above setSettings__2. M2b: rpc_server load moved above alt load | M2: old speed limit; M2b: new rpc port |
| G3 `rw19_add_torrent_swarm_keyed_by_new_id` | addTorrent order init_id -> queue add -> tr_peerMgrAddTorrent (:8401-8409): `swarm_ptr()` non-null, queue position assigned | 1 | M3: tr_peerMgrAddTorrent moved above init_id | `swarm_ptr()` null (keyed under the old id, peer_mgr.rs:4843-4849) |
| G4 `rw19_stop_on_session_thread_is_inline` | `tr_torrentStop` inside `run_in_session_thread`: stopped on return (C2) | 4 | M4: `run_for_torrent` replaced by `queue_session_thread` | `is_running()` true |
| G5 `rw19_set_location_on_session_thread_is_inline` | `tr_torrentSetLocation` on the session thread: state TR_LOC_DONE on return | 4 | M5: the move closure queued | TR_LOC_MOVING |
| G6 `rw19_verify_on_session_thread_is_inline` | `tr_torrentVerify` on the session thread: verify queued/checking on return | 6 | M6: the verify closure queued | old activity |
| G7 `rw19_rpc_session_set_notifies_after_setters` | RPC `session-set {"blocklist-enabled": true}`: the TR_RPC_SESSION_CHANGED callback sees the new value; "success" | 6 | M7: rpcNotify above the setter loop (rpcimpl.rs:2099-2109) | callback sees false |

Not pinned, with reason: (a) PeerMgrBox teardown (S1): same statement (closeImplPart2 :6753), field keeps its
position; full ASan + bug54_regress, c30_ses_regress. (b) S2 field removal: the announcer's mediator is built from the
same `this` at the same statement (:8324-8325); announcer_udp_test + GS tracker-smoke-utp. (c) RW-17b (S5): signature
only. (d) setSettings__2 step order: tests::rw18_regress (unchanged). (e) add_incoming: rw15f test 2. (f) RPC bytes
for S6: tests::rw22_regress (65 goldens) + GRPC. (g) initImpl head/setSettings/tail order (M1 last sentence): no
observable hook exists before init returns (callbacks are registered on the returned session); the split moves no
statement (one caller, :4928) and the reviewer checks the diff; session_test/settings_test init cases cover the
values. (h) R1 getters (S2, S6): pure reads, pinned by session_test.rs:256, :267, :1066, :1117 and blocklist_test.rs
(8 sites), unchanged values. (i) H2 `addr_of_mut!` (S1): same addresses, no observable change; peer_mgr/rw15 filters.

## 4. Stages
Order: 0 golden, 1-5 track A files only, 6 last (rpcimpl.rs, announcer_udp.rs: track B files). One stage = one
commit. Each stage runs G1-G7 that exist for it plus filters `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent
blocklist cache` before and after, and records its count-unsafe delta in its commit note.

### Stage 0: golden file
- `tests/rw19_regress.rs` (new), `tests/mod.rs` (+1). Mutation logs M1, M1b, M2, M2b, M3-M7.
- Unsafe: Δp 0; Δt +6..+12 (raw C-API calls and fixture derefs, about one block per test; exact count in the
  stage note).

### Stage 1: PeerMgrBox (17), session receivers (19), manager pointers (29)
- Files/lines: session.rs 3658-3669 (owner), 3684 (field), 6752-6753 (reset), 8296 (init null), 8330 (New),
  8380-8410 (addIncoming/addTorrent), 4507 (caller); peer_mgr.rs 3961-3971 (swarm_ptr reader), 4004-4027 (New/Free);
  torrent.rs 4190-4200 (freeTorrent reader), 4896 (addTorrent caller); tr_utp.rs 185; tests (D-697 list,
  `.peer_mgr_.ptr_` -> `.peer_mgr()`, `(*s).addIncoming(x)` -> `tr_session::addIncoming(s, x)`):
  peer_mgr_wishlist_test.rs:4160, rw15c_regress.rs:75, :201, bug86_regress.rs:261, rw15f_regress.rs:24, :99, :167,
  :168, :169, :170, rw15e_regress.rs:83, :287, :382, rw15b_regress.rs:138.
- Design: `pub struct PeerMgrBox(NonNull<tr_peerMgr>)`, `Drop` = `Box::from_raw`; field `peer_mgr_:
  Option<PeerMgrBox>` at the same position; `pub fn peer_mgr(&self) -> *mut tr_peerMgr` (null when None).
  `tr_peerMgrNew` stays `unsafe fn` and returns `PeerMgrBox`; inside it, H2: `std::ptr::addr_of_mut!((*session)
  .torrents_)` and `addr_of_mut!((*session).blocklists_)` replace `(*session).torrents() as ..`/`.blocklist() as ..`
  (no reference formed; `session` is the root `this`, session.rs:8330). The `timerMaker()` pointer at :4012 is the same
  class; S5 makes it a `&dyn` pointer (shared tag, not popped by later shared retags). tr_peerMgrFree is gone.
  `addIncoming(this: *mut tr_session, ..)` and `addTorrent(this: *mut tr_session, ..)` are raw receivers.
- Sound: one owner frees exactly once; no `&mut tr_session` across add_incoming or AddTorrent; manager pointers keep
  the root's tag. L4: there is no sound zero-unsafe form of addIncoming: `&self` would still conflict with the
  handshake path that links into `top_bandwidth_` (RW-15f-design.md:171-173).
- Unsafe, real (no merges): owner Drop block -1, tr_peerMgrFree fn and block -2, PeerMgrBox Drop block +1 (moved
  helper booked as added), addIncoming `unsafe fn` +1 (its block stays), addTorrent 0 (already `unsafe fn` with three
  blocks; the two new derefs `(*this).torrents().add`/`torrent_queue_.add` go into the existing blocks, no keyword
  added, none removed). Callers: session.rs:4507, tr_utp.rs:185 and the test sites already deref the session inside
  unsafe: 0. **Δp -1, Δt 0.**

### Stage 2: drop `announcer_udp_mediator_` (11, session part) and R1a getters (33)
- Files/lines: session.rs 3682, 8298, 8324-8325 (create with `Box::new(tr_session__AnnouncerUdpMediator::new(this)) as
  Box<dyn tr_announcer_udp__Mediator>`, announcer_udp.rs:1749 impl, no edit there now); session.rs 5900-5910, 6536-
  6544, 7158-7168 (`pub fn tr_sessionIsIncompleteDirEnabled(session: &tr_session)`, `tr_sessionGetPaused(&tr_session)`,
  `tr_sessionIsUTPEnabled(&tr_session)`); torrent.rs:4871 (unchanged text compiles: it passes `&*session`); tests
  (D-697): session_test.rs:256, :267 (block moves into the argument), :1066, :1117 (`s` -> `&*s` inside the existing
  outer unsafe), test_fixtures.rs:855 (outer `unsafe` of the call becomes unused and is removed).
- Sound (R1, verified): each wraps an `&self` member that takes the session lock inside (`useIncompleteDir`
  :2185-2187, `shouldPauseAddedTorrents` :2814-2816, `allowsUTP` :7140-7142); the raw form already formed that same
  `&tr_session`, so the safe signature changes no reference and no lock order. Not converted: `tr_sessionGetPeerPort`
  :5979 and `tr_sessionIsPexEnabled` :7082 (lock taken before the reference), daemon-called fns (sec. 5 table).
- Unsafe: 3 x (fn + block) = **Δp -6**, **Δt -1** (test_fixtures.rs:855). DEVIATIONS: session.581 note (field gone);
  new row "RW-17 raw getters back to `&tr_session`" (public signature change).

### Stage 3: setSettings/initImpl chain (8), set_blocklist_enabled session part (9), alt load (31)
- Files/lines: session.rs 2269-2286 (add `set_blocklist_enabled_quiet(&mut self)` = settings write +
  `Blocklists::set_enabled_quiet`; `set_blocklist_enabled(&mut self)` stays = quiet + emit until S6 removes its rpcimpl
  use, M4); 5207-5260 (`initImpl_head(&mut self, data) -> (RecursiveRawGuard, settings)` up to :5244,
  `initImpl_tail(&mut self, data)` after :5245); 4928 (caller in its existing block: `let (lock, settings) =
  (*session).initImpl_head(&data); tr_session::setSettings(session, &settings, true); (*session).initImpl_tail(&data);
  drop(lock);` so the guard spans head, setSettings and tail, as today's single `lock` at :5208 does; the guard owns an
  Arc clone and holds no borrow of the session, :2028-2030, M3); 5287-5305 (`pub unsafe fn setSettings(this: *mut
  tr_session, ..)`: setSettings__2(this), then `tr_session_alt_speeds::load(addr_of_mut!((*this).alt_speeds_), ..)`,
  then `(*this).rpc_server_.as_deref_mut().unwrap()` per expression for load/start, all in the one existing block;
  rpc_server `start` -> `start_server` reads `(*self.session).event_base()` (rpc_server.rs:2313) with no session `&mut`
  live, H4 last part); 5506-5508 and 7477-7486 (callers: `(*this).set_blocklist_enabled_quiet(v);
  (*this).blocklists_.emit_changed();` two statements in the existing block); 5684 (tr_sessionSet closure:
  `tr_session::setSettings(session, ..)`, existing unsafe context); session_alt_speeds.rs 552-562 (`pub(crate) unsafe
  fn load(this: *mut Self, settings)`: the body's three statements go into the existing `set_active__2` block, `let
  this = self` gone); blocklist.rs 1225-1236 (`set_enabled` -> `set_enabled_quiet(&mut self)` + `emit_changed(&self)`;
  its only caller is session.rs:2283, so the r1 claim about blocklist_test callers is withdrawn, M4); tests (D-697):
  rw18_regress.rs:95 (`tr_session::setSettings(sp.get(), ..)`, existing unsafe). session_test.rs:382 stays on the
  wrapper until S6.
- Sound: no `&mut tr_session` is live across setSettings__2 in init or tr_sessionSet; the blocklist emit runs with only
  `&Blocklists` live (observer reads `&*blocklists_` and the separate `torrents_` field, writes peer and torrent
  allocations); load's forced `set_active__2` runs with no protected `&mut tr_session_alt_speeds`. Not fixed here
  (item 32, LEFT): load's own `(*this).update_scheduler()` still forms `&mut self` across check_scheduler ->
  set_active -> the same mediator when the scheduler is on and a change is due (session_alt_speeds.rs:555, :605-640).
  Partial disagreement with H4 (sec. 9): "+1 for load/set_active" does not fix the chain; the full class is 8 methods.
- Unsafe: setSettings `unsafe fn` +1, load `unsafe fn` +1, all other changed lines in existing blocks (0). **Δp +2,
  Δt 0.**

### Stage 4: tr_torrentStop (21, stop_ptr of 20), tr_torrentSetLocation (22 C-API part), tr_ioWrite call (28)
- Files/lines: torrent.rs 4569-4614: new `pub(crate) fn stop_by_id(session: *mut tr_session, id)` = today's
  `run_for_torrent(session, id, |tor| unsafe { stop_now(tor) })` (moved block, safe fn taking the raw session exactly as
  `run_for_torrent` :4356 does); new `pub(crate) fn stop_mut(&mut self)` = today's `tr_torrentStop(&mut)` body (lock
  block, fields, `stop_by_id`) for the `&mut` callers; `pub unsafe fn tr_torrentStop(tor: *mut tr_torrent)` = today's
  stop_ptr body (`tr_isTorrent_ptr`, lock block, field block) ending in `stop_by_id`; stop_ptr removed, its caller
  :1914 calls `tr_torrentStop(this)` (existing block); :5301 -> `self.stop_mut()` (item 24, LEFT: no new unsafe);
  inout.rs:545 -> `tor.stop_mut()` (item 28, LEFT: no new unsafe). 5385-5427: `pub(crate) fn
  set_location_by_id(session, id, ..)` holds today's `run_for_torrent_with` block (moved, 0); `set_location(&mut
  self)` calls it (kept until S6); `pub unsafe fn tr_torrentSetLocation(tor: *mut tr_torrent, ..)`: `tr_isTorrent_ptr`
  first (L3: torrents_test.rs:143 passes a torrent with a null session), then one block reads session/id, then
  `set_location_by_id`. Tests (D-697): rw15e_regress.rs:252, :327, rw27_regress.rs:408, c37_regress.rs:205
  (`tr_torrentStop(torr_mut(p))` -> `unsafe { tr_torrentStop(p) }`), move_test.rs:363, torrents_test.rs:143
  (`&mut orphan` -> `&mut orphan as *mut _` inside a block).
- Sound: no `&mut tr_torrent` parameter is live across the inline `stop_now`/move when the C-API is called with a raw
  pointer (C2). The `&mut self` callers keep today's form via `stop_mut` (item 24/28 LEFT; no worse than now).
- Unsafe: Stop today 6 (tr_torrentStop 2 + stop_ptr 4); after 5 (stop_mut lock 1, stop_by_id closure 1, raw
  tr_torrentStop fn + lock + field = 3): -1, a real deletion (stop_ptr's duplicate closure block is gone, its call
  goes to the one helper; booked as removal, the review may rebook it as a merge: then 0). Callers :1914, :5301,
  inout.rs:545: 0. SetLocation +1 fn +1 block = +2. **Δp +1** (+2 if rebooked). **Δt +0..+6** (each named test
  site that is not already inside `unsafe` gets one block).

### Stage 5: RW-17b `timerMaker(&self)` (6)
- Files: timer.rs 149-158 (`TimerMaker::create(&self)`, `create__2(&self)`, `create__3(&self)`), timer_ev.rs 62-66,
  466 (EvTimerMaker), session.rs 1894 (`tr_session::timerMaker(&self) -> &dyn TimerMaker`, `as_deref()`), 391, 431,
  490, 537, 712, 748, 823, 847 (mediator `timerMaker`), handshake.rs 54 (trait) + 224, tr_lpd.rs 108 (trait),
  ip_cache.rs 90, port_forwarding.rs 63, 654 (MockMaker), 676, tr_dht.rs 259, peer_mgr.rs 1489, 1492, 1533, 1565,
  1586, 3650, 4012 (`NonNull<dyn TimerMaker>`/`*mut dyn` storage -> `*const dyn`/`NonNull` from `&dyn`); tests:
  dht_test.rs 756, 832, 899, handshake_test.rs 164, 246, 1272, 1284, ip_cache_test.rs 63, 150, 165, 274, 393, 447,
  554, 639, lpd_test.rs 125, 195; tools/difftest/src/lib_dht.rs 106, 149, tools/difftest/src/bin/difftest_peer/
  session_modes.rs (its timer_maker impl). Source-compatible, not edited: announcer.rs:621, peer_io.rs:911,
  peer_msgs.rs:2644, rpc_server.rs:2207, tr_utp.rs:383, webseed.rs:357 (method calls), watchdir_*.rs and
  crates/daemon/src/daemon.rs:825 (`&mut dyn TimerMaker` params still accept the maker). Re-check with `cargo check`
  and grep at code time.
- Sound: removes the transient `&mut tr_session`/`&mut` maker formed by every mediator call and the H2 maker pointer
  class. Precondition checked first: EvTimerMaker::create and the mocks mutate no maker state; if one does, the stage
  stops and item 6 is LEFT to RW-31b.
- Unsafe: `as_mut` -> `as_ref` in existing blocks. **Δp 0, Δt 0.** Cross-track: timer_ev.rs, handshake.rs (C84 done,
  track C holds no files now), tools/difftest: B2 if another track holds them at code time.

### Stage 6 (LAST; rpcimpl.rs, announcer_udp.rs): sess_set! (5), blocklist row (9), field rest (11), set_location (22), Verify (23), R1b (34)
- Files/lines: rpcimpl.rs 303-322 (`sess_set!` takes the raw `tgt` as is: `$f($tgt, ..)` in its one `@call`
  block), 325-339 (`sess_get!` removed: dead after R1b), 1700-1722 (`SessionSetter` and the `session_rows!` setter type
  `Fn(*mut tr_session, &tr_variant)`; safe rows use `session_mut(tgt)` per expression; `SessionSetter` has no user
  outside rpcimpl.rs, grep), 1739-2045 (11 sess_set! rows), 1790-1794 (blocklist row: `session_mut(tgt)
  .set_blocklist_enabled_quiet(val); session_ref(tgt).blocklists_.emit_changed();`), 1796 (`tr_blocklistGetRuleCount
  (src)`), 2096-2111 (sessionSet: `setter(session, val)`), 492 (`verify_by_id(torrent_ref(tor).session,
  torrent_ref(tor).id())`), 1204 (`set_location_by_id(..)`, L3); tools/rpcdiff/gen_corpus.py:160 parses
  `session_accessors()` text: the row syntax stays, check the corpus is unchanged. session.rs 7448-7456
  (`tr_blocklistGetRuleCount(session: &tr_session)`), 2279 (wrapper `set_blocklist_enabled` removed); torrent.rs
  6068-6100: `pub(crate) fn verify_by_id(session: *mut tr_session, id)` holds today's two blocks (moved) and looks the
  torrent up by id under the session lock (no `SessionPtr::new(tor)` from a `&mut`; same check: gone or deleting ->
  return); `pub unsafe fn tr_torrentVerify(tor: *mut tr_torrent)` = `tr_isTorrent_ptr`, one block for session/id,
  `verify_by_id`; internal callers 4801, 5327, 6610, 7433 -> `verify_by_id(self.session, self.id())` (no new block);
  5385 `set_location(&mut self)` removed, 6659 -> `set_location_by_id`; announcer_udp.rs 1754-1758 (dead impl, no
  unsafe). Tests (D-697): session_test.rs:382 (two statements), blocklist_test.rs:88, :104, :179, :189, :199, :209,
  :219, :238 (`unsafe { f(p) }` -> `f(unsafe { &*p })`), rw27_regress.rs:490, :570, tb17_regress.rs:148,
  test_fixtures.rs:1006 (`tr_torrentVerify(torr_mut(p))` -> `unsafe { tr_torrentVerify(p) }`), torrents_test.rs:248.
- Sound: no `&mut tr_session` setter parameter is live across a raw re-entrant setter; the blocklist emit runs with
  only `&Blocklists`; no `&mut tr_torrent` parameter across the inline verify closure.
- Unsafe: R1b fn + block -2, sess_get! -1; Verify +1 fn +1 block; callers 0 (by-id); rpcimpl rows 0. **Δp -1, Δt
  +0..+5.**

### Budget per stage (production / tests)
| stage | Δp | Δt |
|---|---|---|
| 0 | 0 | +6..+12 |
| 1 | -1 | 0 |
| 2 | -6 | -1 |
| 3 | +2 | 0 |
| 4 | +1 (+2 if the stop_ptr dedupe is booked as a merge) | +0..+6 |
| 5 | 0 | 0 |
| 6 | -1 | +0..+5 |
| total | **-5 (range -5..-3)** | **+5..+22** |
Expected production 1238 -> 1233. The range covers the S4 booking (+1) and one unforeseen caller block (+1).

## 5. LEFT items (reason, home)
Homes marked (proposed) need an OWNER ruling (sec. 8); the COORD forwards it. No stage waits on it.
- 1 mediators (context per call): called from libevent timers/sockets with no caller context; needs the driver to own
  the session. Home RW-19 stays the record until a ruling re-homes it (proposed RW-31f Add, sec. 8 R3).
- 2, 13, 20 (rest): raw receivers across user callbacks at the upstream point; queueing changes order (C4, D-690).
  Sound as is (D-19032). Proposed: close as accepted (R1).
- 3: run/queue/lock across threads; the raw guard and runner are the sound forms. Proposed RW-31f Add (R3).
- 4 (rest of the RW-17 raw fns), per fn:

| class | fns | why raw stays |
|---|---|---|
| daemon-called | tr_sessionClose, tr_sessionConfigDirIsContended :5830, tr_sessionGetConfigDir :5814, tr_sessionLoadTorrents :7000, tr_sessionReloadBlocklists :7438, tr_sessionSet :5664, tr_sessionSetRPCCallback :7631 | callers in crates/daemon (track C; out of RW-19) |
| lock before the reference | tr_sessionGetPeerPort :5979, tr_sessionIsPexEnabled :7082, tr_sessionLock :4642 | `unique_lock(session)` precedes any `&tr_session` (BUG-15a) |
| raw receiver by design | tr_sessionFetch :4454 (D-115(a1)), setSettings__2 :5415 (item 7), setDefaultTrackers__raw :7298, closeImplPart1/2, new :4530 | re-entry or construction/teardown |
| setters (re-entrant or reach a mediator/emit) | SetIncompleteDirEnabled :5890, SetPeerPort :5950, SetPeerPortRandom :5993, UseAltSpeedTime :6320, SetAltSpeedBegin/End/Day :6345/:6369/:6394, UseAltSpeed :6417, SetPexEnabled :7054, SetDHTEnabled :7112, SetUTPEnabled :7177, SetLPDEnabled :7206, SetCacheLimit_MB :7246, SetDefaultTrackers :7350, SetPortForwardingEnabled :7397, blocklistSetEnabled :7477, blocklistSetContent :7502, SetRPCEnabled :7576, SetRPCPort :7601 | a `&mut`/`&` receiver would be protected across the callee's re-entry (alt-speed ones: item 32); each needs its own trace before any is converted: home RW-19b (proposed) |
| convertible now | IsIncompleteDirEnabled, GetPaused, IsUTPEnabled, blocklistGetRuleCount | done: S2, S6 (items 33, 34) |

- 7: inline re-entrant steps at upstream positions (RW-18, D-8131). Proposed: close as accepted (R1).
- 10: inline UDP completion re-entry (D-19011, D-19020); a deferred transport tick is a behaviour change. Proposed:
  close as accepted (R1).
- 12: stored for timer callbacks and tier lookups (D-19027 homed it to RW-19). Proposed RW-31f Add (R3); until then
  it stays on RW-19's record.
- 14: getTorrents pointers re-resolved after callbacks (BUG-86b form). Proposed: close as accepted (R1).
- 15, 24, 26, 27, 28, 32 (real UB rests: a protected `&mut` across synchronous re-entry): each needs a per-path trace
  and a raw-receiver chain (cache API, tr_ioWrite on a raw torrent, peer_msgs session access, the alt-speed method
  set, the `&mut self` torrent callers) whose unsafe cost is not yet known; 32 alone is about +6..+8 (8 methods).
  Doing them now would break the net-down budget. Home: RW-19b (proposed, R2).
- 16, 18 (real UB rests in peer_mgr: `rechokeSoon` `&mut tr_peerMgr` in the started_ emit :4808, `detach_swarm` in
  doomed_ :2847; pump path): replacing the back-pointers moves unsafe (D-685) and needs the swarm by context. Home
  RW-19b (proposed, R2).
- 30 (H3): `init` must hand the Box root to `addTorrent` (init as a raw receiver across the BUG-86 completeness
  callback, DEV torrent.590): RW-27 territory. Home RW-27 (proposed Add, R4).
- 25: RW-27 (D-19037).

## 6. Full file list (for the in-flight file; re-check with `cargo check` at code time)
Paths under crates/libtransmission/src/ unless named.
- S0: tests/rw19_regress.rs (new), tests/mod.rs.
- S1: session.rs, peer_mgr.rs, torrent.rs, tr_utp.rs, tests/peer_mgr_wishlist_test.rs, tests/rw15c_regress.rs,
  tests/bug86_regress.rs (track B holds it for BUG-86b: a one-line `.peer_mgr()` edit, sequenced after B83 lands),
  tests/rw15f_regress.rs, tests/rw15e_regress.rs, tests/rw15b_regress.rs.
- S2: session.rs, tests/session_test.rs, tests/test_fixtures.rs.
- S3: session.rs, session_alt_speeds.rs, blocklist.rs, tests/rw18_regress.rs.
- S4: torrent.rs, inout.rs, tests/rw15e_regress.rs, tests/rw27_regress.rs, tests/c37_regress.rs, tests/move_test.rs,
  tests/torrents_test.rs.
- S5: timer.rs, timer_ev.rs, session.rs, handshake.rs, tr_lpd.rs, ip_cache.rs, port_forwarding.rs, tr_dht.rs,
  peer_mgr.rs, tests/dht_test.rs, tests/handshake_test.rs, tests/ip_cache_test.rs, tests/lpd_test.rs,
  tools/difftest/src/lib_dht.rs, tools/difftest/src/bin/difftest_peer/session_modes.rs.
- S6: rpcimpl.rs, announcer_udp.rs, session.rs, torrent.rs, tests/session_test.rs, tests/blocklist_test.rs,
  tests/rw27_regress.rs, tests/tb17_regress.rs, tests/test_fixtures.rs, tests/torrents_test.rs; tools/rpcdiff
  corpus check only (no edit expected).
- Not touched: rpc_server.rs, api_compat.rs, announcer.rs, transmission.rs (re-exports keep their names),
  crates/daemon/*.
- Records (L2), each on its stage commit: DEVIATIONS.md rows: session.581 (field gone, S2); RW-17 getters back to
  `&tr_session` (S2, S6); PeerMgrBox owner and raw `addIncoming`/`addTorrent` (S1); `Blocklists::set_enabled` split
  and the emit moved to the caller (S3); `setSettings` and `tr_session_alt_speeds::load` raw receivers, initImpl split
  (S3); public `tr_torrentStop`/`tr_torrentSetLocation`/`tr_torrentVerify` from safe `&mut` to `unsafe fn(*mut)`
  (re-exported at transmission.rs:1222, :1307, :2187), stop_ptr gone (torrent.557) (S4, S6); rpcimpl setter type
  (rpcimpl.450) (S6). Also DECISIONS.md, LEDGER.csv, docs/audit/batches/A88/.

## 7. UNS-03 overlap, gates, blockers
- UNS-03 wide list vs RW-19: peer_mgr.rs (S1, S5) and rpcimpl.rs (S6). No overlap with shim/iter.rs, shim/fmt.rs,
  net, web_utils, webseed, announcer_http, show.rs, remote.rs, utils.rs. New r2 files (inout.rs, session_alt_speeds.rs,
  tr_lpd.rs, tests/lpd_test.rs, tests/blocklist_test.rs, tests/session_test.rs, tests/test_fixtures.rs) are not on the
  UNS-03 list as known here; re-check against the UNS-03 in-flight file at code time. If both run at once, UNS-03 takes
  peer_mgr.rs after S5 commits (or RW-19 S1/S5 first); rpcimpl.rs is sequenced with S6 (both need track B's hand-over).
- Gates (M7; RULEBOOK-OPS "Gates": workers run only their unit tests, the COORD runs the batch gates): per stage the
  filters of sec. 4 and the goldens; batch: G0, full `scripts/asan.sh test` (rc 0), GS (S1 peers, S2/S6
  tracker-smoke-utp, S5 timers), GPe (S1 peer_mgr, S5 handshake), GRPC (S3, S6), docker-ci + amd64-tests at batch end.
- Miri (entry "Miri on newly reachable parts"): two pure-Rust tests in S3 run under `scripts/miri.sh`: (a)
  `Blocklists` quiet + emit with a stub observer reading the blocklists through a raw pointer; (b)
  `tr_session_alt_speeds::load` (raw) with a stub mediator that reads `speed_limit` through a raw pointer to the owner
  (on the base `&mut self` form it is the H4 pattern; the test is run on the base too and its Miri result recorded).
  Everything else needs a libevent session (FFI; Miri cannot run it): full ASan and the goldens are the evidence.
- B1 (r1, budget): resolved; plan is -5 net.
- B2: S5 edits timer_ev.rs, handshake.rs and tools/difftest; S6 needs rpcimpl.rs and announcer_udp.rs from track B;
  S1 needs a one-line edit in tests/bug86_regress.rs (track B BUG-86b). No stage edits crates/daemon/*.
- Golden mutations M1, M1b, M2, M2b, M3-M7 run on the base before stage 1 (stage 0 evidence), each with its log.

## 8. Rulings asked (proposals for the OWNER; the COORD forwards; nothing blocks on them)
- R1 close as accepted, as recorded: items 2, 13, 20 (D-19032), 7 (D-8131), 10 (D-19011), 14 (BUG-86b form). The
  entry's "notifications queued" design is a behaviour change; retire it as RW-18's `Vec<Deferred>` was (D-8130).
- R2 new unit RW-19b "protected `&mut` across synchronous re-entry, rests", PLAN Add text: "RW-19b (from A88 RW-19
  design r2): items 15 (set_metainfo via peer_msgs.rs:2392), 16 (`tr_swarm.tor`, pump path), 18 (`rechokeSoon`
  :4808, `detach_swarm` :2847), 24 (`&mut self` Stop/Verify/set_location/recheck callers), 26 (peer_msgs session
  `&mut` :2642/:3952/:4207/:4762), 27 (Cache write_block_in/write_contiguous across tr_ioWrite), 28 (tr_ioWrite
  `&mut tr_torrent` across inline stop), 32 (alt-speed `&mut self` method set) and the item-4 setters; each with a
  per-path trace and an unsafe budget before code. High · full suite, ASan, GS, GPe, GRPC, Miri where session-less."
- R3 re-home items 1, 3, 12 to RW-31f, Add text: "Adds (A88 RW-19 r2): per-call session context for mediators (item
  1), the cross-thread run/queue/lock raw forms (item 3) and the announcer's stored `*mut tr_session` (item 12, from
  D-19027) need the driver to own the session." Until ruled, they stay on RW-19's record.
- R4 item 30 (torrent table pointer from `init_dirs_(&mut self)`) to RW-27, Add text: "`init` hands the Box root to
  `tr_session::addTorrent` (raw receiver across the BUG-86 completeness callback)".

## 9. r2 changes
| finding | r2 change |
|---|---|
| B1 budget | Agreed (verified: tr_torrentStop callers torrent.rs:5301, inout.rs:545; Verify callers 4801/5327/6610/7433 and rpcimpl.rs:492 are in safe bodies). R1 adopted (S2: 3 getters, S6: GetRuleCount + sess_get!); R2 adopted (stop_by_id/stop_mut, verify_by_id, set_location_by_id; callers gain no unsafe); no merges (addTorrent keeps its blocks); per-stage table sec. 4: Δp -5 (-5..-3), Δt +5..+22. My figure differs from the review's "-9": S4 is +1 here because tr_torrentSetLocation needs +2 (fn + block) and the Stop side yields -1, not -2. |
| H1 | Agreed (verified peer_msgs.rs:4207-4213, cache.rs:271/111/201, inout.rs:545, close_torrent_files session.rs:8031 touches the protected cache). Items 26, 27, 28; inout.rs in S4 (call adapted, 0 unsafe); UB rests LEFT to RW-19b (R2). |
| H2 | Agreed. Item 29, S1 `addr_of_mut!`, 0 unsafe; C1/C3 updated; the timerMaker pointer of the same line goes to S5. |
| H3 | Agreed (torrent.rs:4896, :5113, :5240). C3 rewritten; S6 no longer claims a provenance gain; item 30 LEFT to RW-27 (R4). |
| H4 | Agreed on the chain; partially disagreed on the fix size: `load` raw (+1, item 31, S3) removes the always-taken forced path only; `update_scheduler`/`check_scheduler`/`set_active` (session_alt_speeds.rs:605, :618, :455) and the four schedule setters keep the same pattern, so the full fix is 8 methods (item 32, LEFT, R2). rpc_server lines spelled out in S3. |
| M1 | Agreed. G2 replaced (alt callback records speed limit and rpc port; M2, M2b); init order: reason (g) in sec. 3. |
| M2 | Agreed. G1 records `contains(&A)`; M1b added. |
| M3 | Agreed. head returns the guard (RecursiveRawGuard owns an Arc clone, session.rs:2028-2030); caller holds it across all three. |
| M4 | Agreed (grep: only caller session.rs:2283). Wrapper kept until S6; claim withdrawn. |
| M5 | Agreed; S5 list completed (session.rs:1894, :712, :748, tr_lpd.rs, lpd_test.rs, create__3, peer_mgr storage, plus the source-compatible files named). |
| M6 | Agreed. Sec. 5 rewritten with per-fn table for item 4; closes, RW-19b and RW-31f/RW-27 re-homes are proposals in sec. 8. |
| M7 | Agreed. Gates and two Miri tests named in sec. 7. |
| L1 | Item 8 reworded as the A75 Add. |
| L2 | DEVIATIONS rows listed in sec. 6. |
| L3 | rpcimpl.rs:492/:1204 named in S6; torrents_test.rs:143 null-session check first (S4). |
| L4 | S1 shows real counts with no merges; no sound zero-unsafe addIncoming (stated in S1). |
