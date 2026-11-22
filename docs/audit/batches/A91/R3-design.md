# A91 R3 (BUG-94): WebMediator::clamp without curl-thread access to torrent bytes — design

Base: A91-R3 at 34b6d4e3. No product code here. Sources: A98 BUG-94-S10-note.md "R3", BUG-94-S10-code-review.md "R3".

## 1. Problem
- `tr_session__WebMediator::clamp` (session.rs:4404-4418) runs on the curl thread (web.rs:337, `write_callback` ->
  `self.shared.mediator.get().clamp(tag, bytes_used)`). It takes the session lock (:4408), looks up the torrent
  pointer in `torrents_` (:4412, place access, RW-19b C6s), then calls `(*tor).bandwidth()` (:4415).
- `tr_torrent::bandwidth(&mut self)` (torrent.rs:514-516) forms a whole-torrent `&mut tr_torrent` on the curl thread.
- The session thread holds and uses `&mut tr_torrent` without the session lock (RPC setters such as
  `set_speed_limit`/`use_speed_limit` (torrent.rs:533-555), `tr_torrentUseSessionLimits` (torrent.rs:3688-3690),
  `set_dirty`, `save_resume_file`, every `&mut self` method). Upstream takes no lock there either.
- The data the clamp needs (band state) is already mutex-protected in `Node` (bandwidth.rs:489-500), so there is no
  hardware data race. The defect is the aliasing model: the curl thread reads the bytes of the `tr_torrent`
  allocation (at least the `bandwidth_` field, torrent.rs:3070, i.e. the `Arc<Node>` pointer) while a session-thread
  `&mut tr_torrent` covering the same bytes is live and used again later.
  - SB: a read through the curl thread's tag (raw `tor`, `&tr_torrent`, `&tr_bandwidth` or the place
    `(*tor).bandwidth_`) disables every Unique above it on those bytes; the session thread's next use of its `&mut`
    (or a protected `&mut self` mid-call) is UB. A session-thread `&mut` retag (a write in SB) likewise kills the
    curl thread's shared tag mid-`clamp`. This holds for **any** byte of the torrent, not only `bandwidth_`.
  - TB: base form: the curl thread's `&mut tr_torrent` reborrow is protected for the duration of `bandwidth()`; a
    session-thread write to any byte it covers in that window is UB (protector). The place read of `bandwidth_`
    would be TB-clean (those bytes are never written after construction), but not SB-clean.
- Conclusion: changing the `tr_bandwidth` setters to `&self` does not help: the session thread still forms
  whole-torrent `&mut` through every `&mut self` torrent method. The only form sound under both models is one in
  which the curl thread touches **no byte of `tr_torrent`**.

## 2. Candidate forms
| form | what | prod unsafe | SB | TB | lines outside grant |
|---|---|---|---|---|---|
| A | `(*tor).bandwidth__2().clamp(..)` | 0 | UB (whole-torrent `&` vs session `&mut`) | UB window: the protected `&self` of `bandwidth__2` covers the whole torrent; a session-thread write to any byte of it during the call is UB | none |
| B | `&self` setters on `tr_bandwidth` + place `(&(*tor).bandwidth_).clamp(..)` | 0 | UB: whole-torrent `&mut` from every `&mut self` torrent method still covers `bandwidth_` | clean (field never written) | bandwidth.rs setters only; but not sound under SB |
| C | **share in the table**: `tr_torrents` keeps a second owner of each torrent's bandwidth node (`Arc<Node>` handle), registered by `addTorrent` and cleared by `remove`, both under the session lock; the mediator clones it under the lock and clamps through it | **-1** | clean | clean | torrents.rs (struct, new, remove, 2 new fns), session.rs:8595 (+1 line) |
| D | the webseed task carries a node handle instead of the torrent id (`speed_limit_tag`) | -1 | clean | clean | web.rs FetchOptions/task API, webseed.rs: changes upstream's mediator API (`clamp(int torrent_id, ..)`) — rejected (D-19050) |
| E | all session-thread torrent access through raw receivers (no `&mut tr_torrent`) | ? | clean | clean | hundreds of lines (RW-19b scale) — rejected |


## 3. Chosen form: C (share in the table)
### 3.1 Code (exact shape)
bandwidth.rs (append after the `tr_bandwidth` struct/Node block, ~bandwidth.rs:536; Rust-only, no `//|` line):
```rust
/// A second owner of a bandwidth node (A91 R3): lets the curl thread clamp a torrent's node without reading the
/// torrent. Only `&tr_bandwidth` is handed out; the node state behind it is mutex-protected.
pub(crate) struct tr_bandwidth_share(tr_bandwidth);
impl Clone for tr_bandwidth_share { fn clone(&self) -> Self { Self(tr_bandwidth { node: self.0.node.clone() }) } }
impl std::fmt::Debug for tr_bandwidth_share { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("tr_bandwidth_share") } }
impl tr_bandwidth_share { pub(crate) fn bandwidth(&self) -> &tr_bandwidth { &self.0 } }
impl tr_bandwidth { pub(crate) fn share(&self) -> tr_bandwidth_share { tr_bandwidth_share(tr_bandwidth { node: self.node.clone() }) } }
```
`tr_bandwidth` gets no `Clone` (upstream deletes its copy constructor); `tr_bandwidth` has no `Drop` (the deparent is
`Node::drop`, bandwidth.rs:151), so a second handle only delays the node's drop while it lives (see 3.3).

torrents.rs (outside the grant):
- struct :237-241: `+ bandwidth_: Vec<Option<tr_bandwidth_share>>,` (index = torrent id; `derive(Clone, Debug)` holds).
- `new` :244-248: `+ bandwidth_: Vec::new(),`.
- `remove` after :441 (`self.by_id_[tor_id] = null`): `+ if let Some(s) = self.bandwidth_.get_mut(tor_id as usize) { *s = None; }`.
- new impl block after :449 (Rust-only, `// [deviation: torrents.0xx]`):
  `pub(crate) fn set_bandwidth_share(&mut self, id, share)` (resizes to `id + 1`, stores `Some(share)`) and
  `pub(crate) fn bandwidth_share(&self, id) -> Option<tr_bandwidth_share>` (`self.bandwidth_.get(id as usize)?.clone()`;
  ids are `> 0` and come from `add`, a negative `i32` maps to a huge index and returns `None`, as `get` returns null).

session.rs `addTorrent` :8594-8597 (outside the grant; not in inflight-B/C: B101 holds 8408-8508 at 520bd0f3, where
`addTorrent` is also at 8592; C100 holds 8494): inside the existing `unsafe` block, after `let id = ...add(tor);`:
`+ (*this).torrents_.set_bandwidth_share(id, (*tor).bandwidth__2().share());` (SAFETY text of the block extended by
"the share is a place borrow of the table like `add`"). 0 new unsafe sites.

session.rs `clamp` :4410-4415 (granted):
```rust
//|     auto const* const tor = session_->torrents().get(torrent_id);
        // SAFETY: (unchanged C6s text) ... A91 R3: the lookup clones the torrent's bandwidth share from the table under
        // the lock, so no byte of the torrent is read on this thread.
        let tor = unsafe { (*self.session_).torrents_.bandwidth_share(torrent_id) };
//|     return tor == nullptr ? 0U : tor->bandwidth().clamp(TR_DOWN, byte_count);
        match tor { None => 0, Some(tor) => tor.bandwidth().clamp(TR_DOWN, byte_count) }
```
The third `unsafe` (:4414-4415) goes. Structure and order kept: lock, lookup, null test, `bandwidth().clamp(TR_DOWN, ..)`.
`tor` (the share) is declared after `lock`, so it drops before the lock is released.

torrent.rs 505-575 and web.rs: **no change**. `bandwidth(&mut self)` stays; after C its only callers are on the session
thread (torrent.rs:535, 549, 3688, 3690, 5009, 7039-7041; peer_io.rs:1538 and peer_mgr.rs:6828 are session-thread).

### 3.2 Unsafe delta
Production: session.rs -1 (:4414-4415); addTorrent 0 (existing block); torrents.rs 0; bandwidth.rs 0. **Net -1.**
No new `unsafe impl` in production: the share is created on the session thread inside `tr_session`, cloned and dropped
on the curl thread under the session lock, exactly as the base reached the same `Node` from that thread (cf. the
`SendBandwidth` note, webseed.rs:219-224). Tests: +6 (see 4).

### 3.3 Soundness
Curl-thread accesses under C: (1) the `torrents_` field of `tr_session` by place (existing C6s argument, unchanged);
(2) the table's `bandwidth_` Vec heap; (3) the `Arc` count (atomic); (4) `Node` through `&Node` (mutexes).
- Ordering: every write to (2) (`set_bandwidth_share` in `addTorrent`, `remove` in `tr_torrentFreeInSessionThread`,
  torrent.rs:4304) runs on the session thread under the session lock (addTorrent's `# Safety`, BUG-91 text at :4304);
  the curl thread reads (2) under the same lock. No data race.
- SB: the session thread's `&mut tr_torrent` / `&mut tr_bandwidth` retags cover the torrent allocation only; the `Arc`
  heap (`Node`) is never retagged by them (a reference retags its pointee bytes, not memory behind an `Arc`/`NonNull`).
  The Vec heap is reached through `Vec`'s raw `NonNull`, also not retagged by a `&mut tr_session`/`&mut tr_torrents`.
  All `Node` accesses on both threads are `&Node` -> `Mutex` (UnsafeCell: SharedReadWrite). The curl thread touches
  no byte of `tr_torrent`, so no Unique on the torrent is ever disabled. Clean.
- TB: same argument per location; `Node` bytes are interior-mutable (Cell permission), Arc counts are atomics. Clean.
- Lifetime/behaviour: the share is the same node as `tor.bandwidth_` (the field is never reassigned: it is set once
  at torrent.rs:401, moved with the torrent, linked by `set_parent_shared`, which keeps the node). `remove` drops the
  table's handle before the torrent is freed, and the curl thread's clone lives only under the session lock, which
  `tr_torrentFreeInSessionThread` also holds; so the torrent's own field is still the last owner and `Node::drop`
  (deparent) runs at the same point as before. Unknown or removed id: `None` -> 0, as the null pointer did.
- Lock order unchanged (session lock, then `band_`, as the base).

## 4. Tests (new `src/tests/a91_r3_bandwidth_share.rs`, one append line `pub mod a91_r3_bandwidth_share;` after
tests/mod.rs:455; session-less, Miri-runnable)
Why no test fails on the base through production code: `WebMediator::clamp` needs a `tr_session` (its ctor needs
libevent: an FFI call Miri cannot run, scripts/miri.sh header) and the curl write callback (a native callback into Rust:
unsupported). ASan sees nothing (no memory error; the defect is aliasing-model only). So the regression is pinned on the
production pieces the mediator now uses: `tr_torrents::bandwidth_share` and `tr_bandwidth::clamp`.
- T1 `a91_r3_miri_mediator_read_races_session_setters` (two threads, `std::thread::scope`, one `Barrier(2)`):
  `tor = Box::into_raw(tr_torrent::new(tr_torrent_metainfo::new()))`; `torrents.add(tor)` (one entry: no comparator
  call); `torrents.set_bandwidth_share(id, (*tor).bandwidth__2().share())`.
  - session thread: `let t = &mut *tor;` `t.use_speed_limit(TR_DOWN, true)`; wait 1; wait 2;
    `tr_torrentUseSessionLimits(t, false); t.use_speed_limit(TR_DOWN, false)`; wait 3; wait 4; `t.speed_limit(TR_DOWN)`
    (same `t` used after each curl-side read, which is what SB punishes).
  - curl thread: wait 1; `let a = torrents.bandwidth_share(id).map_or(0, |b| b.bandwidth().clamp(TR_DOWN, 1000))`;
    wait 2; wait 3; `let b = ...` same; wait 4.
  - asserts: `a == 0` (limited, `bytes_left_` 0), `b == 1000` (unlimited, parent limits off); then on the main thread
    `torrents.remove(&*tor, 0)`, `bandwidth_share(id).is_none()`, `Box::from_raw(tor)`.
  Test unsafe: `unsafe impl Send` for a raw-pointer wrapper, `unsafe impl Sync` for a `&tr_torrents` wrapper, `&mut *tor`,
  `(*tor).bandwidth__2()`, `&*tor`, `Box::from_raw` (+6), each with SAFETY.
- T2 `a91_r3_share_is_the_torrent_node_and_dies_with_the_entry` (one thread): `top = tr_bandwidth::new_shared(None,true)`,
  torrent node parented under `top`; set a down limit through `t.set_speed_limit`/`use_speed_limit`, check the share's
  `get_desired_speed`/`clamp` equal `t.bandwidth__2()`'s (same node); `remove` -> `None`; after `Box::from_raw` drop,
  `top.child_count() == 0` (deparent timing unchanged: the table does not keep the node alive).
- Base demonstration (worker, recorded, not committed): T1 with the curl-side read replaced by the base form
  `(*torrents.get(id)).bandwidth().clamp(TR_DOWN, 1000)`: expected Miri SB UB at the session thread's use of `t` after
  wait 2 (tag disabled by the curl-side retag). Record the TB outcome as observed.
- Runs: `MIRI_ONLY=a91_r3 scripts/miri.sh a91_r3_bandwidth_share` and with `MIRI_TREE=1` (both clean after C);
  `cargo test -p libtransmission --lib -- a91_r3 torrents_test bandwidth webseed rw10 bug72`.
- Mutations: M1 `remove` keeps the share (T1 `is_none` / T2 child_count kill it); M2 `addTorrent` registers no share
  (clamp returns 0 for a live torrent: only visible in session tests: run `rw10`/webseed goldens with a speed limit or
  record as survivor with reason); M3 share made from a fresh node instead of the torrent's (T2 kills).

## 5. Lines touched (at 34b6d4e3)
- Granted: session.rs 4410-4415 (clamp: 4415 sits 3 past "~4412"; same function); bandwidth.rs append ~536 (new
  type + `share()`, not a receiver change: COORD to confirm it is inside "bandwidth.rs (receivers)");
  new src/tests/a91_r3_bandwidth_share.rs; tests/mod.rs append after 455.
- **Outside the grant (OWNER):** torrents.rs 237-241, 244-248, 441-442 (insert), new block after 449;
  session.rs 8594-8597 (`addTorrent`, +1 line in the existing unsafe block).
- Not touched: torrent.rs 505-575, web.rs 330-345.
- Records (COORD): DEVIATIONS torrents.0xx (table keeps a share of each torrent's bandwidth node; upstream reads the
  torrent), bandwidth.0xx (`tr_bandwidth_share`).
