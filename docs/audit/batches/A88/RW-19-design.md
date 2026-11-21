# RW-19 design r3 (A88, worker 88-D3 opus; no code)

Base: `port` b04c6882 (branch A88-RW19). Rust lines are of that base, `crates/libtransmission/src/` unless named.
r1: 3b474c72 (88-D1), review r1 def6f222. r2: c4730990 (88-D2), review r2 `RW-19-design-review-r2.md` 1840380a (FIX
narrow: M1-M3, L1-L5). Every r2 finding was re-checked on the code for r3; sec. 10 maps each to its change. Track B
cell B83 was read on its landing branch `B83L` (merge base = b04c6882, `git diff port...B83L`) for sec. 6b.
Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-19" with all its Adds (A75/D-8131, A78/D-19013, A82/D-8811,
A82/D-8821, D-19027, A86/D-9210), the RW-18 status line (A75) and the RW-27 A85/A86 lines that home items here, and
the rests named in `handover/coord-82.md`, `coord-83.md` "Next" and `coord-86.md` (incl. the UNS-09b peer_msgs
session `&mut` rest, A86 UNS-09b-fixer-note.md:21). Form: `../A86/RW-15f-design.md`.
Unsafe base (scripts/count-unsafe.sh, D-19037): total 1801, production 1238, tests 563; session.rs 273, peer_mgr.rs
181, torrent.rs 193, announcer.rs 68, rpcimpl.rs 31, announcer_udp.rs 13, session_alt_speeds.rs 7.

## 0. Verdict
- 34 items (sec. 2): 14 planned in 6 code stages (1-6) after golden stage 0; 20 LEFT with reason and home (sec. 5).
- Budget (sec. 4, per stage): production **-4** (range -4..-3; 1238 -> 1234), tests **+9..+35** (the goldens are
  most of it). Counting rule: real removals only. No block merges are booked as removals: unsafe moved into a helper,
  or a call moved into an existing block, is booked 0 (D-685). Every new unsafe at every caller is counted.
- Order (sec. 6b): stages 0-5 touch no file of track B cell B83 and can start now; S6 (rpcimpl.rs) runs after B83
  lands. No OWNER ruling is needed to start.
- The core of the entry (context per call; notifications queued so the DEV session.553/.100/.101 raw members become
  `&mut self`) is LEFT: those members run user or subsystem callbacks that re-enter the session synchronously at the
  upstream point; queueing moves that point (behaviour change, D-690), and `&mut` across it is UB. Rulings asked
  (sec. 8) for the "accepted as recorded" closes and for a narrow RW-19b.
- Behaviour change: none. Same calls, same order, inline (same-thread) runs stay inline; the `TR_LOC_MOVING` store
  stays on the caller's thread before the move is scheduled (S4, G5b).

## 1. Shared constraints
- C1 (re-entry). No `&mut tr_session`, `&mut tr_torrent`, `&mut tr_peerMgr`, `&mut tr_session_alt_speeds` or `&mut
  Cache` may be live (as a receiver or parameter, protected for the whole call) across a call that can reach that
  object through another pointer: the session pointer stored in every mediator/subsystem, the torrent table pointer,
  the manager's `torrents_`/`blocklists_` pointers (peer_mgr.rs:3877-3878, HandshakeMediator :3661), `tr_swarm.tor`
  /`.manager` (:3377-3378), the libutp user data (tr_utp.rs:360, read back at :221).
- C2 (inline runs). `run_in_session_thread`/`run_for_torrent(_with)` (torrent.rs:4333, :4356) run the closure inline
  when the caller is on the session thread (RPC handlers, timers, callbacks, cache writes). A `&mut tr_torrent`
  parameter of a fn that schedules work is therefore live across the work whenever the caller is on that thread.
- C3 (provenance). Stored pointers must be taken without a reference: from the root (the `Box::into_raw` pointer of
  tr_sessionInit, session.rs:4908, carried as `session_p` into the init closure, :4920-4928; inside `tr_session::new`
  the `this` of :8270-8330), or by `addr_of_mut!` on it. The torrent table pointer is NOT a root: it is `self as *mut
  Self` taken in `init_dirs_(&mut self)` (torrent.rs:4896) under `init(&mut self)` (:5113, called at :5240), so the
  next use of `init`'s `self` or of the root pops it (item 30, LEFT). No provenance gain is claimed from swapping one
  torrent pointer for another: the by-id helpers (S4, S6) look the torrent up exactly as `run_for_torrent` does today.
- C4 (order). Same calls, same order; queued signals (BUG-11c) still drained at the same points.
- C5 (D-685). Unsafe moved into a helper, macro or Drop counts as added there. No block merges booked as removals.
  New derefs or calls placed in an existing block add no keyword and are named as such (booked 0).
- C6 (track files). Only S6 touches a track B file (rpcimpl.rs, held by B83 until it lands; sec. 6b). announcer_udp.rs
  is held by no track (target/sched/inflight-A/B/C.txt, 2026-11-20): its dead impl goes with S7 (review r3 A1). rpc_server.rs,
  api_compat.rs, announcer.rs, transmission.rs are not edited by any stage. Nothing in crates/daemon/* (track C, C87;
  grep: no daemon caller of any changed fn; daemon.rs:825 builds its own EvTimerMaker and is source-compatible with
  S5).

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
| 8 | `setSettings(&mut self)` :5287 / `initImpl(&mut self)` :5207 across setSettings__2 (A75 Add); utp user data from `&mut self` :5249 (r2 review M3) | 3 | +1 | 0 |
| 9 | `set_blocklist_enabled` `&mut` across `changed_.emit` (D-19008): session sites :5508, :7483 (S3), rpcimpl row :1790-1794 (S6) | 3, 6 | 0 | 0 |
| 10 | announcer `unsafe fn` upkeep :3680, onAnnounceDone :2502, onScrapeDone :3088 (D-19011, D-19020) | L | | |
| 11 | unused field `announcer_udp_mediator_` :3682 + dead IntoMediator impl (announcer_udp.rs:1754-1758) | 2, 7 | 0 | 0 |
| 12 | announcer `*mut tr_session` (UNS-06 rest, D-19027) | L | | |
| 13 | RW-22 Notify kind: `rpcNotify` raw pointer (D-8420) | L | | |
| 14 | UNS-18 rests: `session_ref`/`session_mut`, getTorrents raw pointers | L | | |
| 15 | BUG-11c rest: `set_metainfo(&mut self)` from peer_msgs.rs:2392 metadata path | L | | |
| 16 | `tr_swarm.tor` and readers; pump path (A82 add) | L | | |
| 17 | RW-15f item 9: peer manager owner (session.rs:3658-3669) + tr_peerMgrFree | 1 | -2 | 0 |
| 18 | `tr_swarm.manager` uses: rechokeSoon :4808, detach_swarm :2847, PeerStats :5262, AddPex :4392 | L | | |
| 19 | `addIncoming(&mut self)` :8386, `addTorrent(&mut self)` :8400 (A86 add) | 1 | +1 | 0 |
| 20 | A85 raw receivers (do_idle_work_queued :1888, recheck_completeness_queued :6678, stop_ptr :4596) | L (stop_ptr folded in S4) | | |
| 21 | `tr_torrentStop(&mut)` torrent.rs:4569 (+ stop_ptr) | 4 | 0 | +0..4 |
| 22 | `tr_torrentSetLocation(&mut)` :5416 / `set_location(&mut self)` :5385 | 4, 6 | +2 | +0..4 |
| 23 | `tr_torrentVerify(&mut)` :6068 (closure keeps `SessionPtr::new(tor)` from the `&mut`) | 6 | +2 | +0..6 |
| 24 | `&mut self` callers of Stop/Verify/set_location/recheck (torrent.rs:4801, 5301, 5327, 6610, 6659, 7433; set_files_wanted__2_queued :2480, compat :2891ff, :6718, set_metainfo/use_*) | L (call by-id helpers, 0 new unsafe) | | |
| 25 | `tr_torrent::add_pex(&mut self)` :490 | out of scope: RW-27 (A86) | | |
| 26 | H1a: peer_msgs `&mut tr_session` across cache/DHT: :2642 timerMaker, :3952 maybe_add_dht_node, :4207 write_block_in, :4762 read_block_slice (UNS-09b rest, coord-86) | L | | |
| 27 | H1b: `Cache::write_block_in(&mut self, &tr_torrents)` (cache.rs:271) and write_contiguous across tr_ioWrite -> inline stop_now -> `close_torrent_files` -> `self.cache.as_deref_mut()` (session.rs:8031) | L | | |
| 28 | H1c: `tr_ioWrite(tor: &mut tr_torrent)` (inout.rs:531) -> :545 `tr_torrentStop` inline (tests/cache_session_thread_test.rs:4-9) | L (S4 adapts the call, 0 unsafe) | | |
| 29 | H2: tr_peerMgrNew stores `torrents()`/`blocklist()` pointers made from transient `&mut tr_session` (peer_mgr.rs:4012, session.rs:1976, :2269) | 1 | 0 | 0 |
| 30 | H3: torrent table pointer derived from `init_dirs_(&mut self)` under `init(&mut self)` (torrent.rs:4896, :5113, :5240) | L | | |
| 31 | H4a: `alt_speeds_.load(&mut self)` (session_alt_speeds.rs:552) forced `set_active__2` -> mediator -> inline `update_bandwidth` (`&mut tr_session` over the inline field :3692) | 3 | +1 | 0..+1 |
| 32 | H4b: the rest of that class: `update_scheduler`/`check_scheduler`/`set_active` (`&mut self`, :605, :618, :455) and the four schedule setters (:343, :364, :384, :404); reached from load, tr_sessionUseAltSpeed, the alt-speed C-API setters and on_now_timer :4961 | L (RW-19b, ranked first) | | |
| 33 | R1a: raw getters with no gain: `tr_sessionIsIncompleteDirEnabled` :5905, `tr_sessionGetPaused` :6540, `tr_sessionIsUTPEnabled` :7162 -> `fn(&tr_session)` | 2 | -6 | -1 |
| 34 | R1b: `tr_blocklistGetRuleCount` :7452 -> `fn(&tr_session)`; `sess_get!` (rpcimpl.rs:325-339) dead | 6 | -3 | 0 |

Item rows sum to Δp -4 (17: -2, 19: +1, 8: +1, 31: +1, 22: +2, 23: +2, 33: -6, 34: -3).

## 3. Golden tests (stage 0)
Appended to the existing `tests/rw18_regress.rs` as `rw19_*` tests (additions only, D-697; no existing line
changes in stage 0). Reason: a new file needs a `tests/mod.rs` line (generated file, `tools/gen-mods`), and
tests/mod.rs is held by B83 until it lands (sec. 6b); rw18_regress.rs is held by no track, already in S3's list, and
already has the session fixture these tests need (`start`, `edited`, `apply`, `stop`; rw18_regress.rs:52-80). The
cargo filter `rw19` still selects exactly these tests. Each test passes on the base and is killed by its mutation
(applied, run, reverted; one log per mutation, as rw15e/f). Site mutations named "at S<n>" run on that stage's commit
(the site exists only there); a mutation that survives stops the stage until the test or mutation is strengthened.

Blocklist fixture (G1a-G1c, review r2 L3): a rule set containing address A loaded with blocklist off; the observer on
`blocklists_.changed_` is registered AFTER the load (load emits too, blocklist.rs:1250, :1369) and records
(`blocklist_enabled()`, `blocklists_.contains(&A)`) per call (blocklist.rs:1072, gated by `is_enabled_`). Expected:
exactly one record, (true, true). setSettings__2 calls `set_blocklist_enabled` unconditionally (:5508), so one
tr_sessionSet gives one emit.

| test | pins | stage | mutation | expected kill |
|---|---|---|---|---|
| G1a `rw19_blocklist_set_enabled_observer` | entry `tr_blocklistSetEnabled` (session.rs:7477-7486): settings write, each blocklist's setEnabled, then the emit (session.rs:2281-2283, blocklist.rs:1228-1235) | 3 | base M1: settings write moved below the `set_enabled` call (:2281/:2283). base M1b: in `Blocklists::set_enabled` the emit moved above the setEnabled loop. at S3 M1c: `emit_changed()` removed at the :7483 site | M1: enabled false; M1b: contains false; M1c: no record |
| G1b `rw19_session_set_blocklist_observer` | entry `tr_sessionSet` (`apply` with `blocklist-enabled` true) -> setSettings__2 :5508 | 3 | base M1d: emit removed from `Blocklists::set_enabled` (blocklist.rs:1235). at S3 M1e: `emit_changed()` removed after the quiet call at the :5508 site | no record (under M1e G1a and G1c still pass: the kill is site-specific) |
| G1c `rw19_rpc_session_set_blocklist_observer` | RPC `session-set {"blocklist-enabled": true}` (tr_rpc_request_exec, unchanged by B83) -> rpcimpl.rs:1792 row | 6 | base M1d. at S3 M1f: emit removed from the kept wrapper `set_blocklist_enabled` (session.rs:2279; after S3 its only callers are rpcimpl.rs:1792 and session_test.rs:382). at S6 M1g: `emit_changed()` removed from the rpcimpl blocklist row | no record (under M1f/M1g G1a, G1b pass) |
| G2 `rw19_session_set_alt_callback_sees_new_limit_old_rpc` | setSettings order: setSettings__2 -> alt_speeds load -> rpc_server load (:5290-5304), and inside load `settings_ = settings` before `set_active__2` (session_alt_speeds.rs:553-561). Register `tr_sessionSetAltSpeedFunc` (:6441); `apply` a new `speed-limit-up`, `alt-speed-enabled` flipped, and a new `rpc-port`. load fires the callback (force=true, session.rs:6195-6205). In it record `tr_sessionGetSpeedLimit_KBps(TR_UP)` (:6240), `tr_sessionGetRPCPort` (:7618) and the callback's `is_active` argument | 3 | base M2: alt load moved above setSettings__2. base M2b: rpc_server load moved above alt load. base M2c: in `load`, `settings_ = settings` moved below `set_active__2` | M2: old speed limit; M2b: new rpc port; M2c: old `is_active` |
| G3 `rw19_add_torrent_swarm_keyed_by_new_id` | addTorrent order init_id -> queue add -> tr_peerMgrAddTorrent (:8401-8409): `swarm_ptr()` non-null, queue position assigned | 1 | base M3: tr_peerMgrAddTorrent moved above init_id | `swarm_ptr()` null (keyed under the old id, peer_mgr.rs:4843-4849) |
| G4 `rw19_stop_on_session_thread_is_inline` | `tr_torrentStop` inside `run_in_session_thread`: stopped on return (C2) | 4 | base M4: `run_for_torrent` replaced by `queue_session_thread` | `is_running()` true |
| G5 `rw19_set_location_on_session_thread_is_inline` | `tr_torrentSetLocation` on the session thread: state TR_LOC_DONE on return | 4 | base M5: the move closure queued | TR_LOC_MOVING |
| G5b `rw19_set_location_off_thread_stores_moving` | the TR_LOC_MOVING store on the caller's thread before the move is scheduled (torrent.rs:5386-5393; S4 moves it into `set_location_by_id`). The test thread queues a `run_in_session_thread` task that blocks on an mpsc channel (holds the session thread), sets a leaked `AtomicI32` to -1, calls `tr_torrentSetLocation(.., Some(state))`, reads the state, then releases the channel and waits for DONE | 4 | base M5b: the MOVING store removed (:5392). at S4 M5c: the same store removed from `set_location_by_id` | -1 read on return (instead of TR_LOC_MOVING) |
| G6 `rw19_verify_on_session_thread_is_inline` | `tr_torrentVerify` on the session thread: verify queued/checking on return | 6 | base M6: the verify closure queued | old activity |
| G7 `rw19_rpc_session_set_notifies_after_setters` | RPC `session-set {"blocklist-enabled": true}`: the TR_RPC_SESSION_CHANGED callback sees the new value; "success" | 6 | base M7: rpcNotify above the setter loop (rpcimpl.rs:2099-2109) | callback sees false |

Miri tests (moved here from S3, r2 sec. 7), also appended to rw18_regress.rs, pure Rust, no libevent:
- `rw19_miri_blocklists_emit_reads_through_raw`: `Blocklists` (empty folder) + a stub observer that reads the
  blocklists through a raw pointer; on the base it calls `set_enabled(&mut self)`, at S3 `set_enabled_quiet` then
  `emit_changed`.
- `rw19_miri_alt_load_mediator_reads_owner`: `tr_session_alt_speeds` with a stub mediator that reads `speed_limit`
  through a raw pointer to the owner; on the base `load(&mut self)` (the H4 pattern), at S3 the raw `load`.
Both pass under `cargo test`. `MIRI_ONLY=rw19_miri scripts/miri.sh rw18_regress` runs on the base (an expected Miri
error, recorded as evidence of the UB) and after S3 (rc 0 required). Their call lines are the S3 D-697 lines.

Not pinned, with reason: (a) peer manager teardown (S1): same statement (closeImplPart2 :6753), field unchanged;
full ASan + bug54_regress, c30_ses_regress. (b) S2 field removal: the announcer's mediator is built from the same
`this` at the same statement (:8324-8325); announcer_udp_test + GS tracker-smoke-utp. (c) RW-17b (S5): signature
only. (d) setSettings__2 step order: rw18 tests (unchanged). (e) add_incoming: rw15f test 2. (f) RPC bytes for S6:
tests::rw22_regress (65 goldens) + GRPC. (g) initImpl head/setSettings/utp order: no observable hook exists before
init returns (callbacks are registered on the returned session); S3 moves no statement out of order (one caller,
:4928) and the reviewer checks the diff; session_test/settings_test init cases and GS tracker-smoke-utp (utp accept
through the user data) cover it. (h) R1 getters (S2, S6): pure reads, pinned by session_test.rs:256, :267, :1066,
:1117 and blocklist_test.rs (8 sites). (i) H2 `addr_of_mut!` (S1): same addresses; peer_mgr/rw15 filters.

## 4. Stages
Order: 0 golden; 1-5 need no track B file (start now); 6 after B83 lands (sec. 6b). One stage = one commit. Each
stage runs the goldens that exist for it plus filters `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist
cache` before and after, its site mutations (sec. 3), and records its count-unsafe delta in its commit note.

### Stage 0: goldens
- `tests/rw18_regress.rs` (append G1a-G7 and the two Miri tests). Base mutation logs M1, M1b, M1d, M2, M2b, M2c,
  M3, M4, M5, M5b, M6, M7; Miri base log.
- Unsafe: Δp 0; Δt +10..+20 (raw C-API calls, fixture derefs and the two stub raw reads, about one block per test;
  exact count in the stage note).

### Stage 1: peer manager owner (17), session receivers (19), manager pointers (29)
- Design (r3, changed from r2's `PeerMgrBox`): the owner keeps its name, field and shape: `tr_session__peer_mgr_
  unique_ptr { pub ptr_: *mut tr_peerMgr }` at the same position (session.rs:3659-3661, :3684). Its Drop
  (:3663-3669) frees in its existing block: `//| delete manager;` `drop(Box::from_raw(self.ptr_))` (null test kept).
  `tr_peerMgrFree` (peer_mgr.rs:4017-4027) is removed: its only caller was that Drop (grep crates, tools). Every
  reader of `.peer_mgr_.ptr_` compiles unchanged: peer_mgr.rs:3966, torrent.rs:4197, session.rs:8388, :8409, :6753,
  :8296, :8330 and the nine test sites (peer_mgr_wishlist_test.rs:4160, rw15c_regress.rs:75, bug86_regress.rs:261,
  rw15f_regress.rs:24, :99, :168, :170, rw15e_regress.rs:83, :287, :382). Why: r2's `Option<PeerMgrBox>` changed
  those nine lines, one of them in B83's bug86_regress.rs; the gain (one owner, `Box::from_raw` exactly once, the C
  deleter gone) is the same.
  H2: in `tr_peerMgrNew` (peer_mgr.rs:4012) `std::ptr::addr_of_mut!((*session).torrents_)` and
  `addr_of_mut!((*session).blocklists_)` replace `(*session).torrents() as ..`/`.blocklist() as ..` in the existing
  block (no reference formed; `session` is the root `this`, session.rs:8330). The `timerMaker()` pointer of the same
  line is S5's. Comment at peer_mgr.rs:3709 ("freed only by Box::from_raw in tr_peerMgrFree") reworded to the Drop.
  `pub unsafe fn addIncoming(this: *mut tr_session, socket)` (:8386): body `(*(*this).peer_mgr_.ptr_).add_incoming`
  in the existing block. `pub unsafe fn addTorrent(this: *mut tr_session, tor)` (:8400): `(*this).torrents().add(tor)`
  joins the init_id block, `(*this).torrent_queue_.add(tor_id)` the tor_id block, the manager call stays in its
  block (three blocks, as today).
- Callers (existing blocks, 0): session.rs:4507 `tr_session::addIncoming(session, ..)`, tr_utp.rs:185 likewise,
  torrent.rs:4896 `tr_session::addTorrent(session, self as *mut Self)` (item 30 unchanged). Tests (D-697, `(*s)
  .addIncoming(x)` -> `tr_session::addIncoming(s, x)`, inside existing unsafe): rw15b_regress.rs:138,
  rw15c_regress.rs:201, rw15f_regress.rs:167, :169.
- Sound: one owner frees once; no `&mut tr_session` across add_incoming or AddTorrent; manager pointers keep the root's
  tag. There is no sound zero-unsafe form of addIncoming: `&self` would still conflict with the handshake path that
  links into `top_bandwidth_` (RW-15f-design.md:171-173).
- Unsafe: tr_peerMgrFree fn and block -2 (its `Box::from_raw` goes into the Drop's existing block, which stays: 0),
  addIncoming `unsafe fn` +1, addTorrent 0. **Δp -1, Δt 0.**

### Stage 2: drop `announcer_udp_mediator_` (11) and R1a getters (33)
- Files/lines: session.rs 3682, 8298, 8324-8325 (create with `Box::new(tr_session__AnnouncerUdpMediator::new(this)) as
  Box<dyn tr_announcer_udp__Mediator>`, served by the Box impl announcer_udp.rs:1749); S7 (review r3 A1), not S2:
  announcer_udp.rs 1754-1758 (the `&mut tr_session__AnnouncerUdpMediator` impl, dead after :8325 changes: grep finds no
  other user; no unsafe) and the doc text at :1744-1745 ("which the session also keeps in a field" goes). session.rs
  5900-5910, 6536-6544, 7158-7168
  (`pub fn tr_sessionIsIncompleteDirEnabled(session: &tr_session)`, `tr_sessionGetPaused(&tr_session)`,
  `tr_sessionIsUTPEnabled(&tr_session)`); torrent.rs:4871 (unchanged text compiles: it passes `&*session`); tests
  (D-697): session_test.rs:256, :267 (block moves into the argument), :1066, :1117 (`s` -> `&*s` inside the existing
  outer unsafe), test_fixtures.rs:855 (outer `unsafe` of the call becomes unused and is removed).
- Sound (R1, verified): each wraps an `&self` member that takes the session lock inside (`useIncompleteDir`
  :2185-2187, `shouldPauseAddedTorrents` :2814-2816, `allowsUTP` :7140-7142); the raw form already formed that same
  `&tr_session`. Not converted: `tr_sessionGetPeerPort` :5979 and `tr_sessionIsPexEnabled` :7082 (lock taken before
  the reference), daemon-called fns (sec. 5 table).
- Unsafe: 3 x (fn + block) = **Δp -6**, **Δt -1** (test_fixtures.rs:855). DEVIATIONS: session.581 note (field gone),
  announcer_udp.502 note (one impl left; S7, review r3 A1); new row "RW-17 raw getters back to `&tr_session`".

### Stage 3: setSettings/initImpl chain (8), set_blocklist_enabled session part (9), alt load (31)
- initImpl (r3, review r2 M3): no tail. `initImpl_head(&mut self, data: &tr_session__init_data) ->
  crate::shim::RecursiveRawGuard` holds today's :5208-:5242 (lock, asserts, SIGPIPE block, log queue, blocklists
  load, version log) and returns the guard (`session_lock()` owns an Arc clone and holds no borrow, :2026-2030). The
  caller at :4928, in its existing block, on the root `session` (= `session_p.get()`, the Box::into_raw pointer of
  :4908):
  `let lock = (*session).initImpl_head(&data); tr_session::setSettings(session, &data.settings, true);
  tr_utp_init(session); drop(lock);`
  The guard spans the three steps as today's single `lock` (:5208) spans initImpl. The utp user data
  (tr_utp.rs:360, read back at :221 and handed to `addIncoming` at :185) is now the root, not `self as *mut
  tr_session` from a protected `&mut self` (:5249). The `//|` lines of initImpl after `setSettings(settings, true);`
  (`tr_utp_init(this);`, cleanup comment, DEV session.501 note) move to the caller with the call.
- setSettings: `pub unsafe fn setSettings(this: *mut tr_session, settings: &tr_variant, force: bool)` (:5287-5305):
  setSettings__2(this, ..), then `tr_session_alt_speeds::load(addr_of_mut!((*this).alt_speeds_), ..)`, then
  `(*this).rpc_server_.as_deref_mut().unwrap()` per expression for load/start, all in the one existing block;
  rpc_server `start` -> `start_server` reads `(*self.session).event_base()` (rpc_server.rs:2313) with no session
  `&mut` live (no edit in rpc_server.rs). Other callers: :5684 tr_sessionSet closure `tr_session::setSettings(session,
  &*settings, false)` (existing block); tests rw18_regress.rs:95 (`tr_session::setSettings(sp.get(), ..)`, existing
  block).
- Blocklist: session.rs 2269-2286 adds `set_blocklist_enabled_quiet(&mut self)` = settings write +
  `Blocklists::set_enabled_quiet`; `set_blocklist_enabled(&mut self)` stays = quiet + emit for rpcimpl.rs:1792 and
  session_test.rs:382 until S6. Session callers become two statements in their existing blocks: :5508
  `(*this).set_blocklist_enabled_quiet(v); (*this).blocklists_.emit_changed();` (rw18 trace line :5509 stays after
  both), :7483 the same on `session`. blocklist.rs 1225-1236: `set_enabled` -> `set_enabled_quiet(&mut self)` +
  `emit_changed(&self)` (`//| changed_.emit();` goes with the emit; its only caller is session.rs:2283).
- Alt load: session_alt_speeds.rs 552-562 `pub(crate) unsafe fn load(this: *mut Self, settings)`: the body's three
  statements in the existing `set_active__2` block, `let this = self` gone; order `settings_ = settings`,
  `update_scheduler`, `set_active__2` unchanged (G2/M2c pins the first and last).
- Tests (D-697): rw18_regress.rs:95; the two Miri tests' call lines (sec. 3). session_test.rs:382 stays on the
  wrapper until S6.
- Sound: no `&mut tr_session` is live across setSettings__2 in init or tr_sessionSet; the stored utp pointer keeps the
  root's tag (C3); the blocklist emit runs with only `&Blocklists` live (observer reads `&*blocklists_` and the
  separate `torrents_` field); load's forced `set_active__2` runs with no protected `&mut tr_session_alt_speeds`. Not
  fixed here (item 32, LEFT): load's own `(*this).update_scheduler()` still forms `&mut self` across check_scheduler
  -> set_active -> the same mediator when the scheduler is on and a change is due (session_alt_speeds.rs:555,
  :605-640).
- Unsafe: setSettings `unsafe fn` +1, load `unsafe fn` +1; initImpl's utp block (:5249) is gone and its call joins
  the caller's existing block (a merge: booked 0, D-685); all other changed lines in existing blocks (0). **Δp +2,
  Δt 0..+1** (the raw `load` call of the Miri test, if not already in a block).

### Stage 4: tr_torrentStop (21, stop_ptr of 20), tr_torrentSetLocation (22 C-API part), tr_ioWrite call (28)
- Stop: torrent.rs 4569-4614: new `pub(crate) fn stop_by_id(session: *mut tr_session, id)` = today's
  `run_for_torrent(session, id, |tor| unsafe { stop_now(tor) })` (moved block); `pub(crate) fn stop_mut(&mut self)` =
  today's `tr_torrentStop(&mut)` body (lock block, fields, `stop_by_id`) for the `&mut` callers; `pub unsafe fn
  tr_torrentStop(tor: *mut tr_torrent)` = today's stop_ptr body (`tr_isTorrent_ptr`, lock block, field block) ending
  in `stop_by_id`; stop_ptr removed, its caller :1914 calls `tr_torrentStop(this)` (existing block); :5301 ->
  `self.stop_mut()`, inout.rs:545 -> `tor.stop_mut()` (items 24/28 LEFT: no new unsafe).
- SetLocation (r3, review r2 M2), bodies stated:
  `pub(crate) fn set_location_by_id(session: *mut tr_session, id: tr_torrent_id_t, location: &[u8],
  move_from_old_path: bool, setme_state: tr_torrent__LocationState)`: FIRST the `TR_LOC_MOVING` store with its `//|`
  lines (today :5386-5393, AtomicI32 SeqCst, DEV torrent.592), on the caller's thread; THEN today's
  `run_for_torrent_with` block (:5397-5411, moved, 0) with the ERROR store in its gone-branch.
  `set_location(&mut self, ..)` (kept until S6) = `set_location_by_id(self.session, self.id(), ..)`.
  `pub unsafe fn tr_torrentSetLocation(tor: *mut tr_torrent, location: Option<&CStr>, move_from_old_path,
  setme_state)` keeps today's order (:5418-5426): `tr_return_if_fail!(tr_isTorrent(tor))` (null and null-session
  test first; torrents_test.rs:143 passes a torrent with a null session), `tr_return_if_fail!(location.is_some())`,
  `tr_return_if_fail!(!location.is_empty())`, then one block reads `((*tor).session, (*tor).id())`, then
  `set_location_by_id`. Log text (review r2 L2): a block-local `fn tr_isTorrent(tor: *const tr_torrent) -> bool {
  tr_isTorrent_ptr(tor) }` shadows the `&tr_torrent` form inside the fn, so `stringify!` still logs
  `tr_isTorrent(tor)` (torrent.rs:3228) and torrents_test.rs:143 counts the same line; no DEVIATIONS text change.
- Tests (D-697): rw15e_regress.rs:252, :327, rw27_regress.rs:408, c37_regress.rs:205 (`tr_torrentStop(torr_mut(p))`
  -> `unsafe { tr_torrentStop(p) }`), move_test.rs:363, torrents_test.rs:143 (`&mut orphan` -> `&mut orphan as *mut
  _` inside a block), rw18_regress.rs G4, G5, G5b call lines (review r2 L4). Site mutation M5c (sec. 3).
- Sound: no `&mut tr_torrent` parameter is live across the inline `stop_now`/move when the C-API is called with a raw
  pointer (C2); MOVING is stored before scheduling, as today (G5b). `&mut self` callers keep today's form.
- Unsafe (review r2 L1, adopted): Stop today 6 (tr_torrentStop 2 + stop_ptr 4); after 5; the lost keyword is the
  second closure block calling `stop_now` (:4590, :4610), now one block in `stop_by_id` reached from both callers: a
  move into a helper, booked 0. SetLocation fn +1, block +1 = +2. Callers :1914, :5301, inout.rs:545: 0. **Δp +2.
  Δt +0..+9** (6 named test sites + 3 golden sites, each one block if not already inside `unsafe`).

### Stage 5: RW-17b `timerMaker(&self)` (6)
- Files: timer.rs 149-158 (`TimerMaker::create(&self)`, `create__2(&self)`, `create__3(&self)`), timer_ev.rs 62-66,
  466 (EvTimerMaker), session.rs 1894 (`tr_session::timerMaker(&self) -> &dyn TimerMaker`, `as_deref()`), 391, 431,
  490, 537, 712, 748, 823, 847 (mediator `timerMaker`), handshake.rs 54 (trait) + 224, tr_lpd.rs 108 (trait),
  ip_cache.rs 90, port_forwarding.rs 63, 654 (MockMaker), 676, tr_dht.rs 259, peer_mgr.rs 1489, 1492, 1533, 1565,
  1586, 3650, 4012 (`NonNull<dyn TimerMaker>`/`*mut dyn` storage -> `*const dyn`/`NonNull` from `&dyn`); tests:
  dht_test.rs 756, 832, 899, handshake_test.rs 164, 246, 1272, 1284, ip_cache_test.rs 63, 150, 165, 274, 393, 447,
  554, 639, lpd_test.rs 125, 195; tools/difftest/src/lib_dht.rs 106, 149, tools/difftest/src/bin/difftest_peer/
  session_modes.rs (570-572, its timer_maker impl). Source-compatible, not edited: announcer.rs:621, rpc_server.rs:2207
  (B83L: :2092), peer_io.rs:911, peer_msgs.rs:2644, tr_utp.rs:383, webseed.rs:357 (method calls `timerMaker().create
  ..()`), watchdir_*.rs and crates/daemon/src/daemon.rs:825 (`&mut dyn TimerMaker` params still accept the maker).
  Re-check with `cargo check` and grep at code time; if `cargo check` forces an edit in announcer.rs or rpc_server.rs
  (B83 files), S5 waits for B83 (sec. 6b).
- Sound: removes the transient `&mut tr_session`/`&mut` maker formed by every mediator call and the H2 maker pointer
  class. Precondition (checked by review r2 M5 on the mocks; re-checked first at code time): EvTimerMaker::create and
  the mocks mutate no maker state; if one does, the stage stops and item 6 is LEFT to RW-31b.
- Unsafe: `as_mut` -> `as_ref` in existing blocks. **Δp 0, Δt 0.**

### Stage 6 (after B83 lands; rpcimpl.rs): sess_set! (5), blocklist row (9), set_location (22), Verify (23), R1b (34)
- rpcimpl.rs (base lines; re-locate by name on the post-B83 file, which shifts them by about +50): `sess_set!`
  303-322 takes the raw `tgt` as is (`$f($tgt, ..)` in its one `@call` block); `sess_get!` 325-339 removed (dead
  after R1b); `SessionSetter` and the `session_rows!` setter type 1700-1722 -> `Fn(*mut tr_session, &tr_variant)`;
  safe rows use `session_mut(tgt)` per expression (`SessionSetter` has no user outside rpcimpl.rs, grep); 11 sess_set!
  rows 1739-2045; blocklist row 1790-1794 -> `session_mut(tgt).set_blocklist_enabled_quiet(val);
  session_ref(tgt).blocklists_.emit_changed();`; 1796 `tr_blocklistGetRuleCount(session_ref(src))`; sessionSet
  2096-2111 `setter(session, val)`; torrentVerify (base :492) and torrentSetLocation (base :1204): on top of B83's
  loop (`for id in getTorrentIds(..) { let Some(tor) = find_live_torrent(session, id) else { continue }; ..`) the
  calls become `verify_by_id(session, id)` and `set_location_by_id(session, id, location, move_flag, None)` (B83's
  skip and the rpcNotify on `tor` unchanged). tools/rpcdiff/gen_corpus.py:160 parses `session_accessors()` text: the
  row syntax stays; check the corpus is unchanged.
- session.rs 7448-7456 (`tr_blocklistGetRuleCount(session: &tr_session)`), 2279 (wrapper `set_blocklist_enabled`
  removed); torrent.rs 6068-6100: `pub(crate) fn verify_by_id(session: *mut tr_session, id)` holds today's two
  blocks (moved) and looks the torrent up by id under the session lock (no `SessionPtr::new(tor)` from a `&mut`; same
  check: gone or deleting -> return); `pub unsafe fn tr_torrentVerify(tor: *mut tr_torrent)` =
  `tr_return_if_fail!(tr_isTorrent(tor))` with the same block-local shadow as S4 (torrents_test.rs:248 counts the same
  log line, review r2 L2), one block for session/id, `verify_by_id`; internal callers 4801, 5327, 6610, 7433 ->
  `verify_by_id(self.session, self.id())` (no new block); 5385 `set_location(&mut self)` removed, 6659 ->
  `set_location_by_id(self.session, self.id(), ..)`.
- Tests (D-697): session_test.rs:382 (two statements, existing block), blocklist_test.rs:88, :104, :179, :189, :199,
  :209, :219, :238 (`unsafe { f(p) }` -> `f(unsafe { &*p })`), rw27_regress.rs:490, :570, tb17_regress.rs:148,
  test_fixtures.rs:1006 (`tr_torrentVerify(torr_mut(p))` -> `unsafe { tr_torrentVerify(p) }`), torrents_test.rs:248,
  rw18_regress.rs G6 call line (review r2 L4). Site mutation M1g (sec. 3).
- Sound: no `&mut tr_session` setter parameter is live across a raw re-entrant setter; the blocklist emit runs with
  only `&Blocklists`; no `&mut tr_torrent` parameter across the inline verify closure.
- Unsafe: R1b fn + block -2, sess_get! -1; Verify fn +1, block +1; callers 0 (by-id); rpcimpl rows 0. **Δp -1, Δt
  +0..+6.**

### Budget per stage (production / tests)
| stage | Δp | Δt | production after |
|---|---|---|---|
| 0 | 0 | +10..+20 | 1238 |
| 1 | -1 | 0 | 1237 |
| 2 | -6 | -1 | 1231 |
| 3 | +2 | 0..+1 | 1233 |
| 4 | +2 | +0..+9 | 1235 |
| 5 | 0 | 0 | 1235 |
| 6 | -1 | +0..+6 | 1234 |
| 7 | 0 | 0 | 1234 |
| total | **-4 (range -4..-3)** | **+9..+35** | **1234** |
The range covers one unforeseen caller block (+1). Each stage records its measured delta in its commit note; a stage
whose measured Δp exceeds its row by more than +1 stops for the COORD.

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
- 14: getTorrents pointers re-resolved after callbacks (BUG-86b form; B83's `getTorrentIds`/`find_live_torrent`).
  Proposed: close as accepted (R1).
- 32 (ranked first of the rests, review r2 L5): the most reachable real UB rest (on_now_timer :4961 ->
  check_scheduler at every schedule flip). Cheaper option for RW-19b to cost first: `check_scheduler`/
  `update_scheduler` return the decision (`scheduler_change` is already pure, session_alt_speeds.rs:648-655) and the
  raw callers apply it with `set_active__2` on the field place, instead of seven new `unsafe fn` receivers (about
  +6..+8). Home RW-19b (proposed, R2).
- 15, 24, 26, 27, 28 (real UB rests: a protected `&mut` across synchronous re-entry): each needs a per-path trace
  and a raw-receiver chain (cache API, tr_ioWrite on a raw torrent, peer_msgs session access, the `&mut self` torrent
  callers) whose unsafe cost is not yet known. Doing them now would break the net-down budget. Home: RW-19b
  (proposed, R2).
- 16, 18 (real UB rests in peer_mgr: `rechokeSoon` `&mut tr_peerMgr` in the started_ emit :4808, `detach_swarm` in
  doomed_ :2847; pump path): replacing the back-pointers moves unsafe (D-685) and needs the swarm by context. Home
  RW-19b (proposed, R2).
- 30 (H3): `init` must hand the Box root to `addTorrent` (init as a raw receiver across the BUG-86 completeness
  callback, DEV torrent.590): RW-27 territory. Home RW-27 (proposed Add, R4).
- 25: RW-27 (D-19037).

## 6. Full file list (paste form for target/sched/inflight-A.txt; re-check with `cargo check` at code time)
Paths under crates/libtransmission/src/ unless noted. Line lists per file are in sec. 4.
```
A88-RW19 S0: tests/rw18_regress.rs (rw19_* goldens + 2 Miri tests appended; additions only)
A88-RW19 S1: session.rs peer_mgr.rs torrent.rs tr_utp.rs tests/rw15b_regress.rs tests/rw15c_regress.rs tests/rw15f_regress.rs
A88-RW19 S2: session.rs tests/session_test.rs tests/test_fixtures.rs
A88-RW19 S7 (review r3 A1; after track B released announcer_udp*.rs): announcer_udp.rs session.rs
A88-RW19 S3: session.rs session_alt_speeds.rs blocklist.rs tests/rw18_regress.rs
A88-RW19 S4: torrent.rs inout.rs tests/rw15e_regress.rs tests/rw27_regress.rs tests/c37_regress.rs tests/move_test.rs tests/torrents_test.rs tests/rw18_regress.rs
A88-RW19 S5: timer.rs timer_ev.rs session.rs handshake.rs tr_lpd.rs ip_cache.rs port_forwarding.rs tr_dht.rs peer_mgr.rs tests/dht_test.rs tests/handshake_test.rs tests/ip_cache_test.rs tests/lpd_test.rs tools/difftest/src/lib_dht.rs tools/difftest/src/bin/difftest_peer/session_modes.rs
A88-RW19 S6 (after B83 lands): rpcimpl.rs session.rs torrent.rs tests/session_test.rs tests/blocklist_test.rs tests/rw27_regress.rs tests/tb17_regress.rs tests/test_fixtures.rs tests/torrents_test.rs tests/rw18_regress.rs; tools/rpcdiff corpus check only (no edit)
A88-RW19 NOT: rpc_server.rs api_compat.rs announcer.rs transmission.rs tests/mod.rs tests/bug86_regress.rs tests/rpc_test.rs tests/announcer_test.rs tests/rw20b_regress.rs tests/peer_mgr_wishlist_test.rs crates/daemon/*
A88-RW19 records: DEVIATIONS.md DECISIONS.md LEDGER.csv docs/audit/PLAN-units-rewrites.md(RW-19) docs/audit/batches/A88/* ci-logs/*A88*
```
- Union S0-S5 (held from the code start): session.rs peer_mgr.rs torrent.rs tr_utp.rs
  session_alt_speeds.rs blocklist.rs inout.rs timer.rs timer_ev.rs handshake.rs tr_lpd.rs ip_cache.rs
  port_forwarding.rs tr_dht.rs, tests/ rw18_regress rw15b_regress rw15c_regress rw15f_regress rw15e_regress
  rw27_regress c37_regress move_test torrents_test session_test test_fixtures dht_test handshake_test ip_cache_test
  lpd_test, tools/difftest/src/lib_dht.rs tools/difftest/src/bin/difftest_peer/session_modes.rs. S6 adds rpcimpl.rs,
  tests/blocklist_test.rs, tests/tb17_regress.rs; S7 adds announcer_udp.rs (review r3 A1).
- Records (L2), each on its stage commit: DEVIATIONS.md rows: session.581 note (S2), announcer_udp.502 note (S7, review r3 A1); RW-17
  getters back to `&tr_session` (S2, S6); peer manager owner frees in Drop, tr_peerMgrFree gone, raw
  `addIncoming`/`addTorrent` (S1); `Blocklists::set_enabled` split and the emit moved to the callers (S3);
  `setSettings` and `tr_session_alt_speeds::load` raw receivers, initImpl head + caller-side `tr_utp_init` on the root
  (S3); public `tr_torrentStop`/`tr_torrentSetLocation`/`tr_torrentVerify` from safe `&mut` to `unsafe fn(*mut)`
  (re-exported at transmission.rs:1222, :1307, :2187, text unchanged), stop_ptr gone (torrent.557) (S4, S6); rpcimpl
  setter type (rpcimpl.450) (S6).

## 6b. Track B overlap (cell B83, not yet on `port`)
B83's files (target/sched/inflight-B.txt) checked against its landing branch `B83L` (merge base b04c6882 = our base):
`git diff port...B83L` touches rpcimpl.rs, rpc_server.rs, api_compat.rs, announcer.rs (base :2105, :2125-2126,
:3776-3782, :4111, :4120), transmission.rs (:1929-1933, :1961-1965), tests/announcer_test.rs, tests/rw20b_regress.rs
(:199, :205), tests/bug86_regress.rs (:10, :16, +315 after :400), tests/rpc_test.rs, tests/mod.rs (+4 after :414)
and four new test files (rs06_rpcimpl_golden, rs06_server_api_compat, rs07b_sitename_golden,
rs07b_trackerstats_golden). None of those B83 test files calls an API that RW-19 changes (grep on B83L for
addIncoming, `peer_mgr_.`, tr_torrentStop/SetLocation/Verify, set_blocklist_enabled, tr_blocklistGetRuleCount, the
three R1a getters, setSettings, timerMaker: only bug86_regress.rs:263 `.peer_mgr_.ptr_`, which S1 keeps compiling,
and the source-compatible announcer.rs:621 / rpc_server.rs:2092 `timerMaker().create..()` calls).

| stage | B83 files touched | lines vs B83 | when |
|---|---|---|---|
| S0 | none (goldens appended to rw18_regress.rs; no tests/mod.rs line) | - | now |
| S1 | none (r3 keeps `.peer_mgr_.ptr_`, so bug86_regress.rs:261 is not edited) | - | now |
| S2 | none (announcer_udp.rs left to S7, review r3 A1) | - | now |
| S3 | none (rpc_server.rs only called, not edited; rpcimpl.rs:1792 keeps the wrapper until S6) | - | now |
| S4 | none (rpcimpl.rs:1204 calls `set_location`, kept until S6; transmission.rs:1307 re-export text unchanged) | - | now |
| S5 | none expected (announcer.rs:621, rpc_server.rs:2207 source-compatible); if `cargo check` forces an edit there, S5 waits | (:621 and :2207 are disjoint from B83's lines, but the files are held) | now, else after B83 |
| S7 | none (after track B released announcer_udp*.rs) | - | after track B released announcer_udp*.rs |
| S6 | rpcimpl.rs | overlapping: base :492 (torrentVerify) is next to B83's changed :491 loop head, base :1204 (torrentSetLocation) next to B83's :1203; both B83 hunks rewrite the loop the S6 calls sit in. Disjoint: 303-339, 1700-2111 (nearest B83 hunks :1683 and :2125) | **after B83 lands** |

Stages 0-5 therefore start now; S6 starts after B83 is on `port` (B83L is gated, c0849c41) and is written against the
post-B83 rpcimpl.rs. RW-19 rebases onto `port` before S6 (D-642: B83 is another track's code, so G0 re-runs).

## 7. UNS-03 overlap, gates, blockers
- UNS-03 wide list vs RW-19: peer_mgr.rs (S1, S5) and rpcimpl.rs (S6). No overlap with shim/iter.rs, shim/fmt.rs,
  net, web_utils, webseed, announcer_http, show.rs, remote.rs, utils.rs. New files (inout.rs, session_alt_speeds.rs,
  tr_lpd.rs, announcer_udp.rs, tests/lpd_test.rs, tests/blocklist_test.rs, tests/session_test.rs,
  tests/test_fixtures.rs, tests/rw18_regress.rs) are not on the UNS-03 list as known here; re-check against the
  UNS-03 in-flight file (B86) at code time. If both run at once, UNS-03 takes peer_mgr.rs after S5 commits (or
  RW-19 S1/S5 first); rpcimpl.rs is sequenced with S6.
- Gates (RULEBOOK-OPS "Gates": workers run only their unit tests, the COORD runs the batch gates): per stage the
  filters of sec. 4, the goldens and the site mutations; batch: G0, full `scripts/asan.sh test` (rc 0), GS (S1
  peers, S2/S3/S6 tracker-smoke-utp, S5 timers), GPe (S1 peer_mgr, S5 handshake), GRPC (S3, S6), docker-ci +
  amd64-tests at batch end.
- Miri: the two tests of sec. 3, base run (S0) and after S3. Everything else needs a libevent session (FFI; Miri
  cannot run it): full ASan and the goldens are the evidence.
- B2 (track files): S6 needs rpcimpl.rs after B83 lands (sec. 6b). timer_ev.rs, handshake.rs and tools/difftest
  are held by no track now (C84 landed; C87 holds crates/daemon only). No stage edits crates/daemon/*.
- Golden mutations: base M1, M1b, M1d, M2, M2b, M2c, M3, M4, M5, M5b, M6, M7 before stage 1 (stage 0 evidence);
  site mutations M1c, M1e, M1f at S3, M5c at S4, M1g at S6; each with its log.

## 8. Rulings asked (proposals for the OWNER; the COORD forwards; nothing blocks on them)
- R1 close as accepted, as recorded: items 2, 13, 20 (D-19032), 7 (D-8131), 10 (D-19011), 14 (BUG-86b form). The
  entry's "notifications queued" design is a behaviour change; retire it as RW-18's `Vec<Deferred>` was (D-8130).
- R2 new unit RW-19b "protected `&mut` across synchronous re-entry, rests", PLAN Add text: "RW-19b (from A88 RW-19
  design r3): first item 32 (alt-speed `&mut self` method set; most reachable: on_now_timer -> check_scheduler at
  every schedule flip; cost first the option where `check_scheduler`/`update_scheduler` return the decision, as the
  pure `scheduler_change` already does, and the raw callers apply it with `set_active__2` on the field place, before
  seven new `unsafe fn` receivers); then items 15 (set_metainfo via peer_msgs.rs:2392), 16 (`tr_swarm.tor`, pump
  path), 18 (`rechokeSoon` :4808, `detach_swarm` :2847), 24 (`&mut self` Stop/Verify/set_location/recheck callers),
  26 (peer_msgs session `&mut` :2642/:3952/:4207/:4762), 27 (Cache write_block_in/write_contiguous across
  tr_ioWrite), 28 (tr_ioWrite `&mut tr_torrent` across inline stop) and the item-4 setters; each with a per-path
  trace and an unsafe budget before code. High · full suite, ASan, GS, GPe, GRPC, Miri where session-less."
- R3 re-home items 1, 3, 12 to RW-31f, Add text: "Adds (A88 RW-19 r3): per-call session context for mediators (item
  1), the cross-thread run/queue/lock raw forms (item 3) and the announcer's stored `*mut tr_session` (item 12, from
  D-19027) need the driver to own the session." Until ruled, they stay on RW-19's record.
- R4 item 30 (torrent table pointer from `init_dirs_(&mut self)`) to RW-27, Add text: "`init` hands the Box root to
  `tr_session::addTorrent` (raw receiver across the BUG-86 completeness callback)".

## 9. r2 changes (kept for the record)
| finding | r2 change |
|---|---|
| B1 budget | Agreed (verified: tr_torrentStop callers torrent.rs:5301, inout.rs:545; Verify callers 4801/5327/6610/7433 and rpcimpl.rs:492 are in safe bodies). R1 adopted (S2: 3 getters, S6: GetRuleCount + sess_get!); R2 adopted (stop_by_id/stop_mut, verify_by_id, set_location_by_id; callers gain no unsafe); no merges; per-stage table. |
| H1 | Agreed. Items 26, 27, 28; inout.rs in S4 (call adapted, 0 unsafe); UB rests LEFT to RW-19b (R2). |
| H2 | Agreed. Item 29, S1 `addr_of_mut!`, 0 unsafe; the timerMaker pointer of the same line goes to S5. |
| H3 | Agreed (torrent.rs:4896, :5113, :5240). C3 rewritten; item 30 LEFT to RW-27 (R4). |
| H4 | Agreed on the chain; the full fix is 8 methods (item 32, LEFT, R2); `load` raw (item 31, S3). |
| M1-M7, L1-L4 | Agreed; see r2 c4730990 sec. 9. |

## 10. r3 changes (review r2, 1840380a)
| finding | r3 change | evidence (base b04c6882 unless named) |
|---|---|---|
| M1 | Agreed. G1 split into G1a (entry `tr_blocklistSetEnabled`, :7483), G1b (`tr_sessionSet` -> setSettings__2 :5508) and G1c (RPC `session-set` -> rpcimpl.rs:1792), one observer fixture, exactly one record expected. Base kill M1d (emit removed in `Blocklists::set_enabled`); site kills M1c/M1e/M1f at S3 and M1g at S6, each leaving only its own variant unrun | emit sites: session.rs:2283 (wrapper) reached from :5508, :7483, rpcimpl.rs:1792 (grep `set_blocklist_enabled`, plus session_test.rs:382); `set_blocklist_enabled` runs on every setSettings__2 (:5506-5508) |
| M2 | Agreed. S4 states both bodies: `set_location_by_id` does the MOVING store first, then today's block; raw `tr_torrentSetLocation` keeps tr_isTorrent, location present, location non-empty, then the session/id read. G5b added (off-thread call while the session thread is held; mutation M5b on base, M5c at S4; kill: the -1 sentinel) | torrent.rs:5386-5393 store, :5397-5411 block, :5418-5426 checks; `tr_torrent__LocationState = Option<&'static AtomicI32>` (:2953) |
| M3 | Agreed, review's form: no `initImpl_tail`. `initImpl_head` returns only the guard; the caller at :4928 runs `setSettings(session, &data.settings, true)` and `tr_utp_init(session)` on the root inside its existing block, then drops the guard. The utp block at :5249 merges into the caller's block: booked 0. S3 stays +2 | :5245-5249 are the only statements after the head (setSettings, utp); `session` at :4928 is `session_p.get()` of the Box::into_raw pointer :4908; user data stored tr_utp.rs:360, read :221, used :185 |
| L1 | Adopted: S4 Stop dedupe booked as a move (0); S4 = +2; total -4 (1238 -> 1234), range -4..-3; production-after column in the budget table | torrent.rs:4590, :4610 closure blocks |
| L2 | Adopted: raw SetLocation (S4) and Verify (S6) keep `tr_return_if_fail!(tr_isTorrent(tor))` via a block-local `fn tr_isTorrent(*const tr_torrent)` shadow over `tr_isTorrent_ptr`; the logged text is unchanged, no DEVIATIONS text change | torrent.rs:3049 (`tr_isTorrent_ptr`, safe fn), :3224-3228 (`stringify!`), :5418, :6070 |
| L3 | Adopted: observer registered after the load, exactly one record expected; G2 records `is_active`, mutation M2c (`settings_ = settings` below `set_active__2`) | blocklist.rs:1250, :1369; session_alt_speeds.rs:553-561 |
| L4 | Adopted: the golden file is in S4 and S6 lists and line lists (now rw18_regress.rs, see "other") | sec. 4 S4/S6, sec. 6 |
| L5 | Adopted: item 32 ranked first in sec. 5 and in R2's Add text, with the decision-returning option named for costing | session_alt_speeds.rs:648-655 |
| unsafe rebook | Production per stage 0/-1/-6/+2/+2/0/-1 = -4, 1238 -> 1234, range -4..-3; tests +9..+35 (G1b, G1c, G5b and the Miri tests added to S0) | sec. 4 table |
| other: track B (COORD brief b) | sec. 6b added. Goldens appended to tests/rw18_regress.rs instead of a new file, so no stage before S6 touches tests/mod.rs (B83 +4 after :414). S1 keeps the owner struct and its `ptr_` field (Drop frees, tr_peerMgrFree removed) instead of r2's `Option<PeerMgrBox>`: same -2, and bug86_regress.rs:261 plus eight other test lines stay unedited. announcer_udp.rs dead impl moved from S6 to S2 (no track holds the file; review r3 A1: moved on to S7). S6 alone waits for B83 (rpcimpl.rs :492/:1204 sit in loops B83 rewrites) | `git diff port...B83L` hunks; inflight-A/B/C.txt; grep `.peer_mgr_.ptr_` (peer_mgr.rs:3966, torrent.rs:4197, session.rs:8388, :8409, 9 test lines) |
| other: Miri | The two Miri tests are written in S0 against the base API (base Miri run recorded), their call lines change in S3 | scripts/miri.sh takes a module name and MIRI_ONLY |
| other: file list (COORD brief c) | sec. 6 rewritten in paste form, every file per stage with tests, plus the union held from code start and a NOT line | sec. 6 |
