# UNS-07 rest plan: review (A88, reviewer 88-R10 opus)

Reviewed: `docs/audit/batches/A88/UNS-07-plan.md` at 20f7f9e2 (branch A88-RW19). All file:line below are at 20f7f9e2
(`git show 20f7f9e2:<path>`). Read against: PLAN-units-unsafe.md "### UNS-07" (B51, A59), D-6511, D-9470, D-685,
RW-19 code note, PLAN-units-rewrites.md "### RW-19b". Nothing built (brief).

## Verdict: FIX

The five big sub-items are rightly LEFT, but the plan misses 19 real production unsafe removals that are sound now,
inside the file list, with no behaviour change and no new `&mut` across re-entry; one "no deref left" claim is false;
three homes are wrong or not real units.

## 1. LEFT reasons, checked on the code

| sub-item | reason true? | note |
|---|---|---|
| 1 `tr_torrents` owns `Box` | yes | torrents.rs:238-239 `Vec<*mut tr_torrent>`, add :415, remove :431; torrent.rs:5238 `Box::into_raw` in tr_torrentNew, frees :4224, :4692-4693, test :8302. tr_torrentNew keeps and returns the raw pointer; swarm/announcer/closures hold raw pointers; a moved `Box` is retagged Unique (same reason as `tr_session__peer_mgr_unique_ptr`, RW-15a `SwarmBox`). torrent.rs:4218 reads `(*tor).id()` after `remove` (:4210): true. |
| 2 session parameter on start/stop/init/set_location | partly | `&mut tr_session` parameter across re-entry is unsound and a `*mut` parameter only moves unsafe: true. set_location :5277 `close_torrent_files`, :5282 (plan says :5280) `verify_remove`, both `&mut self` session methods (session.rs:8050, verify): true. But "no session deref left in init" is false, see §3. |
| 3 queue get_pos/set_pos | yes | torrent_queue.rs:233 `get_pos(&mut self)` (pos cache), no `&self` variant; set_pos :271 `&mut`; torrent_queue.rs is outside the list. (Plan cites :4090; the queue reads are :4055/:4098 `(*tor).queue_position()`, raw `tor`; harmless drift.) |
| 4 rename callback `void*` | yes for the alias | transmission.rs:1227 alias; typing it needs transmission.rs (outside the list). Two corrections: callers are libtransmission only (rpcimpl.rs:1266 and tests c30_tor_regress.rs:76, rename_test.rs:233, rw27_regress.rs:616, torrents_test.rs:305); no other crate calls it (`git grep` crates/ tools/). Typing `*mut c_void` alone does not remove torrent.rs:7892 `AssertSend` (the `Box<dyn FnMut>` is not `Send`; needs a `+ Send` bound too). And the rpcimpl caller can stop using the `void*` now, see §2 D. |
| 5 pex callers, VerifyMediator ctor | yes | session.rs DhtMediator/LpdMediator take a raw `tor` from the table lookup and call `tr_peerMgrAddPex(&*tor, ..)`; the deref stays until a safe lookup exists. VerifyMediator ctor is verify.rs (outside list). |

## 2. Doable now (fixer task spec)

All sites use the existing safe accessor `tr_torrent::session_ref(&self) -> &tr_session` (torrent.rs:482) and the
existing const overload `tr_session::torrents__2(&self) -> &tr_torrents` (session.rs:1987). Every target session method
takes `&self` (session.rs: mayWriteConfigDir :2084, torrentDir :2094, incompleteDir :2164, script :2251,
sequential_download :2402, queueStalledEnabled :2734, queueStalledMinutes :2743, isClosing :2761, idleLimitMinutes :2945,
speed_limit :3031, desiredRatio :3103, count_queue_free_slots :5053, tr_sessionIsIncompleteDirEnabled(&tr_session) :5934;
`tr_torrents::get`/`get__2` are `&self`, torrents.rs:64, :381). The raw form already creates a temporary `&tr_session`
(autoref) at the same point; `session_ref()` creates the same temporary from the same pointer, so aliasing is unchanged;
the `torrents()` -> `torrents__2()` sites replace a temporary `&mut tr_session` with a `&tr_session` (strictly weaker).
Same calls, same order, same values: no behaviour change, no DEV row. Each site needs a live `&tr_torrent`/`&mut
tr_torrent` (method receiver or parameter); raw-`tor` fns are not in this list. Counting: these are real removals by the
D-6511 precedent (A59's 20 `session_ref` conversions were counted 197 -> 176 and accepted); `session_ref` already exists,
no unsafe is added or moved into a new helper (D-685). If the OWNER reads UNS-07 "(funnel, not counted)" otherwise,
only part D is unambiguous; say so in the record.

A. init helpers (init path, `&mut self`; claim "init has no deref left" is false, §3), 9 sites, -9:
- torrent.rs:4873 `unsafe { tr_sessionIsIncompleteDirEnabled(&*session) }` -> `tr_sessionIsIncompleteDirEnabled(self.session_ref())`.
- :4885 `Some(unsafe { &(*session).top_bandwidth_ })` -> `Some(&self.session_ref().top_bandwidth_)` (`bandwidth__2(&self)`, both shared).
- :4913 `set_sequential_download(unsafe { (*session).sequential_download() })` -> `self.session_ref().sequential_download()` (two-phase borrow, `bool`).
- :4937 `migrate_file(unsafe { (*session).torrentDir() }, ..)` -> `self.session_ref().torrentDir()`.
- :4958, :4963 `speed_limit(TR_UP|TR_DOWN)`, :4976 `desiredRatio()`, :4988 `idleLimitMinutes()` -> `self.session_ref().…` (Copy values; :4988 keeps the BUG-12 clamp and its deviation tag).
- :5022 `unsafe { (*session).mayWriteConfigDir() }` -> `self.session_ref().mayWriteConfigDir()`.
- Remove the now-unused `let session = self.session;` in init_load_resume_ (:4917). Keep it in init_dirs_ (addTorrent :4898) and init_announcer_register_ (announcer :5064).
- Not :4878 `incompleteDir()`: it returns `&Vec<u8>`, borrowed from `self` it conflicts with `self.incomplete_dir_.operator_assign__2` (E0502); leave it (a clone would change the copy shape).

B. free fns and `&self` methods with a torrent reference, 6 sites, -6:
- torrent.rs:3910 `tr_sessionIsScriptEnabled(&*session, ..)` and :3913 `(*session).script(r#type)` in `callScriptIfEnabled(tor: &tr_torrent)` -> `tor.session_ref()`; drop `let session` :3905.
- :4156 `torrentShouldQueue(tor: &tr_torrent)`: `(*(*tor).session).count_queue_free_slots(dir)` -> `tor.session_ref().count_queue_free_slots(dir)`.
- :5595 `IsStalled(tor: &tr_torrent, ..)`: two blocks `queueStalledEnabled()`, `queueStalledMinutes()` -> `tor.session_ref().…` (-2).
- :6812 set_bandwidth_group empty-name branch `&(*session).top_bandwidth_` -> `&self.session_ref().top_bandwidth_` (:6821 `getBandwidthGroup(&mut self)` stays).

C. stop_now and the table lookups, 3 sites, -3:
- :4466 in `stop_now`, `tor = &mut *this` (:4450) is live: `unsafe { (*tor.session).isClosing() }` -> `tor.session_ref().isClosing()` (the reborrow still ends before `verify_remove` :4474).
- :2003 `set_queue_position`: `unsafe { (*self.session).torrents().get(changed_id) }` -> `self.session_ref().torrents__2().get(changed_id)` (returns `*mut`, the borrow ends before `self.mark_changed()`).
- :2879 `registration(&self)`: `unsafe { (*session).torrents().get(id) }` -> `self.session_ref().torrents__2().get(id)` (only after the `!session.is_null() &&` short-circuit, so `session_ref`'s non-null assert holds).

D. rpcimpl.rs rename caller without `void*`, 1 site, -1:
- rpcimpl.rs:1258-1272 `torrentRenamePath`: capture the reply in the closure as `let mut pending = Some(std::mem::ManuallyDrop::new(idle_data));`, pass `std::ptr::null_mut()` as user data; the closure does `if let Some(p) = pending.take() { torrentRenamePathDone(tor, old_path, new_name, error, std::mem::ManuallyDrop::into_inner(p)) }` (safe API); `torrentRenamePathDone` takes `Box<Pending>`. Removes rpcimpl.rs:1248 `unsafe { Box::from_raw(user_data as *mut tr_rpc_idle_data) }`.
- `ManuallyDrop` keeps today's behaviour when the torrent is gone before the session-thread task (run_for_torrent skips, torrent.rs:4345-4349): the reply is leaked, not dropped, as now (cf. D-6000 "unrun state leaked, as base"). The closure still crosses threads inside the existing torrent.rs:7892 `AssertSend` (no new unsafe, no torrent.rs change).

Unsafe delta: production torrent.rs -18, rpcimpl.rs -1, total -19; tests 0. Files: torrent.rs, rpcimpl.rs (plus one new
test file). `//|` lines unchanged; SAFETY comments of removed blocks removed.

Pinning: a new golden file (e.g. `src/tests/uns07r_regress.rs`), run before (base) and after, covering what existing
tests do not: new torrent without resume inherits session speed limits, seed ratio, idle minutes (and the >65535 clamp),
sequential download and the incomplete dir when enabled; `tr_torrentStat` isStalled with queue-stalled on;
`set_bandwidth_group("")` parent is the session top bandwidth; queue move marks the other torrents changed. Existing
module tests: `torrent_test`, `torrents_test`, `rw27_regress` (queue), `bug86_regress` (registration), `rw18_regress`
(rw19 goldens), `rename_test`, `c30_tor_regress`, and rpc_test `RpcTest.idAsync`, `tagAsyncLegacy`,
`NotificationAsync` (torrent-rename-path async reply, part D). Batch gate: ASan full suite, GRPC.

## 3. "start/stop/init have no session deref left"

- start: true for `start(&mut self)` (:4237-4330). Its session-thread body `start_in_session_thread` (raw `this`) keeps
  :4368 `am_in_session_thread` and :4421 `announcer_->startTorrent`: raw receiver, correctly not in this unit.
- stop: true for `stop_mut`/`stop_by_id` (:4600-4612). `stop_now` (raw) keeps :4441, :4474, :4482, :4486 (raw/re-entrant,
  LEFT is right) and :4466 (doable, §2 C).
- init: false. `init` (:5115) is only the four-step driver; the init body is in `init_dirs_`, `init_load_resume_`,
  `init_announcer_register_` (RW-27 split), which hold 12 session derefs: :4873, :4878, :4885, :4898 (addTorrent, item
  30), :4913, :4937, :4958, :4963, :4976, :4988, :5022, :5064 (announcer addTorrent, `&mut`). 9 are doable (§2 A).

## 4. Homes

- Item 1 "RW-19b item 30 and its holder unit": RW-19b item 30 is only "init hands the Box root to addTorrent"; RW-19b
  has no line for `tr_torrents` owning the torrents, and "its holder unit" names nothing. Fix: add the owning goal to
  RW-19b's text (with the plan's finding that only a `NonNull` owner with `Drop` is sound and that this is a move under
  D-685, so the OWNER may drop the "owns Box" goal), or name a new unit.
- Items 2 and 3 "RW-15 session `&mut self`": wrong. RW-15a..f are the peer_mgr ownership/pulse units; none is about
  session `&mut self`. RW-19b item 24 fits the session `&mut self` callers (Stop/Verify/set_location). Queue
  `get_pos`/`set_pos` is in neither: RW-19b item 24 does not name it and it needs torrent_queue.rs (a `&self` get_pos
  with a `Cell` cache, or the queue behind the session id lookup). Fix: add the queue item to RW-19b item 24's text with
  torrent_queue.rs in its Where, or a new unit.
- Item 4 "C-API unit for transmission.rs; RW-31 family": no such unit exists. RW-31a..f are the libevent -> mio units
  (PLAN-units-rewrites.md "### RW-31a".."### RW-31f"); DC-03 is dead public API; RS-05 "closures instead of (fn, void*)"
  covers session only. UNS-06 (A82, D-8810) had sent the same item to "RW-15e, RW-19 (UNS-07 rest)", and now UNS-07
  sends it back out: the item has no home. A new unit is needed, e.g. "UNS-07b rename callback typed": alias in
  transmission.rs:1227 as a closure without the `*mut c_void` argument and with `+ Send`; torrent.rs rename_path
  (:7786, :7878, :7909) without `callback_user_data`, drop the `AssertSend` at :7892; callers rpcimpl.rs (after part D
  only the argument goes) and the four tests (D-697 line list). Unsafe: -1 (torrent.rs:7892) plus the test blocks
  (rename_test.rs:223 user-data reclaim).
- Item 5: pex callers RW-19b item 16 / RW-20: acceptable (RW-19b item 16 is `tr_swarm.tor`; the session-side lookups
  with raw `tor` belong there with a safe table lookup). VerifyMediator ctor with verify.rs: acceptable, but it has no
  named unit either; the record should name one (it was "stays with verify.rs" since B51).

## 5. Required plan/record changes

1. Do §2 A-D (one fixer, torrent.rs + rpcimpl.rs + new golden file), or state an OWNER ruling that `session_ref`
   conversions do not count under D-685 and leave A-C to a named unit.
2. Correct the init claim (§3) and the item-4 caller list (§1).
3. Replace the RW-15 and RW-31 homes (§4); add the owning-Box and queue items to RW-19b's text or open new units; open a
   unit for the rename callback type.
4. D-9470 is then superseded by the fixer's record row.
