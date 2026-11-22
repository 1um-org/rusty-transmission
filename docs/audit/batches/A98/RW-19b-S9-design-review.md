# RW-19b S9 design review (A98, reviewer 98-6 opus; no code, no cargo)

Reviewed: `RW-19b-S9-design.md` r1 (cd9acfd8). Code: base 91609e5c, `crates/libtransmission/src/` unless named. Upstream:
`upstream/libtransmission/webseed.cc`, `peer-mgr.cc`. Context read: A92 `RW-19b-design.md` sec. 1, 3.7; D-19045, D-19050.
I checked every claim below against the code by reading it. Nothing was built or run.

## Verdict: ACCEPT WITH CHANGES

Form W2 (`Rc<UnsafeCell>` root cell, with the swarm's Box holding the handle) is sound under SB and TB for the webseed object. It
keeps upstream's function structure and order of effects, and it costs +2, which is credible. Rejecting the r3 by-id
sketch is correct. The three production paths (T1, T2, T5) are real under SB. T5 is UB under SB only (F4). Three changes
are must-fix:
- the G9b golden as written fails on the base (F1);
- the SAFETY text W2 prescribes is not true as worded (F2);
- the T6 "checked, sound" row misses torrent and session writes from the curl thread (F3).

Two must-fix items are wording on the verdict (F5) and on the curl thread (F3). None changes the W2 code plan or the unsafe
count.

Findings: High 1 (F1), Medium 3 (F2, F3, F5), Low 6 (F4, F6-F10). Must-fix: F1, F2, F3, F5.

## Claims verified (no change asked)
- **T1** (webseed.rs:358, :372, :681, peer_mgr.rs:2705-2706): `r1` comes from `u1`, a child of the Box tag. The first
  Box retag after `new` pops it under SB. Under TB, a later write through a Box-derived sibling disables `u1`. This is real.
- **T2** (peer_mgr.rs:2978-2981, add_strike :2731-2738, ban -> stop webseed.rs:405): `&mut **webseed` is a Unique
  retag of the pointee, and the strike and ban writes follow. This is real under both models.
- **T3** is test-only. The only `request_blocks` callers on a webseed are rw10:200 and :422; peer_msgs uses
  `queue_request_blocks`. This is real.
- **T4** (peer_mgr.rs:3447, :4080, webseed.rs:312-316): the foreign read freezes the Active `u1`, and the write at :447
  is then UB under TB. This is real.
- **K1, K2, K5, K6**: the line numbers match the base. `tr_peer__virtual::has_piece` is an inherent fn on the dyn type
  (peer_common.rs:456-460), so the mediator reads only `has()`.
- **W2 soundness.** `Rc::new` leaks a Box into a raw pointer, and every `&RcBox` deref adds SRW items next to that pointer.
  `r1` (`UnsafeCell::get`) and the parent of every later `get`/`get_mut` therefore sit in one SRW block. The Unique retag
  of `get_mut` is a write through a member of that block, so `r1` survives it. A later write through `r1` pops only the
  dead Unique. Under TB, `&UnsafeCell` gives `r1` a tag that tolerates foreign writes.

  Moves and retags of the swarm's `Box<RootCell>` cover only the 8-byte `Rc`. `Rc` is `!Send`, but nothing clones it
  (no `Clone`, no `Weak`). It is touched only on the session thread, and bug72's `SendBox` hands it on through channels as
  a single owner. `tr_swarm`, `tr_torrent` and `tr_session` have no `unsafe impl Send`, and `tr_webseed_impl` was already
  `!Send`.

  On drop order: `Rc` runs `tr_webseed_impl::drop` (webseed.rs:568-579) when the handle's Box is dropped, as the Box
  did. That drop clears `Core.peer` under the session lock before the allocation goes, so no `Core.peer` is left dangling
  after `rebuild_webseeds` :2690 or after the swarm drops. Nothing casts a dyn webseed address to `tr_webseed_impl` or
  `tr_webseed` (grep), so the DEV address split is safe. The address comparisons the design lists (:2784, :3311, :3322,
  :5145, :5606, :6034) involve BitTorrent peers only.
- **T5 fix at 0.** `tr_peer::new(&tr_torrent)` (peer_mgr.rs:3980), `tr_torrent::bandwidth__2(&self)` (torrent.rs:523),
  `tr_session::timerMaker(&self)` (session.rs:1896) and `TimerMaker::create__2(&self)` (timer.rs:152) all take `&`, so
  `&*tor_in` and `&*session` compile and need no new unsafe.
- **Rejecting form A** is correct. `tr_webseed::create` with a client callback is used only by rw10 (rw10:195, :420)
  and bug72. By-id resolution would never find those webseeds, so the tests would have to go through the swarm, where
  `record` cannot be injected. That weakens them, which D-697 forbids, and D-19050 R1 then excludes the form.
- **+2 is credible.** `get` needs one unsafe block (`&*UnsafeCell::get`) and `get_mut` needs one. A safe `get_mut` through
  `Rc::get_mut(..)` needs an `unwrap` or `expect` on the session thread, which L2 forbids. W1 is +3. No sound form at
  +0 or +1 keeps the trait's `fn base(&self) -> &tr_peer`.
- **G9a** fails under M9a and M9b and passes on the base. The mechanism: on_idle :303/:316 return without a request, and
  Step::Idle only reaches the same on_idle. The bound is 30 s, and the test owns its server and torrent.
- **UB-webseed-002 is real.** At webseed.cc:410 the curl thread reads `dead` with no lock (`stop()` writes it at :240 on
  the session thread), which is a data race. The lock is taken only at :415, and :416 calls `webseed_->got_piece_data`.
  `~tr_webseed_impl` (:192-195) can run `stop()` and free the webseed between :410 and :415. A locking destructor
  (BUG-72's fix) does not close this window, because the check is not repeated under the lock. The task object itself
  stays alive, since only `on_partial_data_fetched` :426-429 frees it, so the use-after-free is on `webseed_`. The port is
  not affected: the liveness check runs under the lock (webseed.rs:603-604), and Drop clears `live` under the same lock
  (:573-575).

## Findings

**F1 (High, must-fix). The G9b snapshot `ranges >= 5` contradicts the code, so the golden fails on the base.**
`ws_torrent` has 4 pieces of one block each. `Wishlist::next` sorts the wanted blocks and calls `make_spans`
(peer_mgr_wishlist.rs:161-164, :38-56), which merges blocks 0..4 into one span. `request_spans` (webseed.rs:437-450)
then makes one task, and the single-file torrent gives one chunk, so each round is **one range**. The piece check is
synchronous (`on_block_received_queued` torrent.rs:7479-7500 calls `check_piece` then `on_piece_failed`), so:
- round 1 gives 4 bad pieces and 4 strikes;
- the trailing Step::Idle (webseed.rs:520) starts round 2;
- the first bad piece of round 2 is strike 5 (`MaxBadPiecesPerPeer`), which bans the webseed;
- the trailing Idle then returns at :303.

The count is stable at **2**, so the snapshot (true, true, true) is (false, true, true) on the base.

Change in sec. 6, G9b row: snapshot `ranges == 2` (and stable). Write it as `ranges >= 2` only if the coder's base run
shows another count; the note then records the observed count and this trace. Each mutation is still killed by "never
stable": M9c, M9e and M9f stop no requests, and under M9d the trailing Idle of every finished task keeps requesting,
because `stop()` has already stopped the timer and only that Idle drives the loop.

Also add one sentence to the row saying that the kill under M9d depends on Step::Idle following the Block steps
(webseed.rs:520, :543). Otherwise a future change to that order could silently turn M9d into a survivor.

**F2 (Medium, must-fix). The SAFETY text W2 prescribes is not true as worded.**
Sec. 4.1 (SAFETY of `RootCell::get`/`get_mut`) says a `&mut T` exists only through `get_mut` or through `as_ptr` in
`Core::with_peer`. Sec. 4.1 also says the with_peer note (:258) reads "session thread only". Both are wrong. References
are also formed through `r1` outside `with_peer`:
- **writes** in the GotBlock arm, `(*peer).base_mut()` at peer_mgr.rs:3153 and :3155 (the peer is `r1`, published by
  `Core::publish` webseed.rs:265);
- **reads** in `tr_peerMgrGetNextRequests_raw`'s closure, `(*peer).has_piece(p)` at peer_mgr.rs:4083 (the peer is `r1`,
  from on_idle :309-312).

In addition, `with_peer` runs on the curl thread when a test mediator keeps the inline `run` (webseed.rs:583-585,
web.rs:172-174). No webseed test uses such a mediator today (checked by grep).

The code is still sound. Every `r1` use is on the session thread and lasts one statement. The only `r1` use from the curl
thread, the GotPieceData publish, never dereferences `r1`. No handle reference is live across any of them.

Changes:
- (a) The `RootCell::get`/`get_mut` SAFETY text names every path that turns `Core.peer` into a reference: `with_peer`,
  the swarm callback arms reached from `publish` (peer_mgr.rs:3153, :3155), and the `has_piece` closure (:4083). It
  states that each one is statement-scoped on the session thread and that none overlaps a `get`/`get_mut` borrow.
- (b) The with_peer SAFETY at :258 says "on the session thread (the inline test mediator would call it on the curl
  thread, and no webseed test uses one)".
- (c) The sec. 4.2 T6 bullet repeats (a).

The reviewer checks that the S9 diff's SAFETY lines match (a)-(c).

**F3 (Medium, must-fix, text and record only). T6 ("checked, sound"; "the GotPieceData arm reads only the swarm and the
torrent") is wrong.**
The arm calls `on_client_got_piece_data` (peer_mgr.rs:3185-3193), which **writes** the torrent and the session from the
curl thread:
- `bytes_downloaded_` (:3189);
- `set_date_active(&mut self)` (:3191, torrent.rs:1489), which forms a whole-torrent `&mut`;
- `add_downloaded(&mut self)` on the session (:3193, session.rs:2663).

It also reads `(*s).tor` (:2131, :3040). These writes are protected only by the session lock. Timer callbacks run with
no lock (timer_ev.rs:480, :758), so on_idle on the session thread can hold `&mut tr_swarm` (peer_mgr.rs:4079) and
`&tr_torrent` (:4080) at the same time. Under SB that is a cross-thread aliasing violation. It is a data race wherever an
unlocked session-thread path reads the same fields.

This does not involve the webseed object, it is the same before and after W2, and it has the same shape upstream. So it
does not block S9, but the design must not record it as sound.

Changes:
- Rewrite the T6 row to "webseed object: no access through r1 (sound); swarm, torrent and session: written from the
  curl thread under the session lock only, see T9".
- Add a T9 row with the trace above, marked "not S9, residual".
- Widen the Q3 doc line on `tr_peer_callback_webseed` to say that ClientGotPieceData arrives on the curl thread under
  the session lock and that the callback may touch only lock-protected state.
- The COORD opens a residual item, e.g. a UNS-06b follow-up, for the GotPieceData torrent and session writes. UNS-06b
  (d) is closed only for the webseed object.

**F4 (Low). T5's TB column is wrong.**
Under TB a `&mut` reborrow is a read access: the new tag starts Reserved and becomes Active only on a write. `new`
(webseed.rs:341-371) never writes through `tor`. The emit's protected `&got_metainfo_` (torrent.rs:2886, observable.rs:209)
sees only a foreign read, which is allowed. T5 is UB under SB only. There, the Unique retag is a write over the protected
SharedReadOnly of `SimpleObservable::inner_` (an `Rc` pointer, so no UnsafeCell). The fix is unchanged.

Change: T5's TB cell becomes "sound (the reborrow is a read; no write through `tor`)", and sec. 0 and K4 say "UB under
SB". The same applies to `&mut *session` (:344).

**F5 (Medium, must-fix, wording). The S9 verdict is conditional on S8.**
Sec. 4.2 and sec. 8 rightly name S8's precondition, but sec. 0 says T1-T4 are gone and W2 is sound without condition.
A swarm drop or a handle `get`/`get_mut` reached from `write_block_in` (webseed.rs:561, under `on_block`'s protected
`&mut`) is UB under W2 as well. `Rc`'s drop writes through the base tag and would pop a protected item.

Change: sec. 0 says "sound, given S8 precondition P8 (nothing reached from the cache write in `on_block` touches this
webseed or drops its swarm)". Sec. 5 tells the COORD to close UNS-06b (d) only when S9 and either S8's step form or S8's
proof of P8 have both landed. The S9 gate note names P8 as open until then.

**F6 (Low). T1's mechanism text is inaccurate.**
Miri's default `-Zmiri-retag-fields` is `all`, not `scalar`. The first pop happens earlier than the push at :2706: it
is the retag of the Box that `new` returns, in `create` :681 (and again on every later Box retag). The conclusion stands.

Change: replace the parenthesis in T1 with "(the first Box retag after `new` returns, at :681, pops it; Miri retags Box
values like `&mut`)".

**F7 (Low). The forwarded method count is wrong.**
Sec. 4.1 says the new `impl tr_peer__virtual for RootCell<tr_webseed_impl>` "forwards all eleven methods". The trait
(peer_common.rs:559-569) has nine: eight required methods plus the default `maybe_cancel_block_request`.

Change: list the eight required methods by name. `maybe_cancel_block_request` keeps its default, because
`tr_webseed_impl` does not override it, so behaviour is the same.

**F8 (Low). The upstream bug's id and format.**
UPSTREAM_BUGS.md has no `UB-webseed-001`, so the next id is **UB-webseed-001**. The entry follows the file's format
(UPSTREAM_BUGS.md:5-16):
- upstream: `libtransmission/webseed.cc:410`;
- kind: `race`, plus the use-after-free noted under what or why-bug;
- translated-as: "not affected (liveness checked under the lock)";
- rust anchor: `// [upstream-bug: UB-webseed-001]` at webseed.rs:602-604.

That anchor is a comment line in S9's file, so add webseed.rs(602-604) to the sec. 7 list. Optionally cross-reference
BUG-72 (UPSTREAM_BUGS.md:1088).

**F9 (Low). T7 is incomplete for steps run from `on_idle`.**
`on_idle(&idle_core)` borrows `core` from the timer closure (webseed.rs:356-357), and that closure is owned by the
webseed's `idle_timer_`. If a step run at :317 freed the webseed, `core` would dangle for the rest of that `run_steps`
loop. This cannot happen today: SentRequest and GotRej only reach `tr_swarm::handle`, which notifies the wishlist
(`tr_swarm::handle` peer_mgr.rs:3091-3100), and in production Fetch queues.

Change: T7 and the with_peer note say "steps run from on_idle must not free the webseed (true: SentRequest, GotRej)".
No code change. A `let core = core.clone();` in on_idle would remove the condition at 0 unsafe, if the OWNER wants that.

**F10 (Low). Make MS9a match the harness and the real path.**
Run it as `MIRI_ONLY=rw19b_s9_miri scripts/miri.sh rw10_webseed_golden`, then the same with `MIRI_TREE=1` (scripts/miri.sh:4,
:46), and add the test to docs/phase4/miri-list.md. Add two steps:
- upcast `&mut **b as *mut dyn Trait` through a `Box<dyn Trait>` of the RootCell, as peer_mgr.rs:2980 does;
- call a fn that takes `get_mut()`'s `&mut` (a protector) while `p` is unused, then write through `p`.

These steps exercise the T2 and T3 shapes. The control run stays as specified.

## Designer's questions
- **Q1**: Confirm W2. The by-id rejection is correct (D-19050 R1, D-697).
- **Q2**: Take the step form (`Step::CacheWrite`, then `Step::Publish(GotBlock)`, with the `unset` kept under the
  borrow), in **S8**, which owns webseed.rs:552-565. The order stays as upstream webseed.cc:392-394, and the cost is
  0 unsafe. Until it lands, P8 stays open (F5).
- **Q3**: Accept the doc line, widened as F3 asks, and open the residual item for the curl-thread torrent and session
  writes. Do not route GotPieceData without a peer: that changes behaviour.
- **Q4**: Confirm +2 (F7 changes no count).
- **Q5**: Yes, as **UB-webseed-001** in the file's format, with the anchor (F8).
