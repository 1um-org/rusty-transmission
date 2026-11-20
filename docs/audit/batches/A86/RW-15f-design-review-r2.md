# RW-15f design review, round 2 (A86, reviewer 86-4 opus, read-only)

Reviewed: `RW-15f-design.md` at 70a5517a (sec. 10 maps the findings), round-1 review `RW-15f-design-review.md`
(cfff7f99), golden tests `tests/rw15f_regress.rs` (70a5517a), against the base code of this worktree
(`crates/libtransmission/src/` peer_mgr.rs, peer_msgs.rs, webseed.rs, torrent.rs, session.rs, handshake.rs, torrents.rs,
tests c40/wishlist/rw15a/rw15e; lines of fc926ba8). COORD ruling D-9201 taken as given (item 2 in the code step, edits
peer_mgr.rs plus session.rs:8388 only). Logs checked: `ci-logs/test-A86-RW15f-golden-r2.log` (rw15f 4/4 rc 0, fmt rc 0,
clippy rc 0; M3 applied: test 3 fails at rw15f_regress.rs:257, other 3 pass, rc 101). No cargo run by the reviewer.

## Verdict: ACCEPT (0 BLOCKER, 0 HIGH, 5 LOW)

B1 and L1-L6 of round 1 are resolved. Item 2 is sound as designed. The five LOW findings below are all small and can be
applied inline by the code worker in the code step (no new design round). The COORD checks them on the code commits.

## Findings

L1 (LOW, item 3, design line 202-206; peer_mgr.rs:4787). The "one statement each, in this order" body leaves out the
base's first statement `TR_ASSERT!(tr_isTorrent_ptr(tor));`. Required: keep it as the first statement (debug behaviour
unchanged). Inline.

L2 (LOW, item 4 design line 225, item 5 line 255). `tr_peerMgrAddPex(tor: &tr_torrent, ..)` becomes a safe `pub fn`
that does `&mut *tor.swarm_ptr()` with no check, and so does item 5's core through `(*torrent).swarm_ptr()`. A torrent
without a swarm (not added yet, or doomed: `swarm_of` is null then) would be a null deref behind a safe signature.
Required: `TR_ASSERT!(!tor.swarm_ptr().is_null())` before the deref, as the precedents torrent.rs:491 and
peer_mgr.rs:4061 (`create_bit_torrent_peer`) do, and state the "torrent has a live swarm" invariant in the SAFETY
comment. No unsafe change. Inline.

L3 (LOW, item 5 accounting, design lines 253-280 and sec. 9). The private core `fn next_requests(torrent: *const
tr_torrent, ..)` is a safe fn that dereferences a raw-pointer argument. Clippy's `not_unsafe_ptr_arg_deref` stays quiet
only because the fn is private. Part of the "-4 merged" therefore comes from dropping the contract (the base's `unsafe
fn` marker), not from folding blocks (D-685 spirit). Required, either:
- the core is an `unsafe fn` with `# Safety`, and the safe wrapper calls it in one block: item 5 Δ -2; or
- the body lives in `_raw` (an `unsafe fn`), and the safe wrapper calls `_raw` in one block: Δ -3.

Either way, book item 5 as (added, removed, merged) and update the sec. 9 total: production 183-186 instead of
181-183. Still a decrease. The webseed path stays raw, as L4 of round 1 asks. Inline; the record rows carry the
corrected numbers.

L4 (LOW, item 6 webseed sink, design lines 292-293; webseed.rs:226-236, :761-770). `Core` is shared with the curl thread
through `Arc<Core>`. It is `Send + Sync` only because it holds `callback_data: usize`, `session: usize` and `tor: usize`
(no `unsafe impl` exists in webseed.rs). A webseed sink variant that holds a `NonNull<tr_swarm>` inside `Core` makes
`Core` `!Send`/`!Sync`. It would then need an `unsafe impl` that sec. 9 does not book. Also, if `Core`'s `callback` /
`callback_data` fields change shape, the existing test helper `test_core()` in webseed.rs's `#[cfg(test)]` module
(:766-767, `callback: None, callback_data: 0`) changes, and it is not in the sec. 7 file list or the D-697 table.
Required:
- The webseed sink keeps the swarm address as `usize`, as today, or the sink lives outside `Core`. No new `unsafe impl`.
- Either keep `Core`'s two fields unchanged, or list webseed.rs:766-767 under D-697 with its reason.

Inline.

L5 (LOW, item 7, design lines 314-321; peer_mgr.rs:5976-5991, :5870-5874). `close_and_cull` closes the bad peers with
`(*swarm).remove_peer(peer)` and so bypasses `close_bad_peers` and `close_peer`. The text does not keep:
- the trace log `removing bad peer {}` (:5984, upstream 5981), and the `bad_peers_buf.clear()` (:5990);
- close_peer's `TR_ASSERT!(peer.is_some())` (:5871).

Required: keep all three, so that the trace output and the debug checks stay the same. Item 7's unsafe figures ("about 7",
"-4 to -6") are a range. The code commit gives the exact per-function counts, split into removed and merged. Inline.

## Check (1): round-1 findings
- B1 resolved. Item 3 keeps `pub unsafe fn tr_peerMgrAddTorrent(manager: *mut tr_peerMgr, ..)`. The order is:
  - the assert `(*manager).swarm_of(id)`: a statement-scoped `&tr_peerMgr`;
  - `let sw = tr_swarm::new(manager, tor)`;
  - `(*manager).add_swarm(id, sw)`.

  `tr_swarm::new` (peer_mgr.rs:2143-2184) forms no manager reference. It only stores `manager_in`, and its one block
  derefs `this_ptr`/`tor_in`. So while `rebuild_webseeds` -> `tr_webseed::create` -> `tr_peer::new` -> `swarm_ptr()`
  -> `swarm_of` reads `swarms_`, only the raw root is live. The `&mut tr_peerMgr` exists only inside `add_swarm`
  (:3888-3892, own field). The `swarm_of` assert is equal to the base's `swarm_ptr()` assert, because `manager` is
  `self.peer_mgr_.ptr_` (session.rs:8409). C1 (a) now lists the webseed route and on_got_metainfo. The webseed
  `base.swarm == null` at construction is unchanged. Δ 0 is correct (marker and one block).
- L1 resolved. The D-697 table lists rw15a :88-89, :130-134, :146-147, :161-167 and :183-184. The line numbers match
  this base: the round-1 :163/:164/:168 are :161/:162/:167, confirmed by reading the file.
- L2 resolved. Item 1 is +1 only, and the mediator-block removal is booked in item 2. Sec. 9 splits added, removed and
  merged. Arithmetic: 202 + 1 - 13 - (7..9) = 181..183, correct as written. See L3 for item 5.
- L3 resolved. `tr_torrent::add_pex(&mut self)` is named; home RW-27 with entry text.
- L4 resolved. `_raw` and the core take the torrent raw. Webseed.rs:312 passes `core.tor as *const tr_torrent`.
- L5 resolved. The C84 sentence is corrected.
- L6 resolved. Helper `add_pex` (rw15f_regress.rs:27-34). Test 3 calls it. The code step changes only :33 (block
  stays for `&*tor`). The r2 log shows rw15f 4/4 and M3 still kills only test 3.

## Check (2): item 2
- On_done capture:
  - `root_: NonNull<tr_peerMgr>` is a copy of `this_ptr` (`Box::into_raw`, :3636).
  - Both closures capture `root_`, never `self as *mut`. Initiate_connection gets it through `mgr.root_`.
  - Under Stacked Borrows, the root's item stays below the `&mut self` retag. It is used only from later event-loop
    frames, when no manager reference is live.
  - The field needs a placeholder in the struct literal (e.g. `NonNull::dangling()`). It is written inside the existing
    block at :3651. No new unsafe.
- No `&mut self` live across a callback or freeTorrent. Inside `add_incoming` and `make_new_peer_connections`:
  - blocklists: raw, session-owned.
  - `incoming_handshakes`: own field.
  - `tr_peerIo::new_incoming/new_outgoing`: session memory. `peer_mgr_` is only a pointer field of the session.
  - `limit_reached`.
  - `get_peer_candidates`: `is_peer_candidate` (:6489, `(*tor.session).blocklist()`), `getPeerCandidateScore` (torrent
    reads), `(*swarm)` reads of swarm allocations, and `tr_peerMsgs::size()`. With the swarm map passed in, :6717 no
    longer calls `swarm_ptr()`. `&self.swarms_` and `&mut self.outbound_candidates_` are disjoint fields.
  - initiate_connection (:6810-6875): `(*s).tor` reads, `peer_info` RefCell writes, trace log.
  - `tr_handshake::new`. The mediator methods (:1442-1535) read the session, the torrent table and the timer maker.
    None reads the manager except `set_utp_failed`, which only the io error callback reaches. `set_callbacks` runs after
    the io is created, so no io callback reaches the handshake during `new_*`.

  None reaches `swarm_ptr()`, a client callback, a torrent signal, freeTorrent or on_torrent_doomed. The lock is
  `RecursiveRawGuard` (:3713), so it holds no borrow of `self`. `initiate_connection(mgr: &tr_peerMgr, ..)` is a shared
  reborrow, and nothing writes manager memory under it.
- Handshake mediator drop order: `MediatorBox` is the last field, so it is freed after `incoming_handshakes` (cleared in
  Drop :3722-3729) and after `swarms_`/`doomed_swarms_`. `tr_handshake::drop` (handshake.rs:161-165) only calls
  `maybe_recycle_dh` and does not use the mediator. Freeing the mediator later than upstream is the safe direction and
  has no observable effect.
- BUG-83 path: `on_handshake_done` (:4097) is unchanged. The captured pointer has the same value. No handshake.rs or
  timer_ev.rs edit.

## Check (3): no behaviour change
- Same calls in the same order:
  - Item 4's `s.session_lock()` (:2134) is the torrent's session mutex, and so is the manager's `unique_lock()` (:3713).
  - Item 10's `tor.session` equals `(*s.manager).session` (:5491 -> :5495 reorder of two pure reads).
  - Item 7's per-torrent decide/close keeps the interleave.

  With L1 (assert) and L5 (log, clear, assert) applied, nothing observable differs. The GPe/GRPC/GS/ASan cell gate
  confirms.

## Check (4): unsafe accounting
- I checked the per-function base counts against the code. All match:
  - AddIncoming 6 (:4269-4328);
  - initiate_connection 6 (:6810-6875);
  - make_new_peer_connections 6 (:6886-6937);
  - AddPex 4;
  - GetNextRequests 7;
  - AddTorrent 2;
  - swarmGetStats 2;
  - reconnect_pulse 11;
  - close_bad_peers 3.
- The removals and merges named for items 2, 4, 8 and 10 are real:
  - Item 2's removed mediator block becomes the safe `mgr.handshake_mediator_.0.as_ptr()`.
  - Item 2's merge is the two get_peer_candidates argument blocks.
- Merges are booked apart from removals, except item 5's core (L3).
- peer_mgr.rs production goes down in every reading: 202 -> 181-183 as designed, or 183-186 after L3.

## Check (5): files and scope
- Error sites. Every caller of a changed name in crates/ and tools/ (grep) is in the sec. 7 table:
  - session.rs:4184, :4241, :8388;
  - torrent.rs:493, :5598;
  - peer_msgs.rs:2378, :2382, :2390, :4517;
  - webseed.rs:312;
  - c40 :154-156, :168;
  - wishlist :4155, :4159, :4161;
  - rw15a :88-89 and the listed blocks;
  - rw15e :212-213;
  - rw15f :33.
- No test calls tr_peerMgrAddIncoming, make_new_peer_connections or tr_peerMgrAddTorrent. Test 2 goes through
  `(*s).addIncoming`.
- `create(.., callback, data)` stays, so peer_msgs_test.rs:65/:291, rw10_webseed_golden.rs:194/:418,
  bug72_regress.rs:55 and tools/difftest session_modes.rs:440 keep their lines.
- The only gap is webseed.rs:766-767 (L4).
- No track-B file (rpcimpl, rpc_server, api_compat, announcer*, transmission.rs) and no track-C file (net.rs, sys_net.rs,
  timer_ev.rs) is edited.
- The session.rs edits are call-argument changes inside existing blocks. There is no session construction; the session
  receivers and the owner newtype are left to RW-19.
