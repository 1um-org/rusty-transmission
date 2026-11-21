# UNS-07 rest: plan (A88, fixer 88-F2)

Base: A88-RW19 at ae2dda87 (RW-19 S0-S7 done; production/tests unsafe 1229/607). Entry: PLAN-units-unsafe.md "### UNS-07"
(status B51, A59), D-6511. Outcome: nothing in the rest can be done soundly now; every sub-item is LEFT with a home.
No code is changed, so no before/after test run and no fixer note (no existing-test line changes, D-697).

## Sub-items

### 1. `tr_torrents` owns `Box<tr_torrent>`, `remove` returns the Box: LEFT (home RW-19b item 30 and its holder unit)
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

### 2. Session as a parameter on start / stop / init / set_location: nothing left to remove, rest LEFT (home RW-19b item 24 and RW-15 session `&mut self`)
- start (torrent.rs:4237), stop (`stop_mut` :4604, `stop_by_id`), init (:5115): no `(*self.session)` deref is left
  (A59 session_ref, RW-27, RW-19 S4/S6); they already pass `self.session`/the id to by-id helpers.
- set_location_in_session_thread torrent.rs:5253: two raw derefs remain, :5277 `(*self.session).close_torrent_files` and
  :5280 `(*self.session).verify_remove`; likewise :4486, :4519, :6670 (`close_torrent_files`), :1553 and :7308
  (`flush_torrent_files`), :4090 and :4218 (queue). All are session `&mut self` methods that re-enter torrents
  (`verify_remove`, `close_torrent_files` -> file cache, `announcer_->stopTorrent`).
- A `session: &mut tr_session` parameter would be protected for the whole call while the same call chain reaches the
  session again through the torrent map pointer (`stop_by_id`, `verify_add`, by-id closures): the aliasing RW-19 removed.
  A `*mut tr_session` parameter keeps the same unsafe blocks (moved, not removed, D-685).
- Expected unsafe change: none (LEFT).

### 3. `queue_position` / `set_queue_position` session derefs (A59 rest "queue set_pos/get_pos"): LEFT (home RW-19b item 24 / RW-15)
- torrent.rs:1985 `get_pos` and :1998 `set_pos`: `tr_torrent_queue::get_pos` is `&mut self` (torrent_queue.rs:233, it
  updates `pos_cache_`, as upstream), so a shared `session_ref()` cannot reach it, and changing it needs torrent_queue.rs
  (outside this unit's file list; stop rule). `set_pos` is `&mut` and its loop re-enters the torrent map.
- Expected unsafe change: none (LEFT).

### 4. Rename callback `void*` -> typed closure/pointer: LEFT (home: C-API unit for transmission.rs; RW-31 family)
- torrent.rs:7791, :7883, :7914 `callback_user_data: *mut c_void`, handed back at :7864; the type alias
  `tr_torrent_rename_done_func = Option<Box<dyn FnMut(*mut tr_torrent, *const c_char, *const c_char, i32, *mut c_void)>>`
  is in transmission.rs:1227, with callers in rpcimpl.rs:1266, tests and other crates. It is the public C-API
  signature (upstream `void* callback_user_data`); typing it forces transmission.rs (re-export text), crates/daemon and
  tests: stop rule. Behaviour-neutral only if all callers move at once.
- Expected unsafe change: none (LEFT).

### 5. Other rests named in A59
- `closeTorrentFiles`, `verify_remove`, `flush_torrent_files`: see item 2 (session `&mut self`, re-entrant): LEFT, RW-19b item 24.
- `tr_peerMgrAddPex` callers: session.rs:4190, :4247 hold a raw `tor` inside session callbacks and peer_msgs.rs
  `(*this).tor_` (outside the file list): LEFT, RW-19b item 16 (`tr_swarm.tor`, pump path) / RW-20.
- `VerifyMediator` ctor type: stays with verify.rs (A59), not in the file list: LEFT.

## Result
0 sub-items done, 5 LEFT with homes. Unsafe unchanged (production 1229, tests 607). This is the acceptable outcome of the brief.
