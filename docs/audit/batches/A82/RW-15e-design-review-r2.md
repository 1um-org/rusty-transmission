# RW-15e design review, round 2 (A82, reviewer 82-R2 opus, read-only)

Reviewed: `RW-15e-design.md` round 2 (ad50fa61) against round 1 review `RW-15e-design-review.md` (fd5deb42), golden
tests `tests/rw15e_regress.rs` (bc2a12e3, d4aa4169), base code of this worktree (`crates/libtransmission/src/`
peer_mgr.rs, peer_msgs.rs, peer_io.rs, timer.rs, timer_ev.rs, torrent.rs, torrents.rs, webseed.rs, shim/ptr.rs), and
upstream `peer-mgr.cc`, `peer-msgs.cc`. Logs checked: `ci-logs/test-A82-RW15e-r2-before.log` (175/175, rw15e 5/5),
`ci-logs/test-A82-RW15e-mutation-M5.log` (rc 101, 4 passed 1 failed).

## Verdict: ACCEPT (0 BLOCKER, 0 HIGH, 3 LOW)

The narrowed unit is sound. I found no live borrow across a call that can reach the manager, the swarm or the torrent
table, and no order change in any execution where upstream is defined. The three LOW items are text items for the
design note and the code phase's SAFETY lines. The COORD can check them on the code commit; no round 3 is needed.

## Check 1: round-1 items
| item | status | evidence |
|---|---|---|
| B1 mediator | moved out, home RW-15f items 1-2 with lines | no `&mut tr_peerMgr` method in the unit; `make_new_peer_connections`/`tr_peerMgrAddIncoming` stay raw (peer_mgr.rs:6814, :4315 unchanged) |
| B2 :5495 under manager `&mut` | fixed | the swarm comes from `swarm_ptr()` -> `swarm_of` (peer_mgr.rs:3894-3896, a copy of the SwarmBox NonNull), not from `swarm_mut` (:3899); the pulse holds only `this: *const Self` (:5692, :3784-3786, closure :3680-3683); `unique_lock` returns an Arc guard (:3713), no borrow |
| B3 torrent `&mut` receivers | moved out, RW-27 add (sec. 6.3), lines check: torrent.rs:1886, :1901, :4497, :6464, :6548 | C4 wording no longer claims "no reference live" |
| H4 UAF sites | split: :5706/:5723/:6412/:6415/:6417 in; torrent.rs:3916, :6549ff, :2824 (other callers, e.g. peer_mgr.rs:3155) to BUG-86 with fix sketch, container-only ASan test, UPSTREAM_BUGS row text | lines checked |
| H5, H6, L11 | moved out, RW-15f items 3, 6, 5 with the provenance rules | AddTorrent, callback type and webseed argument unchanged in RW-15e |
| H7 Ctx | answered: no Ctx; owned `Vec<id>`; each `get` is a call-scoped `&self` (torrents.rs:64-70) | also ends the base's live `iter()` borrow across callbacks (:5706, :6412) |
| H8 | test 5 added and killed by M5; reconnect pin goes to RW-15f item 7 (reconnect unchanged here); removal test to BUG-86 | logs above |
| L9, L10 | fixed | sec. 4.2; sec. 2 C1 a |
| Item 5 | accepted as in round 1 | sec. 5 |
Homes: RW-15f (6.1), BUG-86 (6.2) and RW-27 add (6.3) have entry texts. RW-19 has none: see LOW 1.

## Check 2: borrows in what stays
P phase (`s: &mut tr_swarm` from `swarm_ptr()`, used by `rechokeUploads` then `updateInterest`, ended before the
next id). I traced every call:
- Swarm-local: `peers.iter()`, `optimistic`, `optimistic_unchoke_time_scaler`, sort, `tr_rand_int`. `session_lock`
  (:2134) clones the mutex Arc through `s.tor`.
- Torrent reads: `client_can_upload`/`client_can_download` -> `is_piece_transfer_allowed` (torrent.rs:2424-2433, which
  reads the session's speed limits), `bandwidth().is_maxed_out`, `is_done`, `piece_is_wanted`, `has_piece`,
  `piece_count`, `is_private` (get_rate :5446). None of them calls `swarm_ptr` or reaches the manager.
- `(*(*s).manager).session` (:5495) is a raw read of manager memory. No manager reference is live in the pulse.
- Peer calls go through `SharedPtr::get_unsized` (shim/ptr.rs:179), a stored raw pointer to a separate allocation:
  - `set_choke` (peer_msgs.rs:1371-1385) -> `set_peer_choked` -> `protocol_send_choke` -> `protocol_send_message`
    (:2516) -> `tr_peerIo::write` -> `write_bytes` -> `flush_outbuf_soon` (peer_io.rs:1871). That is
    `evtimer_add`, which is deferred (timer_ev.rs:197-222). `reject_all_requests` (:1614) sends buffered rejects.
    `update_active__2` -> `set_active` (:306) writes a field.
  - `set_interested` (:1434) follows the same pattern.
  - `is_seed`, `has_piece`, `peer_info.borrow()` and `get_piece_speed` (io) only read.
  - No peer event is published, and nothing reads the swarm's struct bytes through another pointer.
  - Neither the 12 observer closures nor the peers' swarm handles can fire, because the P phase emits no signal and
    publishes no event.
  - The webseed path that reads the swarm (webseed.rs:312 -> peer_mgr.rs:4017) runs from a session-thread timer
    (webseed.rs:357), so it cannot overlap the pulse.
- Heap memory owned through the swarm (Vec buffers, `Box<Wishlist>`, peer_info) is outside the `&mut tr_swarm`
  range, so even the protector does not cover it. The WishlistMediator borrows swarm fields per call (:4035, :4744),
  not across the pulse.
- Retagging `&mut *root` invalidates pointers derived from earlier references to the swarm. The base already writes
  through the same root on every call (`(*s).optimistic_unchoke_time_scaler` or `(*s).optimistic`, :5509-5516), so
  this adds no new invalidation. Stored-pointer provenance stays RW-15f's rule (item 6).
- Manager `&mut`: none in the unit. Swarm through `tor.swarm_ptr()`: the only call is before `s` is made.
  `stats.borrow()` is a temporary of the `if` condition and is dropped before the block.
R steps: the rechoke ratio/idle callback and the bandwidth idle-work and emit run with only raw `tor`/`this` and an
owned `ids`. No `&tr_torrents` and no `&mut tr_swarm` is live across them. The torrent's own receivers are open under
RW-27 add, and the design says so (C4).

## Check 3: order
- rechoke: snapshot at the loop head, after `lock`/`now`. Per torrent in list order: is_running -> stop_if_seed_limit
  -> is_running -> peer_count -> rechokeUploads -> updateInterest. This matches peer-mgr.cc:2204-2223. Tests 4 and 5
  pin it; M4 and M5 kill them.
- set_choke order (send choke, then reject) matches peer-msgs.cc:429-440.
- bandwidth: pumpAllPeers -> allocate -> per torrent idle work then emit, in list order -> reconnect. This matches
  2557-2571 (the emit is torrent.590, existing). Tests 1 and 2 pin it.
- The snapshot and re-resolve add no reordering, so no new pin is needed. Test 5 has no race on its precondition: the
  choked check, the callback install and `rechokeSoon` run in one `on_session` closure.

## Check 4: re-resolve against upstream
- Upstream is defined only when no callback removes or inserts a torrent. A removal frees the torrent synchronously
  (torrent.cc:780-789, session-thread.cc:214-222) and erases from `by_hash_` (torrents.cc:86-87), which invalidates
  the range-for.
- In every defined execution `get(id)` returns the same pointer (ids are never reused, torrents.cc:74-75), so the
  behaviour is identical.
- In the UB case the port skips the removed torrent. This is a bug fix, recorded as a deviation and an UPSTREAM_BUGS
  row (6.2).
- The UAF in `stop_if_seed_limit_reached` (torrent.rs:3916) remains until BUG-86 lands. The note says so, and the
  row's status is "open".

## Check 5: scope
- The unit is worth doing small. It removes the live `iter()` borrow across client callbacks (two pulses), closes
  peer_mgr.rs:5723 and :6417, turns `rechokeUploads` and `updateInterest` into safe fns, and removes about 5-7 unsafe.
- Could have stayed:
  - torrent.rs:3916, a 3-line re-resolve inside a fn that is already a raw receiver. It would have added torrent.rs
    to the unit's files, and the ASan test cannot pass until :6549ff is fixed too, so BUG-86 as one unit is the
    better cut.
  - RW-15f item 8 (`tr_swarmGetStats(&tr_swarm)`). It changes test lines, so moving it out is fine.
- Nothing moved out had to stay.

## Items (LOW; fold into the note and the code phase, COORD checks)
1. LOW, design.md sec. 5 (lines 121-122): `tr_swarm.tor` -> RW-19 and "peer-pulse loop and upkeep stay raw until C1 a
   is gone (RW-19, with RW-27)" have no entry text, and the RW-19 entry (PLAN-units-rewrites.md:162) does not mention
   them. Add an "RW-19 add" paragraph with:
   - the field (peer_mgr.rs:3372), its readers (event arms, `unique_lock` :2127, rechokeUploads/updateInterest
     `s.tor`), and the pump loop (pumpAllPeers :6344-6385, peer_msgs.rs:4538 -> :4017 `swarm_ptr`);
   - the precondition (C1 a gone: the swarm lookup does not read through `session->peer_mgr_`);
   - the tests (rw15 golden, GPe, ASan).
2. LOW, code phase, rechokeUploads (:5480ff) and updateInterest (:5299ff): the planned `let tor: &tr_torrent =
   unsafe { &*s.tor };` stays live across `set_choke`/`set_interested`. The SAFETY line must give the reason it holds:
   those calls only read the torrent (`tor_ref()` in `protocol_send_message` :2528, `calculate_active` :1559-1576,
   `logtrace`). Otherwise take `&*s.tor` per use. Also add one line on why `swarm` is non-null for a running torrent
   before `&mut *swarm`: the swarm is detached only in on_torrent_doomed (:2842), which runs after the stop. The
   upstream deref has the same precondition.
3. LOW, design.md sec. 6.1 item 10 (line 142): the RW-15f manager-use list leaves out :5495 (stays a raw read after
   RW-15e) and :2842 (on_torrent_doomed -> `detach_swarm`, a `&mut tr_peerMgr` made inside any callback). Add both,
   with the rule that no RW-15f `&mut tr_peerMgr` method may be live across a path that reaches freeTorrent, or the
   B2 problem comes back in RW-15f.

Note (no change needed): `updateInterest` writes no swarm field, so `&tr_swarm` would be enough. `&mut` is also
correct and matches upstream's non-const pointer.
