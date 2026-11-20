# RW-15f code review (A86, worker 86-6 opus, independent)

Reviewed: `git diff df37efbd 792259cc` on branch A86-RW15f (code 5c2493b2, records 792259cc), against
`RW-15f-design.md` round 2, `RW-15f-design-review-r2.md` (LOW 1-5) and `RW-15f-code-note.md`. Files read in full where
changed: peer_mgr.rs, peer_msgs.rs, webseed.rs, session.rs, torrent.rs, the five test files, DECISIONS/DEVIATIONS/PLAN
hunks, the unsafe and test logs. Own run on the committed head 792259cc (container, `scripts/dev.sh cargo test -p
libtransmission --lib -- rw15 --test-threads=4`, heavyA2 lock): 24 passed, 0 failed, rc 0 (load 2.3). No code or record
edited.

## Verdict: ACCEPT (0 BLOCKER, 0 HIGH, 4 LOW)

The LOW findings are records and one hardening point; none blocks the cell gate. They can be applied by the COORD's
records step or homed.

## Findings

L1 (LOW, records, D-685/D-688). `rw15a_regress.rs` 9 -> 4 is booked "removed 5" (code note sec. 3 line 55, D-9210,
design sec. 9). Each of the five sites now calls the existing safe helper `torr()` (tests/test_fixtures.rs:1179), whose
own unsafe block does the raw torrent deref. That is a move into a helper, not a removal. Required: book it as "moved 5
(into the existing `torr` helper)" in the code note and D-9210. Totals (tests 545 -> 540, 1808 -> 1781) stay as they are.

L2 (LOW, hardening of the new safe signatures). `tr_peerMgrAddPex(&tr_torrent, ..)` (peer_mgr.rs:4381-4389) and the
safe `tr_peerMgrGetNextRequests` (:4050-4054) guard the `swarm_ptr()` deref only with `TR_ASSERT!`. That assert is
compiled out without `debug_assertions` (tr_assert.rs:50-53). So in a release build, a torrent with no swarm (not added
yet, or doomed) makes a safe fn dereference null. No current caller does this. This is what review r2 L2 asked for, and
torrent.rs:491 does the same. Required, one of:
- an always-on check with the same message, as `create_bit_torrent_peer` already does at :4117
  (`NonNull::new(tor.swarm_ptr()).expect("the torrent has a swarm")`). Valid input behaves the same, and a broken
  precondition panics instead of hitting UB;
- or a home line in RW-19.

L3 (LOW, records). The cell is "RW-15f + UNS-09b rest" and design sec. 5 maps the UNS-09b rest. But
`docs/audit/PLAN-units-unsafe.md` UNS-09b (:79-84) gets no status line for A86. Required: add one.
- Done in A86: the AddPex/GetNextRequests signatures and the peer_msgs.rs call sites (:2390, :2394, :2402, :4529).
- Unchanged, with their homes: the constructor `Box::into_raw`/`new_cyclic` (D-088) and the tor_/io_/session
  back-pointer derefs (RW-19).

L4 (LOW, records, D-625). The design (sec. 0, 4 item 2, 10) and review r2 cite the COORD ruling D-9201 (item 2
unblocked). D-9210 rests on it. D-9201 has no line in DECISIONS.md, either on the branch or on `port` (git grep).
Required: the COORD writes the D-9201 line before G0.

Nit (no change needed): DEV peer_mgr.669 gives 3893-3920 for MediatorBox. The struct starts at 3892, and the range runs
into SwarmBox's Drop (:3916). devcheck accepts it.

## Check (1): soundness
- Live `&mut` across re-entry. Three new `&mut tr_peerMgr` scopes: `add_incoming`, `make_new_peer_connections` and
  `close_and_cull`. Every call inside them was walked.
  - Blocklists: raw, session memory.
  - `incoming_handshakes`: own field.
  - `tr_peerIo::new_incoming`/`new_outgoing`: session memory. `peer_mgr_` is only a pointer.
  - `tr_handshake::new`: the mediator is now a separate allocation. Its methods read no manager memory except
    `set_utp_failed`, which only the io error path reaches. `set_callbacks` runs after io creation.
  - `get_peer_candidates`: :6784 is now `swarm_in`. `is_peer_candidate` uses the session blocklist. Score: torrent reads.
  - `remove_all_peers`/`remove_peer`: swarm allocation, wishlist mediator (read-only methods :2041-2068), stats RefCell.
  - Peer Drop (peer_msgs.rs:1189-1206, :5045-5054): `set_active` on its own fields, `io.clear()`, peer_info RefCell
    (an Rc allocation), the global atomic. No swarm memory and no manager memory.
  - enforceSwarmPeerLimit/enforceSessionPeerLimit close through raw back-pointers.

  A grep of every `swarm_ptr()` and `peer_mgr_` reader (the only routes into manager memory) finds none on these paths.
  Nothing in these scopes emits a signal or calls a client callback, so nothing reaches freeTorrent/on_torrent_doomed.
  Item 3 keeps the raw receiver: `tr_swarm::new` runs with only the root live, and `&mut` exists only inside `add_swarm`.
- `close_bad_peers(&mut tr_swarm)`. The peers are freed at `bad_peers_buf.clear()` while `s` is still live. Peer Drop
  does not touch swarm memory (see above), so there is no conflict. `p` (the `&dyn` of the peer) is last used before
  `remove_peer` forms the peer's `&mut`.
- `tr_peerMgrGetNextRequests` (peer_msgs path) holds `&tr_torrent` and `&tr_peerMsgsImpl` across the walk. The mediator
  methods and `has_piece` only read, as design item 5 argued. The webseed path stays `_raw`.
- Provenance. Every stored pointer was traced to where it comes from:
  - `root_` (:3680): copy of the `Box::into_raw` `this_ptr`.
  - `self_root` (:2172): copy of the swarm's `this_ptr`, written before `rebuild_webseeds` (:2200).
  - MediatorBox: its own `Box::into_raw`.
  - `create_for_swarm`'s swarm: `tor.swarm_ptr()` = `swarms_[id].0`.

  The on_done closures capture `root_` (:4349, :6940). `self as *mut` was removed from rebuild_webseeds (:2701-2704). No
  `self as *mut` of a `&mut self` is captured anywhere in the diff.
- Mediator drop order. `handshake_mediator_` is the last field (:3888), so it drops after the `Drop::drop` clear of
  `incoming_handshakes` and after `swarms_`/`doomed_swarms_`. `tr_handshake::drop` does not use the mediator.
- SAFETY comments. All new or edited ones are true as written: AddIncoming :4326, :4356; GetNextRequests :4052, :4063;
  MediatorBox :3904; AddPex :4387; GetStats :4922; rechoke :5550; close_bad_peers :6031; close_and_cull :6187, :6194,
  :6216, :6232; make_new :6970, :6996; webseed :311; peer_msgs :4528. L2 above is about release-build input checking,
  not about a false comment.

## Check (2): no behaviour change
- Same calls in the same order:
  - Item 4's `s.session_lock()` uses the same recursive session mutex.
  - Item 10 reorders two pure reads.
  - Item 7: the three loops keep their order, decide and close stay together per torrent, and the trace line `removing
    bad peer {}` goes to the same swarm (asserted).
  - `bad_peers_buf.clear()` and close_peer's `TR_ASSERT!(peer.is_some())` are kept.
  - Item 3 keeps `TR_ASSERT!(tr_isTorrent_ptr(tor))` first.
  - `swarm_of(id)` is equal to `swarm_ptr()` (:3961-3972), since the session has one manager.
  - PeerSink::Swarm publishes `peer_callback_bt` with the same swarm. The webseed gets the same handler and address
    (L4: `Core` unchanged).
- The new asserts are debug-only and pure.
- Logs: before and after, 239/239 with the same test names (checked by diff). ASan rc 0, with LEAK(harness) only.
- Deviations from the design text (code note sec. 4), judged:
  - `close_and_cull` as an impl block inside reconnect_pulse: accepted; it keeps the `//|` order.
  - Direct iteration of `*self.torrents_` (session memory) instead of an id snapshot: accepted; nothing in the loops
    removes torrents.
  - The `impl Fn` lookup for enforceSessionPeerLimit: as designed.
  - No webseed enum: required by r2 L4.
  - `'static` on the `_raw` peer: forced by peer_common.rs, which is not on the file list.

## Check (3): unsafe accounting
- Own per-function count of peer_mgr.rs, with the count-unsafe stripping, df37efbd against 5c2493b2: total 202 -> 181.
  | function | before -> after | booked as |
  |---|---|---|
  | AddIncoming -> add_incoming | 6 -> 2 | -4 removed |
  | initiate_connection | 6 -> 4 | -2 removed |
  | make_new_peer_connections | 6 -> 4 | -1 removed, -1 merged |
  | AddPex | 4 -> 2 | -2 removed |
  | GetNextRequests | 7 -> 1 + `_raw` 3 | +1 added, -4 merged |
  | reconnect_pulse | 11 -> 1 + close_and_cull 5 | -5 merged: loop 1 3->1, loop 2 3->1, session 2->1 |
  | close_bad_peers | 3 -> 1 | -2 removed: marker and `&*s` (the peer deref stays as the `p` block) |
  | swarmGetStats | 2 -> 1 | -1 removed |
  | rechokeUploads | 7 -> 6 | -1 removed (manager deref gone) |
  | drop | 1 -> 2 | +1 added (MediatorBox) |
- Totals: added 2, removed 13, merged 10. Every "merged" site still holds its raw deref inside the merged block.
- Moved 1 (peer_msgs.rs): create 1 -> 0, create_with_sink 0 -> 1, file 37 -> 37. This is booked as moved, not removed
  (D-685).
- torrent.rs -1: the add_pex call is now safe; the deref is in AddPex's existing block.
- Test side: see L1.
- The 1808 base. The +9 over A85's 1799 is exactly `tests/rw15f_regress.rs`:
  - 7 sites from the golden commit 3c0558db (`unsafe-A86-RW15f-golden.log`: 1806);
  - plus 2 from the round-2 `add_pex` helper (marker and block).

  The diff of `unsafe-A85.log` against the before log differs only in that file's line. Tests 536 + 9 = 545, production
  1263 unchanged.

## Check (4): D-697
- The changed lines of existing tests match the code note's sec. 5 table and design sec. 7, line for line:
  - c40 :154-156, :168;
  - wishlist :4155, :4159, :4161;
  - rw15a :88-89, :130-134, :146-147, :161-167, :183-184;
  - rw15e :212-213;
  - rw15f :33.
- No test was removed, and no expectation changed (the before and after name sets are identical).
- rw15b_regress.rs +4 (the child-module declaration) and rw15f :27-34/:242 changed before the code step, as design sec. 3
  and sec. 7 list.

## Check (5): files
- `git diff --stat fc926ba8 792259cc`: the code files are peer_mgr, peer_msgs, session, torrent and webseed (.rs), plus
  the six test files.
- Not touched: handshake.rs, timer_ev.rs, net.rs, sys_net.rs, session_modes.rs, any track-B file, tests/mod.rs.
- session.rs: three call-argument changes inside existing blocks (:4184, :4241, :8388). No session construction.

## Check (6): records
- DEVIATIONS: peer_mgr.669-682 and peer_msgs.477 (p6-refactor) match the tags in the code. The anchor lines match the
  commit (nit above). devcheck reports 0 findings.
- D-9210: its figures match the logs (239/239, ASan rc 0, 202 -> 181, 1808 -> 1781, 1263 -> 1241, 545 -> 540), except
  the "removed" label of L1.
- PLAN-units-rewrites.md: the RW-15f status line and the RW-19 and RW-27 adds agree with the code note. The status says
  "done" for items 1-8 and 10, with item 9 homed in RW-19; this follows the D-625 practice (rows before G0).
- Missing: the UNS-09b status (L3) and D-9201 (L4).
- No co-author line in fc926ba8..HEAD (`git log -i --grep`: empty).
