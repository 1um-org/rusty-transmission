# RW-19b S9 design addendum r1 (A98, designer 98-3 opus; no code)

Base: 91609e5c (A95-gate tip, branch A98-D9). Rust lines are of that base, `crates/libtransmission/src/` unless named.
Upstream: `upstream/libtransmission/webseed.cc`, `peer-mgr.cc`. Inputs: `../A92/RW-19b-design.md` r3 sec. 1 (C1-C10), 3.7,
5 row 9; `docs/audit/PLAN-units-rewrites.md` RW-19b "Add (D-9702, B89 UNS-06b rest)"; `../B89/UNS-06b-notes.md` item (d);
`../A95/RW-19b-S7-design.md` and its three reviews (format). Rulings: D-19045 (soundness before the count), D-19050 (R1:
the lowest count among the sound forms that keep upstream's function structure and order of effects; by-id only where it
changes no behaviour; a net raise above +6 goes to the OWNER costed). Budget (A92 sec. 5 row 9): 0..+2. Counting: D-685
(moved unsafe is not removed); `count-unsafe.sh` per file, so a `#[cfg(test)]` module of webseed.rs counts as production.
SB = Stacked Borrows, TB = Tree Borrows (Miri's two models).

## 0. Verdict
- **Unsound at base: yes.** Three production paths (T1 creation, T2 bad piece, T5 got-metainfo), one test-only path (T3)
  and one TB-only path (T4), sec. 2. T1 alone means that under SB the address in `Core.peer` is dead before the first
  callback of every swarm-owned webseed.
- **The r3 sketch (A92 sec. 3.7: `Core` holds (torrent id, webseed serial), resolved through the session table and the
  swarm) is not taken.** It changes behaviour (a webseed made by the public `tr_webseed::create` with its own callback is in
  no swarm, so it would never act again), which breaks the six RW-10 goldens and the BUG-72 test; it would also walk the
  table and the swarm's webseed Vec from the curl thread (sec. 3, form A). D-19050 allows by-id only where it changes no
  behaviour.
- **Form W2 (chosen): the webseed lives in its own `Rc<UnsafeCell<_>>` allocation (`RootCell`); the swarm's Box holds the
  handle.** `Core.peer` keeps `UnsafeCell::get` of that allocation. No retag of the swarm's Box reaches it (the Box covers
  the handle only), so T1-T4 are gone. T5 is closed at 0 by making `new` take `&` (not `&mut`) of the torrent and session.
  No method body changes, no effect moves, peer_mgr.rs is not touched, no existing test line changes.
- **Production: +2 booked, +2 measured** (webseed.rs 11 -> 13: `RootCell::get`, `RootCell::get_mut`). That is the top of
  the 0..+2 budget, so no OWNER ruling is needed (Q4 asks only to confirm). Tests: +5 (sec. 6).
- One behaviour difference with no observable effect (DEV row): the peer address in events is the object's, while the
  swarm's `&**webseed` is the handle's. Nothing compares the two (sec. 5).
- Upstream bug found: one (UB-webseed-002 candidate, sec. 5.2). Questions: Q1-Q5 (sec. 9).

## 1. Corrections to A92 sec. 3.7 and the PLAN add (checked at 91609e5c)
| # | finding | evidence | effect |
|---|---|---|---|
| K1 | The PLAN says "the swarm reads it [`active_requests`] via `&sw.webseeds`, peer_mgr.rs:4080". The mediator built at :4080 reads only `has_piece` (:3447, i.e. `have_`). No production code reads a webseed's `active_requests` except the webseed itself (`active_req_count` :392, used by tests rw10:260, :341, :464). The swarm **writes** the webseed's `tr_peer` through the published address (GotBlock arm :3153 `blocks_sent_to_client`, :3155 `blame`) and through its Box (`add_strike` :2731-2738 `strikes`, `ban`). | grep `active_req_count`, `.active_requests` in peer_mgr.rs / peer_mgr_wishlist.rs | the base fields the two sides share are `blame`, `strikes`, `blocks_sent_to_client` (both sides write) plus `active_requests` (only the webseed writes it) |
| K2 | `request_blocks(&mut self)` (:657) has no production caller for a webseed: peer_mgr calls it only for BitTorrent peers (peer_msgs.rs:2033); `on_idle` calls `request_spans` through `Core`. | grep `request_blocks` | T3 is test-only (rw10:200, :422) |
| K3 | Creation itself pops `Core.peer`. A92 names only `&mut **webseed` and `request_blocks`. | sec. 2 T1 | the address is dead under SB from the first push on |
| K4 | `new` :341 `&mut *tor_in` is not only "C3" (A92). On the got-metainfo path it is a whole-torrent write-retag while `emit` holds a protected `&` to a torrent field. | sec. 2 T5 | UB today; fixed in S9 at 0 |
| K5 | A92 lists peer_mgr.rs :2684-2705, :2979, :3025 as S9 files. Under W2 none of them changes: the swarm keeps `Box<dyn tr_webseed__virtual>`, and `&mut **webseed` (:2980) then covers only the handle. | sec. 4 | the COORD may release the peer_mgr.rs hold |
| K6 | Lines moved: A92 :2979 is now :2980 (`//|` at :2979); PLAN `request_spans :450` is now :447. :227, :253, :259, :262, :265, :294, :309, :312, :372, :491, :559 are unchanged; Drop is :568-579 (clear :575). | file | sec. 7 gives every line |

## 2. Path traces at base (who holds what; which retag pops which tag)
Tags: `b` = the swarm's Box of the webseed (its tag changes at every Box retag), `u1` = the `&mut *this` reborrow at
:372, `r1` = the raw `Core.peer` derived from `u1`. SB keeps a raw pointer as long as its item stays in the stack. A
write access, or a Unique (`&mut`, Box) retag, through a tag below `r1` pops `r1`. A read through a tag below `r1` leaves
it (it is SharedReadWrite). Under TB, `r1` carries `u1`'s tag. A write through any tag that is not `u1` or its child
disables `u1`. A foreign read freezes `u1` once it has been written (Active), and a write after that is UB.

| # | path (thread) | sequence | SB | TB | reach |
|---|---|---|---|---|---|
| T1 | creation (session thread) | `new` :358 `Box::new` (b0) -> :372 `&mut *this` (u1) `as *mut` (r1) stored -> :373 return -> `create` :681 `as Box<dyn>` + `Some` -> `create_for_swarm` :686 -> `rebuild_webseeds` :2705 -> :2706 `self.webseeds.push(webseed)`. The fn-entry retag of the `Option<Box<dyn _>>` argument is a Unique reborrow from b0, so a write: it pops u1 and r1 (Miri's default `retag-fields=scalar` retags this scalar-pair Option). | every later `Core.peer` use is UB: `with_peer` :259, the GotBlock writes :3153/:3155 via `publish` :265, `has_piece` via :312 | the new Box tag is a sibling of u1. Its first write (T2) disables u1 | every swarm-owned webseed, at creation |
| T2 | bad piece (session thread) | `on_got_bad_piece` :2978-2981 `&mut **webseed.as_mut().unwrap()`: a Unique retag of the pointee through the Box tag. Then `add_strike` :2735 writes `strikes`, and :2738 `ban` -> `stop` :405 writes `tasks` | pops r1 (would do so even without T1) | disables u1 | any corrupt piece of a torrent with a webseed |
| T3 | tests (session thread) | rw10:200, :422 `request_blocks(&mut *ws, ..)` -> :657 `&mut self`; the tests also move the Box into `WS` (rw10:201) | pops r1 | disables u1 | the RW-10 goldens; bug72 moves its Box through `SendBox` |
| T4 | swarm reads (session thread) | `on_idle` :303 `with_peer` -> :312 `tr_peerMgrGetNextRequests_raw` -> :4080 mediator `&sw.webseeds` -> :3447 `&**webseed` reads `have_` (foreign read) -> :316 `with_peer(request_spans)` writes :447 `set_span`. Also `count_active_webseeds` :2256, `tr_peerMgrWebseed` :5045, `Wishlist::new` :4809-4810 | tolerated (reads keep SRW items) | u1 is Active after the first `with_peer` write, the foreign read freezes it, and :447 is UB | every idle tick that requests, after the first write |
| T5 | got-metainfo (session thread) | `emit_pending_signals` torrent.rs:2886 `(*tor).got_metainfo_.emit((id,))` (`emit(&self)`: the field reference is protected for the call) -> observer peer_mgr :2184 -> `on_got_metainfo` :3000 -> `rebuild_webseeds` -> :2705 -> `new` :341 `&mut *tor_in`: a whole-torrent Unique retag, i.e. a write over the protected field | UB (a protected item is popped) | UB (a foreign write to a protected tag) | metadata completion of a torrent with webseeds (magnet `ws=`, or `url-list`) |
| T6 | curl thread (checked, sound) | `on_data_received` :598-614: session lock :603, `task_live` :604 (`Core.shared`), `bandwidth` mutex :608, `publish` :612 hands r1 to the callback, `limiter` :613. No reference to the object is formed. The callback's GotPieceData arm (peer_mgr :3037-3040) reads only the swarm and the torrent | no access through r1 | as SB | every data chunk |
| T7 | re-entry (checked) | `with_peer` closures return `Steps`. `run_steps` :270 runs them after the borrow: Publish -> swarm callback (may free the swarm and the webseed through `emit_pending_signals` -> client remove; `Drop` clears r1 and the next step finds `None`); Fetch -> inline failure -> nested `on_partial_data_fetched` (no outer `&mut` live); Block -> `run_in_session_thread`, inline on the session thread -> `with_peer(on_block)` | sound, except S8's cache write inside `on_block` (sec. 8) | as SB | - |
| T8 | Drop (session thread) | rebuild :2690 `clear`, swarm drop, test drops -> `Drop` :568: session lock :573 (waits for a curl callback inside `publish`, BUG-72), `stop`, clear :575, bandwidth take | sound | sound | - |

`new` :344 `&mut *session` is a whole-session write-retag. No protected session reference was found up-stack on the two
callers (`tr_peerMgrAddTorrent` -> `tr_swarm::new` :2202; T5), but `&` removes the condition at 0 (sec. 4).

Threads: the **session thread** runs the idle timer (`on_idle`), production fetch completions (the web mediator hands the
done function to `run_in_session_thread`, B60 RW09 note), `Step::Block` closures, the steps queued by `request_blocks`,
the swarm callbacks, every swarm read and `Drop`. The **curl thread** runs `on_data_received` always (under the session
lock) and `on_partial_data_fetched` only with a test mediator that runs done functions inline (also under the lock). The
curl thread never forms a reference to the object, before or after S9.

## 3. Forms costed (production unsafe, booked; m = measured where it differs)
| form | what | Δp | sound | behaviour | verdict |
|---|---|---|---|---|---|
| F status quo | document only | 0 | no (T1-T5) | - | rejected (D-19045) |
| A r3 sketch | `Core` = (tor id, serial); resolve session -> `torrents_.get(id)` -> `swarm_ptr()` -> scan `webseeds` for the serial -> `&mut **b` -> downcast. One resolver block replaces :259 (0). Downcast through an `as_any_mut` trait method (0) or a cast (+1). Drop no longer clears | 0..+1 | yes for swarm webseeds | **changes**: a `create` webseed (client callback, no swarm) never resolves, so rw10 (6 tests) and bug72 would need rewriting through the swarm, where `record` cannot be injected (tests weakened). `publish` from the curl thread would walk `torrents_` and the `webseeds` Vec off-thread, while `rebuild_webseeds` :2690-2711 mutates the Vec with no lock (a data race), unless GotPieceData passes a dummy peer (another change) | rejected (D-19050: by-id only where it changes nothing) |
| A' | A for `create_for_swarm`, the base pointer kept for `create` | +1..+2 | no (the `create` path keeps T3) | two homes | rejected |
| W1 root box | `create` does `Box::into_raw`; handle `NonNull<Impl>` with `get`/`get_mut` (+2) and `Drop` `Box::from_raw` (+1) | +3 | yes | none | not taken (W2 is the same at +2) |
| **W2 root cell** | handle `RootCell<Impl>(Rc<UnsafeCell<Impl>>)` with `get` (+1) and `get_mut` (+1); `Rc` frees it with no unsafe; `Core.peer` = `UnsafeCell::get`; :259 stays | **+2** | yes (sec. 4.2) | none (one address DEV, sec. 5) | **chosen** |
| C swarm owns raw | `tr_swarm::webseeds: Vec<NonNull<dyn _>>`; every swarm read is a deref (:2256, :3447, :2980, :5045, rebuild into_raw/from_raw), plus a trait method to set `Core.peer` after `into_raw` | +5..+7 | swarm side only (`create` still returns a Box: T3 stays) | peer_mgr.rs structure changes | rejected |
| D interior mutability | `Cell`/`UnsafeCell` fields in Impl, `Core` keeps `*const` | 0 | no (Box retags pop it all the same) | - | rejected |
| E `Mutex` in Core | Core owns `Mutex<Option<Box<Impl>>>`, the swarm's Box holds `Arc<Core>` | 0..+2 | only if `base()`/`has()` return through the guard: impossible with `fn base(&self) -> &tr_peer`, so either a trait change (all of peer_mgr) or `data_ptr` per accessor (+2); a non-recursive lock held across `with_peer` deadlocks if anything inside reads the swarm's webseed (S8 path) | trait signatures | rejected |
| G `RefCell` handle | `Rc<RefCell<Impl>>` | 0 | `base(&self) -> &tr_peer` cannot outlive a `Ref` | - | rejected (also L2: no RefCell borrow added on the session thread) |

## 4. Form W2 (coder detail; lines 91609e5c)
### 4.1 Code
- **RootCell** (new; insert after `on_idle` :319, before `// ---- the webseed` :321; S8 may add a `Step` arm at
  :193-203 or :278-298, so keep away from those):
  `pub(crate) struct RootCell<T>(Rc<UnsafeCell<T>>);` with `new(v) -> Self`, `as_ptr(&self) -> *mut T` (`UnsafeCell::get`,
  safe), `get(&self) -> &T` (one block, +1), `get_mut(&mut self) -> &mut T` (one block, +1). No `Clone`, so there is one
  owner. Doc: "the object lives in its own allocation; retags of the Box that owns the handle (moves, `&mut **webseed`)
  cover the handle only, so the address `Core` keeps stays valid". SAFETY of `get`: "a `&mut T` from this cell exists only
  through `get_mut(&mut self)` (excluded by the borrow) or through `as_ptr` in `Core::with_peer`, which runs only while
  no reference from `get`/`get_mut` is live (with_peer note)". SAFETY of `get_mut`: the same with `&mut self`. `pub(crate)`
  so MS9a (sec. 6) can use it from the test file.
- **new** :339-374: returns `Self` (upstream ctor; `make_unique` is in `create`): :341 `&mut *tor_in` -> `&*tor_in`,
  `let tor: &tr_torrent`; :344 `&mut *session` -> `&*session`, `let session_ref: &tr_session` (`timerMaker(&self)`
  session.rs:1896, `session_mutex_` clone); :358 `Box::new(Self {` -> `Self {`; :370-371 unchanged; :372 store removed;
  :373 returns the value. `tr_webseed::new` :37 `tor_in: &mut tr_torrent` -> `&tr_torrent` (`tr_peer::new(&tr_torrent)`
  peer_mgr.rs:3980). SAFETY texts of :341/:344 say "shared: only reads, and no write is live (T5)". Count 0.
- **make_handle** (new, private): `fn make_handle(ws: Self) -> RootCell<Self> { let cell = RootCell::new(ws);
  cell.get().core.peer.store(cell.as_ptr(), Ordering::Release); cell }`. 0.
- **with_peer** :253-260: code unchanged; SAFETY :258 rewritten: "p is `as_ptr()` of the webseed's `RootCell` (stored in
  `make_handle`, cleared in `Drop` under the session lock); its tag comes from the `Rc` allocation through
  `&UnsafeCell`, which no retag of the swarm's Box reaches; session thread only; no reference from `RootCell::get`/
  `get_mut` is live while a step runs, because the handle's methods are statement-scoped and none reaches `Core`
  (`request_blocks` queues its steps); the closures return `Steps` before anything is published or fetched". Doc :251-252
  and file header :5-10: "owned by its swarm through a `RootCell` handle". 0.
- **publish** :262-267, **on_idle** :302-319: code unchanged (r1 is now the root-cell address); the :311 SAFETY gains
  "the webseed is reached through its root cell, not the swarm's Box". 0.
- **trait impls** :626-677: `impl tr_peer__virtual for tr_webseed_impl` stays (the published `*mut dyn tr_peer__virtual`
  is the object). `impl tr_webseed__virtual` moves from `tr_webseed_impl` to `RootCell<tr_webseed_impl>` (`base` ->
  `&self.get().base`, `base_mut` -> `&mut self.get_mut().base`, `get_view` -> `self.get().get_view()`). A new `impl
  tr_peer__virtual for RootCell<tr_webseed_impl>` forwards all eleven methods (`&self` -> `get()`, `&mut self` ->
  `get_mut()`, statement-scoped). 0.
- **create** :680-682: `Some(Box::new(tr_webseed_impl::make_handle(tr_webseed_impl::new(..))) as Box<dyn
  tr_webseed__virtual>)`. `create_for_swarm` :685-687 unchanged. 0.
- **bug72_create** (cfg(test) seam) :693-699: `let ws = tr_webseed_impl::make_handle(tr_webseed_impl::new(..)); let core =
  ws.get().core.clone();` and `Box::new(ws) as Box<dyn _>`. Signature unchanged, so bug72_regress.rs is untouched. 0.
- **Drop** :568-579: unchanged. `Rc` runs it when the swarm drops the handle, as the Box did.
- Imports :29-32: `std::cell::UnsafeCell`, `std::rc::Rc`.
- Not touched: :552-565 (S8), :190-250, :270-300, :381-551, peer_mgr.rs, rw10 and bug72 existing lines.

### 4.2 Why W2 is sound (traces T1-T8 re-run)
- T1: `RootCell::new` moves the object into the `Rc` allocation before any address is taken. `make_handle` takes
  `UnsafeCell::get` through `&RcBox` (SRW over the cell). The swarm's Box (made in `create`) holds only the `Rc` pointer,
  so its retags (:2706 push, moves) cover the handle's 8 bytes and never the allocation. r1 survives.
- T2: :2980 `&mut **webseed` covers the handle. `add_strike` :2731-2738 `(*peer).base_mut()` -> handle `get_mut()` ->
  `&mut Impl`, a child of the cell, scoped to the statement. A later write through r1 pops (SB) or disables (TB) only
  that dead child. `ban` -> `get_mut().ban()`, the same.
- T3: rw10 `request_blocks(&mut *ws)` -> handle `get_mut()` -> `&mut Impl` (protected for the call) -> `request_spans`
  -> steps queued. r1 is not used during the call.
- T4: the mediator's `&**webseed` -> handle `get()` -> `&Impl` reads (UnsafeCell: TB "Cell" permission, SB SRW).
  r1's writes afterwards are fine in both models.
- T5: `&*tor_in`, `&*session` are reads. A read under the emit's protected shared field reference is allowed.
- T6, T8: unchanged. `Rc` is not `Send`; the handle never leaves the session thread except in bug72's `SendBox` (one
  owner, moved while nothing touches it, as its note says). `Core` holds no `Rc`, so `Core: Send + Sync` is unchanged.
- T7: unchanged. The one open condition is S8's cache write inside `on_block`'s `&mut` (sec. 8, Q2).

## 5. Effect order vs upstream; behaviour; records
| step | upstream | base | W2 |
|---|---|---|---|
| create | `make_unique<tr_webseed_impl>` (ctor body: `have_.set_has_all`, `idle_timer_->start_repeating`) webseed.cc:506-512, :183-184 | `new`: Box, the two calls, store address | `new` (the two calls), `RootCell::new`, store address, Box. Nothing observable between: the timer cannot fire before the event loop runs again |
| request_blocks / on_idle / on_rejection / fetch done / use_fetched_blocks / block lambda / data received / publish / dtor | webseed.cc:233-338, :364-457 | as base (BUG-82 order, webseed.013 lock) | unchanged: no body changes |
| swarm: rebuild, bad piece, callback | peer-mgr.cc:712-716, :843, peer_callback_webseed | as upstream | unchanged |

- Behaviour difference (DEV **webseed.014**, p6-fix): "the swarm's `unique_ptr<tr_webseed>` is a Box of a `RootCell`
  handle; the object lives in its own `Rc<UnsafeCell>` allocation, whose address `Core` keeps (RW-19b S9, UNS-06b (d)).
  The peer address in the webseed's events is the object's; the swarm's `&**webseed` is the handle's. Nothing compares
  them: the address comparisons in peer_mgr.rs (:2784, :3311, :3322, :5145, :5606, :6034) involve BitTorrent peers only,
  and :2784 compares a BitTorrent peer with the webseed, which never matched before either." A CORRECTION for webseed.013
  updates the line (Drop unchanged, at :568). `tr_webseed::new(&tr_torrent)` and `new` returning `Self` go in the same
  row.
- PLAN RW-19b: the D-9702 add closes; UNS-06b item (d) is closed by S9. The COORD writes these records.

### 5.2 Upstream
- **UB-webseed-002 (candidate, new):** `tr_webseed_task::on_data_received` webseed.cc:408-416 reads `dead` (a plain bool
  that `stop()` :240 writes on the session thread) on the curl thread **before** it takes the session lock (:415). That is
  a data race on `dead`, and a check-then-lock window: `~tr_webseed_impl` can run `stop()` and free the webseed between
  :410 and :415, and :416 `webseed_->got_piece_data` then uses freed memory. BUG-72 (UPSTREAM_BUGS:1088) records the free
  without the lock while the callback is inside `publish`. This window lies before the lock and stays open even with a
  locking destructor. The port is not affected: it checks liveness under the lock (webseed.rs:603-604, `Core.shared`).
  Record row only, no code change.
- Checked, not a bug: the block lambda :387 captures the raw `webseed_` and checks only that the torrent is alive. In
  upstream production the done function runs on the session thread (session.cc:361), so `run_in_session_thread` runs the
  lambda inline while the webseed is alive.

## 6. Goldens (written FIRST, on the base; appended to tests/rw10_webseed_golden.rs as `rw19b_s9_*`)
Rules as A95 S7 sec. 5: one session-thread closure per step, which returns a snapshot; asserts run on the test thread;
no unwrap/assert inside a closure; own server (`serve`), own torrent, own counters; nothing removed by hand; fixture
teardown closes. Each golden passes on the base before S9 and after it. Mutations run by script in the Linux dev container,
one log per run `ci-logs/A98-S9-mutations.log`, each reverted. The existing RW-10 goldens (6), bug72 and rw15a (a
swarm-owned webseed in the wishlist) are the unchanged regression set: they pin every `Core` path of a `create` webseed
(blocks, rejection, ban, drop, inline bad URL, BUG-72 lock).

Torrent helper `ws_torrent(this, port, real_hashes)` (in the test file, after rw15a.rs:195-215): single file `t`, 65536
bytes, piece length 16384, `url-list` `http://127.0.0.1:<port>/`, paused via `tr_ctorSetPaused(TR_FORCE, true)`.
`pieces` = four `tr_sha1::digest` of 16384 zero bytes (`real_hashes`), or rw15a's fake bytes. `tr_ctorFree` after
`tr_torrentNew`. The webseed is the swarm's own, made by `rebuild_webseeds` through `create_for_swarm`.

| test | steps and snapshot | mutation (base unless "S9") | killed because |
|---|---|---|---|
| G9a `rw19b_s9_swarm_webseed_downloads_the_torrent` | `ws_torrent(real)`, `serve(0)`; closure: `tr_torrentStart(tor)`. Wait up to 30 s for `has_all()` (closure snapshot). Snapshot: (done, `ranges.len() >= 1`, `tr_peerMgrWebseed(&*tor, 0).is_downloading == false` once done): (true, true, true). Path: `on_idle` -> wishlist -> fetch -> `on_block` -> GotBlock through `peer_callback_webseed` | M9a: in `on_idle` :316 `core.with_peer(..)` -> `None::<Steps>` (no request). **S9** M9b: `make_handle` without the store (`Core.peer` null: the failure mode of form A) | (false, false, ..) |
| G9b `rw19b_s9_swarm_webseed_banned_after_bad_pieces` | `ws_torrent(fake)`, `serve(0)`; start. Every piece fails its hash -> `on_got_bad_piece` -> the webseed's `blame` (set by GotBlock through the published address, :3155) -> `add_strike` through the swarm's Box (:2980) -> the 5th strike (`MaxBadPiecesPerPeer` :3357) -> `ban` -> `is_banned_` -> `on_idle` :303 returns. Wait until `ranges.len()` has not changed for 7 s (3.5 idle periods), within 60 s. Snapshot: (`ranges >= 5`, stable, `is_downloading == false`): (true, true, true) | M9c: peer_mgr :2978-2982 (webseed strike loop) removed. M9d: `ban` :413 `is_banned_ = true` removed. **S9** M9e: the handle keeps its own `tr_webseed` base and `base`/`base_mut` return it (the swarm reads `blame` where GotBlock never wrote it). **S9** M9f: the handle's `ban` forwards to nothing | never stable: (.., false, ..) |
| MS9a `rw19b_s9_miri_root_cell_survives_owner_retags` (plain `#[test]`, no session) | `RootCell::new(Probe { x: 0 })`, `p = as_ptr()`; move into `Vec<Option<Box<RootCell<Probe>>>>` (push, then a second push to force a reallocation), `&mut **b` and `get_mut().x += 1`, `unsafe { (*p).x += 1 }` (Δt +1), `get().x == 2`, `(*p).x` read, drop. Run under `cargo miri test` with the default (SB) and with `-Zmiri-tree-borrows`: rc 0 both | control (scratch, **not** committed): the same steps with `Box<Probe>` and `p = &mut *b as *mut` taken before the push: Miri SB reports "tag does not exist in the borrow stack" and TB reports a disabled-tag write. The coder records both outputs in the note | (control) |

Δt: G9a +2 (start closure, snapshot closure), G9b +2, MS9a +1 = **+5**. No existing test line changes (D-697 list empty).
Miri: MS9a is the only new candidate (the forms need no session). Optional: run the existing session-free
`rw10_slab_tests::data_received_races_with_task_insert_and_remove_on_the_session_thread` (webseed.rs:781) under Miri as
evidence that the curl-thread path forms no reference (unchanged by S9; 5000 iterations, slow).
Filters before/after: `webseed rw10 bug72 rw15a rw19b_s9 peer_mgr peer_msgs` plus A92 sec. 5's base set.
G9a/G9b use loopback HTTP, as rw10 does, so they run in the normal test run.

## 7. Files and lines (91609e5c; the single source for the published list)
```
A98-S9: crates/libtransmission/src/webseed.rs(1-10,29-32,36-40,251-260,302-321 insert RootCell after 319,336-374,568-579 comment only if touched,624-700) tests/rw10_webseed_golden.rs(append)
A98-S9 NOT: webseed.rs(552-565: S8) peer_mgr.rs (no line changes; K5) tests/bug72_regress.rs (unchanged) tests/mod.rs rpcimpl.rs rpc_*.rs sys_net.rs and track C's test files
```
- webseed.rs per-file count: 11 -> 13 (`RootCell::get`, `RootCell::get_mut`). :259 stays (now sound), :312 stays, :341
  and :344 stay (`&` instead of `&mut`), nothing else changes. **Production +2 booked, +2 measured**; tests +5.
- If S8 lands first and adds a `Step` arm or moves the cache write, S9 re-locates by content; the hunks do not overlap.

## 8. Interaction with S8 (cache write in `on_block`, :552-565, S8's)
`on_block` runs inside `with_peer` with a protected `&mut tr_webseed_impl` (the closure argument). Its cache write
(:560-561 `write_block_in`, under the whole-session `&mut` :557) is the one call made under that borrow that can reach
far (flush, `tr_ioWrite`, error paths: items 27/28 of S8). W2 is sound if nothing reached from :561 touches this webseed
(handle `get`/`get_mut`, `Core.peer`) or drops the swarm. The swarm's `stop` (:2748-2756) and `on_torrent_stopped`
(:4818) touch no webseed, and a freeing completeness callback runs later, in the GotBlock publish outside the borrow.
That is a precondition S8 owns, so Q2 proposes the step form: `on_block` keeps `unset` :559 under the borrow and returns
`[Step::CacheWrite { block, data }, Step::Publish(GotBlock)]`, with `run_steps` doing the write. The order stays as
upstream (unset, `write_block`, publish: webseed.cc:392-394), and the write leaves the protected borrow. Whoever takes it,
it is 0 unsafe: the :557 block moves into `run_steps`. S9 itself does not touch :552-565.

## 9. Questions for the OWNER
- **Q1** Form: W2 (`RootCell`, +2) replaces A92 sec. 3.7's by-id/serial sketch, which changes behaviour for `create`
  webseeds and would weaken the RW-10/BUG-72 tests (sec. 3). Confirm.
- **Q2** S8 interaction (sec. 8): S8 moves the cache write out of `on_block`'s borrow into a `Step` (0 unsafe, order
  kept), or proves the precondition in its trace. Which, and in which stage (S8 owns :552-565)?
- **Q3** Curl-thread `publish` (T6): the event carries the peer address to a client callback while the session thread may
  hold `&mut` of the object (`on_idle` takes no lock). This is sound only because no callback dereferences the peer for
  GotPieceData (peer_mgr :3037-3040; the test callbacks ignore it). It is the same in upstream. Proposal: a doc line on
  `tr_peer_callback_webseed` (0 unsafe, no behaviour change); the alternative (no peer for off-thread events) changes
  behaviour. Accept the doc line?
- **Q4** Budget: +2 booked/measured, the top of 0..+2. W1 (+3) not taken. Confirm.
- **Q5** UB-webseed-002 (sec. 5.2): add the UPSTREAM_BUGS row (the port is not affected, no code)?

## r2 (review applied; COORD rulings D-10402; coder 98-10)
Every finding of `RW-19b-S9-design-review.md` is applied here. Where r2 and sec. 0-9 differ, r2 wins.
- **Q1/Q4 (D-10402):** W2 confirmed; it replaces the A92 3.7 sketch. Booked +2 production, measured +2 (webseed.rs 11 -> 13).
- **F1:** G9b expects `ranges == 2` and stable, which is (2, true, true). The base run confirmed 2. Each round is one range: four
  blocks make one span and one task. Round 1 gives 4 strikes. The trailing Step::Idle starts round 2, and its first bad
  piece is strike 5, which bans the webseed. The kill under M9d depends on Step::Idle following the Block steps
  (`partial_data_fetched`, `use_fetched_blocks`), because `stop()` has already stopped the timer. The test comment says so.
- **F2:** the SAFETY texts of `RootCell::get`/`get_mut` name every path that turns `Core.peer` into a reference:
  - `Core::with_peer`;
  - the GotBlock arm reached from `Core::publish` (peer_mgr.rs `blocks_sent_to_client`/`blame` writes);
  - the `has_piece` read in `tr_peerMgrGetNextRequests_raw` (from `on_idle`).

  Each is statement-scoped on the session thread, and none overlaps a `get`/`get_mut` borrow. The curl thread's
  GotPieceData publish never dereferences the address. The with_peer SAFETY says "on the session thread (the inline test
  mediator would call it on the curl thread, and no webseed test uses one)".
- **F3 (T6 corrected):** "webseed object: no access through r1 (sound); swarm, torrent and session: written from the curl
  thread under the session lock only, see T9".
- **T9 (new row, not S9, residual):** the GotPieceData arm (peer_mgr `on_client_got_piece_data`) runs on the curl thread
  under the session lock. It writes `bytes_downloaded_`, then `set_date_active(&mut self)` (a whole-torrent `&mut`),
  then `add_downloaded(&mut self)` on the session, and it reads `(*s).tor`. Timer callbacks run with no lock, so the
  session thread's `on_idle` can hold `&mut tr_swarm` / `&tr_torrent` (`tr_peerMgrGetNextRequests_raw`) at the same time.
  Under SB that is cross-thread aliasing, and it is a data race wherever an unlocked session-thread path reads the same
  fields. The shape is the same before and after W2 and the same upstream. **Not fixed in S9.** The COORD opens a
  residual item (UNS-06b follow-up). UNS-06b (d) closes only for the webseed object.

  The Q3 doc line on `tr_peer_callback_webseed` says that ClientGotPieceData arrives on the curl thread under the
  session lock, that the callback may touch only lock-protected state, and that it must not dereference the peer for
  that event.
- **F4:** T5 is UB under SB only. Under TB the `&mut` reborrow is a read, and nothing writes through `tor`. The fix (`&`) is
  unchanged.
- **F5 (verdict):** sound given S8 precondition P8. P8 says that nothing reached from the cache write in `on_block`
  (webseed.rs `write_block_in`, under the protected `&mut`) touches this webseed (handle `get`/`get_mut`, `Core.peer`) or
  drops its swarm. The step form for that write (Q2) belongs to S8. S9 does not touch the `on_block` lines.
  UNS-06b (d) is closed only once S9 has landed together with either S8's step form or S8's proof of P8. Until then, P8
  is open.
- **F6:** T1. The first Box retag after `new` returns, at `create`'s `as Box<dyn>`, pops the address (Miri retags Box
  values like `&mut`). The conclusion stands.
- **F7:** `impl tr_peer__virtual for RootCell<tr_webseed_impl>` forwards the eight required methods: `base`, `base_mut`,
  `get_piece_speed`, `display_name`, `has`, `active_req_count`, `request_blocks` and `ban`. `maybe_cancel_block_request`
  keeps its default, as on the object.
- **F8:** the upstream bug is **UB-webseed-001**. The row is written by paperwork, not by S9. The anchor
  `// [upstream-bug: UB-webseed-001]` is in `on_data_received` (webseed.rs 641).
- **F9:** the with_peer doc says "steps run from `on_idle` must not free the webseed (true: SentRequest, GotRej)". There
  is no code change.
- **F10:** MS9a moves the handle through a `Box<dyn Trait>` in a Vec and reallocates the Vec. It then upcasts
  `&mut **b as *mut dyn` (as peer_mgr's bad-piece loop does), calls a fn with `get_mut()`'s protected `&mut`, and writes
  through `p`. It runs with `MIRI_ONLY=rw19b_s9_miri scripts/miri.sh rw10_webseed_golden`, with and without MIRI_TREE=1.
  Row M-38 is in docs/phase4/miri-list.md.
- **Tests Δt measured +2, not +5:** `ws_start`'s `tr_torrentStart` block and MS9a's one block. The snapshot closure uses
  `torr` and has no unsafe.
