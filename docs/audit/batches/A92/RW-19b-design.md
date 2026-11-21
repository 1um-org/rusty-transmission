# RW-19b design r1 (A92, designer 92-D opus; no code)

Base: branch A92-RW at f3c2ce21 (A88 + B86). Rust lines are of that base, `crates/libtransmission/src/` unless named.
Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-19b" with its Adds (D-19038, D-19043); `../A88/RW-19-design.md`
(item numbers, sec. 2/4/5/8), `../A88/RW-19-code-note.md` (stale-comment rests), `../A88/UNS-07-plan.md` (items 1, 3),
`handover/coord-88.md` (commit 4677f13a), D-685. Form: as `../A88/RW-19-design.md`.
Unsafe base (scripts/count-unsafe.sh at f3c2ce21): total 1809 = production 1194 + tests 615. session.rs 266,
torrent.rs 178, peer_mgr.rs 179, peer_msgs.rs 33, peer_io.rs 42, session_alt_speeds.rs 8, cache.rs 1, inout.rs 3,
torrent_magnet.rs 5, torrents.rs 4, webseed.rs 11, rw18_regress.rs 33.
Out of scope: the rename path (UNS-07b fixer, stacked below RW-19b code); web.rs, webseed.rs (B89); tests/session_test.rs,
tests/test_fixtures.rs, crates/daemon/* in wave 1.

## 0. Verdict
- 24 items traced (sec. 2). Three are new: 35b (blocklist `load`/`update_primary_blocklist` `&mut Blocklists` across the
  emit), 26b (cache read flush under a protected `&tr_torrent`, the most reachable peer-side UB) and 36
  (`tr_torrentRemove(&mut)` frees the torrent under its own protector).
- Item 32: the decision-returning form costs **Δp 0** (7 `unsafe fn` receivers: +7..+9 production, about +20 test
  sites in the upstream alt-speeds tests). Chosen. Stage 1.
- Wave 1 = S1-S4 (sec. 5): production **0 booked, -1 measured**. Tests +24..+34 (goldens and Miri tests, all in S0).
  No wave-1 stage raises production unsafe. Wave 1 needs no OWNER ruling to start S0-S2. S3 and S4 wait until B86 lands
  (blocklist.rs, peer_mgr.rs). Every stage needs the same-file ruling R4 with B89-U6 on session.rs.
- Later stages S5-S9 are the torrent-`&mut` class (items 30, 15, 24, 36, 25, 27, 28) and the webseed handle. Only raw
  receivers make them sound, and that raises production unsafe by about **+20..+33**: **needs OWNER ruling** (R1) per
  stage. Sec. 7 lists the rulings.
- Sound as is, to be closed (R5): items 16 (except the C3 site), 18, 26a, 26c, queue `set_pos`, and 14 of the item-4
  setters.
- Behaviour change: none in any stage (same calls, same order, inline runs stay inline).

## 1. Shared constraints (A88 C1-C5 hold; additions)
- C1-C5 as `../A88/RW-19-design.md` sec. 1 (re-entry, inline runs, provenance, order, D-685 counting).
- C6 `run_for_torrent_with` (torrent.rs:4327-4345) looks the torrent up with `(*session).torrents().get(id)`, and
  `torrents(&mut self)` (session.rs:1977) write-retags the whole session (`torrents_` :3696 included). Any caller that holds
  a protected `&tr_torrents`, `&tr_session` or `&mut Cache` (in the session struct) is popped by every by-id run. Fixed in
  S2 (R0).
- C7 table-pointer provenance (item 30): the pointer stored by `addTorrent` (torrent.rs:4889, `self as *mut Self` under
  `init_dirs_(&mut self)`, under `(*tor).init(ctor)` :5223) is popped by the next write through the `Box::into_raw` root
  (:5221). Until S5, a Miri run sees every table-pointer use as UB (run_for_torrent, `torrent_of` cache.rs:58-61,
  on_blocklists_changed, `Box::from_raw` :4686). This is why no torrent-side Miri test is planned before S5.
- C8 track files: wave 1 avoids web.rs, webseed.rs, tests/session_test.rs, tests/test_fixtures.rs, crates/daemon/*,
  tests/mod.rs (B89 adds one line). Goldens are appended to tests/rw18_regress.rs as `rw19b_*` (no mod.rs line; the filter
  `rw19b` selects exactly them; `rw19` also matches them).
- C9 L2: no assert or unwrap added on the session thread or in an `extern "C"` callback. Goldens record in session-thread
  closures and assert on the test thread, as the A88 rw19 goldens do.

## 2. Items
Δp/Δt = production/test unsafe keywords, booked (D-685); "m" = measured where it differs. S = stage (sec. 5).

| # | item | path traced (who holds what across which re-entry) | verdict | form | S | Δp | Δt |
|---|---|---|---|---|---|---|---|
| 32 | alt-speed `&mut self` set | sec. 3.1 | UB: inline `update_bandwidth` `&mut tr_session` (session.rs:4034) over the protected `&mut tr_session_alt_speeds` | decision returned, raw apply | 1 | 0 | in S0 |
| 32c | alt mediator `&mut self` (session.rs:261-265, :6196, :6204) | user alt callback (inline, :6224-6232) -> tr_sessionUseAltSpeed -> `set_active__2` -> 2nd `&mut` mediator while the first is protected (session_alt_speeds.rs:679-681) | UB on re-entry from the callback | trait `&self` | 1 | 0 | 0 |
| 35 | `initImpl_head(&mut self)` across blocklist load emit | session.rs:4938 -> :5224 -> :5254 `blocklists_.load` -> blocklist.rs:1259 emit -> peer_mgr.rs:3808 `on_blocklists_changed` reads `(*self.torrents_)` :3814 (pointer stored by tr_peerMgrNew peer_mgr.rs:4014, from tr_session::new session.rs:8350, before init) | UB at **every tr_sessionInit** (a foreign read of a protected `&mut tr_session`, table empty or not) | head split, load quiet + emit at the caller | 3 | 0 | in S0 |
| 35b | `Blocklists::load(&mut self)` :1252 / `update_primary_blocklist(&mut self)` :1333 across `changed_.emit` (:1259, :1378) | callers tr_sessionReloadBlocklists session.rs:7462, tr_blocklistSetContent :7531 (RPC `blocklist-update` rpcimpl.rs:1381), init :5254 -> observer reads `&*self.blocklists_` (peer_mgr.rs:3835) | UB whenever a torrent has peers | `*_quiet(&mut self)` + `emit_changed(&self)` at the callers (as A88 S3 for `set_enabled`) | 3 | 0 | in S0 |
| 26b | cache read under `&tr_torrent` | peer_msgs.rs:4762-4770 `read_block_slice(&torrents_, tor_ref, ..)` -> cache.rs:252 -> `read` :213 (`tor: &tr_torrent` protected) -> `flush_range` :127 -> `write_span` :102 -> `torrent_of` :58-61 `&mut *tor` of the **same** torrent | UB on **every** peer read that overlaps cached blocks (success path) | `read`/`read_block_slice`/`flush_file(_in)` take `tor_id`; torrent fetched after the flush through `torrent_of` | 2 | 0 | 0..+1 |
| R0 | C6 by-id lookup | torrent.rs:4339 `(*session_p.get()).torrents().get(id)` | write retag of the whole session under callers' protected shares | place access `(*session_p.get()).torrents_.get(id)` (shared retag of the field only), existing block | 2 | 0 | 0 |
| Q | queue `get_pos(&mut self)` (torrent_queue.rs:233), `queue_position(&self)` torrent.rs:1982 via `torrent_queue(&mut self)` session.rs:1997 | `get_pos` only touches Vecs (sound); `torrent_queue()` write-retags the session under any caller holding `&tr_session` (e.g. getters reached with `session_ref`) | UB only under a protected session share | `pos_cache_` in a `RefCell` (no re-entry: no panic), `get_pos(&self)`; `queue_position` = `self.session_ref().torrent_queue_.get_pos(id)` | 4 | 0 (m -1, funnel) | 0 |
| Qs | queue `set_pos` / `set_queue_position` loop (torrent.rs:1994-2005) | Vec work and `mark_changed` (:7961); other torrents through the table (C7 only) | sound | `(*self.session).torrent_queue_.set_pos` place access (no whole-session retag) | 4 | 0 | 0 |
| L1 | peer_io.rs:945 SAFETY text ("`&mut tr_session` call ... timerMaker") | `timerMaker(&self)` session.rs:1895 | stale comment | text "`&tr_session` call in `new` (`timerMaker`)" | 4 | 0 | 0 |
| L2 | peer_mgr.rs:1566 `timer_maker_: NonNull<dyn TimerMaker>` built by `cast_mut()` (:1492), read by `as_ref` (:1537) | read only, own Box | sound; type says "mutable" | field `*const (dyn TimerMaker + 'static)`, read `&*self.timer_maker_` in the existing :1537 block; `new` (:1489) keeps its keyword | 4 | 0 | 0 |
| A3 | addTorrent `(*this).torrents().add(tor)` (session.rs ~:8428; review S01 LOW-3) | transient `&mut tr_session` | sound, wide retag | `(*this).torrents_.add(tor)` place access, existing block | 4 | 0 | 0 |
| 26a | peer_msgs.rs:2642 `&mut *session` for timerMaker in `reply_to_ltep_handshake` | unprotected local; `timerMaker(&self)` | sound | `&*session` (existing block) | 4 | 0 | 0 |
| 26c | peer_msgs.rs:3952 `on_dht_port` -> `maybe_add_dht_node(&mut self)` session.rs:3151 -> tr_dht.rs:632 -> libdht -> `dht_sendto` (tr_dht.rs:451) | mediator is its own Box; no path back to the session | sound | close (R5) | - | | |
| 26d | peer_msgs.rs:4207 `client_got_block` -> `write_block_in` (cache.rs:271) | error path = item 27/28 chain | UB on write error | with 27/28 | 8 | | |
| 16 | `tr_swarm.tor` (stored peer_mgr.rs:2155; 35 readers) | only :4298 forms `&mut *(*swarm).tor` (`on_handshake_done`, no other torrent `&mut` live); pump path `pumpAllPeers` :6441 -> peer_msgs.rs:4524 -> `tr_peerMgrGetNextRequests_raw` :4059 reads `&tr_torrent` | sound except C3 at :4298 (`tr_peerMsgsImpl::new(torrent: &mut)` stores `tor_` from a transient `&mut`) | :4298 passes the raw `(*swarm).tor`; `new` takes `*mut tr_torrent` | 7 | 0..+1 | 0 |
| 18 | `tr_swarm.manager`: `rechokeSoon` peer_mgr.rs:3747 (from :4804 in `on_torrent_started`), `detach_swarm` :3947 (from :2848), PeerStats :5258, AddPex :4388/:4400 | manager pulses take raw receivers (:5744, :6161, :6487); no protected `&tr_peerMgr` above; detach only moves the SwarmBox | sound for the manager; the UB at those emits is torrent-side: `start(&mut self)` torrent.rs:4231 (started_ :4422) and `tr_torrentRemove(&mut)` (doomed_ :4186) = items 24, 36 | close (R5) | - | | |
| 15 | metadata completion `&mut` chain | queued closure torrent_magnet.rs:742-749 `(*tor).on_have_all_metainfo()` :616 (`&mut self`) -> `use_new_metainfo(&mut self)` :524 -> `set_metainfo(&mut self)` torrent.rs:5155 -> `set_metainfo_raw(self as *mut)` :5162 -> `onMetadataCompleted` :5134 (observers via the table) -> `on_metainfo_completed` -> completeness callback -> `tr_torrentRemove` frees the torrent under 4 protectors. peer_msgs.rs:2392 itself only queues (sound) | UB (dealloc under protector) | raw `on_have_all_metainfo(this)`, `use_new_metainfo` = `&mut` prepare + raw `set_metainfo_raw`; `set_metainfo(&mut self)` removed (no caller left) | 6 | +3 | 0 |
| 15b | `tr_torrentSetMetainfoFromFile(tor: &mut)` torrent.rs:3384 -> `use_metainfo_from_file(&mut self)` torrent_magnet.rs:401 -> `set_metainfo` | as 15 | UB (dealloc under protector) | `pub unsafe fn(tor: *mut tr_torrent, ..)`, `use_metainfo_from_file(this: *mut)` | 6 | +3 | +1 |
| 30 | table pointer from `init_dirs_` | sec. 3.4 | C7 (provenance of every table use) + BUG-86 free under `init`'s protectors (:5059 -> :5066) | raw `init(this)`; addTorrent gets the root | 5 | +2..+3 | 0 |
| 24 | `&mut self` callers across inline by-id runs | sec. 3.5 (11 fns) | UB (protected `&mut` re-reached through the table; free under protector where a completeness callback runs) | raw receivers along each chain | 7 | +10..+16 | +0..+6 |
| 36 | `tr_torrentRemove(tor: &mut)` torrent.rs:4611 | `run_for_torrent_with` inline :4626 -> `tr_torrentRemoveInSessionThread` -> `freeTorrent` :4164 (doomed_ :4186) -> `Box::from_raw` :4686 | UB (dealloc under protector) on every session-thread remove (RPC torrent-remove rpcimpl.rs:469, announcer.rs:4166) | `pub unsafe fn(tor: *mut)` (as tr_torrentStop, A88 S4); about 70 test callers change | 7 | +2 | +3..+70 (note) |
| 25 | `tr_torrent::add_pex(&mut self)` torrent.rs:490 | -> `tr_peerMgrAddPex` peer_mgr.rs:4378 reads the torrent through `swarm.tor` (:2130-2135 lock, :2414/:2418) while `&mut self` is protected; callers resume.rs:185 (under `init`), torrent.rs:7084 (`on_tracker_response_queued(&mut self)`) | UB | `add_pex(&self)` (it only calls `tr_peerMgrAddPex(&tr_torrent, ..)`): a shared protector is compatible with the swarm's reads | 7 | 0 | 0 |
| 28 | `tr_ioWrite(tor: &mut tr_torrent)` inout.rs:531 -> `stop_mut` :546 inline | stop_now through the table under `tor` | UB on write error | sec. 3.6 | 8 | 0..+2 | 0 |
| 27 | Cache write chain `write_block_in` cache.rs:271 -> `write` :196 -> `trim` :180 -> `flush_biggest` :155 -> `write_span` :102 -> tr_ioWrite | on error: `close_torrent_files` session.rs:8050 forms a 2nd `&mut Cache` (:8051) and a `&mut tr_session` over the protected `reg: &tr_torrents` | UB on write error | sec. 3.6 (plan/execute split) | 8 | 0..+2 | 0..+2 |
| CL | tr_sessionSetCacheLimit_MB session.rs:7265 -> `set_limit` (cache.rs:240) -> trim -> item 27 chain | as 27 | UB on write error | with 27 | 8 | 0 | 0 |
| UB1 | `tr_torrents` owning `Box<tr_torrent>` (UNS-07 rest 1) | add/remove (torrents.rs:415, :431) are sound; frees torrent.rs:4218, :4686, test :8284 | an owning `Box` retags on every move and kills all raw pointers; a `NonNull` owner moves the `Box::from_raw` blocks (D-685: 0) | drop the goal (R2) | - | | |
| W | webseed task raw pointer | sec. 3.7 | likely UB (Core.peer from `&mut` of the Box; later `&mut **webseed` peer_mgr.rs:2979 pops it) | peer handle; overlaps B89 UNS-06b (R3) | 9 | 0..+2 | 0 |
| 4 | item-4 raw setters | sec. 3.8 | 14 sound, 4 move with 32/35b/CL | close the 14 (R5) | - | | |

## 3. Traces and forms

### 3.1 Item 32 (stage 1)
Every path ends in `set_active__2` (session_alt_speeds.rs:668) -> `mediator_.is_active_changed` (:681) ->
session.rs:6204 -> `run_in_session_thread` :6236, which runs **inline** on the session thread (C2) -> `(*session)
.update_bandwidth` (:4034, `&mut tr_session`: a write retag over `alt_speeds_`) -> `active_speed_limit(&self)` reads
`alt_speeds_` (:6170-6176) -> the user `alt_speed_active_changed_func_` (:6224).

| entry (thread, reach) | protected `&mut tr_session_alt_speeds` | site |
|---|---|---|
| on_now_timer, every second (session) | `check_scheduler` :625 -> `set_active` :647 -> :455 | session.rs:4975 |
| tr_sessionUseAltSpeed: RPC `alt-speed-enabled` (rpcimpl.rs:1770, the turtle button), daemon, clients | `set_active` :455 | session.rs:6446 |
| tr_sessionUseAltSpeedTime (rpcimpl.rs:1790) | `set_scheduler_enabled` :343 -> `update_scheduler` :612 -> `check_scheduler` | session.rs:6350 |
| tr_sessionSetAltSpeedBegin/End/Day (rpcimpl.rs:1777, :1784) | `set_start_minute` :364 / `set_end_minute` :384 / `set_weekdays` :404 -> `update_scheduler` | session.rs:6375, :6399, :6424 |
| `load` (raw since A88 S3; from setSettings session.rs:5324) | statement-scoped `(*this).update_scheduler()` :565 across check_scheduler -> set_active | session_alt_speeds.rs:565 |

Options costed:

| option | production | tests | notes |
|---|---|---|---|
| **A (chosen): return the decision** | **0** | 0 (+ goldens) | `scheduler_change` is already pure (:655); the raw callers apply with `set_active__2` on the field place in their existing blocks |
| B: seven `unsafe fn` receivers (set_active, check_scheduler, update_scheduler, 4 setters) | +7 fn, +2 blocks (update_scheduler, check_scheduler bodies) = +9; callers in existing blocks | +20..+25: the upstream test session_alt_speeds_test.rs (:223, :251-257, :269-307, :330-349) and phase6_regress.rs (:35-36, :100-103) call the setters on a stack value, each would need a block | breaks the 1:1 test text |
| C: queue the mediator call | 0 | 0 | behaviour change (D-690): the callback would run after the setter returns; rejected |

Form A (session_alt_speeds.rs):
- `fn check_scheduler_decide_(&mut self) -> Option<bool>`: today's check_scheduler body (enabled test, `mediator_.time()`,
  `scheduler_change`, the log, `scheduler_set_is_active_to_ = Some(active)`), returning `Some(active)` where
  `set_active(active, Scheduler)` stood. Its `//|` lines stay in place (L1); the `set_active` line gets
  `[deviation: session_alt_speeds.009]`.
- `fn update_scheduler(&mut self) -> Option<bool>` = update_minutes, reset, `check_scheduler_decide_()`.
- `pub(crate) fn set_scheduler_enabled_decide(&mut self, bool) -> Option<bool>`, `set_start_minute_decide`,
  `set_end_minute_decide`, `set_weekdays_decide` (`#[must_use]`): field write, then `update_scheduler()`, same order.
- The upstream `&mut self` API stays for standalone objects (upstream tests; mock mediators that do not reach the object):
  `check_scheduler`, `set_scheduler_enabled`, `set_start_minute`, `set_end_minute`, `set_weekdays` = decide +
  `self.apply_scheduler_(d)` (safe: `if let Some(a) = d { self.set_active(a, Scheduler) }`, the existing :459 block).
  Doc line on each: the session's field goes through the decide form.
- `set_active__2` becomes `pub(crate)` (visibility only).
- `load`: `let d = (*this).update_scheduler(); if let Some(a) = d { Self::set_active__2(this, a, Scheduler, false) }`
  then today's forced `set_active__2(this, (*this).settings_.is_active, LoadSettings, true)`, one existing block.
- 32c: `tr_session_alt_speeds__Mediator::{is_active_changed, time}` take `&self` (the session mediator holds only
  `session_: *mut tr_session`; the mocks keep their state in Rc<Cell/RefCell>). DEV row session_alt_speeds.007 text.

Callers (session.rs, all in their existing blocks, `p = addr_of_mut!((*session).alt_speeds_)`):
- :4975 on_now_timer: `let d = (*this).alt_speeds_.check_scheduler_decide_(); if let Some(a) = d { tr_session_alt_speeds::set_active__2(addr_of_mut!((*this).alt_speeds_), a, Scheduler, false) }` (`check_scheduler_decide_` is pub(crate)).
- :6350, :6375, :6399, :6424: the same with the matching `*_decide` call.
- :6446 tr_sessionUseAltSpeed: `set_active__2(p, enabled, User, false)`.
- rpcimpl.rs rows unchanged (they call the raw C-API fns).

Sound: no `&mut tr_session_alt_speeds` is protected across the mediator; the decide `&mut` ends with its statement; the
mediator call borrows only the mediator Box contents (`&self` after 32c), so a re-entering callback forms a second
shared reference only. Order: log -> record -> set_active, unchanged; `load` keeps scheduler-apply before the forced set.

Budget: **Δp 0** (new code in existing blocks; no new fn is `unsafe`). Δt: 32c D-697 lines are signatures only (0).

### 3.2 Items 35, 35b (stage 3)
- 35: initImpl_head (session.rs:5224) is called on the root at :4938. The peer manager exists from tr_session::new
  (:8350 tr_peerMgrNew -> peer_mgr.rs:4014 stores `addr_of_mut!` of `torrents_`/`blocklists_`, :3697 registers the
  observer), so the init load emit reaches `on_blocklists_changed` (:3808), which reads `(*self.torrents_)` (:3814)
  through a foreign tag while `initImpl_head`'s `&mut self` and `load`'s `&mut Blocklists` are protected.
- Form: initImpl_head ends after `tr_logSetQueueEnabled` (code; its `//|` lines stay in place with `[deviation:
  session.610]`, as A88 S3). The caller at :4938, in its existing block, on the root:
  `let lock = (*session).initImpl_head(&data); let en = (*session).blocklist_enabled();
  (*session).blocklists_.load_quiet(&(*session).blocklist_dir_, en); (*session).blocklists_.emit_changed();
  (*session).log_version_(); tr_session::setSettings(..); tr_utp_init(session); drop(lock);`
  (`log_version_(&self)` = the version tr_logAddInfo, a plain helper). Same statements, same order, same guard span.
- 35b, blocklist.rs: `load` -> `load_quiet(&mut self, ..)` (folder_, blocklists_) and the emit moves to the callers;
  `update_primary_blocklist` -> `update_primary_blocklist_quiet(&mut self, ..) -> usize`, the emit at the caller only
  `-> Option<usize>`: `None` = today's early `return 0` (no emit), `Some(n)` = pushed (the caller emits, then returns `n`).
  `//| changed_.emit();` lines stay in place with `[deviation: blocklist.108]`.
- Callers: session.rs:7462 tr_sessionReloadBlocklists: `load_quiet` then `emit_changed()`; :7531 tr_blocklistSetContent:
  `match ..quiet(..) { None => 0, Some(n) => { emit_changed(); n } }`; both in their existing blocks.
- Budget: **Δp 0**, Δt 0 (blocklist_test calls tr_blocklistSetContent, unchanged).

### 3.3 Item 26b, R0 (stage 2)
- Form: `Cache::read(&mut self, reg: &tr_torrents, tor_id, loc, setme)`: compute `first`/`last` from
  `torrent_of(reg, tor_id)` used as `&` (statement scope), `flush_range(reg, tor_id, ..)`, then fetch again for
  `tr_ioRead`. `read_block_slice` and `flush_file(_in)` take `tor_id` the same way. cache.rs is the RW-11 rewrite (no `//|`
  lines on these fns). No new unsafe: `torrent_of` (cache.rs:61) stays the one funnel.
- Callers: peer_msgs.rs:4765 passes `tor_ref.id()` (the `tor_ref` use ends before the call), inout.rs:471
  `recalculate_hash` passes `tor.id()` (its own `tor: &tr_torrent` param remains protected above: item 24 class, S7),
  session.rs:8065 `close_torrent_file` passes `tor.id()`.
- Residual: inout.rs `recalculate_hash(tor: &tr_torrent)` (:441, from tr_ioTestPiece :557) and `close_torrent_file`'s
  caller `on_file_completed(&mut self)` keep a protected torrent reference above the flush (S7).
- R0: torrent.rs:4339 `(*session_p.get()).torrents_.get(id)` (shared field retag; `get` is `&self`).
- Budget: **Δp 0**; tests: cache_test.rs wrappers forced (D-697 lines :31, :330, :365, :426, :441-444, :463-466, :532:
  `tor` -> `tor.id()`/`tor_id`), Δt 0.

### 3.4 Item 30 (stage 5, needs R1)
- tr_torrentNew torrent.rs:5221 `Box::into_raw` -> `(*tor).init(ctor)` :5223 (`&mut`) -> `init` :5098 -> `init_dirs_
  (&mut self)` :4834 -> `tr_session::addTorrent(session, self as *mut Self)` :4889 -> torrents.rs:415-421 and the swarm
  (peer_mgr.rs:4844). The `init_load_resume_` reborrow (:5100) pops that pointer's parent chain; the root's next write
  pops it entirely (C7). BUG-86: `init_start_decision_` :5059 -> `on_metainfo_completed` :5066 -> `recheck_completeness`
  -> completeness callback (session.rs:2621) -> `tr_torrentRemove` frees the torrent under four protectors.
- Form: `unsafe fn init(this: *mut tr_torrent, ctor)`; `init_dirs_` split at the addTorrent call (head `&mut self`,
  then `tr_session::addTorrent(session, this)` with the root); `init_load_resume_`, `init_announcer_register_` stay
  `&mut self` statement-scoped on `(*this)`; `init_start_decision_` raw (it reaches on_metainfo_completed, S7 converts
  that one). tr_torrentNew passes the root. Callers of tr_torrentNew unchanged (signature same).
- Budget: init `unsafe fn` +1, its block +1, init_start_decision_ `unsafe fn` +1, init_dirs_ addTorrent block moves to init
  (booked 0, measured -1): **Δp +2..+3**. **Needs OWNER ruling (R1).**
- Miri: after S5 a session-less torrent test is still out of reach (tr_torrentNew needs a session); evidence = full ASan +
  goldens. Behaviour: same statements; G30 (below) pins the add order and the BUG-86 path.

### 3.5 Items 24, 36, 25 (stage 7, needs R1)
Common: `stop_by_id` (torrent.rs:4593), `verify_by_id` (:6083), `set_location_by_id` (:5372), `run_for_torrent`
(:4319) run inline on the session thread (C2) and reach the torrent through the table.

| fn (unsafe now) | protected | across | callers |
|---|---|---|---|
| `start(&mut self)` :4231 | self | `run_for_torrent` -> `start_in_session_thread` :4356 (started_ emit :4422) | tr_torrentStart :6040, StartNow :6053, :4816, :6437 |
| `stop_mut(&mut self)` :4597 (1) | self | `stop_by_id` -> `stop_now` :4432 | :5287, inout.rs:546 |
| `verify_mut(&mut self)` :6076 (0) | self | `verify_by_id` (`is_deleting_` :6101, stop_now :6122, `did_files_disappear(&mut *tor)` :6128) | :4796, :5313, :6622, :7444 |
| `set_location_in_session_thread(&mut self)` :5236 (2) | self | close_torrent_files :5260, stop_mut :5287, set_download_dir :5298, verify_mut :5313 | :5391 (raw), tests/tb17_regress.rs:149 |
| `recheck_completeness_head_(&mut self)` :6599 (1) | self | verify_mut :6622, close_torrent_files :6652, set_location_by_id :6671 | :6692 |
| `set_download_dir(&mut self)` :7426 (0) | self | verify_mut :7444, recheck_completeness :7453 (callback may free) | :5298, :5467 |
| `tr_torrentSetDownloadDir(tor: &mut)` :5467 | tor | set_download_dir | rpc/daemon/tests (code time grep) |
| `on_metainfo_completed(&mut self)` :4782 (0) | self | verify_mut :4796, recheck_completeness :4804 (may free), start :4816 | :5066, :5145 |
| `set_files_wanted__2_queued(&mut self)` :2479 (2) | self | `recheck_completeness_queued` :2498 (may free) | :2914, :2920 |
| `recheck_completeness(&mut self)` :2925 (1) | self | recheck_completeness_queued :2929 (may free) | :4804, :7453 |
| `set_sequential_download_queued(&mut self)` :1544 (1) | self | flush_torrent_files :1553 -> torrent_of | :2894, rpcimpl.rs:1138 |
| `on_piece_completed(&mut self)` ~:7274 (1) | self | flush_torrent_files :7289 | :7384 |
| `on_file_completed(&mut self)` ~:7250 (1) | self | close_torrent_file :7254 | :7304 |
| `tr_torrentRemove(tor: &mut)` :4611 (36) | tor | inline remove + free | rpcimpl.rs:469, announcer.rs:4166, difftest session_modes.rs:200, ~70 tests |

- Form: each becomes a raw receiver whose `&mut` steps are statement-scoped on `(*this)` (the A85 `do_idle_work_queued`
  pattern); by-id helpers keep their bodies. 36: `pub unsafe fn tr_torrentRemove(tor: *mut ..)` as tr_torrentStop.
  25: `add_pex(&self)`, 0. Sound only after S5 (C7).
- Budget estimate: 13 fns x (`unsafe fn` +1, net blocks 0..+1) minus merges booked 0 = **+10..+16**; 36: +2 (fn, block);
  25: 0. Tests: 36 changes about 70 call lines in 20 files (each `tr_torrentRemove(torr_mut(p), ..)` -> `unsafe {
  tr_torrentRemove(p, ..) }`, +1 each unless in a block), among them tests/session_test.rs/test_fixtures.rs (B89 files)
  and announcer.rs, rpcimpl.rs: 36 runs after B89 lands. **Needs OWNER ruling (R1).**
- Alternative costed: keep the `&mut self` forms and hand the closure the caller's pointer when inline (the pre-S6
  `SessionPtr::new(tor)` form): removes the table-pointer foreign access only; stop_now still reaches the torrent through
  `swarm.tor`, the cache `torrent_of` and the announcer: not sound. Rejected.

### 3.6 Items 27, 28, CL (stage 8, after B89; needs R1 if > 0)
- Form (plan/execute): cache write methods stop calling tr_ioWrite under `&mut self`; `write_block_in`/`set_limit`/`flush_*`
  return the spans to write (owned bytes + torrent id), and a free fn `cache_execute(session: *mut tr_session, jobs)`
  runs tr_ioWrite with no `&mut Cache` or `&tr_torrents` live, then re-enters the cache to drop written spans. tr_ioWrite
  returns `needs_stop`; the executor calls `stop_by_id` right after it (same point in time: before the writer's next
  step, item 28 order kept). Callers: peer_msgs.rs:4212, webseed.rs:561 (B89), session.rs:7275/:8041/:8051/:8065,
  tests cache_test.rs, cache_session_thread_test.rs, move_test.rs:205, c37_regress.rs:171, bug38c_regress.rs:18.
- Budget: executor 1 block (session deref) per caller class, offset by none: **Δp 0..+2**. Behaviour risk: medium (error
  ordering of cache.009, "the owner is read first"); goldens G27a/b below.

### 3.7 Webseed handle (stage 9, after B89; R3)
- `Core.peer: AtomicPtr<tr_webseed_impl>` (webseed.rs:227) set at :372 from `&mut *this` of the Box; readers
  `with_peer` :253 (`&mut *p`), `publish` :262, `on_idle` :309; cleared in Drop :569. Any `&mut **webseed` (peer_mgr.rs:2979)
  or `request_blocks(&mut self)` (:657) through the swarm's Box pops `Core.peer`. `on_block` (:553) under `with_peer`'s
  `&mut` runs the item-27 chain. `new` (:339) makes `&mut *tor_in` from `swarm.tor` (C3).
- Form: `Core` holds (torrent id, webseed serial); resolution session -> `torrents_.get(id)` -> `swarm_ptr()`
  (peer_mgr.rs:3962) -> webseed by serial. Files: webseed.rs, peer_mgr.rs (:2684-2705, :2979, :3025), tests
  rw10_webseed_golden.rs:194, :418, bug72_regress.rs:55. Budget **Δp 0..+2** (with_peer keeps 1, lookup +1..+2,
  `AtomicPtr` deref -1). UNS-06b (B89) already says "the webseed task owns its state instead of a raw pointer": one home
  must be chosen (R3).

### 3.8 Item-4 raw setters (per fn)
| fn (session.rs) | body | verdict |
|---|---|---|
| SetIncompleteDirEnabled :5921 | `useIncompleteDir__2` lock + field | sound raw; a reference on a foreign thread would race (BUG-15a): stays |
| SetPeerPort :5977, SetDHTEnabled :7135, SetUTPEnabled :7196, SetLPDEnabled :7225 | `set_in_session_thread` (item 7, accepted) | stays |
| SetPeerPortRandom :6020 | `randomPort(&self)` then SetPeerPort | stays |
| SetPexEnabled :7077, SetPortForwardingEnabled :7416 | session-thread closure; port forwarding `set_enabled` -> `stopForwarding` -> natPulse -> mediator -> onAdvertisedPeerPortChanged (raw), no path back to `port_forwarding_` | stays |
| SetDefaultTrackers :7369 | setDefaultTrackers__raw (by design) | stays |
| blocklistSetEnabled :7492 | A88 S3 form | done |
| SetRPCEnabled :7596, SetRPCPort :7621 | `&mut tr_rpc_server` (own Box) across start/stop; server reads `(*session).event_base()` only | stays |
| UseAltSpeedTime, SetAltSpeedBegin/End/Day, UseAltSpeed | item 32 | S1 |
| blocklistSetContent :7522 | item 35b | S3 |
| SetCacheLimit_MB :7265 | item 27 chain | S8 |
Closed as accepted (R5): 14 fns stay raw: no reference form is sound on a caller thread.

## 4. Golden tests (stage 0; appended to tests/rw18_regress.rs, additions only)
Fixture: the A88 helpers `rw19_start`/`rw19_on_session`/`rw19_poll`/`rw19_blocklist_fixture`/`rw19_stop`. Each test
passes on the base. Mutations: applied by script, the named filter run with `scripts/dev.sh cargo test -p libtransmission
--lib <filter>` in the **Linux dev container** (a mutated session may abort; no host run), reverted with `git checkout`,
one log per run (`ci-logs/A92-S0-mutations.log`, site runs `A92-S<n>-mutations.log`). "at S<n>" = on that stage's commit.

| test | pins | stage | mutation (how) | expected kill |
|---|---|---|---|---|
| G32a `rw19b_alt_setter_applies_schedule_inline` | on the session thread: alt callback recorder (is_active, by_user, tr_sessionUsesAltSpeed); Day(0), Begin(0), End(0), UseAltSpeedTime(true): no record; Day(ALL): exactly one record (true, false, true) before the call returns | 1 | base M32a: in `set_weekdays` the field write moved below `update_scheduler()`; at S1 M32b: apply removed at the tr_sessionSetAltSpeedDay site (:6424) | no record |
| G32b `rw19b_alt_use_alt_speed_user_inline` | after G32a's state, UseAltSpeed(false): one record (false, true, false) on return | 1 | base M32c: `set_active` at :6446 queued via `queue_session_thread`; at S1 M32d: the :6446 `set_active__2` given reason Scheduler | M32c: no record on return; M32d: by_user false |
| G32c `rw19b_now_timer_applies_scheduler_change` | after G32b: `rw19b_forget_scheduler_record()` (new `#[cfg(test)] pub(crate)` hook in session_alt_speeds.rs, resets `scheduler_set_is_active_to_`), then `tr_session::on_now_timer(s)` on the session thread: one record (true, false, true); a second on_now_timer: none | 1 | base M32e: `scheduler_set_is_active_to_ = Some(active)` removed in check_scheduler; base M32f: check_scheduler call removed at :4975; at S1 M32g: apply removed at :4975 | M32e: a second record; M32f/M32g: no record |
| G32d `rw19b_session_set_alt_schedule_order` | tr_sessionSet with alt-speed-time-enabled true, day ALL, begin 0, end 0, alt-speed-enabled false: records [(true,false,true),(true,false,true)] (scheduler apply, then the forced LoadSettings set) | 1 | base M32h: in `load` the forced `set_active__2` moved above `update_scheduler`; at S1 M32i: the scheduler apply moved below the forced call in `load` | records [(false,..),(true,..)] |
| G35a `rw19b_reload_blocklists_observer` | blocklist on, observer registered after the fixture load; level1 file rewritten to contain A; tr_sessionReloadBlocklists on the session thread: one record (true, contains A = true) | 3 | base M35a: in `Blocklists::load` the emit moved above `blocklists_ = load_folder(..)`; at S3 M35c: emit removed at the :7462 site | M35a: contains false; M35c: no record |
| G35b `rw19b_set_content_observer` | tr_blocklistSetContent with a file containing A: one record (true, true); with an unreadable file: no record and 0 | 3 | base M35b: emit moved above the push in `update_primary_blocklist`; at S3 M35d: emit removed at the :7531 site; at S3 M35e: emit made unconditional | M35b: contains false; M35d: no record; M35e: a record on the failure call |
| G26b `rw19b_peer_read_flushes_overlapping_cache` | session torrent with cache limit > 0: `write_block_in` block 0 (pattern bytes), then a read through `read_block_slice` of an overlapping range at a different offset returns the pattern and the cache holds no block 0 afterwards | 2 | base M26a: `flush_range` removed from `Cache::read`; at S2 M26c: `flush_range` given `tor_id + 1` | wrong bytes |
| G30 `rw19b_add_torrent_from_new_registers_root` | tr_torrentNew: `torrents_.get(id)` equals the returned pointer, swarm keyed (`swarm_ptr()` non-null), queue position set (with A88 G3). Provenance itself is not visible natively: evidence is full ASan + review | 5 | at S5 M30a: the addTorrent call moved below `init_load_resume_` | resume-loaded peers (add_pex during load) find no swarm: `swarm_ptr()` null at the resume hook; G3 also fails |
| G36 `rw19b_remove_on_session_thread_is_inline` | `tr_torrentRemove` inside `rw19_on_session`: the table no longer holds the id on return | 7 | base M36: `run_for_torrent_with` replaced by `queue_session_thread` in tr_torrentRemove | id still present |
| G15 `rw19b_metainfo_completion_order` | magnet torrent: metadata pieces set, the queued completion runs: got_metainfo_ observer runs before `onMetadataCompleted`'s announce, then the dirty/edited tail (records in order) | 6 | base M15: in `set_metainfo_raw` the drain moved below `set_metainfo_session_` | order swapped |
| G27a/b `rw19b_cache_write_error_stops_owner` / `.._other_torrent` | read-only download dir: a write failure stops the writer (inline) and reports another torrent's span to that torrent (cache.009) | 8 | at S8 M27a: executor calls stop after the next write; M27b: other torrent's error returned to the writer | is_running true / wrong error |

Miri (session-less, pure Rust; `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` in the container; base run expected
to show the Stacked Borrows error, after the stage rc 0):
- `rw19b_miri_alt_setter_reads_owner` (S1): boxed `tr_session_alt_speeds` with a stub mediator reading the owner through the
  raw root; base: `(*p).set_weekdays(ALL)` with scheduler on (the session's form); S1: `set_weekdays_decide` + `set_active__2`.
  Depends on Miri's `localtime_r` shim; if Miri reports it unsupported, record it and keep the next test as the evidence.
- `rw19b_miri_alt_use_alt_speed_reads_owner` (S1): base `(*p).set_active(true, User)`; S1 `set_active__2(p, ..)`. No libc.
- `rw19b_miri_alt_mediator_reenters` (S1, 32c): the stub's `is_active_changed` calls `set_active__2(owner, !a, User,
  false)` once; base: trait `&mut self` -> Miri error; after: rc 0.
- `rw19b_miri_blocklists_load_emit_reads_through_raw` (S3): `Blocklists::load` of an empty temp folder (base) vs
  `load_quiet` + `emit_changed` (S3) with the A88 raw-reading observer. Needs `-Zmiri-disable-isolation` only if miri.sh
  does not already pass it (check at code time; else use a non-existent folder: `load_folder` then reads nothing).
- Not under Miri (libevent session, FFI): every G* test; S2 cache path (cache needs a registered torrent, which needs a
  session; C7 makes table pointers invalid until S5 anyway).

## 5. Stages (ordered by reach; one stage = one commit)
Each stage runs before and after: its goldens, filters `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17` plus its own, its site mutations, and records count-unsafe per file. A stage whose measured Δp
exceeds its row by more than +1 stops for the COORD.

| S | items | files (crates/libtransmission/src/) | Δp booked (m) | Δt | goldens / Miri | extra filters | wait for |
|---|---|---|---|---|---|---|---|
| 0 | goldens G32a-d, G35a-b, G26b + 4 Miri; the G32c `#[cfg(test)]` hook | tests/rw18_regress.rs, session_alt_speeds.rs (hook only) | 0 | +24..+34 | base mutations M32a, c, e, f, h; M35a, b; M26a; Miri base | `rw19b` | - |
| 1 | 32, 32c | session_alt_speeds.rs, session.rs, tests/rw18_regress.rs (Miri call lines, Rw19AltStub signature), tests/session_alt_speeds_test.rs, tests/phase6_regress.rs | **0** | 0 | G32a-d; M32b, d, g, i; Miri 3x rc 0 | `alt_speed phase6 rpc` | - |
| 2 | 26b, R0 | cache.rs, peer_msgs.rs, inout.rs, session.rs, torrent.rs, tests/cache_test.rs | **0** | 0 | G26b; M26c | `cache inout peer_msgs` | - |
| 3 | 35, 35b | session.rs, blocklist.rs, tests/rw18_regress.rs (Miri call line) | **0** | 0 | G35a-b, G1a-c (A88); M35c, d, e; Miri rc 0 | `blocklist rpc` | B86 landed (blocklist.rs) |
| 4 | Q, Qs, L1, L2, A3, 26a | torrent_queue.rs, torrent.rs, session.rs, peer_io.rs, peer_mgr.rs, peer_msgs.rs | **0 (m -1)** | 0 | none (no order change; reviewer diff; G3 of A88 pins addTorrent order) | `torrent_queue queue peer_io handshake` | B86 landed (peer_mgr.rs) |
| 5 | 30 | torrent.rs, (session.rs comment) | +2..+3 | 0 | G30, M30a | `resume torrents` | R1 |
| 6 | 15, 15b | torrent_magnet.rs, torrent.rs, tests/bug86_regress.rs (:355) | +3..+6 | +1 | G15, M15 | `magnet bug86` | R1; after S5 |
| 7 | 24, 36, 25, 16 (C3 site) | torrent.rs, inout.rs, resume.rs, peer_mgr.rs, peer_msgs.rs, rpcimpl.rs, announcer.rs, tools/difftest session_modes.rs, ~20 test files incl. session_test.rs/test_fixtures.rs | +12..+19 | +3..+70 | G36, M36; A88 G4-G6 | `announcer rpc difftest` | R1; after S5, B89 |
| 8 | 27, 28, 26d, CL | cache.rs, inout.rs, session.rs, peer_msgs.rs, webseed.rs, cache tests | 0..+2 | 0..+2 | G27a-b, M27a-b | `webseed bug38c` | after B89; R1 if > 0 |
| 9 | W | webseed.rs, peer_mgr.rs, tests/rw10_webseed_golden.rs, tests/bug72_regress.rs | 0..+2 | 0 | rw10 goldens (existing), GS webseed scenario | `webseed rw10 bug72` | after B89; R3 |

Totals: wave 1 (S0-S4) production 1194 -> 1194 booked (1193 measured); all stages: +17..+34 booked if R1 accepts all of
S5-S9. Batch gates (COORD): G0, full ASan, GS, GPe (S2, S4 peer_msgs/peer_mgr), GRPC (S1, S3: RPC alt-speed and
blocklist-update bytes must be identical), docker-ci + amd64 at batch end.

## 6. Wave 1 (S0-S4)
Proposal: S0, S1, S2 start at once (no held file); S3, S4 after B86 lands. Paste form for target/sched/inflight-A.txt:
```
A92-RW19b S0: crates/libtransmission/src/tests/rw18_regress.rs (rw19b_* goldens + 4 Miri tests appended; additions only) crates/libtransmission/src/session_alt_speeds.rs (#[cfg(test)] hook only)
A92-RW19b S1: crates/libtransmission/src/session_alt_speeds.rs crates/libtransmission/src/session.rs(4963-4980,6340-6450) crates/libtransmission/src/tests/session_alt_speeds_test.rs crates/libtransmission/src/tests/phase6_regress.rs crates/libtransmission/src/tests/rw18_regress.rs
A92-RW19b S2: crates/libtransmission/src/cache.rs crates/libtransmission/src/peer_msgs.rs(4755-4770) crates/libtransmission/src/inout.rs(441-480) crates/libtransmission/src/session.rs(8060-8070) crates/libtransmission/src/torrent.rs(4327-4345) crates/libtransmission/src/tests/cache_test.rs
A92-RW19b S3 (after B86 lands): crates/libtransmission/src/blocklist.rs crates/libtransmission/src/session.rs(4930-4945,5224-5262,7455-7535) crates/libtransmission/src/tests/rw18_regress.rs
A92-RW19b S4 (after B86 lands): crates/libtransmission/src/torrent_queue.rs crates/libtransmission/src/torrent.rs(1980-2005) crates/libtransmission/src/session.rs(1995-2000,8420-8440) crates/libtransmission/src/peer_io.rs(945) crates/libtransmission/src/peer_mgr.rs(1485-1540,1566) crates/libtransmission/src/peer_msgs.rs(2635-2645)
A92-RW19b NOT (wave 1): web.rs webseed.rs rpcimpl.rs announcer.rs transmission.rs tests/session_test.rs tests/test_fixtures.rs tests/mod.rs crates/daemon/*
A92-RW19b records: DEVIATIONS.md DECISIONS.md LEDGER.csv docs/audit/PLAN-units-rewrites.md(RW-19b) docs/audit/batches/A92/* ci-logs/*A92*
```
Union: session_alt_speeds.rs session.rs cache.rs peer_msgs.rs inout.rs torrent.rs blocklist.rs torrent_queue.rs peer_io.rs
peer_mgr.rs; tests rw18_regress.rs session_alt_speeds_test.rs phase6_regress.rs cache_test.rs. Re-check with `cargo
check --workspace --tests` at each stage; a forced file outside the list stops the stage.

Overlaps:
| file | other holder | lines | handling |
|---|---|---|---|
| session.rs | B89-U6 forced caller lines (WebMediator session.rs:599-660, `fetch` :780) | ours 1995-2000, 4930-4980, 5224-5262, 6340-6450, 7455-7535, 8060-8070, 8420-8440: disjoint | D-647 same-file pattern; **OWNER ruling R4**; whoever integrates second rebases |
| rpcimpl.rs | B89-U6 (:1290-1462); UNS-07b fixer | wave 1 does not edit it | - |
| torrent.rs | UNS-07b fixer (rename path ~:7780-7920) | ours 1980-2005, 4327-4345 | stacked in-cell (RW-19b code on UNS-07b), no ruling |
| blocklist.rs, peer_mgr.rs | B86 (gated, held until it lands) | - | S3, S4 start after B86 is on `port` |
| tests/mod.rs, session_test.rs, test_fixtures.rs | B89 | not edited | - |
| peer_msgs.rs, cache.rs, inout.rs | none (inflight-B) | - | - |

## 7. Rulings asked (the COORD forwards; S0-S2 start without them)
- R1 production unsafe rises (D-685: may only fall): S5 item 30 +2..+3, S6 items 15/15b +3..+6, S7 items 24/36 +12..+19,
  S8 items 27/28 0..+2, S9 webseed 0..+2. These are the only sound forms found (raw receivers on a re-entrant chain; the
  rejected alternatives are deferral = behaviour change, D-690, and pointer hand-over = not sound, sec. 3.5). Options per
  stage: (a) accept the rise, (b) close as accepted-as-recorded (native behaviour is upstream's; UB is Stacked-Borrows-only).
  Recommend (a) for S5 (provenance root of every table pointer) and S6/36 (frees under a protector), (b) or later for the
  rest of S7.
- R2 drop the UNS-07 goal "`tr_torrents` owns `Box<tr_torrent>`, `remove` returns the Box": an owning Box retags on
  every move and kills the table/swarm/closure pointers; the only sound owner (`NonNull` + Drop) moves the
  `Box::from_raw` blocks (D-685: 0) with no soundness gain.
- R3 webseed peer handle: one home, UNS-06b (B89, whose text already says "the webseed task owns its state instead of a
  raw pointer") or RW-19b S9 after B89.
- R4 D-647 exception for session.rs between A92 wave 1 and B89-U6 (disjoint lines, table above).
- R5 close as sound: items 16 (except the C3 site at peer_mgr.rs:4298, kept in S7), 18, 26a (done in S4 as a `&*`),
  26c, queue `set_pos`, and the 14 item-4 setters of sec. 3.8.
- New items recorded here (home RW-19b): 35b, 26b, 36, 15b, and the `start(&mut self)`/`tr_torrentSetDownloadDir(&mut)`
  rows of sec. 3.5.
