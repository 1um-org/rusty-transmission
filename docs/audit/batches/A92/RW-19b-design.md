# RW-19b design r3 (A92, designer 92-D3 opus; no code)

Base: branch A92-RW at f3c2ce21 (A88 + B86). Rust lines are of that base, `crates/libtransmission/src/` unless named.
r1: fbf07eb3. Review: `RW-19b-design-review.md` (fe383f24, FIX, F1-F22); every finding is resolved in sec. 9, none disputed
(two counts corrected: F17, and the verify-path scope of F1, sec. 3.3). r2 (502e8fd7) adds two findings of its own (26e, 26f).
r3: review r2 `RW-19b-design-review-r2.md` (6b76d458, FIX, N1-N12); all 12 applied after a check in the code at f3c2ce21,
none disputed (sec. 10).
Entry: `docs/audit/PLAN-units-rewrites.md` "### RW-19b" with its Adds (D-19038, D-19043); `../A88/RW-19-design.md`
(item numbers, sec. 2/4/5/8), `../A88/RW-19-code-note.md`, `../A88/UNS-07-plan.md` (items 1, 3), D-685 (counting only:
unsafe moved into a helper is not booked as removed).
Unsafe base (scripts/count-unsafe.sh at f3c2ce21): total 1809 = production 1194 + tests 615. session.rs 266,
torrent.rs 178, peer_mgr.rs 179, peer_msgs.rs 33, peer_io.rs 42, session_alt_speeds.rs 8, cache.rs 1, inout.rs 3,
torrent_magnet.rs 5, torrents.rs 4, webseed.rs 11, rw18_regress.rs 33.
Out of scope: the rename path (UNS-07b, stacked below RW-19b code); in wave 1 also web.rs, webseed.rs, rpcimpl.rs,
announcer.rs, torrent_magnet.rs, resume.rs, tests/session_test.rs, tests/test_fixtures.rs, tests/mod.rs, crates/daemon/*.

## 0. Verdict
- 26 items traced (sec. 2). New in r1: 35b, 26b, 36. New in r2: **26e** (inout.rs:413 whole-session `&mut` under the
  protected `reg: &tr_torrents` of every Cache method: UB at every cache disk read or write), **26f** (session.rs:8040,
  :8050, :8064 `&mut self` session receivers across the flush), F18 `freeTorrent(Box)` (the `doomed_` observers and
  `remove_swarm`/`removeTorrent` re-reach the torrent through the table pointer: a foreign access under the Box
  parameter's protector; r3 N12), F17 `tr_torrentStart`/`StartNow`.
- Item 32: decision-returning form, **Δp 0** (sec. 3.1). Item 26b: the flush writes the caller's own torrent through the
  caller's reference (no torrent `&mut` on the caller-own flush success paths; error paths: sec. 3.3 "Residual", S8),
  **Δp 0** (sec. 3.3). Item 25: the lock and session are read from the `tor` argument, **Δp -1** (sec. 3.5), moved into
  wave 1 (S4).
- Wave 1 = S0, S1, S2, S3a, S3b, S4 (S3 split per F8): production **-1 booked** (1194 -> 1193), **-3 measured**
  (1194 -> 1191: S2 -2, S4 -1; r3 N7, N11); tests +24..+34 booked (S0 goldens and Miri), -2 measured in S2. No wave-1
  stage raises production unsafe.
  **Wave 1 needs no OWNER ruling.** S0, S1, S2, S3a start at once; S3b and S4 wait until B86 is on `port`
  (blocklist.rs, peer_mgr.rs). R4 of r1 is dropped (F7: B89-U6 does not touch session.rs).
- Later stages S5-S9 (items 30, 15/15b, 24 + Start/StartNow, 36, F18, 16-C3, 27/28/CL/26d and the read-path flush error,
  webseed handle) raise production by **+24..+40 booked** in total if all are accepted: OWNER ruling R1 per stage (sec. 7).
- Sound as is, to be closed (R5): 18, 26a, 26c, queue `set_pos`, the 11 raw item-4 setters; item 16 except the C3 site
  "sound given S5" (F20).
- Behaviour change: none in any stage (same calls, same order, inline runs stay inline).

## 1. Shared constraints (A88 C1-C5 hold; additions)
- C1-C5 as `../A88/RW-19-design.md` sec. 1 (re-entry, inline runs, provenance, order, D-685 counting).
- C6 `run_for_torrent_with` (torrent.rs:4327-4345) looks the torrent up with `(*session).torrents().get(id)`, and
  `torrents(&mut self)` (session.rs:1977) write-retags the whole session (`torrents_` :3696 included). Any caller that
  holds a protected `&tr_torrents` or `&tr_session` is popped by every by-id run (the Cache is in its own Box,
  `cache: Option<Box<Cache>>` :3691, and is not covered; F13). The same holds for every `torrents()`/`torrent_queue()`
  use (sec. 3.9). Fixed by place access: R0 in S2, the rest in S4.
- C7 table-pointer provenance (item 30): the pointer stored by `addTorrent` (torrent.rs:4889, `self as *mut Self` under
  `init_dirs_(&mut self)`, under `(*tor).init(ctor)` :5223) is popped by the next write through the `Box::into_raw`
  root (:5221). Until S5, a Miri run sees every table-pointer use as UB (run_for_torrent, `torrent_of` cache.rs:58-61,
  on_blocklists_changed, `Box::from_raw` :4686). No torrent-side Miri test is planned before S5.
- C8 track files: wave 1 avoids the out-of-scope list above. Goldens are appended to tests/rw18_regress.rs as `rw19b_*`
  (no mod.rs line; filter `rw19b` selects exactly them; `rw19` also matches them).
- C9 L2: no assert, unwrap or `RefCell` borrow added on the session thread or in an `extern "C"` callback. Goldens run
  all their steps in **one** session-thread closure, which ends by taking a snapshot of the records; asserts run on the
  test thread on that snapshot (sec. 4, F4).
- C10 session-pointer fns: a `pub(crate)` safe fn over `*mut tr_session` with one internal block is the existing crate
  form (`stop_by_id` torrent.rs:4593, `run_for_torrent`, `run_for_torrent_with`): the session outlives all crate code that
  holds its pointer. It is used in S2 for session receivers only. Torrent pointers are freed at run time
  (tr_torrentRemove), so a raw torrent receiver stays an `unsafe fn` (S5-S7).

## 2. Items
Δp/Δt = production/test unsafe keywords, booked (D-685); "m" = measured where it differs. S = stage (sec. 5).

| # | item | path traced (who holds what across which re-entry) | verdict | form | S | Δp | Δt |
|---|---|---|---|---|---|---|---|
| 32 | alt-speed `&mut self` set | sec. 3.1 | UB: inline `update_bandwidth` `&mut tr_session` (session.rs:4034) over the protected `&mut tr_session_alt_speeds` | decision returned, raw apply | 1 | 0 | in S0 |
| 32c | alt mediator `&mut self` (session.rs:261, :6204; trait session_alt_speeds.rs:294) | user alt callback (inline, :6224-6232) -> tr_sessionUseAltSpeed -> `set_active__2` -> 2nd `&mut` of the mediator Box contents while the first is protected (session_alt_speeds.rs:679-681) | UB on re-entry from the callback | trait `is_active_changed(&self)` (`time` unchanged) | 1 | 0 | 0 |
| 35 | `initImpl_head(&mut self)` across the blocklist load emit | session.rs:4938 -> :5224 -> :5254 `blocklists_.load` -> blocklist.rs:1259 emit -> peer_mgr.rs:3808 `on_blocklists_changed` reads `(*self.torrents_)` :3814 (pointer stored by tr_peerMgrNew peer_mgr.rs:4014 from tr_session::new session.rs:8350, before init) | UB at **every tr_sessionInit** | load and version log move to the caller on the root (session.rs only; at init the table is empty, so the observer reads no `blocklists_` byte under `load`'s `&mut`) | 3a | 0 | in S0 |
| 35b | `Blocklists::load(&mut self)` :1252 / `update_primary_blocklist(&mut self)` :1333 across `changed_.emit` (:1259, :1378) | callers tr_sessionReloadBlocklists session.rs:7462, tr_blocklistSetContent :7531 (RPC `blocklist-update` rpcimpl.rs:1381), init (after S3a) -> observer reads `&*self.blocklists_` (peer_mgr.rs:3835) | UB whenever a torrent has peers | `load_quiet(&mut self)`, `update_primary_blocklist_quiet(&mut self, ..) -> Option<usize>`, `emit_changed(&self)` at the callers | 3b | 0 | in S0 |
| 26b | cache flush of the caller's own torrent | (i) peer read peer_msgs.rs:4762-4770 `read_block_slice(.., tor_ref, ..)` -> `read` cache.rs:213 (`tor` protected) -> `flush_range` :227 -> `write_span` :102 -> `torrent_of` :58-61 `&mut` of the **same** torrent; (ii) `on_file_completed(&mut self)` torrent.rs:7252 -> `close_torrent_file(.., tor: &tr_torrent, ..)` session.rs:8064 -> `flush_file` -> same; (iii) `flush_torrent_files` from `on_piece_completed`/`set_sequential_download_queued(&mut self)` torrent.rs:7289, :1553 -> same | UB: (i) on a peer request that crosses a block boundary while a block it covers is cached and is not served whole from one cached block (cache.rs:216-221; aligned whole-block requests never flush, sec. 3.3); (ii) at every file completion with cached blocks; (iii) at sequential-mode piece completion | the flush writes spans of the caller's torrent through the caller's reference (`own`, after today's cache.007 registry check), `tr_ioWrite` split into IO (`&tr_torrent`) and error apply; signatures of `read`/`read_block_slice`/`flush_file`/`flush_torrent_in` unchanged, new `flush_torrent_own` for 26f | 2 | 0 | 0 |
| 26e | inout.rs:413 `&mut *tor.session` (new, r2) | every `tr_ioRead`/`tr_ioWrite` from the Cache (cache.rs:111, :201, :227) runs under the protected `reg: &tr_torrents` (= `&(*s).torrents_`, inline in the session) of `read`/`flush_range`/`write_span`/`write`; the whole-session Unique retag writes the `torrents_` bytes | UB at **every cache disk read or write** (peer reads that miss, verify reads that miss, every flush and trim) | `read_or_write_piece` borrows only `open_files_`, `session_stats_` (`&mut`) and reads two `settings_` fields, in its existing block; `get_fd`/`read_or_write_bytes` take that `IoSession` | 2 | 0 | 0 |
| 26f | session.rs:8040 `flush_torrent_files`, :8050 `close_torrent_files`, :8064 `close_torrent_file` (`&mut self`) (new, r2) | the session `&mut self` is protected across the flush; the IO's access to `open_files_` through `tor.session` (26e form) or the whole session (base) is a foreign access to it | UB at every flush through these fns | `pub(crate) fn f(this: *mut tr_session, tor: &tr_torrent, ..)` (C10), place borrows of `cache`, `torrents_`, `open_files_` | 2 | 0 (m -2) | 0 (m -2) |
| R0 | C6 by-id lookup | torrent.rs:4339 `(*session_p.get()).torrents().get(id)` | write retag of the whole session under callers' protected shares | `(*session_p.get()).torrents_.get(id)` (shared retag of the field), existing block | 2 | 0 | 0 |
| 26b' | peer_msgs.rs:4762 `&mut *self.base.base.session` for the cache read | local whole-session Unique; callers above not traced | narrowing, zero cost | place borrows `(*s).cache`, `&(*s).torrents_` in the existing block | 2 | 0 | 0 |
| Q | queue `get_pos(&mut self)` (torrent_queue.rs:233), `queue_position(&self)` torrent.rs:1982 via `torrent_queue(&mut self)` session.rs:1997 | `get_pos` only touches Vecs (sound); `torrent_queue()` write-retags the session under any caller holding `&tr_session` | UB only under a protected session share | `pos_cache_: Cell<Vec<usize>>`, `get_pos(&self)` takes the Vec, works, puts it back on every return path (no panic path; F10); `remove(&mut self)` (torrent_queue.rs:205-206) uses `self.pos_cache_.get_mut()` (no take/put on `&mut` paths; it is the only other user); `queue_position` = `(*self.session).torrent_queue_.get_pos(self.id())` in its existing block (place form: a shared retag of the one field, not of the whole session; r3 N7) | 4 | 0 | 0 |
| Qs | queue `set_pos` / `set_queue_position` (torrent.rs:1994-2005) | Vec work and `mark_changed` (:7961) | sound | `(*self.session).torrent_queue_.set_pos` place access | 4 | 0 | 0 |
| C6s | the other `torrents()`/`torrent_queue()` sites (F9) | sec. 3.9 | as C6 | place access in each existing block | 4 | 0 | 0 |
| L1 | peer_io.rs:945 SAFETY text | `timerMaker(&self)` session.rs:1895 | stale comment | text "`&tr_session` call in `new` (`timerMaker`)" | 4 | 0 | 0 |
| L2 | peer_mgr.rs:1566 `timer_maker_: NonNull<dyn TimerMaker>` built by `cast_mut()` (:1492), read by `as_ref` (:1537) | read only, own Box | sound; type says "mutable" | field `*const (dyn TimerMaker + 'static)`, read in the existing :1537 block | 4 | 0 | 0 |
| A3 | addTorrent `(*this).torrents().add(tor)` session.rs:8428 | transient `&mut tr_session` | sound, wide retag | `(*this).torrents_.add(tor)` | 4 | 0 | 0 |
| 26a | peer_msgs.rs:2642 `&mut *session` for timerMaker | unprotected local; `timerMaker(&self)` | sound | `&*session` (existing block) | 4 | 0 | 0 |
| 25 | `add_pex(&mut self)` torrent.rs:490 -> `tr_peerMgrAddPex` peer_mgr.rs:4374 | reads torrent bytes through `swarm.tor`: `s.session_lock()` -> `tr_swarm::unique_lock` :2130 -> `(*this).tor`, and `ensure_info_exists` :2414, :2418 `(*self.tor).session`, while `add_peers(tor: &mut)` resume.rs:182, `load_peers`, `init_load_resume_(&mut self)`, `on_tracker_response_queued(&mut self)` torrent.rs:7084 are protected (F14) | UB on every resume with peers and every tracker response with peers | lock from the argument (`tor.session_lock()`, torrent.rs:475, safe), `ensure_info_exists(&mut self, session: *mut tr_session, ..)` gets `tor.session`; `add_pex` unchanged | 4 | -1 | 0 |
| 26c | peer_msgs.rs:3952 `on_dht_port` -> `maybe_add_dht_node` session.rs:3151 -> tr_dht.rs:632 -> `dht_sendto` (tr_dht.rs:451) | mediator is its own Box; no path back | sound | close (R5) | - | | |
| 26d | peer_msgs.rs:4207 `client_got_block` -> `write_block_in` (cache.rs:271) | error path = item 27/28 chain | UB on write error | with 27/28 | 8 | | |
| 16 | `tr_swarm.tor` (stored peer_mgr.rs:2155; 35 readers) | only :4298 forms `&mut *(*swarm).tor` (`on_handshake_done`); pump path reads `&tr_torrent` | sound given S5 (C7), except C3 at :4298 (`tr_peerMsgsImpl::new(torrent: &mut)` stores `tor_` from a transient `&mut`) | :4298 passes the raw pointer; `new` takes `*mut tr_torrent` | 7 | 0..+1 | 0 |
| 18 | `tr_swarm.manager` pulses | raw receivers (:5744, :6161, :6487); the UB at those emits is torrent-side (`start` :4231, `tr_torrentRemove` :4611) | sound given S5 | close (R5) | - | | |
| 15 | metadata completion `&mut` chain | torrent_magnet.rs:742-749 queued `(*tor).on_have_all_metainfo()` :616 (`&mut`) -> `use_new_metainfo` :524 -> `set_metainfo` torrent.rs:5155 -> `set_metainfo_raw` :5162 -> `onMetadataCompleted` :5134 -> completeness callback -> `tr_torrentRemove` frees the torrent under 4 protectors | UB (dealloc under protector) | raw `on_have_all_metainfo(this)`, `use_new_metainfo` = `&mut` prepare + raw `set_metainfo_raw`; also torrent_magnet.rs:744 place access (C6) | 6 | +3 | 0 |
| 15b | `tr_torrentSetMetainfoFromFile(tor: &mut)` torrent.rs:3384 -> `use_metainfo_from_file` torrent_magnet.rs:401 | as 15 | UB (dealloc under protector) | `pub unsafe fn(tor: *mut ..)` | 6 | +3 | +1 |
| 30 | table pointer from `init_dirs_` | sec. 3.4 | C7 + BUG-86 free under `init`'s protectors | raw `init(this)`; addTorrent gets the root | 5 | +3..+4 | 0 |
| 24 | `&mut self` / `&mut` callers across inline by-id runs | sec. 3.5 (12 fns incl. Start/StartNow) | UB (protected `&mut` re-reached through the table; free under protector where a completeness callback runs) | raw receivers | 7 | +14..+19 | +0..+14 |
| 36 | `tr_torrentRemove(tor: &mut)` torrent.rs:4611 | inline `run_for_torrent_with` :4626 -> `tr_torrentRemoveInSessionThread` -> `freeTorrent` :4164 -> `Box::from_raw` :4686 | UB (dealloc under protector) | `pub unsafe fn(tor: *mut)` | 7 | +2 | +0..+63 |
| F18 | `freeTorrent(tor: Box<tr_torrent>)` torrent.rs:4164 | the Box argument carries a weak fn-entry protector for the whole call (a weak protector permits the dealloc at :4218, so the free itself is not the UB); the `doomed_` observers (:4186) and `remove_swarm` (:4194)/`removeTorrent` (:4200) re-reach the torrent through the table pointer, a foreign access that pops the protected Box tag (in LLVM terms: an access through another pointer under a `noalias` Box argument) | UB (foreign access under the Box parameter's protector) at every free | `unsafe fn freeTorrent(tor: *mut tr_torrent)`; id read folded into the `unique_lock` block; callers :4686, test :8284 pass the raw pointer | 7 | +1..+2 | 0 |
| 28 | `tr_ioWrite(tor: &mut)` inout.rs:531 -> `stop_mut` :546 inline | stop_now through the table under `tor` | UB on write error | sec. 3.6 | 8 | 0..+2 | 0 |
| 27 | Cache write chain `write_block_in` -> `write` -> `trim` -> `flush_biggest` -> `write_span` -> tr_ioWrite; also the read-path flush error (`read` -> `flush_range` -> error apply, F22c) | on error: `close_torrent_files` forms a 2nd `&mut Cache` | UB on write error | sec. 3.6 (plan/execute) | 8 | (in 28) | 0..+2 |
| CL | tr_sessionSetCacheLimit_MB session.rs:7265 -> `set_limit` -> trim | as 27 | UB on write error | with 27 | 8 | 0 | 0 |
| UB1 | `tr_torrents` owning `Box<tr_torrent>` (UNS-07 rest 1) | an owning Box retags on every move and kills all raw pointers (F18 is a live instance) | drop the goal (R2) | - | - | | |
| W | webseed task raw pointer | sec. 3.7 | likely UB | peer handle (R3: home RW-19b S9) | 9 | 0..+2 | 0 |
| 4 | item-4 raw setters (19) | sec. 3.8 | 11 stay raw (sound), 1 done (A88 S3), 7 move (5 with 32, 1 with 35b, 1 with CL) | close the 11 (R5) | - | | |

## 3. Traces and forms

### 3.1 Item 32 (S1)
Every path ends in `set_active__2` (session_alt_speeds.rs:668) -> `mediator_.is_active_changed` (:681) ->
session.rs:6204 -> `run_in_session_thread` :6236, inline on the session thread (C2) -> `(*session).update_bandwidth`
(:4034, `&mut tr_session`, a write over `alt_speeds_`) -> `active_speed_limit(&self)` reads `alt_speeds_` -> the user
`alt_speed_active_changed_func_` (:6224).

| entry (thread, reach) | protected `&mut tr_session_alt_speeds` | site |
|---|---|---|
| on_now_timer, every second (session) | `check_scheduler` :625 -> `set_active` :647 -> :455 | session.rs:4975 |
| tr_sessionUseAltSpeed: RPC `alt-speed-enabled` (rpcimpl.rs:1770), daemon, clients | `set_active` :455 | session.rs:6446 |
| tr_sessionUseAltSpeedTime (rpcimpl.rs:1790) | `set_scheduler_enabled` :343 -> `update_scheduler` :612 -> `check_scheduler` | session.rs:6350 |
| tr_sessionSetAltSpeedBegin/End/Day (rpcimpl.rs:1777, :1784) | `set_start_minute` :364 / `set_end_minute` :384 / `set_weekdays` :404 -> `update_scheduler` | session.rs:6375, :6399, :6424 |
| `load` (raw since A88 S3; from setSettings session.rs:5324) | statement-scoped `(*this).update_scheduler()` :565 | session_alt_speeds.rs:565 |

Options costed:

| option | production | tests | notes |
|---|---|---|---|
| **A (chosen): return the decision** | **0** | 0 (+ goldens) | `scheduler_change` is already pure (:655); the raw callers apply with `set_active__2` on the field place in their existing blocks |
| B: seven `unsafe fn` receivers | +9 | +23: session_alt_speeds_test.rs:223, :251-257, :269-307, :330-349, phase6_regress.rs:35-36, :100-103 each need a block | breaks the 1:1 test text |
| C: queue the mediator call | 0 | 0 | behaviour change (D-690): the callback would run after the setter returns; rejected |

Form A (session_alt_speeds.rs):
- `pub(crate) fn check_scheduler_decide_(&mut self) -> Option<bool>`: today's check_scheduler body (enabled test,
  `mediator_.time()`, `scheduler_change`, the log, `scheduler_set_is_active_to_ = Some(active)`), returning `Some(active)`
  where `set_active(active, Scheduler)` stood. Its `//|` lines stay in place; the `set_active` line gets `[deviation:
  session_alt_speeds.009]`.
- `fn update_scheduler(&mut self) -> Option<bool>` = update_minutes, reset, `check_scheduler_decide_()`.
- `#[must_use] pub(crate) fn set_scheduler_enabled_decide(&mut self, bool) -> Option<bool>`, `set_start_minute_decide`,
  `set_end_minute_decide`, `set_weekdays_decide`: field write, then `update_scheduler()`, same order.
- The upstream `&mut self` API stays for standalone objects (upstream tests): `check_scheduler`, `set_scheduler_enabled`,
  `set_start_minute`, `set_end_minute`, `set_weekdays` = decide + `if let Some(a) = d { self.set_active(a, Scheduler) }`.
  Doc line on each: the session's field goes through the decide form.
- `set_active__2` becomes `pub(crate)` (visibility only).
- `load`: `let d = (*this).update_scheduler(); if let Some(a) = d { Self::set_active__2(this, a, Scheduler, false) }`
  then today's forced `set_active__2(this, (*this).settings_.is_active, LoadSettings, true)`, one existing block.
- 32c: only `tr_session_alt_speeds__Mediator::is_active_changed` takes `&self` (session.rs:261, :6204 hold only
  `session_: *mut tr_session`). `time` keeps `&mut self` (no re-entry under it), which keeps the changed test lines to
  five (D-697 list): session_alt_speeds_test.rs:43 (mock inherent `is_active_changed`), :54 (mock inherent `time`, called
  from :43; its state is a `Cell`), :127 (trait impl); phase6_regress.rs:20; rw18_regress.rs:1149 (A88 `Rw19AltStub`).
  The new S0 stub `Rw19bReenterStub` changes its signature line too (sec. 4). DEV row session_alt_speeds.007 text.

Callers (session.rs, each in its existing block, `p = addr_of_mut!((*session).alt_speeds_)`):
- :4975 on_now_timer: `let d = (*this).alt_speeds_.check_scheduler_decide_(); if let Some(a) = d {
  tr_session_alt_speeds::set_active__2(addr_of_mut!((*this).alt_speeds_), a, Scheduler, false) }`.
- :6350, :6375, :6399, :6424: the same with the matching `*_decide` call. :6446: `set_active__2(p, enabled, User, false)`.
- rpcimpl.rs unchanged (it calls the raw C-API fns; `sess_set!` passes a raw `tgt`, rpcimpl.rs:301-321).

Sound: no `&mut tr_session_alt_speeds` is protected across the mediator; the decide `&mut` ends with its statement; the
mediator call borrows only the mediator Box contents (`&self` after 32c), so a re-entering callback forms a second shared
reference only. Order: log -> record -> set_active, unchanged; `load` keeps scheduler-apply before the forced set.
Budget: **Δp 0** (new code in existing blocks; no new fn is `unsafe`).

### 3.2 Items 35 (S3a), 35b (S3b)
- 35: the peer manager exists from tr_session::new (:8350 tr_peerMgrNew -> peer_mgr.rs:4014 stores `addr_of_mut!` of
  `torrents_`/`blocklists_`, :3697 registers the observer), so the init load emit reaches `on_blocklists_changed`
  (:3808), which reads `(*self.torrents_)` (:3814) by a foreign tag while `initImpl_head`'s `&mut self` is protected.
- S3a form (session.rs only): initImpl_head ends after `tr_logSetQueueEnabled`; its `//|` lines for the load and the
  version log stay in place with `[deviation: session.610]`. The caller at :4938, in its existing block, on the root:
  `let lock = (*session).initImpl_head(&data); let en = (*session).blocklist_enabled();
  (*session).blocklists_.load(&(*session).blocklist_dir_, en); tr_logAddInfo!(<the version line, as :5256>);
  tr_session::setSettings(session, &data.settings, true); tr_utp_init(session); drop(lock);`.
  Same statements, same order, same guard span. `load`'s `&mut Blocklists` stays protected across its emit, which at
  init is sound: the table is empty, so the observer reads `torrents_` only (a different field) and no `blocklists_` byte.
- S3b form, blocklist.rs (after B86 lands): `load` -> `load_quiet(&mut self, folder, is_enabled)`;
  `update_primary_blocklist` -> **`update_primary_blocklist_quiet(&mut self, external_file, is_enabled) -> Option<usize>`**
  (`None` = today's early `return 0U`, no emit; `Some(n)` = pushed or replaced, the caller emits, then returns `n`; F12).
  The `//| changed_.emit();` lines stay in place with `[deviation: blocklist.108]`. `emit_changed(&self)` exists
  (blocklist.rs:1241, A88).
- S3b callers: session.rs:7462 `load_quiet` then `(*session).blocklists_.emit_changed()`; :7531
  `match (*session).blocklists_.update_primary_blocklist_quiet(..) { None => 0, Some(n) => { (*session).blocklists_
  .emit_changed(); n } }`; the S3a init line becomes `load_quiet` + `emit_changed()`. All in existing blocks.
- Budget: **Δp 0**, Δt 0 (blocklist_test calls tr_blocklistSetContent, unchanged; the S0 Miri call line changes, sec. 4).

### 3.3 Items 26b, 26e, 26f, R0, 26b' (S2)
Facts (cache.rs at f3c2ce21):
- A whole-block read of a cached block is a cache hit (:216-221, `off + len <= cached.len()`); a whole-block read of an
  uncached block flushes `first..=last` = that one block, which has no span: **the verify path never flushes**
  (`recalculate_hash` inout.rs:441-474 reads whole blocks). At base it forms no torrent `&mut`. r1's form (every read
  through `torrent_of`, `&mut`) would have made every verify read UB under `recalculate_hash`'s protected `tor` (F1 holds
  for r1; this r2 form forms none).
- A flush happens for (i) a read crossing a block boundary with a cached block inside the range, (ii) `flush_file_in`
  (close of a completed file), (iii) `flush_torrent_in`, (iv) trim. (i)-(iii) flush the caller's own torrent while the
  caller holds a protected reference to it (row 26b); (iv) flushes any torrent by id.
- 26e: every IO from the Cache runs under the protected `reg: &tr_torrents` (`torrents_` is inline in tr_session,
  session.rs:3696; tr_torrents = three Vecs, torrents.rs:237-241), and `read_or_write_piece` forms `&mut *tor.session`
  (inout.rs:413), a write over those bytes. The SAFETY text at inout.rs:470 ("nothing is held across tr_ioRead's own
  session access") is wrong at base.

Form 26b ("own"):
- inout.rs: `tr_ioWrite` keeps its signature and `//|` lines; its body becomes `let error = tr_ioWrite_io(tor, loc,
  writeme); tr_ioWrite_failed(tor, &error); return error.code();` with two new helpers after it:
  `pub(crate) fn tr_ioWrite_io(tor: &tr_torrent, loc, writeme) -> tr_error` (the `read_or_write_piece(.., Write ..)` call)
  and `pub(crate) fn tr_ioWrite_failed(tor: &mut tr_torrent, error: &tr_error)` (today's if-block: set_local_error,
  `stop_mut`). `[deviation: inout.013]`. Same statements, same order.
- cache.rs: `write_span(&mut self, reg, span, own: Option<&tr_torrent>)`: when `own` is the span's torrent, it first
  runs today's registry test without forming a reference: `if reg.get(tor_id).is_null() { <today's cache.007 log
  "Dropping cached blocks of removed torrent {}">; return Ok(()) }` (`get` returns a raw pointer that is not
  dereferenced: no unsafe, no `&mut`; r3 N3). So a span of a torrent that left the registry is dropped, not written,
  exactly as base (cache.rs:102-108). Then `loc` and the IO go through `own` (`tr_ioWrite_io`), and only on error
  `torrent_of(reg, id)` (`&mut`) applies `tr_ioWrite_failed` (the error path stays item-27 class, S8, F22c; see
  "Residual"); otherwise as today. `flush_range(.., own)`; `read` passes `Some(tor)` (first/last and `tr_ioRead` through
  `tor`, as today); `flush_file_in` passes `Some(tor)`; `flush_biggest`/`trim`/`set_limit_in` pass `None`.
- Flush by torrent (one form, r3 N2): `flush_torrent_in(&mut self, reg, tor_id)` (:136-138) is unchanged (`own` =
  `None`); `flush_torrent(reg, tor_id)` (:248-250) stays `errno_of(self.flush_torrent_in(..))` for its test callers
  (cache_test.rs:96, :447, :535, :539, :541). New `pub(crate) fn flush_torrent_own(&mut self, reg, tor: &tr_torrent)
  -> i32` = `errno_of(self.flush_range(reg, tor.id(), 0..=tr_block_index_t::MAX, Some(tor)))`, used only by the three
  26f fns. Both lie inside the S2 range cache.rs(100-260).
- Public signatures of `read`, `read_block_slice`, `flush_file`, `flush_torrent`, `write_block_in`, `set_limit`
  unchanged, so tests/cache_test.rs keeps its oracle, trait and differential loop untouched (F11). `torrent_of` (:58-61)
  stays the one funnel; no new unsafe.
- Sound on the caller-own flush success paths (`read`, `flush_file_in`, `flush_torrent_own`): the caller's protected
  `&tr_torrent` (or the `&mut` it was reborrowed from) only sees reads through its own child; no torrent `&mut` is formed
  (F1 a, b). The `None` paths (`trim`/`flush_biggest`, and the write-through branch of `write`, cache.rs:196-203) still
  form a torrent `&mut` through `torrent_of` on success; they are sound only because no caller above them holds a
  reference to that torrent: `client_got_block` is raw (peer_msgs.rs:4177), webseed `on_block` reaches the torrent by
  id (webseed.rs:553-561), `tr_sessionSetCacheLimit_MB` holds none (session.rs:7265).
- Residual (error paths, r3 N4): on a write error under `own`, `torrent_of(reg, id)` (`&mut`, cache.rs:58-61) and
  `tr_ioWrite_failed` (set_local_error, `stop_mut`) run while the caller's `&tr_torrent` is protected: `read`'s `tor`
  (cache.rs:213), `flush_file_in`'s `tor` (:140), `recalculate_hash`'s `tor` (inout.rs:441), `close_torrent_file`'s
  `tor`, and the new `tor` parameter of `flush_torrent_files`/`close_torrent_files` (26f). That is UB. At
  torrent.rs:4479 (`stop_now`, raw `this`) and :4512 (`tr_torrentRemoveInSessionThread`, raw `tor`) the 26f `tor`
  parameter (`&*this`, `&*tor`) is a protector base does not have there. Base is UB at the same event (its
  `tr_ioWrite(tor: &mut)` is protected across `stop_mut` -> `stop_by_id` -> `stop_now` through the table, item 28), so the
  class and the reach are unchanged. These frames are listed in S8 (sec. 3.6) and closed there.

Form 26e: `read_or_write_piece`, in its one existing block, builds `IoSession { open_files: &mut (*s).open_files_,
preallocation: (*s).settings_.preallocation_mode, incomplete_naming: (*s).settings_.is_incomplete_file_naming_enabled,
stats: &mut (*s).session_stats_ }` (fields pub, session.rs:3710, :3713, :3740; the getters return exactly these places:
`openFiles` :2429, `add_file_created` :2671 (-> `stats` :2633), `preallocationMode` :2801 and
`isIncompleteFileNamingEnabled` :3076 (both through `settings` :2037); r3 N8). `get_fd` and `read_or_write_bytes` take `&mut IoSession` instead of `&mut tr_session`
(`openFiles()` -> `io.open_files`, `preallocationMode()` -> `io.preallocation`, `add_file_created()` ->
`io.stats.add_file_created()`). The two settings are read once per call instead of at use: no write between, same
thread. DEV rows inout.004/.008/.011 reworded. inout.rs:470 SAFETY text corrected. Δp 0.

Form 26f (C10): `pub(crate) fn flush_torrent_files(this: *mut tr_session, tor: &tr_torrent)`,
`pub(crate) fn close_torrent_files(this: *mut tr_session, tor: &tr_torrent)`,
`pub(crate) fn close_torrent_file(this: *mut tr_session, tor: &tr_torrent, file_num)`; one block each over
`(*this).cache.as_deref_mut()`, `&(*this).torrents_`, `(*this).open_files_` (places; the existing `.unwrap()` stays,
nothing new on the session thread); `flush_torrent_files`/`close_torrent_files` call `flush_torrent_own(.., tor)`.
DEV rows reworded: `[deviation: session.453]` (session.rs:8039, "`const noexcept` becomes `&mut self`": now a raw
`*mut tr_session` receiver with place borrows, r3 N5) and `[deviation: session.459]` (extended). Callers: torrent.rs:1553, :5260, :6652, :7254,
:7289 become safe calls with `self` (blocks and their SAFETY lines removed); :4479, :4512 keep their block (raw torrent
deref) and pass `&*this` / `&*tor`. Tests: cache_test.rs:36 and cache_session_thread_test.rs:46
`unsafe { (*session).close_torrent_file(tor, f) }` -> `tr_session::close_torrent_file(session, tor, f)` (forced by the
receiver; D-697 list). Δp booked 0 (3 blocks hold the moved unsafe of 5 callers), m -2; Δt booked 0, m -2.

R0: torrent.rs:4339 `(*session_p.get()).torrents_.get(id)` (`get` is `&self`).
26b': peer_msgs.rs:4762-4770: `let s = self.base.base.session;` and, in the existing block, `(*s).cache.as_deref_mut()
.unwrap().read_block_slice(&(*s).torrents_, tor_ref, ..)` (no whole-session `&mut`; `tor_ref` unchanged).
Residual after S2: the error path of every flush (S8; frames named under "Residual" above); `close_torrent_files` re-entry from `stop_now` while the first
`&mut Cache` is live (S8); the `&mut self` torrent fns above these calls for their other reasons (S7).
Budget S2: **Δp 0 (m -2)**, Δt 0 (m -2).

### 3.4 Item 30 (S5, needs R1)
- tr_torrentNew torrent.rs:5221 `Box::into_raw` -> `(*tor).init(ctor)` :5223 (`&mut`) -> `init` :5098 ->
  `init_dirs_(&mut self)` :4834 -> `tr_session::addTorrent(session, self as *mut Self)` :4889. BUG-86:
  `init_start_decision_` :5059 -> `on_metainfo_completed` :5066 -> completeness callback (session.rs:2621) ->
  `tr_torrentRemove` frees the torrent under four protectors.
- Form: `unsafe fn init(this: *mut tr_torrent, ctor)`; `init_dirs_` split at the addTorrent call (head `&mut self`, then
  `tr_session::addTorrent(session, this)` with the root); `init_load_resume_`, `init_announcer_register_` stay `&mut self`
  statement-scoped on `(*this)`; `init_start_decision_` becomes `unsafe fn` with its own SAFETY'd body block (the project
  form, e.g. :5124-5127). tr_torrentNew passes the root; its callers unchanged.
- Budget (F15): init fn +1, init block +1, init_start_decision_ fn +1, its block +1 = **+4 booked**, +3 measured (the
  init_dirs_ addTorrent block moves). **Needs R1.**
- Evidence: full ASan + goldens G30 (sec. 4); no Miri (tr_torrentNew needs a session).

### 3.5 Items 24, 36, F18, 25 (S7 and S4)
Common: `stop_by_id` (torrent.rs:4593), `verify_by_id` (:6083), `set_location_by_id` (:5372), `run_for_torrent`
(:4319) run inline on the session thread and reach the torrent through the table. "may free": a completeness callback
can run `tr_torrentRemove` under the protector.

| fn | protected | across | callers | may free |
|---|---|---|---|---|
| `tr_torrentStart(tor: &mut)` :6040, `tr_torrentStartNow(tor: &mut)` :6053 (F17) | tor | `start` -> `run_for_torrent` -> `start_in_session_thread` (table write, `started_` :4422) | session.rs (1 line) and 14 test lines in 10 files (bug72, bug86, c37, rw10_webseed_golden 2, rw15a, rw15b, rw18, rw27 3, tb17, torrents_test 2) | no |
| `start(&mut self)` :4231 | self | as above | :6040, :6053, :4816, :6437 | no |
| `stop_mut(&mut self)` :4597 | self | `stop_by_id` -> `stop_now` :4432 | :5287, inout.rs:546 (S8) | no |
| `verify_mut(&mut self)` :6076 | self | `verify_by_id` (`is_deleting_` :6101, stop_now :6122, `did_files_disappear` :6128) | :4796, :5313, :6622, :7444 | no |
| `set_location_in_session_thread(&mut self)` :5236 | self | close_torrent_files :5260, stop_mut :5287, set_download_dir :5298, verify_mut :5313 | :5391, tests/tb17_regress.rs:149 | yes (via set_download_dir) |
| `recheck_completeness_head_(&mut self)` :6599 | self | verify_mut :6622, close_torrent_files :6652, set_location_by_id :6671 | :6692 | no |
| `set_download_dir(&mut self)` :7426 | self | verify_mut :7444, recheck_completeness :7453 | :5298, :5467 | yes |
| `tr_torrentSetDownloadDir(tor: &mut)` :5467 | tor | set_download_dir | rpc/daemon/tests (code-time grep) | yes |
| `on_metainfo_completed(&mut self)` :4782 | self | verify_mut :4796, recheck_completeness :4804, start :4816 | :5066, :5145 | yes |
| `set_files_wanted__2_queued(&mut self)` :2479 | self | `recheck_completeness_queued` :2498 | :2914, :2920 | yes |
| `recheck_completeness(&mut self)` :2925 | self | recheck_completeness_queued :2929 | :4804, :7453 | yes |
| `tr_torrentRemove(tor: &mut)` :4611 (36) | tor | inline remove + free | rpcimpl.rs:469, announcer.rs:4166, tools/difftest session_modes.rs:200, **63 test lines in 18 files** (peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3, move_test 2, 13 files with 1; none in session_test.rs/test_fixtures.rs; F16) | yes |
| `freeTorrent(tor: Box)` :4164 (F18) | the Box (weak protector: the dealloc :4218 is permitted) | doomed_ emit :4186, `remove_swarm` :4194, `removeTorrent` :4200 (foreign access through the table pointer) | :4686, test :8284 | yes (itself) |

- r1 rows `set_sequential_download_queued`, `on_piece_completed`, `on_file_completed` leave S7: their only hazard was the
  flush through `torrent_of` under `&mut self`, fixed on the success path by S2 (26b/26f, they pass `self`); the error
  path goes to S8.
- Form: each becomes a raw receiver whose `&mut` steps are statement-scoped on `(*this)` (the A85
  `do_idle_work_queued` pattern); public `&mut` entries become `pub unsafe fn(tor: *mut ..)` as tr_torrentStop (A88 S4).
  F18: `unsafe fn freeTorrent(tor: *mut tr_torrent)` (`let (tor_id, lock) = unsafe { ((*tor).id(), unique_lock(tor)) }`,
  same order).
- Budget (S7): item 24 + Start/StartNow, 12 fns: +12 (`unsafe fn`) + 2..7 body blocks (7 fns have none now: start,
  verify_mut, set_download_dir, on_metainfo_completed, tr_torrentSetDownloadDir, Start, StartNow; the other 5 merge)
  = **+14..+19**; 36: +2; F18: +1..+2; 16-C3: 0..+1; production callers rpcimpl.rs:469, announcer.rs:4166: 0..+2.
  **S7 = +17..+26.** Tests: Remove 63 lines, Start/StartNow 14 lines, each +1 unless already in a block: +0..+77, plus
  difftest 1. S7 runs after B89 and B86 have released rpcimpl.rs (B89-U6, B86) and announcer.rs (B86) (F16).
- Costed alternative per internal fn: by-id form (`stop_by_id` pattern, safe `pub(crate)` over the session pointer, C10)
  drops the `unsafe fn` keyword but resolves the torrent through the table (needs S5) and still needs its body block:
  about -8 on S7 for the internal fns. Offered under R1 as option (c). The public entries have no by-id form: their
  `&mut` parameter is protected until return.
- Rejected: keeping `&mut self` and handing the closure the caller's pointer (pre-S6 `SessionPtr::new(tor)`): stop_now
  still reaches the torrent through `swarm.tor`, the cache and the announcer.
- 25 (F14), **moved to S4** (peer_mgr.rs, after B86): in `tr_peerMgrAddPex`, `let lock = tor.session_lock();`
  (torrent.rs:475, safe, the same mutex `Arc` as `s.session_lock()`), and `s.ensure_info_exists(tor.session, ..)`;
  `ensure_info_exists(&mut self, session: *mut tr_session, socket_address, flags, from)` (its only caller :4402) uses
  the parameter instead of `(*self.tor).session` (block :2414 removed; :2418 `(*(*self.tor).session)` -> `(*session)` in
  its block). No torrent byte is read through `swarm.tor` on this path, so the callers' protected `&mut tr_torrent`
  (resume.rs:182, init chain, torrent.rs:7084) only see reads through their own child; independent of C7. `add_pex`
  keeps `&mut self`. Budget **-1** (a deref removed, not moved). `[deviation: peer_mgr.673]` extended.

### 3.6 Items 27, 28, 26d, CL, read-path flush error (S8, after B89; R1 if > 0)
- Also closed here (r3 N4): the S2 own-path error apply (`torrent_of` `&mut` + `tr_ioWrite_failed`) under a caller's
  protected `&tr_torrent`: `Cache::read` `tor` (cache.rs:213), `flush_file_in` `tor` (:140), `recalculate_hash` `tor`
  (inout.rs:441), `close_torrent_file` `tor`, and the 26f `tor` of `flush_torrent_files`/`close_torrent_files`, incl. the
  frames torrent.rs:4479 (`stop_now`) and :4512 (`tr_torrentRemoveInSessionThread`), where that protector is new in S2.
  The executor below runs `tr_ioWrite_failed` with no caller reference live, which removes them.
- Form (plan/execute): cache write methods stop calling IO under `&mut self`; `write_block_in`/`set_limit`/`flush_*`/
  `read`'s flush return the spans to write (owned bytes + torrent id), and a free fn `cache_execute(session: *mut
  tr_session, jobs)` runs `tr_ioWrite_io`/`tr_ioWrite_failed` with no `&mut Cache` or `&tr_torrents` live, then re-enters
  the cache to drop written spans. The stop on error stays right after the failing write (item 28 order kept).
  Callers: peer_msgs.rs:4212, webseed.rs:561 (B89), session.rs:7275 and the three S2 fns, inout.rs:471, peer_msgs.rs:4765;
  tests cache_test.rs, cache_session_thread_test.rs, move_test.rs:205, c37_regress.rs:171, bug38c_regress.rs:18.
- Budget **0..+2** (executor deref per caller class). Behaviour risk: medium (cache.009 error ordering); G27a/b.

### 3.7 Webseed handle (S9, after B89; R3)
- `Core.peer: AtomicPtr<tr_webseed_impl>` (webseed.rs:227) set at :372 from `&mut *this` of the Box; readers `with_peer`
  :253 (`&mut *p`), `publish` :262, `on_idle` :309; cleared in Drop :569. Any `&mut **webseed` (peer_mgr.rs:2979) or
  `request_blocks(&mut self)` (:657) through the swarm's Box pops `Core.peer`. `new` (:339) makes `&mut *tor_in` (C3).
- Form: `Core` holds (torrent id, webseed serial); resolution session -> `torrents_.get(id)` -> `swarm_ptr()` -> webseed
  by serial. Files: webseed.rs, peer_mgr.rs (:2684-2705, :2979, :3025), tests rw10_webseed_golden.rs:194, :418,
  bug72_regress.rs:55. Budget **0..+2**. B89 closed it as not local to webseed.rs (`docs/audit/batches/B89/
  UNS-06b-notes.md` at b32f817f, item (d): "a real removal needs the peer identity handed out as a handle"); home RW-19b
  S9 (R3, F21).

### 3.8 Item-4 raw setters (19 in the A88 list)
| fn (session.rs) | body | verdict |
|---|---|---|
| SetIncompleteDirEnabled :5921 | `useIncompleteDir__2` lock + field | stays (a reference on a foreign thread would race, BUG-15a) |
| SetPeerPort :5977, SetDHTEnabled :7135, SetUTPEnabled :7196, SetLPDEnabled :7225 | `set_in_session_thread` (item 7) | stay |
| SetPeerPortRandom :6020 | `randomPort(&self)` then SetPeerPort | stays |
| SetPexEnabled :7077, SetPortForwardingEnabled :7416 | session-thread closure; no path back to the field | stay |
| SetDefaultTrackers :7369 | setDefaultTrackers__raw | stays |
| SetRPCEnabled :7596, SetRPCPort :7621 | `&mut tr_rpc_server` (own Box) | stay |
| blocklistSetEnabled :7492 | A88 S3 form | done |
| UseAltSpeedTime, SetAltSpeedBegin/End/Day, UseAltSpeed (5) | item 32 | S1 |
| blocklistSetContent :7522 | item 35b | S3b |
| SetCacheLimit_MB :7265 | item 27 chain | S8 |
11 stay raw + 1 done + 7 move = 19 (F13). Closed as accepted (R5): the 11.

### 3.9 Whole-session accessor sites (C6s, S4; F9)
Place access in each existing block, booked 0: torrent.rs:2839, :2860, :2885, :5199, :6100, :6296, :6381
(`torrents().get*` -> `torrents_.get*`), :4204 (`torrents_.remove`), :4085 (`torrent_queue_.size()`), :4212
(`torrent_queue_.remove`); session.rs:4205, :4408 (mediators), :5200, :6073, :7345 (`torrents_.iter`/`get_all`), :8428
(A3); added in r3 (N6): session.rs:4266 (`LpdMediator::torrents(&self)` :4261, `(*self.session_).torrents()` ->
`&(*self.session_).torrents_`, then `size`/`iter` as today) and :5154 (`on_queue_timer` :5131, raw `this`:
`get_next_queued_torrents(&mut (*this).torrents_, ..)`, a field `&mut` instead of a whole-session one; the helper
:5007 keeps `&mut tr_torrents`). Stay (shared whole-session read retags through `torrents__2(&self)` :1987):
session.rs:4132 (`torrents_allowing_dht`), :4163 (`torrent_info_hash`), :4185 (`add_pex`), :5078
(`count_queue_free_slots`); torrent.rs:2002 (`set_queue_position`), :2877 (`registration`), :3352, :3366, :3378
(`tr_torrentFind*`, public `&tr_session` parameter). A read retag is UB only under a protected `&mut` of a session field
(or of the whole session); none was found on these paths (review r2 N6; at :2002 the Qs `set_pos` borrow ends with its
statement at :1998), and the public finders already take `&tr_session`. Not changed: torrent_magnet.rs:744 (in S6 with item 15, file out of wave 1), session.rs:7068
`tr_sessionGetAllTorrents(session: &mut)` (the public parameter is already a reference), peer_mgr.rs:1504, :1514, :7018
(the manager's own `torrents(&self)` over its stored pointer, peer_mgr.rs:1575).

## 4. Golden tests (S0; appended to tests/rw18_regress.rs, additions only)
Rules (F4): each test builds its whole state itself; all steps run in **one** `rw19_on_session` closure, which ends with a
snapshot of the records (`if let Ok(v) = rec.lock() { v.clone() }`, no unwrap) and returns it with any values read; the
test thread asserts on the returned value. The real now timer runs on the same thread, so it cannot interleave, and
anything it does after the closure is not in the snapshot. The rule holds for every golden, G35a included (r3 N10: its
level1 rewrite now runs inside the one closure); file preparation before the session starts is not a step. The alt callback is installed inside the closure
(`tr_sessionSetAltSpeedFunc`, recorder = the A88 `rw19_alt_cb` shape recording (is_active, by_user,
`tr_sessionUsesAltSpeed`)). Each test passes on the base. Mutations: applied by script, the named filter run with
`scripts/dev.sh cargo test -p libtransmission --lib <filter>` in the **Linux dev container** (a mutated session may panic
or abort; no host run), reverted with `git checkout`, one log per run (`ci-logs/A92-S0-mutations.log`, site runs
`A92-S<n>-mutations.log`). "at S<n>" = on that stage's commit. Each "why killed" names the output the mutation changes.

| test | steps (one closure) and expected snapshot | S | mutation | why killed |
|---|---|---|---|---|
| G32a `rw19b_alt_setter_applies_schedule_inline` | Day(0), Begin(0), End(0), UseAltSpeedTime(true): no record (schedule empty: decision Some(false) = current, no change); Day(ALL): exactly [(true,false,true)] (begin 0/end 0 = all 1440 minutes of every day, so the decision is true whatever the clock) | 1 | base M32a: in `set_weekdays` the field write moved below `update_scheduler()`; at S1 M32b: apply removed at :6424 | M32a: update_scheduler still sees days 0, decides false = current, no emit: []. M32b: the decision is dropped: [] |
| G32b `rw19b_alt_use_alt_speed_user_inline` | G32a's steps, then UseAltSpeed(false): [(true,false,true),(false,true,false)] | 1 | base M32c: `set_active` at :6446 queued via `queue_session_thread`; at S1 M32d: :6446 reason Scheduler | M32c: the queued task runs after the closure, so the snapshot lacks the 2nd record. M32d: by_user false in the 2nd record |
| G32c `rw19b_now_timer_applies_scheduler_change` | G32a's steps (R1), UseAltSpeed(false) (R2), `rw19b_forget_scheduler_record()` (S0 hook), `tr_session::on_now_timer(s)` (R3 (true,false,true)), UseAltSpeed(false) (R4 (false,true,false)), `on_now_timer(s)`: base adds nothing (the record is Some(true) = decision). Snapshot [R1,R2,R3,R4] (F3) | 1 | base M32e: `scheduler_set_is_active_to_ = Some(active)` removed in check_scheduler; base M32f: check_scheduler call removed at :4975; at S1 M32g: apply removed at :4975 | M32e: the record stays None, the last timer decides Some(true) != None and flips false -> true: a 5th record. M32f/M32g: R3 missing, and R4 is no change (already false): [R1,R2] |
| G32d `rw19b_session_set_alt_schedule_order` | `next` built on the test thread (`edited`: alt-speed-time-enabled true, day ALL, begin 0, end 0, alt-speed-enabled false); in the closure `tr_session::setSettings(s, &next, false)` (tr_sessionSet's step, as `apply_forced` with force false): [(true,false,true),(true,false,true)] (scheduler apply flips false -> true, then the forced LoadSettings set re-emits the now-true flag) | 1 | base M32h: in `load` the forced `set_active__2` moved above `update_scheduler`; at S1 M32i: the scheduler apply moved below the forced call | the forced set runs first with is_active false: [(false,false,false),(true,false,true)] |
| G35a `rw19b_reload_blocklists_observer` | fixture `rw19b_blocklist_fixture_without_a` (new helper): level1 = `192.0.2.0/24`; one closure: tr_blocklistSetEnabled(true) + tr_sessionReloadBlocklists, then the A88-style observer registered (records start empty, F2), then level1 rewritten to `10.5.6.7/8` on the session thread (`let wrote = std::fs::write(..).is_ok();`, no unwrap; contains RW19_A; bin regenerated, `<=` mtime test blocklist.rs load_folder), then tr_sessionReloadBlocklists; returns (`wrote`, snapshot): `wrote` true, [(true,true)] | 3b | base M35a: in `Blocklists::load` the emit moved above `blocklists_ = load_folder(..)`; at S3b M35c: emit removed at :7462 | M35a: the observer sees the old lists, which do not contain A: [(true,false)]. M35c: [] |
| G35b `rw19b_set_content_observer` | same fixture; closure: tr_blocklistSetContent(file containing `10.5.6.7/8`) returns 1: [(true,true)]; then tr_blocklistSetContent(non-existent path) returns 0: still [(true,true)] | 3b | base M35b: emit moved above the push in `update_primary_blocklist`; at S3b M35d: emit removed at :7531; M35e: emit made unconditional at :7531 | M35b: old lists without A: [(true,false)]. M35d: []. M35e: a 2nd record on the failing call |
| G26b `rw19b_peer_read_flushes_overlapping_cache` | `rw19_torrent` (64 KiB, 16 KiB pieces = blocks, files absent); closure: `tr_ioWrite` block 1 = 0x5A x BlockSize (to disk), `write_block_in` block 0 = 0xA5 x BlockSize (cached; limit 4 MiB default), `read_block_slice` at byte BlockSize-8, length 16 (crosses the block boundary, so not a cache hit, F6): rc 0, bytes [0xA5 x 8, 0x5A x 8], cache `len()` 0. No unwrap: `if let Some(c) = (*s).cache.as_deref_mut()` | 2 | base M26a: `flush_range` call removed from `Cache::read`; at S2 M26c: in `read` the flush range starts at `last` | block 0 stays cached and the disk holds a hole there: bytes [0 x 8, 0x5A x 8], `len()` 1 |
| G30 `rw19b_add_torrent_from_new_registers_root` | tr_torrentNew with a resume file holding 2 peers (`peers2`): `torrents_.get(id)` equals the returned pointer, `swarm_ptr()` non-null, queue position set, the swarm's connectable pool holds the 2 resume peers | 5 | at S5 M30a: the addTorrent call moved below `init_load_resume_` | the resume `add_pex` runs before the swarm exists: `expect("the torrent has a swarm")` peer_mgr.rs:4384 panics (container only, F22b) |
| G36 `rw19b_remove_on_session_thread_is_inline` | `tr_torrentRemove` in the closure; the closure returns `torrents_.get(id).is_null()`: true | 7 | base M36: `run_for_torrent_with` replaced by `queue_session_thread` in tr_torrentRemove | the removal runs after the closure: false |
| G15 `rw19b_metainfo_completion_order` | magnet torrent: metadata pieces set, the queued completion runs: got_metainfo_ observer before `onMetadataCompleted`'s announce, then the dirty/edited tail | 6 | base M15: the drain moved below `set_metainfo_session_` in `set_metainfo_raw` | order swapped |
| G27a/b `rw19b_cache_write_error_stops_owner` / `.._other_torrent` | read-only download dir: a write failure stops the writer inline; another torrent's span error goes to that torrent (cache.009) | 8 | at S8 M27a: executor stops after the next write; M27b: other torrent's error returned to the writer | is_running true / wrong error |

S0 hook: `#[cfg(test)] pub(crate) fn rw19b_forget_scheduler_record(&mut self)` in session_alt_speeds.rs (resets
`scheduler_set_is_active_to_`), called in the closure as `(*s).alt_speeds_.rw19b_forget_scheduler_record()`.

Miri (session-less; `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` in the container; miri.sh already passes
`-Zmiri-disable-isolation`; base run expected to show the Stacked Borrows error, rc 0 after the stage). Only reachable
API (F5): `pub` methods at base, `pub(crate)` items only after the stage that creates them; changed call lines are listed.
- `rw19b_miri_alt_setter_reads_owner` (S1): boxed `tr_session_alt_speeds` with a stub mediator reading the owner through
  the raw root (as A88 `Rw19AltStub`); state via `tr_session_alt_speeds::load(p, settings{scheduler on, days 0})` (raw,
  A88 S3); step base `(*p).set_weekdays(ALL)` (what session.rs:6424 calls); S1 changes that line to
  `let d = (*p).set_weekdays_decide(ALL); if let Some(a) = d { tr_session_alt_speeds::set_active__2(p, a, Scheduler,
  false) }` (D-697 list of S1). Depends on Miri's `localtime_r` shim; if unsupported, record it and keep the next two.
- `rw19b_miri_alt_use_alt_speed_reads_owner` (S1): base `(*p).set_active(true, User)`; S1 line `set_active__2(p, true,
  User, false)`. No libc.
- `rw19b_miri_alt_mediator_reenters` (S1, 32c): stub `Rw19bReenterStub { owner: Cell<*mut tr_session_alt_speeds>,
  done: Cell<bool> }`; its `is_active_changed` calls `(*owner).set_active(!a, User)` once (pub API at base and after;
  F5). Outer call (r3 N1): `tr_session_alt_speeds::load(p, settings)` with `p` the raw root of the boxed object and
  `settings` = `Default` (scheduler off, so `update_scheduler` reaches no mediator; `load` is `pub(crate) unsafe` at
  base since A88 S3, session_alt_speeds.rs:557). `load` holds no reference to the object: its forced
  `set_active__2(this, .., LoadSettings, true)` (:567) calls the mediator through the field place (:679-681). This call
  line is the same at S0 and S1. Not `(*p).set_active(..)`: its `&mut self` (:455) would stay protected across the
  mediator, and the stub's inner `&mut *owner` would pop it after S1 too. Base error: the outer
  `(*this).mediator_.is_active_changed` (:681) holds a protected `&mut` of the stub (Box contents); the inner
  `set_active` -> `set_active__2` -> `(*this).mediator_.is_active_changed` reborrows the stub `&mut` from the same Box,
  a write that pops the protected outer tag -> Miri error. After S1 both mediator calls take `&self` (the stub state is
  `Cell`): two shared reborrows, and the inner `&mut *owner` covers only the alt-speeds object, not the Box contents;
  load holds nothing on that object: rc 0. S1 changes only the stub's signature line (`&mut self` -> `&self`).
- `rw19b_miri_blocklists_load_emit_reads_through_raw` (S3b): `Blocklists::load` of a non-existent folder (base) vs
  `load_quiet` + `emit_changed` (S3b changes that line) with the A88 raw-reading observer.
- Not under Miri: every G* test (libevent session); S2 (the cache needs a registered torrent, i.e. a session; C7 makes
  table pointers invalid until S5). S2's provenance claim (no torrent `&mut` on the caller-own flush success paths, no
  whole-session `&mut` on the cache IO; error paths are the sec. 3.3 residual, S8) is evidenced by review and a grep of
  the diff; G26b and the cache tests pin behaviour.

## 5. Stages (ordered by reach; one stage = one commit)
Each stage runs before and after: its goldens, filters `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17` plus its own, its site mutations, and records count-unsafe per file. A stage whose measured Δp
exceeds its row by more than +1 stops for the COORD.

| S | items | files (crates/libtransmission/src/) | Δp booked (m) | Δt | goldens / Miri | extra filters | wait for |
|---|---|---|---|---|---|---|---|
| 0 | goldens G32a-d, G35a-b, G26b + 4 Miri; S0 hook | tests/rw18_regress.rs, session_alt_speeds.rs (hook) | 0 | +24..+34 | base mutations M32a, c, e, f, h; M35a, b; M26a; Miri base | `rw19b` | - |
| 1 | 32, 32c | session_alt_speeds.rs, session.rs, tests/rw18_regress.rs, tests/session_alt_speeds_test.rs, tests/phase6_regress.rs | **0** | 0 | G32a-d; M32b, d, g, i; Miri 3x rc 0 | `alt_speed phase6 rpc` | - |
| 2 | 26b, 26e, 26f, R0, 26b' | cache.rs, inout.rs, session.rs, torrent.rs, peer_msgs.rs, tests/cache_test.rs, tests/cache_session_thread_test.rs | **0** (m -2) | 0 (m -2) | G26b; M26c | `cache inout peer_msgs bug38c cache_session_thread p6_uc verify open_files` (r3 N9: `tr_ioTestPiece` and the fd pool the `IoSession` borrows) | - |
| 3a | 35 | session.rs | **0** | 0 | G1a-c (A88), G35a-b unchanged | `blocklist rpc` | - |
| 3b | 35b | blocklist.rs, session.rs, tests/rw18_regress.rs | **0** | 0 | G35a-b; M35c, d, e; Miri rc 0 | `blocklist rpc` | B86 on `port` |
| 4 | Q, Qs, C6s, L1, L2, A3, 26a, 25 | torrent_queue.rs, torrent.rs, session.rs, peer_io.rs, peer_mgr.rs, peer_msgs.rs | **-1** (m -1) | 0 | none new (no order change; A88 G3 pins addTorrent order; resume and pex tests cover item 25) | `torrent_queue queue peer_io handshake resume pex` | B86 on `port` |
| 5 | 30 | torrent.rs | +4 (m +3) | 0 | G30, M30a | `resume torrents` | R1 |
| 6 | 15, 15b | torrent_magnet.rs, torrent.rs, tests/bug86_regress.rs (:355) | +3..+6 | +1 | G15, M15 | `magnet bug86` | R1; after S5 |
| 7 | 24, Start/StartNow, 36, F18, 16-C3 | torrent.rs, inout.rs, peer_mgr.rs, peer_msgs.rs, rpcimpl.rs, announcer.rs, session.rs, tools/difftest session_modes.rs, 28 test files | +17..+26 | +0..+78 | G36, M36; A88 G4-G6 | `announcer rpc difftest` | R1; after S5, B86, B89 |
| 8 | 27, 28, 26d, CL, read-path flush error, S2 own-path error apply (torrent.rs:4479, :4512 frames; r3 N4) | cache.rs, inout.rs, session.rs, peer_msgs.rs, webseed.rs, torrent.rs (:4479, :4512 call lines, if the 26f `tor` argument changes), cache tests | 0..+2 | 0..+2 | G27a-b, M27a-b | `webseed bug38c` | after B89; R1 if > 0 |
| 9 | W | webseed.rs, peer_mgr.rs, tests/rw10_webseed_golden.rs, tests/bug72_regress.rs | 0..+2 | 0 | rw10 goldens, GS webseed scenario | `webseed rw10 bug72` | after B89; R1 if > 0; R3 |

Totals (one figure, F22a): wave 1 production 1194 -> **1193 booked**, **1191 measured** (S2 -2, S4 -1; r3 N11: r2
gave -4, -5 and -4..-5 for rows summing to -4; with N7's place form Q measures 0, so the rows now sum to -3); later stages S5-S9
**+24..+40 booked** (S5 +4, S6 +3..+6, S7 +17..+26, S8 0..+2, S9 0..+2) if R1 accepts them all.
Batch gates (COORD): G0, full ASan, GS, GPe (S2, S4: peer_msgs/peer_mgr), GRPC (S1, S3a, S3b: RPC alt-speed and
blocklist-update bytes identical), docker-ci + amd64 at batch end.

## 6. Wave 1 (S0, S1, S2, S3a, S3b, S4)
Wave 1 changes from r1: S3 split into S3a (now) and S3b (after B86) (F8); item 25 joins S4 (zero-raise form, peer_mgr.rs
already in S4); 26e/26f join S2. No wave-1 stage edits web.rs, webseed.rs, rpcimpl.rs, tests/session_test.rs,
tests/test_fixtures.rs or crates/daemon/*, and none forces an edit there (callers grepped: cache read/flush/close callers
are cache.rs, inout.rs, peer_msgs.rs, session.rs, torrent.rs, cache_test.rs, cache_session_thread_test.rs; webseed.rs:561
calls `write_block_in`, unchanged; alt mediator impls session.rs, session_alt_speeds_test.rs, phase6_regress.rs,
rw18_regress.rs; Blocklists::load/update_primary_blocklist callers only session.rs).
Paste form for target/sched/inflight-A.txt (paths under crates/libtransmission/src/; line ranges of f3c2ce21; r3
re-checked: N2's `flush_torrent_own` lies in cache.rs(100-260), N3's registry check in write_span (:102-108), N5's
session.453 line :8039 in session.rs(8033-8067), N7's `get_mut` in torrent_queue.rs(200-265); N6 adds session.rs
4264-4267 and 5152-5155 to S4; N1 and N10 change only S0 test text):
```
A92-RW19b S0: tests/rw18_regress.rs(1188-end, additions only) session_alt_speeds.rs(655-665, #[cfg(test)] hook only)
A92-RW19b S1: session_alt_speeds.rs(290-300,335-460,555-570,605-690) session.rs(255-270,4963-4980,6196-6240,6340-6450) tests/session_alt_speeds_test.rs(43,54,127) tests/phase6_regress.rs(20) tests/rw18_regress.rs(1149; S0 Miri call lines)
A92-RW19b S2: cache.rs(56-62,100-260) inout.rs(200-430,466-474,527-560) session.rs(8033-8067) torrent.rs(1550-1554,4337-4341,4477-4480,4510-4513,5258-5261,6650-6653,7252-7255,7287-7290) peer_msgs.rs(4755-4771) tests/cache_test.rs(34-37) tests/cache_session_thread_test.rs(45-46)
A92-RW19b S3a: session.rs(4930-4945,5224-5262)
A92-RW19b S3b (after B86 lands): blocklist.rs(1240-1262,1325-1385) session.rs(4930-4945,7452-7535) tests/rw18_regress.rs(S0 Miri call line)
A92-RW19b S4 (after B86 lands): torrent_queue.rs(40-60,125-145,200-265) torrent.rs(1980-2005,2835-2890,4083-4087,4202-4214,5197-5201,6098-6102,6294-6298,6379-6383) session.rs(4203-4207,4264-4267,4406-4410,5152-5155,5198-5202,6071-6075,7343-7347,8426-8430) peer_io.rs(943-947) peer_mgr.rs(1485-1540,1564-1568,2375-2425,4372-4404) peer_msgs.rs(2638-2646)
A92-RW19b NOT (wave 1): web.rs webseed.rs rpcimpl.rs announcer.rs torrent_magnet.rs resume.rs transmission.rs tests/session_test.rs tests/test_fixtures.rs tests/mod.rs crates/daemon/*
A92-RW19b records: DEVIATIONS.md DECISIONS.md LEDGER.csv docs/audit/PLAN-units-rewrites.md(RW-19b) docs/audit/batches/A92/* ci-logs/*A92*
```
Union: session_alt_speeds.rs session.rs cache.rs inout.rs torrent.rs peer_msgs.rs blocklist.rs torrent_queue.rs
peer_io.rs peer_mgr.rs; tests rw18_regress.rs session_alt_speeds_test.rs phase6_regress.rs cache_test.rs
cache_session_thread_test.rs. Against the COORD's published A92-RW list this adds blocklist.rs (S3b, after B86),
peer_io.rs (one comment), tests/phase6_regress.rs and tests/cache_session_thread_test.rs (forced signature/call lines),
and does not use torrents.rs, verify.rs, rpcimpl.rs, tests/torrent_queue_test.rs, tests/rw19b_regress.rs, tests/mod.rs.
Re-check with `cargo check --workspace --tests` at each stage; a forced file outside the list stops the stage.

Overlaps:
| file | other holder | lines | handling |
|---|---|---|---|
| torrent.rs, rpcimpl.rs | A92-U7 (UNS-07b, rename path torrent.rs ~:7780-7920) | ours end at :7290 | stacked in-cell (RW-19b code on UNS-07b), no ruling |
| blocklist.rs, peer_mgr.rs | B86 (gated, held until it lands) | - | S3b, S4 start after B86 is on `port` |
| session.rs | none: B89-U6 does not touch it (`git diff --stat f3c2ce21 b32f817f`; inflight-B "session.rs ... NOT changed") (F7) | - | re-check inflight-B at code time |
| tests/mod.rs, session_test.rs, test_fixtures.rs | B89 | not edited | - |
| inout.rs, cache.rs, peer_msgs.rs, torrent_queue.rs, peer_io.rs | none | - | - |

## 7. Rulings (the COORD forwards; wave 1 needs none)
- R1 production unsafe rises, per stage. Basis: D-19038 R2 asks for "an unsafe budget before code"; the project
  direction is to cut unsafe, so a rise is an OWNER budget decision. (D-685 only rules how moved unsafe is counted; r1's
  "may only fall" citation is withdrawn, F19a.) Options per stage: (a) accept the rise; (b) close as
  accepted-as-recorded, offered **only for rows that free nothing** (a free under a live `&mut` parameter, or any access
  through another pointer under a Box parameter, is a real miscompile risk: `noalias`/`dereferenceable`, F19b, r3 N12); (c) where offered, the cheaper by-id form.
  - S5 item 30: **+4** (+3 measured). No zero-raise form: the table must receive the root pointer, so `init` cannot keep
    a `&mut self` receiver; a raw receiver needs its contract (`unsafe fn`, torrent pointers are freed at run time, C10)
    and a body block, and `init_start_decision_` likewise (it reaches the BUG-86 free). Recommend (a): provenance root of
    every table pointer, and a free under protector (BUG-86).
  - S6 items 15/15b: **+3..+6**. No zero-raise form: the completion chain may free the torrent (completeness callback ->
    tr_torrentRemove), so every frame above it must hold only the raw pointer; `on_have_all_metainfo` and the public
    `tr_torrentSetMetainfoFromFile(&mut)` become `unsafe fn` with a block. Recommend (a) (may free).
  - S7 items 24 + Start/StartNow, 36, F18, 16-C3: **+17..+26** (option (c) for the internal item-24 fns: about -8). No
    zero-raise form: 7 of the 12 fns have no unsafe block today and must deref the pointer in their body; public `&mut`
    entries (Start, StartNow, SetDownloadDir, Remove) keep a protector until return, so only `pub unsafe fn(*mut)` (the
    tr_torrentStop form) is sound; under `freeTorrent`'s Box parameter the observers' table-pointer accesses are foreign
    accesses to a protected tag unless it takes a raw pointer (the dealloc itself is permitted by the weak protector).
    Recommend (a) for every "may free" row (36, F18, set_download_dir, tr_torrentSetDownloadDir,
    set_location_in_session_thread, on_metainfo_completed, set_files_wanted__2_queued, recheck_completeness); (a) or (c)
    for Start/StartNow, start, stop_mut, verify_mut, recheck_completeness_head_; (b) offered for those five only.
  - S8 items 27/28/26d/CL and the read-path flush error: **0..+2**. A raise, if any, is the executor's session deref per
    caller class: the IO must run with no `&mut Cache`/`&tr_torrents` live, so it leaves the Cache methods and needs the
    session through its pointer. Recommend (a) (error paths stop torrents; the stop can re-enter the cache).
  - S9 webseed handle: **0..+2** (lookup through the table and swarm; `AtomicPtr` deref -1). Recommend (a) with R3.
- R2 drop the UNS-07 goal "`tr_torrents` owns `Box<tr_torrent>`, `remove` returns the Box": an owning Box retags on every
  move and kills the table/swarm/closure pointers; the only sound owner (`NonNull` + Drop) moves the `Box::from_raw`
  blocks (D-685: 0) with no soundness gain; F18 (`freeTorrent(Box)`: the `doomed_` observers and
  `remove_swarm`/`removeTorrent` reach the torrent through the table pointer, a foreign access under the Box parameter's
  protector) is a live instance of the hazard.
- R3 webseed peer handle home: **RW-19b S9** after B89; UNS-06b item (d) is closed there (B89 note at b32f817f: "a real
  removal needs the peer identity handed out as a handle (RW-15 family)") (F21).
- R5 close as sound: 18 and item 16 except the C3 site **given S5** (if R1 declines S5 they stay open with S5; F20);
  26a (done in S4 as `&*`), 26c, queue `set_pos`, the 11 item-4 setters of sec. 3.8.
- New items recorded here (home RW-19b): 35b, 26b, 26e, 26f, 36, 15b, F18, the Start/StartNow and SetDownloadDir rows
  of sec. 3.5, and the C6s sites of sec. 3.9.
- (r1 R4 dropped, F7.)

## 8. Wave-1 budget summary
| S | Δp booked | Δp measured | Δt booked | Δt measured |
|---|---|---|---|---|
| 0 | 0 | 0 | +24..+34 | same |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | -2 | 0 | -2 |
| 3a | 0 | 0 | 0 | 0 |
| 3b | 0 | 0 | 0 | 0 |
| 4 | -1 | -1 | 0 | 0 |
| wave 1 | **-1** | **-3** (1191) | +24..+34 | +22..+32 |

## 9. r2 changes (review fe383f24 -> this file)
| F | finding (short) | verified at | r2 change |
|---|---|---|---|
| F1 | S2 forms torrent `&mut` on non-flush reads; close_torrent_file's own `tor`; 26b text | cache.rs:58-61, :213-231; inout.rs:441, :471; session.rs:8064 | Form "own" (sec. 3.3): reads and flushes of the caller's torrent go through the caller's reference; `tr_ioWrite` split; no torrent `&mut` on any success path, unsafe 0. close_torrent_file keeps `tor` (now safe: IO through it) and its session receiver goes raw (26f). Row 26b text: crossing reads with a cached block, plus file completion and sequential flush. Scope note: the verify path never flushes (whole-block reads), so F1's "every verify read" applies to r1's form only. Found while checking: 26e, 26f |
| F2 | G35a/G35b do not kill M35a/M35b | rw18_regress.rs:684-701; blocklist.rs:1252-1259, :1333-1378 | new fixture without A, observer registered after enable+reload (records start empty); kill reasons stated |
| F3 | G32c does not kill M32e | session_alt_speeds.rs:618-635, :668-685 | sequence R1..R4 + final timer; M32e flips the user override back: a 5th record |
| F4 | timer interleaves; tests depend on each other | session.rs:4964-4975 | each test self-contained, one closure, snapshot taken inside it (sec. 4 rules, C9) |
| F5 | Miri stub calls private `set_active__2` | session_alt_speeds.rs:671 | stub calls `pub set_active` (same at base and after); only reachable API, changed call lines listed |
| F6 | G26b served from cache; block 1 missing | cache.rs:213-221 | block 1 written to disk, read at BlockSize-8 len 16; M26a/M26c kill reasons stated |
| F7 | R4 not needed | `git diff --stat f3c2ce21 b32f817f`; inflight-B.txt | R4 and the session.rs overlap row dropped; wave 1 needs no ruling |
| F8 | item 35 needs no blocklist.rs edit | session.rs:4938, :5254; peer_mgr.rs:3808-3814 | S3 -> S3a (session.rs, now) + S3b (after B86) |
| F9 | other whole-session accessor sites | torrent.rs, session.rs (grep) | sec. 3.9 list in S4; torrent_magnet.rs:744 in S6 with reason; three sites stated as not affected |
| F10 | RefCell panic site in `get_pos` | torrent_queue.rs:233 | `Cell<Vec<usize>>` take/put back on every return |
| F11 | cache_test lines not forced | tests/cache_test.rs | public cache signatures unchanged: only :36 (close_file helper) changes, forced by 26f |
| F12 | two signatures for 35b | sec. 3.2 | one: `-> Option<usize>` |
| F13 | `&mut Cache` in C6; item-4 counts | session.rs:3691 | C6 text fixed; 11/1/7 = 19 in sec. 0, 2, 3.8, R5 |
| F14 | `add_pex(&self)` not sound | peer_mgr.rs:2130, :2414, :2418, :4374-4402; resume.rs:182 | lock and session from the `tor` argument; Δp -1; moved to S4 (wave 1) |
| F15 | S5 budget misses a block | torrent.rs:5059, :5098-5103 | S5 +4 booked (+3 measured) |
| F16 | remove test count and dependency | grep `tr_torrentRemove(` | 63 lines in 18 files; dependency via rpcimpl.rs:469 and announcer.rs:4166 (B86/B89) |
| F17 | Start/StartNow missing | torrent.rs:6033-6053 | rows added; count corrected to session.rs 1 + 14 test lines in 10 files (no torrent.rs caller) |
| F18 | `freeTorrent(Box)` | torrent.rs:4164-4218, :4686, :8284 | confirmed; raw `unsafe fn`, +1..+2, S7; cited in R2 (r2's reason "the in-call dealloc is UB" corrected in r3, N12: the UB is the foreign access) |
| F19 | R1 citation and option (b) | DECISIONS D-685 | basis D-19038 R2; (b) only for non-freeing rows; per-stage recommendations |
| F20 | R5 16/18 closure | C7 | "sound given S5" |
| F21 | R3 home | B89 UNS-06b-notes.md item (d) at b32f817f | home RW-19b S9, UNS-06b (d) closed there |
| F22 | totals; G30 kill; read-path flush error | sec. 0, 4, 5 | one total (+24..+40); G30 needs resume peers, kill is a panic (container); read-path error in S8 |
| new 26e | inout.rs:413 whole-session `&mut` under protected `reg` | inout.rs:413; session.rs:3696; cache.rs:111, :201, :227 | S2, narrow field borrows, 0 |
| new 26f | session `&mut self` across the flush | session.rs:8040, :8050, :8064 | S2, C10 raw session receivers, 0 (m -2) |

## 10. r3 changes (review r2 6b76d458 -> this file)
Every N was checked in the code at f3c2ce21 before the change; none disputed.
| N | finding (short) | verified at | r3 change |
|---|---|---|---|
| N1 | Miri re-entry test: outer call not named; `(*p).set_active` keeps the error after S1 | session_alt_speeds.rs:455 (`set_active(&mut self)`), :557, :565, :567 (`load` raw, forced set), :679-681 | sec. 4 Miri test 3: outer call `tr_session_alt_speeds::load(p, Default settings)`, unchanged S0 -> S1; base error (two `&mut` of the stub from one Box, outer protected) and why rc 0 after S1 (`&self` both) stated |
| N2 | `flush_torrent_in` by tor vs `flush_torrent` by id | cache.rs:136-138, :248-250 | `flush_torrent_in(reg, tor_id)` and `flush_torrent` unchanged; new `pub(crate) flush_torrent_own(reg, tor: &tr_torrent) -> i32` for the three 26f fns only (sec. 3.3, row 26b) |
| N3 | `own` path skips the cache.007 registry drop | cache.rs:102-108, :58-61 | `own` path first runs `if reg.get(tor_id).is_null() { cache.007 log; return Ok(()) }` (raw pointer, not dereferenced; no unsafe); behaviour = base (sec. 3.3) |
| N4 | error path forms a torrent `&mut` under caller's protected `&tr_torrent`; new protector at torrent.rs:4479/:4512 | cache.rs:58-61, :140, :196-203, :213; inout.rs:441; torrent.rs:4479, :4512; peer_msgs.rs:4177; webseed.rs:553-561; session.rs:7265 | sec. 3.3 "Residual" names the frames and the :4479/:4512 protector (base UB at the same event via item 28); sec. 3.3/4/0 narrow the claim to caller-own flush success paths; `None` paths sound only because no caller holds a torrent reference (three callers named); S8 (sec. 3.6 and sec. 5 row) lists them |
| N5 | session.453 describes the receiver 26f changes | session.rs:8039 | session.453 reworded with session.459 (sec. 3.3 Form 26f) |
| N6 | session.rs:4266, :5154 missing; `torrents__2()` reads not addressed | session.rs:1977, :1987, :4261-4266, :5007, :5131-5154; torrents__2 sites session.rs:4132, :4163, :4185, :5078, torrent.rs:2002, :2877, :3352, :3366, :3378 | sec. 3.9: :4266 -> `&(*self.session_).torrents_`, :5154 -> `&mut (*this).torrents_` (booked 0, S4 inflight session.rs 4264-4267, 5152-5155); `torrents__2()` reads stay, with reason |
| N7 | Q via `session_ref()` retags the whole session; `&mut` users of `pos_cache_` | torrent.rs:1985; torrent_queue.rs:143, :205-206, :233-262 | `queue_position` = `(*self.session).torrent_queue_.get_pos(self.id())` in its block (m 0 instead of -1); `remove` uses `Cell::get_mut` (row Q) |
| N8 | 26e getter citations | session.rs:2037, :2429, :2633, :2671, :2801, :3076 | citation corrected (sec. 3.3 Form 26e) |
| N9 | S2 filters miss verify/open_files | lib.rs:229 `open_files`, :489 `verify`; tests/open_files_test.rs | `verify open_files` added to S2 extra filters (sec. 5) |
| N10 | one-closure rule vs G35a's two closures | tests/rw18_regress.rs:634 (`rw19_on_session`) | G35a: the level1 rewrite runs on the session thread inside the one closure (`std::fs::write(..).is_ok()` returned, no unwrap); rule kept for all goldens (sec. 4) |
| N11 | three different wave-1 measured totals | sec. 0, 5, 8 | one figure: -3 measured (1191): S2 -2, S4 -1 (after N7); booked -1 unchanged |
| N12 | F18 reason: weak Box protector permits the dealloc | torrent.rs:4164-4218 (`Box::into_raw` :4168, doomed_ emit :4186, remove_swarm :4194, removeTorrent :4200, drop :4218) | rows F18 (sec. 2, 3.5), sec. 0, R1 (b), S7 text, R2 and sec. 9 cite the foreign access through the table pointer under the Box protector; S7 form and booking unchanged |

Wave-1 effect: stages, files and booked budgets unchanged (S0-S4; production -1 booked, Δp 0 per stage except S4 -1).
Measured: S4 -2 -> -1 (N7), wave 1 -3 (1191). Inflight: S4 session.rs gains 4264-4267 and 5152-5155 (N6); S2 filters
gain `verify open_files` (N9). S8 gains the S2 own-path error frames and possibly torrent.rs :4479/:4512 call lines (N4).
