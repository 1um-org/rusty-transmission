# RW-15d fixer note (A78, worker 78-1 opus, D-8410)

Status: partial. Done: golden tests (items 5 and the D-8121 timeout-drain test), item 2 (typed dispatch of the
swarm-local arms), item 1 for the peer-info pulse (`&mut self` + `Ctx`, timer calls `mgr.pulse_peer_info()`). Not done,
with reasons and homes below: item 1 for the other pulses and the facade, item 3, item 6; item 4 out of scope (BUG-83).
No behaviour change; event order unchanged (same calls, same order, inside one method per event).

Files: `peer_mgr.rs`; `tests/rw15d_regress.rs` (new, child of `rw15b_regress.rs` by 4 appended lines);
`tests/peer_mgr_wishlist_test.rs` (1 changed line, below). No file outside the list touched; no forced line.

## Commits (branch A78-RW15d, base port 781c5593)
1. `7c0fc383` golden tests (3), passing on the unchanged code.
2. `e95f620e` the change.
3. records (this note, PLAN status, DECISIONS D-8410, logs).

## Tests (container `rusty-transmission/dev`, `--test-threads=4`)
New, in `tests::rw15b_regress::rw15d_regress`:
- `rw15d_got_port_duplicate_connection_disconnects_one` (item 5): incoming LTEP peers A (40081) and B (40082) both
  announce listen port 6881. A's GotPort moves its info to 6881 (known +1); B's GotPort hits
  on_got_port_duplicate_connection: B is closed, A stays, connected peers show `[6881]`, known count unchanged.
- `rw15d_pulse_timeout_rerequests_in_same_pulse` (D-8121): four unanswered requests; at the timeout the gap between the
  last Cancel and the first re-request read by the remote is < 250 ms. Observable on the wire: with the drain after
  `maybe_send_block_requests` the wishlist still holds the blocks as requested from this peer, so the same pulse sends
  nothing and the re-requests leave at the next bandwidth pulse (500 ms).
- `rw15d_facade_reads_after_bitfield`: tr_peerMgrTorrentAvailability / PieceAvailability / GetDesiredAvailable /
  PeerStats and webseed count after a bitfield (pins the read facade for the follow-up).
Mutations on the unchanged code (ci-logs/test-A78-RW15d-mutation.log): M4 `run_steps` of the timeout SentCancels moved
after `maybe_send_block_requests` in `tr_peerMsgsImpl::pulse` (peer_msgs.rs:4454): kills the timeout test (gap >= 250 ms);
M5 `this_is_more_useful = ... || true` in on_got_port_duplicate_connection: kills the duplicate test (A closed, not B).
Logs:
- before (commit 1): ci-logs/test-A78-RW15d-before.log: `rw15` 15/15 (rw15a 4, rw15b 5, rw15c 3, rw15d 3).
- after: ci-logs/test-A78-RW15d-after.log: filters `rw15 peer_mgr peer_msgs torrent webseed resume` 200/200 (rw15 15/15).
- ci-logs/test-A78-RW15d-checks.log: clippy -p libtransmission --all-targets -D warnings rc 0, `cargo fmt --all --check`
  rc 0, line-check (peer_mgr.rs, peer_msgs.rs) rc 0.
- ASan: ci-logs/test-A78-RW15d-asan.log, `scripts/asan.sh test tests::rw15b_regress` (holds rw15c and rw15d): 11/11,
  verdict LEAK(harness) only (as A75), script rc 0.
Changed lines of existing tests (D-697): `tests/peer_mgr_wishlist_test.rs:4160`
`tr_peerMgr::peer_info_pulse((*this.session_).peer_mgr_.ptr_);` -> `(*(*this.session_).peer_mgr_.ptr_).pulse_peer_info();`
(the pulse is no longer a raw-receiver fn; same pulse, same assertions). No test removed.

## Unsafe (scripts/count-unsafe.sh; ci-logs/unsafe-A78-RW15d-before.log, -after.log)
- peer_mgr.rs 207 -> 204 (production): peer_info_pulse loses its `unsafe fn` and 4 blocks (torrent list, pool, max,
  counts, log swarm); +1 `swarm_mut` (manager-owned swarm by `&mut`, tied to `&mut self`), +1 `pulse_peer_info`
  (torrent list), +1 torrent deref in the pulse; timer closure unchanged (1). The dispatch moved code out of the big
  `unsafe` of peer_callback_bt into safe `tr_swarm::handle` (no count change: one block per callback either way).
- Tests: 0 change (peer_mgr_wishlist_test 1 -> 1, rw15d_regress 0). TOTAL 1862 -> 1859 (production -3, tests 0).

## Re-entrancy tables for the new borrows
| new borrow | callees inside it | can they re-enter manager/swarm/torrent or free the held object? | why not aliased |
|---|---|---|---|
| `&mut tr_swarm` in `tr_swarm::handle` (SentCancel, GotHave, GotHaveAll, GotHaveNone, GotBitfield, GotChoke, SentRequest, GotRej) | `tor_of(&self.tor).piece_loc` (pure), `wishlist_notify` (wishlist + mediator: reads torrent, peers' bitfields/requests through raw handles, webseeds), `mark_all_upload_only_flag_dirty` (Cell flags) | no: no torrent callback, signal emit, bandwidth, peer_io, handshake or swarm removal; wishlist is internal state | same borrow as before (each arm already called `(*s).wishlist_notify`, a `&mut self` method); callers peer_callback_bt/common hold `s` raw; no entry holds a swarm reference (RW-15c table) |
| `&dyn tr_peerMsgs__virtual` of the publisher (GotBitfield `has()`, GotChoke `active_requests`) | the same as above; the mediator may read the publisher through its raw handle | no (reads only) | shared with shared reads only; GotChoke used `base_peer_msgs_mut()` (a `&mut` of the publisher) before, now `&` |
| `&mut tr_peerMgr` in `pulse_peer_info` / `peer_info_pulse` (timer closure, `(*this_ptr).pulse_peer_info()`) | `unique_lock` (session lock), `get_max_peer_info_count` (torrent reads), `swarm_mut`, peer_info `Rc` borrows, `ComparePeerInfo` (pure), `tr_logAddTraceSwarm` (torrent log reads) | no: nothing calls a torrent callback, peer io, wishlist, timer or session; no torrent is added or removed | the timer is called from the event loop frame (no manager reference above it); the pulse reaches swarms only through `swarm_mut` (the manager's own SwarmBox, tied to `&mut self`), never `tor.swarm_ptr()` (which reads the manager through the session) |
| `&tr_torrents` in `Ctx` | iteration only | no (the pulse adds/removes no torrent) | the list is a session object, not part of the manager |
| `&mut tr_swarm` from `swarm_mut` | pool edit, stats `RefCell` | no | disjoint fields; the swarm is a separate heap object owned through `SwarmBox` (raw), so the manager's `&mut` does not cover it twice |

## Not done (reasons, file:line on commit `e95f620e`, homes)
- Item 1, other pulses (need a design change):
  - `bandwidth_pulse` (peer_mgr.rs:6390, emit at :6417): calls `do_idle_work_queued` and
    `tr_torrent::emit_pending_signals` per torrent, i.e. torrent callbacks (completeness, stop, verify) that reach the
    manager through `session.peer_mgr_` and swarms through `tor.swarm_ptr()`; a `&mut self` across them aliases.
    Also `pumpAllPeers` -> peer io writes/errors -> peer callbacks. `reconnect_pulse` (peer_mgr.rs:6077) closes peers
    (peer destructors -> wishlist, bandwidth, peer_io close) and starts handshakes. `rechoke_pulse` (peer_mgr.rs:5692) calls
    `stop_if_seed_limit_reached` (:5716) (torrent stop -> session callbacks). Needed first: signals emitted after the pulse
    (queued to the session) or the pulse split into a pure per-swarm phase (`&mut self`) and a callback phase
    (raw). Home: proposed RW-15e (new unit, COORD to open).
  - Facade by `&tr_torrent`/ids: the read facade (GetPeers, PieceAvailability, TorrentAvailability,
    GetDesiredAvailable, Webseed, PeerStats) already takes `&tr_torrent`; its bodies keep one `unsafe` each for the
    raw peer handles (`peers` holds `*mut dyn`), which a reference to the swarm does not remove. tr_peerMgrGetNextRequests
    (`*mut tr_torrent`, peer_msgs.rs/webseed.rs callers), tr_swarmGetStats (`*const tr_swarm`, torrent.rs callers),
    tr_peerMgrAddPex/AddTorrent/AddIncoming/New/Free (session.rs callers, wrappers needed) not converted: not reached in
    this context budget. Home: RW-15e (with the peers-as-owned-handles change that removes the per-body unsafe).
- Item 3 (callback type in peer_msgs.rs/webseed.rs to a typed swarm handle): `tr_peer_callback_bt` is also built by
  tools/difftest/src/bin/difftest_peer/session_modes.rs (RW-15b ripple), a forbidden file: a forced line. Home RW-15e.
- Item 6 (`tr_swarm` `tor`/`manager` back-pointers): `manager` is used by `on_torrent_started` (rechokeSoon) and the
  handshake/peer creation paths; `tor` by every arm that reads the torrent (incl. `handle` through `tor_of`). Removing
  them means passing the torrent and manager into every swarm method from the manager, which needs the bandwidth and
  reconnect pulses in `&mut` form first (above). Home RW-15e.
- Error arm and GotPort stay in peer_callback_bt (publisher by `&mut`, RW-15c); GotBlock/SentPieceData/GotPieceData keep
  the raw `s` (cancel walk with nested callbacks, torrent signals, session counters).
- Item 4 (on_handshake_done by `&mut`): out of scope, waits for BUG-83.
