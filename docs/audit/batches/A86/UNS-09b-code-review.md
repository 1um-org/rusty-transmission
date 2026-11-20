# UNS-09b rest + RW-15f review L2, code review (A86, worker 86-8 opus)

Diff `c2f16a54..c0829735` (22ab705c UNS-09b rest, 0228c5b7 L2 guard, c0829735 note + logs). Read-only review; no tests
re-run (the fixer's before/after logs cover the touched filters: 130 passed, 0 failed, both).

**Verdict: ACCEPT. 0 BLOCKER, 0 HIGH, 3 LOW.**

## (1) Soundness of the two peer_msgs.rs sites
- peer_msgs.rs:4741 `self.tor_ref().has_piece(req.index)`: `has_piece(&self)` (torrent.rs:748) is a pure read; the
  `&tr_torrent` ends with the expression, before `ensure_piece_is_checked`, `publish` or any send. The old code
  `(*tor).has_piece` autoref'd the same shared reference; nothing changes.
- peer_msgs.rs:4769 `self.tor_detached()`: the reference lives only across `Cache::read_block_slice` (cache.rs:252,
  takes `&tr_torrent`, no callback into the peer, no path to freeTorrent) and ends before `protocol_send_message`. Same
  span as the old `&*tor`. `&mut session.cache` and `&session.torrents_` are disjoint fields; the torrent is shared-only.
- The swarm (and so this peer) is behind the torrent's raw SwarmBox pointer, so the `&tr_torrent` does not overlap the
  live `&mut self`. SAFETY texts of `tor_ref`/`tor_detached` (peer_msgs.rs:2316, :2335) are true for both uses.

## (2) Behaviour
- UNS-09b: identical code paths and order.
- L2 (peer_mgr.rs:4052, :4388): valid input is unchanged (same pointer, same deref). Only a broken precondition
  (no swarm) differs: upstream TR_ASSERT aborts a debug build and is compiled out in release, where a null swarm is UB
  (in practice SIGSEGV); here it panics in every build. Fail-stop for fail-stop, no new reachable path; acceptable
  without a new row. DEV peer_mgr.670 and .673 already say "asserts the torrent has a swarm"; see L3.

## (3) Counts
`ci-logs/unsafe-A86-UNS09b-before.log` / `-after.log` differ in exactly two lines: peer_msgs.rs 37 -> 35 (SAFETY
42 -> 40), TOTAL 1781 -> 1779 (1837 -> 1835). The L2 guard adds none. Grep counts correct; booking: see L1.

## (4) "Stays raw" list
- `ensure_piece_is_checked` (torrent.rs:7960) and `error()` (torrent.rs:1947) take `&mut self`: true.
- Raw-receiver `unsafe fn`s, `myLogMacro`, `get_next_metadata_request`, session `&mut` uses: true (re-entrancy,
  D-075(e)/D-084/D-089; torrent_magnet.rs and RW-19 homes).
- Constructor / weak_this / pex timer "need handshake.rs or timer_ev.rs": **not true.** `tr_peerMsgsImpl::new` has one
  caller, `create_with_sink` (peer_msgs.rs:5081), and handshake.rs does not reference tr_peerMsgsImpl; the timer is
  made through `timerMaker().create__2(Box<dyn FnMut()>)` (timer.rs:151), so timer_ev.rs is not involved. See L2.
  `PeerSink` dispatch (peer_msgs.rs:1873) stays raw for the re-entrant `publish`, which is a peer_mgr.rs/RW-14/15
  matter: true.

## Findings
L1 (LOW, records, D-685/D-688). Both sites now go through the existing accessors `tor_ref`/`tor_detached`, whose own
unsafe blocks (peer_msgs.rs:2317, :2336) do the torrent deref. By the rule this cell's own RW-15f review L1 applied to
`torr()`, that is a move into a helper, not a removal. Required: fixer note line 7-8 ("two unsafe blocks removed ...
Moved 0") and any record of the unit book it as "moved 2 (into the existing tor_ref/tor_detached accessors)". Grep
totals 1781 -> 1779 stay.

L2 (LOW, records/scope; UNS-09b unit text asks for "pex timer with weak_this, new_cyclic constructors"). Fixer note
line 22-24 gives the wrong reason/home. Doable in peer_msgs.rs alone:
- `create_with_sink` (peer_msgs.rs:5080-5087): build with the existing `shim::SharedPtr::from_box_cyclic`
  (shim/ptr.rs:142, `T: ?Sized`; precedent peer_io.rs:955, UNS-04) and set `weak_this` in the struct literal of `new`
  (passed in) instead of the raw write at :5086: -1 unsafe, no other file.
- pex timer (peer_msgs.rs:2651-2656): the closure can capture a `weak_this` clone and `lock()` it, so no raw pointer
  can outlive the peer; the call stays `unsafe` because `send_ut_pex` is a raw receiver (count unchanged).
- `Box::into_raw`/`from_raw` in `new` (:1109, :1174): the post-construction body (ltep handshake, bitfield, dht port,
  `set_callbacks`, update_*) could run in `create_with_sink` on the pointer derived from `ret` at its final address,
  same order; removes the into_raw/from_raw pair (provenance gain, about -1 unsafe), peer_msgs.rs only.
Required: either do the first item (and optionally the others) in a follow-up, or correct the note's line 22-24 to
"peer_msgs.rs-local, deferred" with a home, and give UNS-09b's status line in PLAN-units-unsafe.md that home.

L3 (LOW, records). DEV peer_mgr.670 and peer_mgr.673 say "asserts the torrent has a swarm"; add "(always-on: panics in
release too, where upstream's TR_ASSERT is compiled out and a null swarm is UB)" so the release behaviour is on
record, as the X-DEBUG-ASSERTS rows (torrent.588, session.561) do. Also still open from RW-15f review L3: UNS-09b has
no A86 status line in PLAN-units-unsafe.md (COORD paperwork, not this diff's files).

Nit: `ci-logs/test-A86-UNS09b-before.log:10` prints `rc=` with no value; the result line shows 130 passed, 0 failed.

## (5) Files
Changed: peer_msgs.rs, peer_mgr.rs, the fixer note, five ci-logs. All within the allowed list; no test file touched.
