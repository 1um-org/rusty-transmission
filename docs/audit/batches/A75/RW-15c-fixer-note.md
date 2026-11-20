# RW-15c fixer note (A75, worker opus, D-8120)

Status: partial (cell scope). (a) done; (b) done as far as it is sound and order-preserving: the swarm-local GotPort
path takes the publishing peer by `&mut` (2 production `unsafe` gone); no deferred event queue was introduced, and the
reason is shown below (no callback entry has a live swarm reference, and every deferral point reorders against
upstream). (c) unchanged, with the caller-UAF analysis below and one finding outside the file set (timer path).
The full RW-15c design line (Ctx pulses, facade by `&tr_torrent`/ids) is not done: rest list below, home RW-15d.

Files: `crates/libtransmission/src/peer_mgr.rs`, `crates/libtransmission/src/tests/rw15c_regress.rs` (new),
`crates/libtransmission/src/tests/rw15b_regress.rs` (additions only: 4 lines at the end declaring `rw15c_regress` as
its child module, so the new tests reuse the remote-peer harness without changing any existing line; hence no
`tests/mod.rs` line). `peer_msgs.rs` untouched. No other file touched.

## Commits
1. `07fcaaa8` golden tests (3), passing on the unchanged code, with the mutation logs.
2. the change, rustfmt of the new test file (layout only), records, logs.

## Tests (container `rusty-transmission/dev`, `--test-threads=4`)
New, in `tests::rw15b_regress::rw15c_regress`:
- `rw15c_cancel_walk_sent_cancel_before_got_block`: two blocks per piece; B holds requests for all 8 blocks; A delivers
  block 0 of piece 1. B writes one Cancel(1,0), never re-requests (1,0) in the following 3 s (several pulses), ends
  with cancelsToPeer 1 and activeReqsToPeer 7. Pins the A73 drain order: the wishlist gets `on_sent_cancel` before
  `on_got_block` (upstream: cancel_all_requests_for_block, then got_block.emit).
- `rw15c_pulse_timeout_sent_cancel_rerequests`: the remote never answers 4 requests; after RequestTimeoutSecs (25 s)
  the pulse writes 4 Cancels, the SentCancel events give the blocks back to the wishlist and the same 4 blocks are
  requested again, each Request after its Cancel; cancelsToPeer 4, activeReqsToPeer 4. (~26 s.)
- `rw15c_incoming_handshake_destroyed_when_done`: the manager's `incoming_handshakes` is empty after on_handshake_done
  on each path: hang-up before any byte (on_error), unknown hash, paused torrent, good handshake (can_read).
Mutations (on the unchanged code; logs ci-logs/test-A75-RW15c-mutation1.log, -mutation2.log):
- M1 cancel walk moved after `wishlist.on_got_block` in peer_callback_common: kills the cancel-walk test.
- M2 SentCancel arm no longer calls `wishlist.on_sent_cancel`: kills the pulse-timeout test (rw15b and the cancel-walk
  test survive it: in the GotBlock path on_got_block masks a missing on_sent_cancel by design, only the order shows).
- M3 `incoming_handshakes.remove` dropped in on_handshake_done: kills the handshake test.
- Not distinguishable on the wire: the timeout SentCancels drained after `maybe_send_block_requests` of the same pulse
  (the re-requests then come one pulse later); not pinned.
Logs:
- before (commit 1 on c561de1e): ci-logs/test-A75-RW15c-before.log: `rw15` 12/12 (rw15a 4, rw15b 5, rw15c 3).
- after: ci-logs/test-A75-RW15c-after.log: `rw15` 12/12 twice; modules by filter: peer_mgr 43/43, peer_msgs 35/35,
  torrent 66/66, tr_peer_info_test 2/2, torrents_test 5/5.
- ci-logs/test-A75-RW15c-checks.log: line-check OK (peer_mgr.rs), clippy -p libtransmission --all-targets -D warnings
  rc 0, fmt --check rc 0 (after rustfmt of the new test file; the first fmt rc 1 was that file only).
- ASan: ci-logs/test-A75-RW15c-asan.log, `scripts/asan.sh test tests::rw15b_regress` (the group holds the rw15c child
  module): 8/8 passed, verdict LEAK(harness) only, script rc 0. Load ~48-50 during all runs (other tracks).
- Existing tests: no line changed.
- Not run (COORD gates): G0, full ASan, GS, GPe, GRPC. The duplicate-connection branch of on_got_port
  (`on_got_port_duplicate_connection`, changed here) has no golden test (rw15b's LTEP test covers on_got_port without a
  duplicate); the opus review should read that hunk; a two-peers-same-listen-port test is in the rest list.

## Unsafe (scripts/count-unsafe.sh; ci-logs/unsafe-A75-RW15c.log)
- peer_mgr.rs 209 -> 207: `on_got_port` (`unsafe fn` + its `unsafe {}`) is safe; `on_got_port_duplicate_connection`
  (`unsafe fn` + `unsafe {}`) is safe with 2 narrow blocks for the other peers' raw handles. No unsafe moved to a helper.
- peer_msgs.rs 37 -> 37; tests/rw15c_regress.rs 0 -> 2 (on_session call of addIncoming, manager read).
- TOTAL 1866 -> 1866 (production -2, tests +2).

## (b) Why no deferred event queue (the peer -> swarm direction)
Where `peer_callback_bt` is entered, and what is live above it:
| entry | stack above the callback | swarm reference live? |
|---|---|---|
| can_read -> process_peer_message -> run_steps (Got*, Error, Port, SentRequest via maybe_send_block_requests) | libevent / peer_io raw `this` (D-075) -> peer_msgs raw receivers (RW-13b) | no |
| did_write (SentPieceData), got_error (Error) | peer_io raw, peer_msgs raw | no |
| bandwidth pulse -> `tr_peerMsgsImpl::pulse` (SentCancel of timeouts, SentRequest) | `bandwidth_pulse(*mut tr_peerMgr)`, local Vec of raw peer handles; lock guards own an Arc, no borrow | no |
| cancel walk drain (SentCancel, A73) | `cancel_all_requests_for_block(*mut tr_swarm)` after its `peers.iter()` borrow ended | no |
| GotBlock -> cancel walk -> nested peer_callback_bt | peer_callback_common raw `s` | no |
So no callback runs under a live `&`/`&mut` of the swarm; the remaining "re-entrancy" is only that the handler is a raw
fn pointer. A drain point that keeps upstream order must be the end of the peer trampoline, which is where `run_steps`
already publishes; the next possible drain points are in peer_io (track C's file) or a later pulse, and both move
GotBlock/Error/Port relative to the wishlist, torrent completion and disconnect (the A73 reason). So the event delivery
stays synchronous.

## Re-entrancy table for the new `&mut` (GotPort path)
| new borrow | callees inside it | can they re-enter the swarm/manager or free the object held? | why not aliased |
|---|---|---|---|
| `&mut dyn tr_peerMsgs__virtual` of the publishing peer (`&mut *msgs` in peer_callback_bt, passed to on_got_port and on to on_got_port_duplicate_connection) | `peer_info` Rc borrow/merge, `connectable_pool` insert/remove, stats, `disconnect_soon` (a flag), `mark_all_upload_only_flag_dirty`, `CompareAtomsByUsefulness` | none of them calls a torrent callback, the wishlist, bandwidth, peer_io close, handshake teardown or swarm removal; `disconnect_soon` only sets a flag, the peer is removed later by the reconnect pulse, so neither the peer nor the swarm is freed during the call | the publisher's trampoline holds it raw (run_steps/publish raw receivers, RW-13b/15b); the `info` reference of the GotPort arm ends in the condition before `&mut *msgs` is formed; inside on_got_port_duplicate_connection the peer walk never dereferences the publisher's own handle: it is matched by address and used through `msgs` (before, the walk formed a second `&mut` to the publisher via `get_unsized`) |
| `&mut tr_swarm` (`(*s).on_got_port`) | as above | as above | unchanged from before (the call was already `&mut self`); no entry has a swarm reference live (table above) |
| other peers' `&`/`&mut` (two narrow blocks) | `base_peer_msgs()` read, `disconnect_soon` | no | distinct objects from the publisher (address check), each borrow ends with its statement |

## (c) on_handshake_done: unchanged; caller destruction
- Entered only from the handshake's event-loop trampolines (`can_read`, `on_error`, the timeout timer):
  `tr_handshake::new` writes through the buffered `write_bytes` and never fires on_done, so no manager/swarm method is
  on the stack. It stays a raw receiver (`*mut tr_peerMgr`): making it `&mut tr_peerMgr` would hold the manager across
  `create_bit_torrent_peer` (peer constructor, `swarm.peers.push`, io callbacks) without a proof that nothing in there
  reaches the manager; kept raw (home RW-15d).
- Destroying the caller: `destroy_handshake_of` / `incoming_handshakes.remove` drop the `Box<tr_handshake>` that
  called us. can_read and on_error: impossible to use it after: RW-12's `Finish` owns `on_done` and the result (with
  its own io share), the handshake borrow ends before `Finish::fire`, and neither trampoline touches the handshake after
  `fire` (handshake.rs:733-750). Pinned by `rw15c_incoming_handshake_destroyed_when_done` (ASan clean).
- FINDING (outside the file set, not fixed): the timeout path. The timer closure (handshake.rs:224-228) calls
  `finish.fire()`; on_handshake_done then drops the handshake, which drops `timeout_timer_` and with it the boxed
  closure that is still executing (timer_ev.rs:377-381 calls it through `*mut dyn FnMut`). The closure touches nothing
  after `fire`, so ASan sees no access, but freeing a closure while its `&mut self` call frame is live is a
  Stacked/Tree Borrows violation (protector). Upstream has the same shape (std::function destroyed inside its call).
  Fix needs handshake.rs or timer_ev.rs (e.g. the timer callback takes the closure out of `callback_` for the call and
  puts it back only if the timer still exists, or the handshake timer defers its `Finish` to the session queue); not
  in this unit's file list. Proposed home: a BUG unit for handshake.rs/timer_ev.rs (track owning those files).

## Rest (home RW-15d)
1. RW-15c design line: every pulse/entry `fn x(&mut self, ctx: &mut Ctx)`, timers call `mgr.pulse_*(ctx)`; facade
   `tr_peerMgr*` by `&tr_torrent`/ids (PM-B9 step 2, removes the BUG-55b `unsafe fn` markers). peer_mgr.rs:5375-6770.
2. peer_callback_bt / peer_callback_common: typed dispatch `Swarm::handle(&mut self, peer, event)` for the swarm-local
   arms (SentCancel, GotHave*, GotBitfield, GotChoke, Error, SentRequest, GotRej); the GotBlock arm (cancel walk +
   torrent signals, nested callback) and the torrent/session arms (SentPieceData, GotPieceData) keep the raw `s`.
   Needs the line-check layout kept (the `//|` lines stay in their function).
3. The callback type itself (`fn(*mut dyn tr_peerMsgs__virtual, &tr_peer_event, *mut c_void)` in peer_msgs.rs) to a
   typed swarm handle; touches peer_msgs.rs and webseed.
4. on_handshake_done by `&mut tr_peerMgr` once `create_bit_torrent_peer` is shown not to reach the manager; the
   timer-path finding above first.
5. Golden test for on_got_port_duplicate_connection (two incoming peers announcing the same listen port; one is
   disconnected).
6. `tr_swarm` `tor`/`manager` back-pointers (RW-15a rest).

## Review (D-8121)
- Opus review ACCEPT, partial. Golden tests for the drained on_sent_cancel, the pulse-timeout SentCancel and handshake removal stand (3 mutations killed); on_got_port and on_got_port_duplicate_connection are safe with the publisher by `&mut` (re-entrancy table above checked).
- Not done, by design: deferred drain queue (every later drain point reorders GotBlock/Error/Port against upstream); on_handshake_done stays raw. Rest homed to RW-15d (PLAN-units-rewrites.md).
- New BUG-83 (PLAN-units-bugs.md): handshake timeout frees the running timer closure (latent aliasing UB, low-medium; handshake.rs/timer_ev.rs, after C61).
- Count: peer_mgr unsafe 209 -> 207, total 1866 -> 1866 (+2 test).
