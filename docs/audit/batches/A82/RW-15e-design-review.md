# RW-15e design review (A82, reviewer 82-R1 opus, read-only)

Reviewed: `docs/audit/batches/A82/RW-15e-design.md` (362b9783), golden tests `tests/rw15e_regress.rs` (bc2a12e3),
base code in this worktree, upstream `peer-mgr.cc`, `torrent.cc`, `torrent.h`, `session.h`, `session-thread.cc`,
`bandwidth.cc`, `handshake.cc`, `torrents.cc`. Rust lines are of this worktree (`crates/libtransmission/src/`).

## Verdict: FIX (3 BLOCKER, 5 HIGH, 3 LOW)

The overall shape (thin sequencer, pure `&mut` phases alternating with raw callback phases in upstream order, C3 id
snapshot) is right, and the order claims for the three pulses match upstream (peer-mgr.cc 2199-2226, 2396-2433,
2553-2572). The design breaks on three live borrows it keeps across re-entry, and the item-4 fix covers only one of
the use-after-free sites.

## Findings

1. BLOCKER: handshake mediator use while `&mut tr_peerMgr` is live (make_new_peer_connections, add_incoming).
   `handshake_mediator_` is a field inside the manager allocation (peer_mgr.rs:3862, built at :3653). C2 says the
   root-derived mediator pointer is "stored, not dereferenced, during the call". That is false: `tr_handshake::new`
   dereferences it at once and unconditionally, `this.mediator_mut().timer_maker()` (handshake.rs:224, upstream
   handshake.cc:861). An outgoing plain handshake also calls `mediator().torrent()` in `send_handshake`
   (handshake.rs:312, upstream handshake.cc:712) and `allows_dht`. With `make_new_peer_connections(&mut self)` or
   `add_incoming(&mut self)`, this is a write through a foreign tag into memory covered by a protected `&mut self`,
   which is UB. Required change: either move the mediator out of the manager allocation (own `Box::into_raw` heap
   object with a `NonNull` field, freed in the manager's Drop; order unchanged), or make io+handshake creation an R
   step with no manager `&mut` live. Update C2 and sections 3.2 and 4 accordingly.

2. BLOCKER: rechokeUploads reads the manager through the back-pointer inside the planned P phase.
   peer_mgr.rs:5495 `let session = unsafe { (*(*s).manager).session };` (upstream peer-mgr.cc:2091
   `s->manager->session`). Section 3.3 plans `rechoke(&mut tr_swarm, ..)` "by `swarm_mut`". `swarm_mut` (:3899) is a
   `&mut self` method of the manager, so the manager `&mut` is live while 5495 reads manager memory through the root
   pointer. Required change: take the session from the torrent (`tor.session`, the same object; record the deviation
   on the line), or get the `&mut tr_swarm` from the SwarmBox root with no manager `&mut` live. Section 6 must also
   list every `manager` use: it gives 5, but the uses are :2842 (`on_torrent_doomed` -> `detach_swarm`, a `&mut
   tr_peerMgr` write reached from freeTorrent inside any R phase), :4342, :4759, :5209, :5495, and the handshake
   paths :4315 and :6814.

3. BLOCKER: the R phases are not borrow-free, although sections 3.1, 3.3 and C4 say "no reference live".
   (a) bandwidth upkeep `(*tor).do_idle_work_queued()` (peer_mgr.rs:6415) is `&mut self` (torrent.rs:1886). It stays
   live across `tr_torrentStop(self)` (torrent.rs:1901), which runs `stop_now` synchronously on the session thread
   (run_for_torrent_with torrent.rs:4267, session_thread.rs:584-587): swarm stop -> remove_all_peers -> peer
   destructors and wishlist reading the torrent through raw pointers.
   (b) The same `&mut` stays live through `recheck_completeness_queued(&mut self)` (torrent.rs:6464) across
   `onTorrentCompletenessChanged` (torrent.rs:6548), a client callback that may stop or remove the torrent.
   (c) `tr_torrentStop(tor: &mut tr_torrent)` (torrent.rs:4497) keeps its protected argument live across the
   synchronous `stop_now`. This path is taken by the seed-limit client callback in rechoke, the one test 4 uses.
   These are older than this design, but the design keeps them inside its R phases. Required change: list them in
   the tables, then either convert them in this unit (raw receiver for do_idle_work and recheck_completeness;
   `tr_torrentStop` takes the raw pointer or ends its borrow before the run; add torrent.rs ranges to section 8), or
   get an OWNER ruling that homes them (RW-27) and records them as open aliasing. The SAFETY lines of the R phases
   may not claim "no reference live" until then.

4. HIGH: the item-4 fix is incomplete (see the answer to item 4 below). Re-resolving in rechoke_pulse closes
   peer_mgr.rs:5723 and the live iteration at :5706. It does not close:
   - torrent.rs:3916: `stop_if_seed_limit_reached` takes `&mut *this` after `onRatioLimitHit`/`onIdleLimitHit`.
     Upstream has the same read, torrent.cc:488 `if (is_stopping_)`.
   - peer_mgr.rs:6417: `emit_pending_signals(tor)` reads `(*tor).session` (torrent.rs:2824) after a completeness
     callback inside do_idle_work may have removed the torrent.
   - the tail of recheck_completeness after the callback (torrent.rs:6549ff; upstream torrent.cc:1857ff).
   Required change: name all four sites, re-resolve by id between idle work and emit as well, and take the torrent.rs
   sites to the OWNER (item 4).

5. HIGH: `add_torrent(&mut self, tor: &mut tr_torrent)` (section 4) breaks provenance on the torrent side.
   `tr_swarm::new` stores `tor` in `swarm.tor` and in 12 observer closures (peer_mgr.rs:2145-2190). A pointer derived
   from a protected `&mut tr_torrent` argument is invalidated by the next access through the session's table pointer,
   so every later `(*swarm.tor)` would be UB. Required change: keep the stored torrent pointer root-derived (pass the
   `*mut tr_torrent` that session.rs:8409 already holds). Apply C2 to torrents and swarms, not only to the manager.

6. HIGH: the provenance of the swarm pointer in `PeerSink::Swarm(NonNull<tr_swarm>)` (section 5) and of the pump
   handles (section 3.1) is not stated. Both must be copies of the SwarmBox root (`swarms_[id].0`, :3895) or of the
   stored peer pointers (`get_unsized`). They must not be derived from a `swarm_mut` reference, which a later
   `&mut *root` pops. Required change: state this in C2 and in `create_for_swarm`.

7. HIGH: the lifetime of `Ctx` across R phases is not specified. `Ctx { torrents: &tr_torrents }` (:3874) is built
   once per pulse in the RW-15d timer closure. If a sequencer keeps one Ctx for the whole pulse, the R phases (stop or
   remove from callbacks -> `torrents().remove`, torrent.rs:4144) write the table while the `&tr_torrents` is live.
   Required change: build Ctx per P phase and drop it before every R phase; the C3 snapshot is an owned `Vec<id>`, not
   a slice borrow.

8. HIGH: an order the design touches is not pinned. Test 4 uses one torrent. A sequencer that runs "R stop for all
   torrents, then P rechoke for all" passes all four golden tests, but upstream interleaves per torrent
   (peer-mgr.cc:2207-2223). Required change: add a 2-torrent golden test in which the ratio callback of the second
   torrent observes the choke state the first torrent's rechoke has set, plus a mutation that splits the loop. Also
   not pinned: the per-torrent interleave of remove_all_peers and close_bad_peers in reconnect (LOW), and the C3
   behaviour after removal. For the latter, add a test where the ratio callback calls tr_torrentRemove, run under
   `scripts/asan.sh` in the Linux container (no host crash).

9. LOW: the section 3.1 entry for `allocate` (peer_mgr.rs:6406) is incomplete. `phase_one(TR_DOWN)` -> `flush` ->
   `try_read` (upstream bandwidth.cc:199, 262; peer-io.cc:567) runs the handshake `can_read` -> on_done ->
   on_handshake_done, which writes the manager `incoming_handshakes` and creates peers in the swarm. It also runs peer
   message handlers (GotBlock -> completion, signals). It stays an R phase, but the list is wrong, and the SAFETY
   lines will copy it.

10. LOW: in section 1, C1 a names `tr_torrent::swarm_ptr()` "torrent.rs". It is defined at peer_mgr.rs:3920-3930 and
    reads `(*session).peer_mgr_.ptr_` -> `swarm_of` (:3894). Also, the design's line numbers are 2 lines off in
    rechoke (`is_running` after the callback is at :5723, not :5721).

11. LOW: `tr_peerMgrGetNextRequests(.., peer: &dyn ..)` from webseed.rs:312. The webseed is otherwise reached
    through `core.with_peer` (a lock). Before turning the raw pointer into a `&dyn`, confirm that no `with_peer` on
    another thread can overlap the call, or keep the webseed argument raw.

## Answers to the check items
- Item 1 (re-entry list): the misses are findings 1 (handshake.rs:224, :312), 2 (peer_mgr.rs:5495, :2842), 3
  (torrent.rs:1901, :6548, :4497) and 9 (allocate -> on_handshake_done). Everything else in the tables holds:
  set_choke and set_interested only buffer writes (peer_msgs.rs:1385-1440, 2533) and do not publish;
  get_peers_to_close is pure; new_outgoing has no synchronous callback.
- Item 2 (live borrows): BLOCKERs 1-3.
- Item 3 (order): sections 3.1, 3.2 and 3.3 match upstream line by line (peer-mgr.cc 2557-2571, 2405-2432,
  2205-2223). The tests pin M1, M1b, M2, M3 and M4. The gaps are in finding 8.
- Item 4: upstream has the same use-after-free. `tr_torrentRemove` (torrent.cc:780-789) calls
  `run_in_session_thread`, which runs the function at once when the caller is already on the session thread
  (session-thread.cc:214-222, session.h:586). So `tr_torrentRemoveInSessionThread` -> `freeTorrent` -> `delete tor`
  (torrent.cc:584-602) completes inside the callback. Upstream then reads freed memory at torrent.cc:488 and
  peer-mgr.cc:2215, and its range-for over `torrents_` is invalidated by `by_hash_.erase` (torrents.cc:86-87). There
  is no deferral or queued removal. Re-resolving by id (ids are never reused: `by_id_` push_back, torrents.cc:74-75)
  changes no observable order in any execution where upstream is defined. It changes only the UB case, which then
  skips the removed torrent. This makes it a bug fix that needs an UPSTREAM_BUGS row and a deviation. The
  peer_mgr.rs part (loop snapshot and re-resolve, :5706/:5723/:6412-6417) belongs in this unit with C3. The
  torrent.rs sites (:3916, :6549ff, :2824 via :6417) are outside the unit's file list and touch the RW-27 receivers:
  they need an OWNER ruling, either to widen RW-15e or to open a BUG unit. The design's claim that the C3 re-resolve
  "closes it" is wrong as long as torrent.rs:3916 stays.
- Item 5 (unsafe-to-convert parts):
  - The peer-pulse loop stays raw, and that is justified: peer_msgs.rs:4538 -> tr_peerMgrGetNextRequests
    (peer_mgr.rs:4015 `swarm_ptr`) -> reads the manager through the session (:3925-3930).
  - The upkeep stays raw, and that is justified (torrent.rs:1901, :6548). Its own `&mut tr_torrent` is still live,
    which is finding 3.
  - Moving `tr_swarm.tor` to RW-19 or a new RW-15f is justified: the event arms have no torrent in hand, and a lookup
    by id per GotBlock costs the same unsafe.
  - The whole-pulse `&mut` is rightly rejected (M1b, M3 and M4 kill it).
  - "Callback type via create_for_swarm, no line in session_modes.rs" is sound. `tr_peerMsgs::create` keeps
    `(tr_peer_callback_bt, *mut c_void)` (peer_msgs.rs:5078), session_modes.rs:445-451 passes exactly that and reads
    no sink field, and `create` can wrap it as `PeerSink::Raw`. This makes the PLAN entry's "forced line" unnecessary.
    Swarm pointer provenance for the new constructor: finding 6.
