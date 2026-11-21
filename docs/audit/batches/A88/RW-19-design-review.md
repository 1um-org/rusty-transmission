# RW-19 design review r1 (A88, worker 88-R1 opus; no code, no build)

Reviewed: `RW-19-design.md` at 3b474c72 (branch A88-RW19 = `port` b04c6882). Lines are of that base,
`crates/libtransmission/src/` unless named. Checked against the code, the RW-19 entry with all Adds
(PLAN-units-rewrites.md:172-181), the RW-18 status (:170), the RW-27 A85/A86 lines (:157-158), D-19037 D-19032 D-19027
D-19020 D-19013 D-19011 D-19008 D-6930/D-6931 D-685 D-690 D-697, handover/coord-82/83/86.md and
docs/audit/batches/A86/UNS-09b-fixer-note.md, docs/audit/batches/A63/RW-17-fixer-note.md.
Unsafe base re-counted with scripts/count-unsafe.sh on the worktree: session.rs 273, peer_mgr.rs 181, rpcimpl.rs 31,
announcer.rs 68, announcer_udp.rs 13, session_alt_speeds.rs 7 (equal to the note).

## Verdict: FIX

1 BLOCKER, 4 HIGH, 7 MEDIUM, 4 LOW. The staging idea, the stage order (rpcimpl/announcer_udp last, nothing in
crates/daemon) and the "no behaviour change" claim hold. The budget is wrong in sign (as written the plan adds about +7
production sites, not 0), and production CAN go down soundly now (sec. B1: about -9 real removals, net about -7..-9).
Three re-entry chains in scope are missing, and constraint C3 rests on a false premise.

## BLOCKER

### B1. Unsafe budget misstated; the plan as written goes UP about +7; a sound net decrease is available
Evidence (counts are of `unsafe` keywords, as count-unsafe.sh counts them):
- S4 makes `tr_torrentStop` an `unsafe fn` but leaves out its two safe-context callers: torrent.rs:5301
  (`tr_torrentStop(self)` in a safe `&mut self` method) and inout.rs:545 (`tr_ioWrite`, safe fn). Each needs a new
  block: +2. S4 is then Stop -2, callers +2, SetLocation +2 = **+2**, not 0.
- S6 makes `tr_torrentVerify` an `unsafe fn`. Its callers torrent.rs:4801, :5327, :6610, :7433 are all in safe
  `&mut self` bodies (no enclosing block), and rpcimpl.rs:492 is in a safe handler: +5 new blocks, plus fn +1 and
  block +1 = **+7**, not "+2 (range +2..+3)".
- Corrected total of the note's own plan: S1 -3, S3 +1, S4 +2, S6 +7 = **about +7** (range +6..+8; +1 more if the
  H4 fix uses a raw receiver in session_alt_speeds.rs).
- Of S1's -3, -2 are block merges in `addTorrent` (four sites to two under one receiver). Book merges apart from removals,
  as RW-15f did (A86 RW-15f-design.md sec. 4 item 2, review L2, D-685). Real S1 removals: owner Drop and tr_peerMgrFree
  (3 sites) become one PeerMgrBox Drop (-2), and the new `addIncoming` unsafe fn adds +1. Real S1 = -1.

Sound reductions available now (in scope: RW-19 item 4 = the 34 raw RW-17 fns, item 5 = sess_get!):
- R1 (real removals, -9 production, Δt about 0). Four of the 34 raw C-API getters gain nothing from the raw
  receiver. Each wraps a member that already takes `&self` *before* it takes the lock, so the `&tr_session` exists in
  both forms. The RW-17 fixer note's reason ("they take the session lock inside", A63 RW-17-fixer-note.md:24) is the
  callee's lock, not a lock taken before the reference:
  - `tr_sessionIsIncompleteDirEnabled` session.rs:5905 -> `(*session).useIncompleteDir()` (&self, lock inside :2185-2187); fn+block = -2.
  - `tr_sessionGetPaused` session.rs:6540 -> `shouldPauseAddedTorrents(&self)` (:2814-2816); no caller in the workspace; -2.
  - `tr_sessionIsUTPEnabled` session.rs:7162 -> `allowsUTP(&self)` (:7140-7142); its siblings `tr_sessionIsDHTEnabled(&tr_session)`
    (:7099) and IsLPDEnabled already take `&tr_session` in the same test lines (session_test.rs:1065-1067); -2.
  - `tr_blocklistGetRuleCount` session.rs:7452 -> `blocklists_.num_rules()` (&self; RefCell/Cell inside); -2. Its only
    production caller is rpcimpl.rs:1796, which already has `src: &tr_session`. That makes `sess_get!` (rpcimpl.rs:325-339,
    the one `@call` unsafe) dead: -1.
  None of them has a caller in crates/daemon, crates/utils, tools, rpc_server.rs or api_compat.rs (grep). Callers:
  torrent.rs:4871 already passes `&*session` inside its block (0); tests session_test.rs:256, :267, :1066, :1117,
  test_fixtures.rs:855 (an outer `unsafe` becomes unused: Δt -1) and blocklist_test.rs:88-238 (8 sites, the block moves into
  the argument, 0) go on the D-697 list. The two getters that take the lock *before* forming the reference stay raw
  (`tr_sessionGetPeerPort` :5979, `tr_sessionIsPexEnabled` :7082), and so do the daemon-called ones
  (`tr_sessionGetConfigDir` :5814, `tr_sessionConfigDirIsContended` :5830; crates/daemon/src/daemon.rs).
- R2 (avoids the +5/+2 caller additions, the set_location pattern of S4 applied to Stop and Verify). Add crate-private
  by-id helpers like `set_location_by_id`: `verify_by_id(session, id)`, which holds today's closure block, and
  `stop_by_id(session, id)`, which holds the `run_for_torrent` block, with the torrent field steps in a safe
  `&mut self` helper. The raw `tr_torrentVerify`/`tr_torrentStop` become fn + one block + the call. The internal
  `&mut self` callers (item 24, LEFT anyway) and rpcimpl.rs:492 call the helpers with no new block. These are safe fns
  that take the raw session, exactly as `run_for_torrent(_with)` (torrent.rs:4356) already does.
  Effect: S4 about -1 and S6 about +2 instead of +2 and +7.
- Not acceptable as a reduction: leaving out inner blocks in new `unsafe fn` bodies. lib.rs:26 allows
  `unsafe_op_in_unsafe_fn`, and D-1906 is a precedent for no inner block, but that only hides operations (D-685
  spirit). If it is used, book it apart.

Achievable net production delta: note plan +7; with R2 about 0; with R1 about -2; **with R1+R2 about -9 (range -10..-7)**.
The note's B1 ("not below 0") does not stand.
Required change: correct the per-stage Δp (S4, S6, the S1 merge booking), add R1 as a stage (it touches session.rs, tests,
and rpcimpl.rs:1796 plus sess_get! in the last stage), adopt R2 or justify why not, and restate the budget and B1.

## HIGH

### H1. Missing re-entry chain: peer_msgs session `&mut` -> cache -> tr_ioWrite `&mut tr_torrent` -> inline tr_torrentStop
- peer_msgs.rs:4207-4213 forms `&mut tr_session` and calls `cache.write_block_in(&session.torrents_, ..)` (cache.rs:271,
  `&mut self` plus a protected `&tr_torrents`). That reaches cache.rs:61 `&mut *tor`, then :111/:201 `tr_ioWrite(tor, ..)`
  (inout.rs:531, `tor: &mut tr_torrent`), then inout.rs:545 `tr_torrentStop(tor)`. On the session thread this runs
  `stop_now` inline (tests/cache_session_thread_test.rs:4-9: "run() executes stop_now inline (re-entrantly, inside
  tr_ioWrite)... as in production"). stop_now forms `&mut *this` (torrent.rs:4450) under tr_ioWrite's protected
  `&mut tr_torrent`, and `(*(*this).session).verify_remove`/`close_torrent_files` form `&mut tr_session` over the
  protected `&tr_torrents`. These are three nested protected borrows across one synchronous re-entry.
- The same "session `&mut`" rest (peer_msgs.rs:2642 `maybe_add_dht_node`, :3952, :4207, :4762 cache
  write/read) was homed to RW-19 by A86 (UNS-09b-fixer-note.md:21, coord-86.md:11). The note says it covers coord-86's
  rests but lists none of them. D-6930 also homes "cache trim/io" to RW-19.
Required change: add items for (a) peer_msgs.rs:2642/3952/4207/4762, (b) cache.rs write_block_in/write_contiguous
`&mut self` across tr_ioWrite, (c) inout.rs:531/545. Each gets a stage or a LEFT home with reason. inout.rs goes into the S4
file list (it no longer compiles once tr_torrentStop is `unsafe fn`).

### H2. tr_peerMgrNew stores torrents_/blocklists_ pointers derived from transient `&mut tr_session` (C3 broken at the root)
peer_mgr.rs:4012 passes `(*session).torrents() as *const _ as *mut _` (`torrents(&mut self)`, session.rs:1976) and
`(*session).blocklist() as *mut Blocklists` (`blocklist(&mut self)`, session.rs:2269). The manager keeps both
(peer_mgr.rs:3877-3878; HandshakeMediator::new gets the same `torrents`, :3661). Every later `&mut *session` from the
root (for example `(*session).update_bandwidth`, session.rs:6186) is a write through a parent tag. That invalidates both
child pointers (SB pops them; TB disables them). Stage 3's soundness argument ("the observer only reads session/blocklist
memory", note sec. 4 S3) relies on `(*self.torrents_)` (peer_mgr.rs:3813) and `&*self.blocklists_` (:3830) being valid
pointers.
Required change: S1 already rewrites tr_peerMgrNew. There, take `std::ptr::addr_of_mut!((*session).torrents_)` and
`addr_of_mut!((*session).blocklists_)` (no reference, 0 unsafe delta). Add the item to sec. 2 and C1/C3.

### H3. C3's premise is false: the torrent table pointer is not a root pointer
C3 and S6 ("the closure uses the table pointer `torrents().get(tor_id)` (C3), not `SessionPtr::new(tor)`") assume the
table holds the root. It does not. torrent.rs:5236-5238 `Box::into_raw(tor)` -> `(*tor).init(ctor)` (`init(&mut self)`,
:5113) -> `init_dirs_(&mut self)` (:4839) -> :4896 `(*session).addTorrent(self as *mut Self)` -> session.rs:8401
`torrents().add(tor)`. The stored pointer is a child of `init_dirs_`'s protected `&mut self`, and `init`'s next use of
`self` invalidates it. So the S6 swap of one derived pointer for another does not establish C3.
`init(&mut self)` is also protected across the completeness callback that may free the torrent (BUG-86, DEV torrent.590).
Required change: state this in C3. Either make `init` hand the Box root to `addTorrent` (RW-27 territory: `init` as a raw
receiver), or list it LEFT with a home (RW-27 or RW-19b) and drop the C3 justification from S6.

### H4. setSettings chain: `alt_speeds_.load(&mut self)` re-enters the whole session (not listed; S3 claim "fixes the chain" false)
session.rs:5299 `self.alt_speeds_.load(..)` (session_alt_speeds.rs:552, `&mut self` protected) runs `set_active__2(this,
.., force=true)` (:561). That calls the mediator `is_active_changed` (session.rs:6177), whose `run_in_session_thread`
runs inline and forms `(*session).update_bandwidth` (`&mut tr_session`, which covers the inline field `alt_speeds_`,
session.rs:3692) and calls the user `alt_speed_active_changed_func_`. That is a protected `&mut tr_session_alt_speeds`
across a whole-session `&mut`. It is the same class as item 8, on the same path (init and tr_sessionSet), and also on
tr_sessionUseAltSpeed (:6411) and the four alt-speed `sess_set!` rows. Also rpc_server load/start (:5301-5305) runs
`run_in_session` (rpc_server.rs:812-826) and `start_server` reads `(*self.session).event_base()` (:2313) inline. That is
fine only once setSettings has no `&mut self` (S3), so S3 must reach `rpc_server_` per expression through `this`.
Required change: add the alt_speeds item, either as a raw receiver for `load`/`set_active` in S3 (session_alt_speeds.rs
into the S3 file list, about +1) or as LEFT with a home. Spell out the rpc_server lines in S3.

## MEDIUM

### M1. G2 / mutation M2 will most likely survive on the base
`alt_speeds_.load` and `setSettings__2` read the same dict. `tr_sessionUsesAltSpeedTime` and the peer port end equal in
both orders. The bandwidth set inside setSettings__2 (`apply_verify_and_bandwidth`, :5654) is redone by load's forced
`set_active__2` -> `update_bandwidth`. So "alt-speed field reads the default" is not a plausible kill. M3 (G3) is
plausible: the swarm is keyed by `(*tor).id()` before init_id (peer_mgr.rs:4843-4849), so `swarm_ptr()` misses.
Required change: replace G2 with a test that observes the order. Register `tr_sessionSetAltSpeedFunc` (session.rs:6441),
then call `tr_sessionSet` with a new `speed-limit-up` and alt-speed keys (load always fires the callback with force=true).
In the callback record `tr_sessionGetSpeedLimit_KBps(TR_UP)` (new value expected: setSettings__2 ran first) and an
rpc-server setting such as the port (old value expected: rpc load runs after). M2 kills the first assertion, and an M2b
(rpc load above alt load) kills the second. The init path order (head / setSettings / tail) still needs a pin of its own
or a stated reason.

### M2. G1 does not pin "each blocklist's setEnabled before the emit"
S3 moves the emit out of `Blocklists::set_enabled` (blocklist.rs:1228-1235). The likely S3 slip is emitting before the
loop, and G1 only checks `blocklist_enabled()`. Required change: add M1b (emit above the setEnabled loop) and an
observer assertion on blocklist state, for example a loaded rule set whose `contains` changes with `is_enabled_`
(blocklist.rs:1072-1076).

### M3. initImpl split must keep the session lock across head, setSettings and tail
initImpl takes `let lock = self.session_lock();` at its first line (session.rs:5208) and holds it through setSettings and
tr_utp_init. The S3 split (`initImpl_head` up to :5244, `initImpl_tail`) does not say who holds the guard.
Required change: head returns the guard, or the caller at :4928 takes it, so it spans all three parts (no behaviour change).

### M4. S3/S6 boundary: the `&mut self` wrapper must survive until S6; one claim is false
rpcimpl.rs:1792 calls `tgt.set_blocklist_enabled(val)`. If S3 replaces the method (session_test.rs:382 "two calls"
suggests it does), rpcimpl.rs is edited before the last stage. Also "`Blocklists::set_enabled` stays for blocklist_test
callers" is false: its only caller is session.rs:2283 (grep).
Required change: keep `tr_session::set_blocklist_enabled(&mut self)` (= quiet + emit) until S6 removes the rpcimpl use,
and fix the blocklist claim.

### M5. S5 file list incomplete (the stage's purpose is lost without session.rs:1894)
The transient `&mut tr_session` comes from `tr_session::timerMaker(&mut self)` at session.rs:1894, which is not listed.
Also missing: session.rs:712 and :748 (lpd mediator `timerMaker`), tr_lpd.rs:108 (trait), tests/lpd_test.rs:125, :195,
tests/dht_test.rs:832, :899, tests/handshake_test.rs:164, :246, :1284, tests/ip_cache_test.rs:63,
port_forwarding.rs:654 (MockMaker), tools/difftest/src/lib_dht.rs:149, timer.rs `create__3`, and the
`NonNull<dyn TimerMaker>`/`*mut dyn` storage in peer_mgr.rs:1489, :1492, :1565, :3650, :4012.
Required change: complete the S5 list in sec. 4 and sec. 6 (tr_lpd.rs and tests/lpd_test.rs are whole files missing).

### M6. LEFT homes: RW-19b as proposed is a catch-all; homes need PLAN adds
- Sound as is, with accepted precedent. Close as "accepted as recorded", not a new unit: 2 and 13 (raw receiver across
  user callbacks, D-19032), 7 (D-8131), 10 (D-19011), 14 (BUG-86b form), 20 (D-19032). The entry's "notifications
  queued" design is a behaviour change (C4, D-690). It needs an OWNER ruling to retire it, as RW-18's `Vec<Deferred>`
  was retired (D-8130). It is not a unit.
- Real UB rests (a `&mut` protected across re-entry): 15, 24, 16, 18 (`rechokeSoon` `&mut tr_peerMgr` inside the
  started_ emit, peer_mgr.rs:4808; `detach_swarm` inside doomed_, :2847), and H1, H3 and H4 if not staged. RW-19b is
  warranted for these only, as an OWNER ruling with a PLAN entry listing them.
- 1, 3, 12 -> RW-31f: the RW-31f entry (PLAN-units-rewrites.md:277-280) says nothing about per-call context, and D-19027
  homed item 12 to RW-19 explicitly. A re-home needs an OWNER ruling and an Add line on RW-31f.
- 4: the blanket reason ("cross-thread callers and crates/daemon callers") is false for at least four fns (B1 R1).
  Give a per-fn table: daemon-called, lock-before-reference, re-entrant setter, convertible now.
Required change: rewrite sec. 5 along these lines and list the PLAN Add text per home.

### M7. Entry acceptance not addressed: Miri and the gate set
The entry's tests are "full suite, GS, GDC, Miri on newly reachable parts" (PLAN-units-rewrites.md:175). Every stage is a
Stacked Borrows fix, yet the note names no Miri check and no differential gate per stage.
Required change: name the gates (GPe for S1 peer_mgr, GRPC for S3 and S6, GS, full ASan, and docker-ci at batch end
under RULEBOOK-OPS "Gates"). For Miri, name the session-less parts that can run under it (for example
`Blocklists` quiet+emit with a stub observer, PeerMgrBox drop) or give the reason none can (libevent FFI).

## LOW

- L1. Item 8 is not a "new finding": the A75 Add already homes "raw receivers left by RW-18 (`setSettings__2`,
  setSettings, tr_sessionSet, set_in_session_thread)" (PLAN-units-rewrites.md:176). Reword it. The chain analysis is
  still useful.
- L2. DEVIATIONS rows are missing from sec. 6: public C-API signature changes (`tr_torrentStop`,
  `tr_torrentSetLocation`, `tr_torrentVerify`: safe `&mut` -> `unsafe fn(*mut)`, re-exported at transmission.rs:1222,
  :1307, :2187), the emit moved out of `Blocklists::set_enabled` into tr_session, `setSettings` as a raw receiver, and
  the initImpl split. Add them.
- L3. S6 test list: rpcimpl.rs:492 and :1204 change in S6 but are not named under its "Files/lines" for the Verify and
  set_location rows. torrents_test.rs:143 (`tr_torrentSetLocation(&mut orphan, ..)`, null session) is in S4 and must
  keep `tr_isTorrent` before any session read.
- L4. S1 "Unsafe" text: show the merge booking separately (see B1), and note that the sound alternative to the
  `addIncoming` unsafe fn (+1) is none: `&self` would still conflict with the handshake path that links into
  `top_bandwidth_` (RW-15f-design.md:171-173).

## Checks that pass
- Stage order: S6 alone holds rpcimpl.rs and announcer_udp.rs. rpc_server.rs and api_compat.rs are untouched, and no
  stage edits crates/daemon (grep: no daemon caller of setSettings, addIncoming, tr_torrentStop/Verify/SetLocation or
  the R1 getters).
- Behaviour: every stage keeps the same calls in the same order and inline runs inline (C2, G4-G6). M4-M7 are
  plausible kills.
- S2: `announcer_udp_mediator_` has exactly three sites (session.rs:3682, :8298, :8324-8325) plus the dead
  `IntoMediator for &mut ..` impl (announcer_udp.rs:1754). Removing the field is sound (D-19011, D-8502).
- S1 PeerMgrBox: the reader list matches grep (session.rs :3667, :6753, :8296, :8330, :8388, :8409; torrent.rs:4197;
  peer_mgr.rs:3966; 10 test lines), and one owner frees exactly once.
- Item 25 to RW-27 matches D-19037.
