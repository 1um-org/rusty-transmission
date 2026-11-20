# RW-15e fixer note (A82, worker 82-3 opus, D-8820, D-8821)

Status: partial (the accepted round-2 scope is done). Done: rechoke P phase (`rechokeUploads(s: &mut tr_swarm, now)` and
`updateInterest(swarm: &mut tr_swarm)` are safe fns; the `&mut tr_swarm` is made in rechoke_pulse from the SwarmBox
root via `swarm_ptr()`), and owned id snapshots re-resolved by id after each callback in rechoke_pulse and
bandwidth_pulse. Rest homed: RW-15f (new), RW-19 add, RW-27 add, BUG-86 (proposed, OWNER to rule). No behaviour change in
any execution where upstream is defined; event order unchanged (same calls, same order, per torrent in list order).

Files: `crates/libtransmission/src/peer_mgr.rs` only. No test file touched, no test line changed (D-697).
Design: `RW-15e-design.md` (round 2, accepted by `RW-15e-design-review-r2.md`); the review's three LOWs are applied
(below).

## Commits (branch A82-RW15e, base e0331669 = port 14f52d22 + design and golden tests)
1. `f0b5cd64` the change (peer_mgr.rs).
2. records: this note, design.md LOW 1 and LOW 3 text, PLAN-units-rewrites.md (RW-15e status, RW-15f entry, RW-19 and
   RW-27 adds), DECISIONS D-8820/D-8821, logs.

## What changed (lines of `f0b5cd64`)
- `update_interest_helpers::updateInterest` (peer_mgr.rs:5298): `pub fn (swarm: &mut tr_swarm)`; one
  `let tor: &tr_torrent = unsafe { &*swarm.tor };` (:5304); one block per peer-loop body (set_interested).
- `rechoke_uploads_helpers::rechokeUploads` (:5482): `pub fn (s: &mut tr_swarm, now)`; `tr_swarm::unique_lock(s)` ->
  the existing safe `s.session_lock()` (:5485, UNS-02); `(*(*s).manager).session` kept as a raw read (:5498, 1:1, no
  manager reference is live in the pulse); one `let tor: &tr_torrent` (:5503) for `client_can_upload`,
  `bandwidth__2().is_maxed_out` (the const overload of `bandwidth()`, same member; `bandwidth()` takes `&mut self`) and
  `get_rate`; the first peer loop body is one `unsafe` block (was six); `(*s).` -> `s.`.
- `tr_peerMgr::rechoke_pulse` (:5696, still `pub unsafe fn(this: *const Self)`): `ids: Vec<tr_torrent_id_t>` (:5715)
  replaces the live `iter()` loop; `get(id)` before the first use (:5718) and again after `stop_if_seed_limit_reached`
  (:5739), null -> continue; P phase `let s: &mut tr_swarm = unsafe { &mut *swarm };` (:5761), dropped at the end of
  its block, before the next id.
- `tr_peerMgr::bandwidth_pulse` (:6421): `ids` after allocate (:6447); `get(id)` before `do_idle_work_queued` (:6450)
  and again before `emit_pending_signals` (:6462), null -> continue. pumpAllPeers, allocate and reconnect_pulse unchanged.
- Review r2 LOW 2: the SAFETY lines at both `let tor: &tr_torrent` say the shared borrow stays live across
  set_choke/set_interested, which only read the torrent (`tor_ref()` in protocol_send_message peer_msgs.rs:2528,
  calculate_active :1559-1576, logtrace); the SAFETY line at `&mut *swarm` (and at the stats read) says the swarm is
  non-null because a running torrent's swarm is detached only in on_torrent_doomed (:2842), which runs after the stop
  (upstream dereferences `tor->swarm` under the same precondition).
- R-step comments use the C4 wording ("no peer-manager, swarm or torrent-table reference is live; the torrent's own
  receiver may hold `&mut tr_torrent` ... RW-27 add").

## Tests (container `rusty-transmission/dev`, `--test-threads=4`)
- before (e0331669, unchanged code): `ci-logs/test-A82-RW15e-code-before.log`, filters `rw15 peer_mgr peer_msgs torrent
  webseed resume`: 206/206, rc 0 (rw15e 5/5). Load 72 -> 63.
- after (final form, committed as f0b5cd64): `ci-logs/test-A82-RW15e-code-after.log`: 206/206, rc 0 (rw15e 5/5, rw15
  20/20). Load 45 -> 49.
- ASan: `ci-logs/test-A82-RW15e-asan.log`, `scripts/asan.sh test tests::rw15b_regress` (holds rw15c, rw15d, rw15e):
  16/16, verdict LEAK(harness) only (as A75, A78), script rc 0.
- Checks: `ci-logs/test-A82-RW15e-code-checks.log`: `cargo fmt --all --check` rc 0; clippy -p libtransmission
  --all-targets -D warnings rc 0; line-check peer_mgr.rs rc 0 ("OK ... 2 sections, 3579 lines"); devcheck findings 0,
  rc 0.
- Changed lines of existing tests (D-697): none. Golden tests 1-5 (`tests::rw15b_regress::rw15e_regress`) unchanged.

## Unsafe (scripts/count-unsafe.sh; `ci-logs/unsafe-A82-RW15e-before-code.log`, `-after-code.log`)
- peer_mgr.rs 204 -> 202 (production). Per fn: updateInterest 2 -> 2 (`unsafe fn` and its body block -> tor and peer
  blocks); rechokeUploads 14 -> 7 (`unsafe fn` gone; choke_all and is_maxed_out share the tor block; six peer blocks of
  the first loop -> one); rechoke_pulse 7 -> 10 (+1 table `get`, +1 re-resolve `get`, +1 `&mut *swarm`; the `iter`
  block becomes the snapshot block); bandwidth upkeep 2 -> 4 (+2 `get`). The `get` derefs of the raw `torrents_`
  pointer are the cost of the re-resolve; a helper would only move them (D-685), so none was added.
- Nothing moved into a macro or helper. Tests 509 -> 509. TOTAL 1833 -> 1831 (production 1324 -> 1322, tests 509 ->
  509). The design estimate (-5 to -7) assumed the re-resolve `get`s replace swarm derefs; they add three blocks.

## Re-entrancy table for the new borrows
| new borrow | callees inside it | can they re-enter manager/swarm/torrent or free the held object? | why not aliased |
|---|---|---|---|
| `s: &mut tr_swarm` (rechoke_pulse :5761, passed to rechokeUploads then updateInterest) | `session_lock` (Arc clone through `s.tor`), `(*s.manager).session` (raw read), torrent reads (below), peers by `get_unsized`: `base_peer_msgs(_mut)` reads, `peer_info.borrow()`, `get_piece_speed`, `set_choke` (peer_msgs.rs:1371 -> protocol_send_message :2516 -> `tr_peerIo::write` -> `write_bytes` buffers and `flush_outbuf_soon`, deferred by evtimer; `reject_all_requests` buffered; `update_active__2` -> `set_active` field), `set_interested` (:1434, same pattern), `isPeerInteresting`, salter, sort, `tr_rand_int`, `null_peer_msgs` | no: no peer event published, no signal emitted, no torrent or session callback, no `swarm_ptr`, no handshake, no peer freed; the 12 observer closures and the peers' swarm handles cannot fire | made from `swarm_ptr()` = copy of `swarms_[id].0` (the `Box::into_raw` root), not from `swarm_mut`; no `&tr_peerMgr`/`&mut tr_peerMgr` and no `&tr_torrents` is live in the pulse (raw `this`, the lock is an `Arc` guard); peers, Vec buffers, wishlist and peer_info are separate allocations; `s` ends before the next id's R step |
| `tor: &tr_torrent` in rechokeUploads (:5503) and updateInterest (:5304), live across set_choke/set_interested | `client_can_upload`/`client_can_download` (session speed limits), `bandwidth__2().is_maxed_out`, `is_done`, `is_private`, `piece_is_wanted`, `has_piece`, `piece_count`; peer calls reading the torrent through their stored `tor_` (`tor_ref()` peer_msgs.rs:2528, calculate_active :1559-1576, logtrace) | no: shared reads only; nothing writes the torrent or frees it (no callback runs in the P phase) | shared with shared: the peers' raw `tor_` reads do not conflict; the torrent is a separate allocation from the swarm |
| `ids: Vec<tr_torrent_id_t>` (owned) and call-scoped `&tr_torrents` of `iter()`/`get(id)` (:5715, :5718, :5739, :6447, :6450, :6462) | `iter().map(id).collect()`; `get` (torrents.rs:64, index into `by_id_`) | no: the `&tr_torrents` of each call ends with its statement; the R steps (stop_if_seed_limit_reached, do_idle_work_queued, emit_pending_signals) run with only raw `this`/`tor` and the owned `ids` | ends the base's live `iter()` borrow of the table across client callbacks (a removal erases from `by_hash_`); ids are never reused (torrents.cc:74-75), so `get(id)` is the same pointer in every execution where upstream is defined, null after a removal |

## Order against upstream
- rechoke: snapshot at the loop head after `lock`/`now`; per torrent in list order: is_running -> stop_if_seed_limit ->
  is_running -> peer_count -> rechokeUploads -> updateInterest (peer-mgr.cc:2204-2223). Tests 4 and 5 pin it.
- bandwidth: pumpAllPeers -> allocate -> per torrent idle work then emit, in list order -> reconnect (2557-2571).
  Tests 1 and 2 pin it.
- Only difference: when a callback removes a torrent (upstream UB: freed torrent read, invalidated range-for), the port
  skips the removed torrent.

## Not done / moved out (homes; lines of port 14f52d22)
- RW-15f (new entry, PLAN-units-rewrites.md, design sec. 6.1): handshake mediator as its own heap object, then
  make_new_peer_connections / tr_peerMgrAddIncoming by `&mut self`; AddTorrent/AddPex/GetNextRequests facade; callback
  type `PeerSink`; reconnect decide/close split (pin test first); tr_swarmGetStats(&tr_swarm) (test lines listed);
  New/Free owner newtype; `tr_swarm.manager` uses incl. :5495 and :2842 (review r2 LOW 3).
- RW-19 add (design sec. 5, review r2 LOW 1): `tr_swarm.tor` (:3372) and its readers; the peer-pulse loop (pumpAllPeers
  :6344-6385 -> peer_msgs.rs:4538 -> peer_mgr.rs:4017 `swarm_ptr`); precondition: the swarm lookup no longer reads
  through `session->peer_mgr_`; tests rw15 golden, GPe, ASan.
- RW-27 add (design sec. 6.3): `&mut tr_torrent` receivers across re-entry, torrent.rs:1886/:1901, :6464/:6548, :4497.
- BUG-86 (proposed, OWNER to rule; not opened, PLAN-units-bugs.md untouched): torrent read after a client callback
  removed it, torrent.rs:3916 (`stop_if_seed_limit_reached` after onRatioLimitHit/onIdleLimitHit :3908), torrent.rs:6549ff
  (`recheck_completeness_queued` tail after :6548), torrent.rs:2824 (`emit_pending_signals` for callers other than
  bandwidth_pulse, e.g. peer_mgr.rs:3155). Fix sketch and container-only ASan test: design sec. 6.2. Until it lands, the
  UAF inside torrent.rs:3916 remains; RW-15e closed the peer_mgr reads (:5723, :6417 of the base).
- UPSTREAM_BUGS row text (for the COORD/OWNER to file; UPSTREAM_BUGS.md untouched): `| UB-xx |
  libtransmission/torrent.cc:488, :1857ff; peer-mgr.cc:2215, 2565-2569 | A ratio/idle-limit or completeness callback
  that calls tr_torrentRemove frees the torrent synchronously (run_in_session_thread runs inline on the session thread,
  session-thread.cc:214-222); torrent.cc then reads is_stopping_ / sets dirty on the freed torrent, peer-mgr.cc reads
  tor->is_running() and keeps iterating torrents_ whose by_hash_ vector was erased from (torrents.cc:86-87): use after
  free and iterator invalidation | Port re-resolves the torrent by id after each callback and walks an id snapshot
  (RW-15e peer_mgr part, BUG-86 torrent part) | open |`
- DEVIATIONS (design sec. 7): the peer_mgr.604 line update (sequencer shape: P phase by `&mut tr_swarm` inside the raw
  pulse) and a new row for the id snapshot + re-resolve (behaviour differs only in the upstream-UB case) are not in this
  worker's record list; not filed. No new `[deviation: ...]` tag was added to the code (devcheck stays at 0 findings).
