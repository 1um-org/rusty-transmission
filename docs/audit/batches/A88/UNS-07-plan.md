# UNS-07 rest: plan (A88, fixer 88-F2; updated by fixer 88-F3, D-9471)

Base: A88-RW19 at ae2dda87 (RW-19 S0-S7 done; production/tests unsafe 1229/607). Entry: PLAN-units-unsafe.md "### UNS-07"
(status B51, A59), D-6511. Plan outcome (F2, D-9470): the five big sub-items are LEFT with a home. Review
(`UNS-07-plan-review.md`, verdict FIX) found 19 sound removals the plan had missed; fixer 88-F3 did them (D-9471):
commit A f55d8f4d + 5d8121b1 (torrent.rs, 18 `session_ref()` conversions, uns07r goldens), commit B 0254e1e8 (rpcimpl.rs
rename reply in a `ManuallyDrop`, -1), commit C this record. Details, counts and tests: `UNS-07-fixer-note.md`.

## Sub-items

### 1. `tr_torrents` owns `Box<tr_torrent>`, `remove` returns the Box: LEFT (home: proposed RW-19b add, OWNER to rule; item 30 is its prerequisite)
- Today: torrents.rs:238-239 `by_hash_`/`by_id_: Vec<*mut tr_torrent>`, `add(*mut)` :415, `remove(&tr_torrent, time)` :431;
  allocation `Box::into_raw` torrent.rs:5238 (tr_torrentNew), registration inside `init` via session.rs:8428 addTorrent,
  frees `Box::from_raw` torrent.rs:4224 (freeTorrent), :4693 (tr_torrentFreeInSessionThread), test :8303.
- Not sound now: the torrent is registered in the middle of `init` while tr_torrentNew keeps its own raw pointer from
  `Box::into_raw` (returned to callers, used after addTorrent and after the BUG-86 completeness callback), and the swarm
  (`tr_swarm.tor`), announcer, peer_mgr `torrents_`, wishlist mediator and every `*mut tr_torrent` run closure hold raw
  pointers. A `Box` stored in the map and a `Box` returned by `remove` are retagged (Unique) on every move and call
  boundary under Stacked Borrows, which invalidates all raw pointers derived earlier (the same hazard that made
  peer_mgr.rs:3915 and session.rs `tr_session__peer_mgr_unique_ptr` keep a raw owner with a Drop instead of `Box`).
  torrent.rs:4218 also reads `(*tor).id()` after `remove`, so `remove` returning the Box changes the order of use.
  The only sound shape is an owner over `NonNull` (not `Box`) with `Drop`, which moves the 3 `Box::from_raw` blocks into
  one helper: not a removal under D-685. It also needs item 30 (init hands the Box root to addTorrent) first.
- Pin if done later: rw19_* goldens plus a Miri test that frees through `remove` with the creator pointer live.
- Expected unsafe change now: none (LEFT).

### 2. Session as a parameter on start / stop / init / set_location: rest LEFT (home RW-19b item 24, session `&mut self` callers)
- start (torrent.rs:4237) and stop (`stop_mut` :4604, `stop_by_id`): no `(*self.session)` deref is left (A59 session_ref,
  RW-27, RW-19 S4/S6); they already pass `self.session`/the id to by-id helpers. Correction (review sec. 3): the claim
  "init has no deref left" was false: `init` is only the four-step driver and `init_dirs_`, `init_load_resume_`,
  `init_announcer_register_` held 12 session derefs. 9 were moved to `session_ref()` (commit A: :4873 :4885 :4913 :4937
  :4958 :4963 :4976 :4988 :5022); 3 stay: :4878 `incompleteDir()` (returns `&Vec<u8>` borrowed from the session while
  `self.incomplete_dir_` is assigned: E0502 with `session_ref()`, a clone would change the copy shape), :4898
  `addTorrent` (item 30) and :5064 announcer `addTorrent` (`&mut`). `stop_now` :4466 `isClosing` is done (commit A);
  :4441 :4474 :4482 :4486 stay (raw receiver, re-entrant).
- set_location_in_session_thread torrent.rs:5253: two raw derefs remain, :5277 `(*self.session).close_torrent_files` and
  :5280 `(*self.session).verify_remove`; likewise :4486, :4519, :6670 (`close_torrent_files`), :1553 and :7308
  (`flush_torrent_files`), :4090 and :4218 (queue). All are session `&mut self` methods that re-enter torrents
  (`verify_remove`, `close_torrent_files` -> file cache, `announcer_->stopTorrent`).
- A `session: &mut tr_session` parameter would be protected for the whole call while the same call chain reaches the
  session again through the torrent map pointer (`stop_by_id`, `verify_add`, by-id closures): the aliasing RW-19 removed.
  A `*mut tr_session` parameter keeps the same unsafe blocks (moved, not removed, D-685).
- Done here: see "Done after the review" below. LEFT: the rest, home RW-19b item 24 (session `&mut self`: Stop/Verify/set_location).

### 3. `queue_position` / `set_queue_position` session derefs (A59 rest "queue set_pos/get_pos"): LEFT (home: proposed RW-19b add, OWNER to rule)
- torrent.rs:1985 `get_pos` and :1998 `set_pos`: `tr_torrent_queue::get_pos` is `&mut self` (torrent_queue.rs:233, it
  updates `pos_cache_`, as upstream), so a shared `session_ref()` cannot reach it, and changing it needs torrent_queue.rs
  (outside this unit's file list; stop rule). `set_pos` is `&mut` and its loop re-enters the torrent map.
- Home: RW-19b item 24 does not name the queue and RW-15a..f are the peer_mgr units, so the home is a proposed RW-19b add
  (a `&self` `get_pos` with a `Cell` cache, or the queue behind the session id lookup, with torrent_queue.rs in its
  Where), OWNER to rule. The two `session_ref()` lookups at :2003 and :2879 were done (commit A).

### 4. Rename callback `void*` -> typed closure/pointer: LEFT (home: no unit yet; new unit proposed "UNS-07b rename callback typed (C-API typed rename callback)", OWNER to rule)
- torrent.rs:7791, :7883, :7914 `callback_user_data: *mut c_void`, handed back at :7864; the type alias
  `tr_torrent_rename_done_func = Option<Box<dyn FnMut(*mut tr_torrent, *const c_char, *const c_char, i32, *mut c_void)>>`
  is in transmission.rs:1227, with callers in rpcimpl.rs:1266, tests and other crates. It is the public C-API
  signature (upstream `void* callback_user_data`); typing it forces transmission.rs (re-export text), crates/daemon and
  tests: stop rule. Behaviour-neutral only if all callers move at once.
- Part done (commit B, review sec. 2 D): the rpcimpl caller no longer uses the `void*`: the reply is captured in the
  closure in a `ManuallyDrop` (`Box::from_raw` at rpcimpl.rs:1248 gone, -1). Still LEFT: the alias (transmission.rs:1227
  as a closure without the `*mut c_void` argument and `+ Send`), torrent.rs rename_path (:7786 :7878 :7909) without
  `callback_user_data`, the `AssertSend` at torrent.rs:7892 (-1), and the four test callers (rename_test.rs:233,
  c30_tor_regress.rs:76, rw27_regress.rs:616, torrents_test.rs:305; D-697 line list). Callers are libtransmission only.
  Typing `*mut c_void` alone does not remove the `AssertSend`: the `Box<dyn FnMut>` is not `Send`, it needs `+ Send`.

### 5. Other rests named in A59
- `closeTorrentFiles`, `verify_remove`, `flush_torrent_files`: see item 2 (session `&mut self`, re-entrant): LEFT, RW-19b item 24.
- `tr_peerMgrAddPex` callers: session.rs:4190, :4247 hold a raw `tor` inside session callbacks and peer_msgs.rs
  `(*this).tor_` (outside the file list): LEFT, RW-19b item 16 (`tr_swarm.tor`, pump path) / RW-20 (with a safe table lookup).
- `VerifyMediator` ctor type: verify.rs (outside the file list): LEFT, no unit yet: proposed with the verify.rs owner unit, OWNER to rule.
- Owning `Box` in `tr_torrents` (item 1): home corrected to "proposed RW-19b add, OWNER to rule" (RW-19b item 30 is only
  "init hands the Box root to addTorrent"; the owning goal is not in RW-19b's text; only a `NonNull` owner with `Drop` is
  sound and it is a move under D-685, so the OWNER may drop the goal).

## Done after the review (F3, D-9471)
- Commit A (torrent.rs, f55d8f4d, SAFETY comment fix 5d8121b1): 18 sites to the existing `session_ref()` funnel, same calls
  in the same order: init helpers :4873 :4885 :4913 :4937 :4958 :4963 :4976 :4988 :5022; :3910 :3913 :4156 :5595 (x2)
  :6812; `stop_now` :4466; lookups :2003 :2879 via `torrents__2()`. count-unsafe delta -18 (torrent.rs 196 -> 178). Booked
  as "moved into the funnel": 0 counted (D-685, UNS-07 "funnel, not counted"; D-6511 booked its 20 sites as removals, so
  both numbers are stated). New golden file tests/uns07r_regress.rs (4 tests, +9 test unsafe), passing before and after.
- Commit B (rpcimpl.rs, 0254e1e8): `Box::from_raw` at :1248 removed, -1, a real removal. No behaviour or RPC byte change.
- Skipped: :4878 (E0502, see item 2). No site needed `&mut`.
- Tests: `UNS-07-fixer-note.md`.

## Result
Plan: 5 sub-items LEFT with homes (above). Fixer 88-F3: -19 count-unsafe in production (torrent.rs -18, rpcimpl.rs -1),
booked 1 real (rpcimpl) + 18 moved into the funnel (0 counted). Production 1229 -> 1210, tests 607 -> 616 (new goldens).
