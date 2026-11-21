# RW-19b S4 code review (A92, reviewer 92-R5 opus)

Commit 7032571b (base fdf73b83). Against `RW-19b-design.md` r3 (sec. 2 rows Q..25, 3.5, 3.9, 5 row 4, 6, 10 N6/N7)
and `RW-19b-S4-note.md`. Lines are of 7032571b unless marked "base" (fdf73b83) or "f3" (f3c2ce21, the design's lines).

## Verdict: FIX

Two small text/visibility fixes in peer_mgr.rs (F1, F2), both inside the S4 ranges, no behaviour change, no unsafe
change. The design questions (a)-(e) all come out in the coder's favour; nothing else blocks.

## Findings

F1 (low, C10; peer_mgr.rs:2383). `tr_swarm::ensure_info_exists` is now a **`pub` safe fn** that dereferences a
caller-supplied `session: *mut tr_session` (:2416 closure, :2418 `global_address`). `tr_swarm` is `pub` in `pub mod
peer_mgr` (lib.rs:249, peer_mgr.rs:3367), so the safe signature is reachable from outside the crate with any pointer.
Before S4 the deref went through the swarm's own `tor` field (an invariant of the type), not through an argument. The
design's own form for a safe fn over `*mut tr_session` is `pub(crate)` (sec. 1 C10). Only caller: peer_mgr.rs:4403.
Change: `pub fn ensure_info_exists(&mut self, session: *mut tr_session, ...` ->
`pub(crate) fn ensure_info_exists(&mut self, session: *mut tr_session, ...` (one token; unsafe count unchanged).

F2 (low, stale deviation tag inside the S4 range; peer_mgr.rs:4377). The tag above `tr_peerMgrAddPex` still says
"the lock is the swarm's session lock (the same session mutex as the manager's)"; after item 25 the lock is
`tor.session_lock()` (:4391). The DEV row peer_mgr.673 is already correct. Change the line to:
`// [deviation: peer_mgr.673] RW-15f item 4: the torrent by `&tr_torrent` (safe fn); RW-19b item 25: the lock is the torrent's session lock read from `tor` (the same session mutex as the manager's), and the session is passed to ensure_info_exists`

N1 (no change in S4; home S7). torrent.rs:7079 (outside the S4 ranges) "the call re-enters self only through the
swarm raw pointers" is stale after item 25: the AddPex path no longer reaches the torrent through the swarm at all.
Reword when S7 edits `on_tracker_response_queued` (sec. 3.5 row 24 family), e.g. "the AddPex path reads the torrent
only through `self` (RW-19b item 25)".

## (a) Item 25: F14 vs the coder

Both are right, about different code. F14 (design review r1) describes the **base**: fdf73b83 peer_mgr.rs:4389
`s.session_lock()` -> `tr_swarm::session_lock` :2136 -> `tr_swarm::unique_lock` :2129-2131 -> `(*this).tor` (a read of
the torrent's `session` field through `swarm.tor`), and base :2414 `(*self.tor).session`, :2418
`(*(*self.tor).session)`. Those are foreign reads of the torrent under the callers' protected `&mut tr_torrent`. F14's
"Required change" (first option) is exactly what design r3 sec. 3.5 adopted and S4 implemented, and F14 itself says the
receiver of `add_pex` is not the issue ("`add_pex(&self)` does not make the path sound"). Keeping `add_pex(&mut self)`
is the design's form (sec. 2 row 25, sec. 3.5 last bullet).

After S4 the full AddPex path (peer_mgr.rs:4378-4413):
- `tor.swarm_ptr()` peer_mgr.rs:3962-3973: reads `self.session`, `self.id()` through `tor` (child of the caller's
  reference); `(*mgr).swarm_of` :3931-3938 reads only the manager's `swarms_` map.
- `s: &mut tr_swarm` :4387: the SwarmBox allocation, not torrent bytes. `s.manager` :4388: swarm field.
- `tor.session_lock()` torrent.rs:475-479 -> `tr_session::unique_lock(self.session)` session.rs:2019-2025
  (`addr_of!` of `session_mutex_`, no session retag): the torrent field is read through `tor`.
- `(*manager).blocklists_` :4400: manager field.
- `ensure_info_exists` :2383-2434: `get_existing_peer_info` :2360 (pool), `found_at` :302 / `set_pex_flags` :703
  (peer info), `tr_peer_info::new` :109-136 (values; `update_canonical_priority` :1779 may call the advertised-port
  closure -> `(*session).advertisedPeerPort()`, a session read), `global_address(&self)` session.rs:2997 (`ip_cache_`,
  an `Rc`), `stats` RefCell and `pool_is_all_upload_only_` Cell (swarm). `session` is `tor.session` (:4403), the same
  pointer value as the base's `(*self.tor).session` (swarm found by `tor`'s own id in `tor`'s own session's manager),
  so the session retags (`&tr_session` in `global_address` and the closure) are the same as in the base.
No torrent byte is read through `swarm.tor` or the table on this path. Callers (every one, `grep -E
"add_pex\(|tr_peerMgrAddPex\("`):

| caller | torrent reference held above | after S4 |
|---|---|---|
| torrent.rs:490-494 `add_pex(&mut self)` -> `tr_peerMgrAddPex(self, ..)` | `self` (protected), passed as a shared child | reads through the child only: sound |
| torrent.rs:7081 `on_tracker_response_queued(&mut self)` -> `self.add_pex` | protected `&mut self` | sound (as above) |
| resume.rs:182-185 `add_peers(tor: &mut)` -> `tor.add_pex` (callers `load_peers`, resume `load`, `init_load_resume_(&mut self)`) | protected `&mut tr_torrent` chain | sound (as above) |
| session.rs:4190 `DhtMediator::add_pex(&mut self)` -> `tr_peerMgrAddPex(&*tor, ..)` | none (tor from the table; the mediator is a Box owned by tr_dht, session.rs:3688, not a session field) | unchanged by S4; table provenance is C7 (S5) |
| session.rs:4247 LPD mediator -> `tr_peerMgrAddPex(&*tor, ..)` | none (tor from the table) | unchanged; C7 (S5) |
| peer_msgs.rs:2377, :2381, :2389 `tr_peerMgrAddPex(&*(*this).tor_, ..)` | `tor_` stored from the swarm (item 16 C3) | unchanged; S7 (16-C3) |
| tests: c40_regress.rs:154-168, rw15a_regress.rs:129-175, rw15e_regress.rs:212-213, rw15f_regress.rs:33, peer_mgr_wishlist_test.rs:4156 | `&*tor` from raw test pointers | unchanged |

So the F14 hazard is closed for every caller that holds a protected `&mut tr_torrent`; the remaining callers do not hold
one and their pointer provenance belongs to S5/S7 as designed. The coder's soundness note (S4 note lines 37-42) is
correct.

## (b) The -1 production unsafe

Base peer_mgr.rs (ensure_info_exists; same lines at f3) had three unsafe blocks: :2414 `let session = unsafe { (*self.tor).session }`,
:2416 the closure `unsafe { (*session).advertisedPeerPort() }`, :2418 `unsafe { (*(*self.tor).session).global_address(..)
}`. Now: :2416 the closure (unchanged) and :2418 `unsafe { (*session).global_address(..) }`. The session read moved to
`tr_peerMgrAddPex` as the plain field read `tor.session` (:4403) on a `&tr_torrent`, which needs no unsafe; no helper
and no new block anywhere (diff: one `unsafe` removed, the timer_maker block :1537 rewritten 1:1, nothing added).
count-unsafe peer_mgr.rs 179 -> 178, TOTAL 1804 -> 1803 (`ci-logs/A92-S4-checks.log`). A real removal under D-685.
Protector check: `tor.session` is a read through the caller's own child reference; `(*session)` then forms the same
`&tr_session` retag the base formed through `(*self.tor).session` (same pointer value, same provenance: the value is
copied out of the same torrent field). No caller of the path holds a protected `&mut` of a session field (the DHT and
LPD mediators are separate Boxes, session.rs:3688), so no protector conflict is added; one (the read through
`swarm.tor`) is removed.

## (c) C6s sites

All 18 sites named in sec. 3.9 (torrent.rs 10, session.rs 8, incl. N6 :4266, :5154 and A3 :8428) and the Q/Qs sites
(torrent.rs:1984, :1997) now use the field place: `tr_torrents::get/get__2/get_all/iter/size(&self)` (torrents.rs:64,
:381, :206, :258, :164) give a shared retag of `torrents_` only; `torrents_.remove`/`add` (:431, :415),
`torrent_queue_.remove`/`set_pos` (`&mut self`) and on_queue_timer's `&mut (*this).torrents_` give a `&mut` of that one
field, ending with the statement (or with the candidate vector, session.rs:5172). Every new retag is a sub-range of the
old whole-session `&mut` (session.rs:1976-1980 `torrents(&mut self)`, :1994-1998 `torrent_queue(&mut self)`) with equal
or weaker permission, so no site can add a conflict, and none forms a whole-session `&mut` any more. Remaining
`.torrents()` / `.torrent_queue()` in production are the design's "stay"/"not changed" sites (session.rs:7112) or files
out of wave 1 (announcer.rs, rpcimpl.rs, torrent_magnet.rs:744, tr_lpd.rs's own mediator, peer_mgr.rs:1504/:1514/:7019).
Q: `get_pos(&self)` (torrent_queue.rs:236-270) takes the Vec, and puts it back before both returns (:253, :268); the
body calls nothing outside the queue, so no re-entry can see the taken (empty) cache; no new panic site. `remove`
uses `get_mut` (:207).

## (d) Order of effects; golden

No ordering change: same calls in the same order; the lock is taken at the same point (after the swarm lookup, before
the loop) on the same mutex `Arc` and dropped at return; `ensure_info_exists` gets the same session value; the Cell
take/put brackets have no effect visible to anything but `get_pos` itself; C6s/A3/26a/L1/L2 change retag width, a
comment or a pointer type. **No golden or mutation is needed.** The only effect a wrong edit could have that no
existing test sees is a lost put-back in `get_pos` (cache emptied, same results, recomputed next call): a performance
effect, not an ordering one, so not golden-worthy. Item 25's observable results (n_used, peer-info fields) are pinned
by c40 `SessionTest_c40_bug55b_add_pex_slice_adds_the_peers`, rw15a/e/f and the rw13 pex tests.

## (e) Ranges, DEV rows, L2

- Every hunk lies inside the S4 ranges of sec. 6, mapped back from fdf73b83 to f3c2ce21 through `git diff -U0
  f3c2ce21 fdf73b83` (39 hunks, all OK; e.g. session.rs:5171 -> f3 5153-5154, :7388 -> f3 7344-7345, :8496/:8498 ->
  f3 8426/8428; peer_mgr.rs unchanged between f3 and base). Only DEVIATIONS.md outside the code list (records, allowed).
- `DEV torrent_queue.003`: anchors torrent_queue.rs:143 (field tag) and :235 (get_pos tag) are the tag lines;
  upstream torrent-queue.h:42 (`get_pos` decl), :68 (`pos_cache_`), torrent-queue.cc:48 (`get_pos` def) verified.
- `DEV peer_mgr.673`: anchors :2382 (new tag) and :4377 (tag) are the tag lines; upstream peer-mgr.cc:536
  (`ensure_info_exists`) and :1473 (`tr_peerMgrAddPex`) verified. The row text is right; the :4377 tag text is not (F2).
- devcheck rc 0 (1857 rows, findings 0).
- L2: no assert, unwrap or RefCell borrow added. HandshakeMediator::new :1492 `if is_null() { panic!(..) }` replaces the
  old `.expect` with the same text (not added; `new` runs at tr_peerMgrNew). `// SAFETY:` directly above each touched
  `unsafe`; `//|` lines unmoved.

## Evidence

- Review run (Linux dev container, this worktree at 7032571b): `scripts/dev.sh cargo test -p libtransmission --lib --
  c40 rw15 torrent_queue queue pex resume handshake peer_io dht lpd`, log `ci-logs/A92-S4-review-tests.log`: `test result: ok. 132 passed; 0 failed; 3 ignored; 0 measured;
  1588 filtered out`, rc 0 (first attempt rc 101: the worktree lacked `upstream/`; synced by the rulebook rsync, re-run).
- Coder logs re-read: `ci-logs/A92-S4-before.log`/`-after.log` (374 = 374 ok), `-check.log`, `-fmt.log`, `-checks.log`.
