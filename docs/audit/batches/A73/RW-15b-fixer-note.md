# RW-15b fixer note (A73, worker opus, X=RW15B)

Status: partial, review-ready subset. The swarm-originated re-entry (swarm -> peer -> swarm callback) and the RW-13b
`pulse` residual are drained; the peer -> swarm callback itself and `on_handshake_done` stay (reasons and homes below).

Files: `crates/libtransmission/src/peer_mgr.rs`, `crates/libtransmission/src/peer_msgs.rs`,
`crates/libtransmission/src/tests/rw15b_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs` (its mod line).
Ripple (published in `target/sched/inflight-A.txt` before the edit): `tools/difftest/src/bin/difftest_peer/session_modes.rs`,
one call statement (`msgs.pulse()` -> `tr_peerMsgsImpl::pulse(msgs.as_msgs_impl())`, rustfmt split it over 5 lines).
`torrent.rs` and `tests/rw15a_regress.rs` untouched. No B72 announcer call-site line touched.

## Commits
1. golden tests `rw15b_regress` (5 tests), passing on the unchanged code.
2. the rewrite below.

## What changed
- Cancel drain (the real re-entry). A GotBlock event makes the swarm cancel the block at every other peer
  (`cancel_all_requests_for_block`). Each peer published its SentCancel from inside that walk, which re-entered
  `peer_callback_bt` (it takes the swarm again: lock, `wishlist_notify`) while the walk held `&mut self` of the swarm.
  Now the peers return the event (`tr_peerMsgs__virtual::maybe_cancel_block_request_event`, which writes the Cancel and
  returns the SentCancel instead of publishing it); `cancel_all_requests_for_block` is a raw receiver (`s: *mut tr_swarm`)
  that collects `(peer, event)` and, after the walk, hands each to `peer_callback_bt(peer, &event, s)`, in peer order.
  Same events, same order, same wire bytes: the Cancel is still written inside the walk; nothing reads the wishlist
  between the cancels, so it gets the same `on_sent_cancel` calls in the same order, still before the caller's
  `blocks_sent_to_client` / `blame` / `on_got_block`. `maybe_send_cancel_request` takes the `tr_peerMsgs__virtual` handle
  and returns the event. `cancel_block_request` returns its event (callers queue it), so `maybe_cancel_block_request`
  (tests, trait) and the swarm form share one body.
- `pulse` residual of RW-13b. `pulse(&mut self)` cast `self` to a raw pointer for `maybe_send_block_requests` and
  published the timeout SentCancels through `flush`, with the caller's `&mut` of the peer live across peer-mgr (the
  wishlist walks every peer of the swarm, this one included). `pulse` is now a raw receiver `pub unsafe fn pulse(this)`:
  each own step takes a short `&mut`; the timeout events are queued (`queue_check_request_timeout`) and run with
  `run_steps` at the same point as before (before the next requests are picked). It left the `tr_peerMsgs__virtual`
  trait (it cannot be a raw receiver there); peer-mgr's bandwidth pulse calls `tr_peerMsgsImpl::pulse((*peer).as_msgs_impl())`
  (`as_msgs_impl`: new trait method returning the object pointer; `tr_peerMsgsImpl` is the only implementor).
- `flush` residual. Its raw pointer from `&mut self` is no longer reached from peer-mgr: it serves only the `&mut self`
  entries `request_blocks`, `maybe_cancel_block_request`, `check_request_timeout` (now a wrapper over the queued form),
  whose callers are the peer_msgs tests. Kept for them (no test changed).

## Not done (named and homed)
- `peer_callback_bt` as a `Swarm::handle(&mut self, ..)` without the re-entrant callback: the peer -> swarm direction
  keeps the callback. The handler cannot hold `&mut tr_swarm`: GotBlock reaches `emit_pending_signals` (torrent signals
  -> the swarm again through `tor.swarm_ptr()`), Error/GotPort mutate the publishing peer (`disconnect_soon`,
  `on_got_port`). Queueing the events and draining them later (e.g. in a pulse) would change when the wishlist and the
  torrent see them (behaviour change). Home: RW-15c (Ctx-based pulses/entries), together with the `tor`/`manager`
  back-pointers RW-15a left.
- `on_handshake_done`: unchanged. It is not a peer-event callback but the handshake's done callback; its body destroys
  the outgoing handshake object that is calling it and builds the peer (constructor writes to the io); a queued drain
  would delay the peer's creation (behaviour change). Home: RW-15c.
- Raw receivers that stay raw (each reaches the swarm callback, which mutates this peer or walks the swarm's peers):
  `publish`, `run_steps`, `process_peer_message`, `client_got_block` (GotBlock -> piece completed -> `on_piece_completed`
  on every peer, this one included), `maybe_send_block_requests` (wishlist walks the peers), `did_write`, `got_error`,
  `can_read`, `send_ut_pex` and `reply_to_ltep_handshake` (`tr_peerMgrGetPeers` walks this peer), now also `pulse`.
  Home: RW-15c.
- Records for the COORD/paperwork: DEV `peer_msgs.460` text says "`pulse` passes `self as *mut Self` for the call only";
  now `pulse` itself is the raw receiver (update the row text). DECISIONS line for the design (drain of the cancel events;
  `pulse` off the trait). No new deviation tag was added; no `//|` / `//@` line changed (line-check OK on both files).

## Unsafe (scripts/count-unsafe.sh; ci-logs/unsafe-A73-RW15b.log)
- peer_msgs.rs 37 -> 37: 1 removed (the `unsafe { maybe_send_block_requests(self as *mut Self) }` block in `pulse`),
  1 added/moved (`pulse` is an `unsafe fn` raw receiver).
- peer_mgr.rs 209 -> 209: none removed or added (`cancel_all_requests_for_block` was and is an `unsafe fn`; the peer
  deref block and the bandwidth-pulse block are kept, the latter now calls the raw `pulse`).
- torrent.rs 171 -> 171; tests/rw15b_regress.rs 0 -> 3 (new file: on_session, connect, start). TOTAL 1870 (base) -> 1873.
- Removed hazards rather than keywords: no swarm callback re-enters the swarm under the cancel walk, no `&mut` of a
  peer is live across peer-mgr in the pulse.

## Tests (container `rusty-transmission/dev`, `--test-threads=4`)
- Golden `rw15b_regress` (handshake ok/unknown hash/paused torrent; bitfield, have, unchoke -> requests, choke drops and
  re-requests, piece -> block counted, haveValid, downloadedEver, Have sent; a block from peer A cancels peer B's
  request: Cancel before Have on B's wire, B cancelsToPeer 1; EMSGSIZE and hang-up disconnect; LTEP `p` sets the listen
  port and the known pool). Mutation check on the unchanged code: dropping the cancel walk, the GotChoke wishlist call,
  `on_got_port` or the Error `disconnect_soon` each fails its test (ci-logs/test-A73-RW15b-mutation.log, -mutation2.log).
- Before (commit 1 on 9b0f6cc0): ci-logs/test-A73-RW15b-before.log: rw15a+rw15b 9/9 twice; modules (peer_mgr peer_msgs
  torrent tr_peer_info_test torrents_test peer_mgr_wishlist) 143/143.
- After: ci-logs/test-A73-RW15b-after.log: 9/9 twice; modules 143/143. Full lib: ci-logs/test-A73-RW15b-full.log:
  1229 passed, 4 failed, 12 ignored; the 4 are `subprocess_test` SpawnAsync{Args,CwdExplicit,Env,CwdInherit}, which need
  the `subprocess-test` helper binary that `cargo test --lib` does not build; with it built (same log, appended) 7/7.
- ci-logs/clippy-fmt-A73-RW15b.log: clippy --workspace --all-targets -D warnings rc 0, fmt --check rc 0, line-check OK
  (peer_mgr.rs, peer_msgs.rs). ci-logs/check-A73-RW15b.log: cargo check --workspace --all-targets rc 0.
- Existing tests: no line changed (rw15a_regress unchanged).
- Not run (COORD gates): GS, GPe (the difftest-peer `pulse` flag path goes through the ripple line), GRPC, ASan.
