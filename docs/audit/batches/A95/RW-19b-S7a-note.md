# RW-19b S7a (A95, coder 95-S7a)

Design: `RW-19b-S7-design.md` r3 (accepted by `RW-19b-S7-design-review-r3.md`), sec. 2 rows 1, 4, 5, 14, 15, sec. 2.1,
sec. 4 row S7a, sec. 5 G24a/G24k/G24h (+ MF18, M5), sec. 6 S7a list. OWNER ruling D-19050 (form B). Base 5f59e8c8
(A95-RW = S6 + review F1/F2). Files, all inside the S7a list (torrent.rs re-located by content after S6):
`torrent.rs` (freeTorrent, start -> start_by_id and its five callers, set_location_in_session_thread and the
set_location_by_id closure, the recheck head inlined, two comments naming the changed callers), `peer_msgs.rs`
(create, create_for_swarm, create_with_sink, tr_peerMsgsImpl::new), `peer_mgr.rs` (create_bit_torrent_peer and its
call), `tests/tb17_regress.rs` (one call), `tests/rw18_regress.rs` (goldens appended). No file outside the list was
needed: `scripts/dev.sh cargo check --workspace --tests` rc 0, no warning (rpcimpl.rs, session.rs, inout.rs untouched;
peer_msgs_test.rs and difftest session_modes.rs coerce `&mut` to `&` unchanged).

## Forms (lines of this commit)
- **start_by_id** (torrent.rs:4244, `pub(crate) fn(session, id, bypass_queue, has_any_local_data)`, one block):
  `tr_session::unique_lock(session)` (the mutex `session_lock` took), `torrents_.get(id)` (null -> return), upstream's
  switch / queue / files-disappeared / seed-ratio / is_running_ / set_dirty steps on the table pointer with
  statement-scoped reborrows, then `run_for_torrent(session, id, ..)` unchanged, `drop(lock)`. `start(&mut self)` is
  gone. Callers: tr_torrentStart :6097, tr_torrentStartNow :6111 (entries still `&mut`, sec. 4 F9), on_metainfo_completed
  :4839 (`&mut self`, until S7b), init_start_decision_ :5105, on_verify_done :6496.
- **set_location_in_session_thread** (:5284, `pub(crate) fn(session, id, path, move_from_old_path, setme_state)`, one
  body block): assert, lookup (null -> return before any store), then the body on `(*tor)` / `&*tor`;
  `tr_torrentStop(tor)` (:5340) for `stop_mut()`, `(*tor).set_download_dir(path, false)` statement-scoped (K4: no free),
  `tr_torrentVerify(tor)` (:5367) for `verify_mut()`. The set_location_by_id closure passes `session_p.get()` (a
  `SessionPtr` capture) and the id; its old block is gone.
- **recheck head inline** (recheck_completeness_queued :6660): its first block holds `'head: { .. }` with RW-27's
  `recheck_completeness_head_` statements on `(*this)`: `tr_torrent::unique_lock(this)`, the status closure over one
  shared reborrow, `tr_torrentVerify(this); break 'head None;` (:6686-6688) for `verify_mut(); return None;`,
  `close_torrent_files(.., &*this)`, `tr_announcerTorrentCompleted(&*this)`, `set_location_by_id((*this).session,
  (*this).id(), ..)`, `break 'head Some((was_running, lock))` (:6745). `recheck_completeness_head_` is gone.
- **freeTorrent** (F18, :4180, `pub unsafe fn freeTorrent(tor: *mut tr_torrent)` with `# Safety`): `let (tor_id,
  lock) = unsafe { ((*tor).id(), tr_torrent::unique_lock(tor)) };` then unchanged; callers tr_torrentRemove's step
  :4708 and the bug01 test :8334 `unsafe { start_stop_helpers::freeTorrent(tor) }`.
- **16-C3**: peer_mgr.rs:4299 `&*(*swarm).tor`; create_bit_torrent_peer :4103, peer_msgs.rs create :5071,
  create_for_swarm, create_with_sink, tr_peerMsgsImpl::new :1109 take `&tr_torrent`; in `new` the base block moved
  above `let this = Self {` (:1115) and also returns `tor_ = (*torrent_in.session).torrents_.get(torrent_in.id())`.
- Order of effects: unchanged on every path (same statements, same order; only receivers and the lookups by id).

## 16-C3 precondition trace (design sec. 2.1)
While `create_bit_torrent_peer` runs (its `&tr_torrent` protected), nothing writes the torrent's bytes:
`tr_peer::new` (peer_mgr.rs:3980) reads session, swarm_ptr, block_count; `tr_peerMsgs::new` takes `&tr_torrent`;
`tr_peerMsgsImpl::new` reads piece_count and the table; `create_with_sink`'s body: `send_ltep_handshake`,
`protocol_send_bitfield`, `protocol_send_dht_port`, `update_desired_request_count`, `update_active` read the torrent
through `tor_ref()` (shared) only; their writes go to the peer object, its io (`write` -> outbuf, `flush_outbuf_soon`
arms a timer) and the session; create_bit_torrent_peer then writes the swarm (its own allocation). No fallback needed.

## SAFETY reasoning per site
- start_by_id: the session is live (as upstream's `session`); a registered torrent is in the table from addTorrent to
  freeTorrent (S5: the Box root), the lookup runs under the lock `start` took, so it is never null on a traced path;
  every reborrow ends with its statement; none is live at `run_for_torrent`, which may free the torrent.
- set_location_in_session_thread: session thread (asserted), same table/root argument; no reborrow live at
  tr_torrentStop, at set_download_dir's return or at tr_torrentVerify (both re-enter through the table, inline).
- recheck head: each `(*this)` access is a statement-scoped place access or reborrow; the status closure's shared
  reborrow ends with `status`; none is live at tr_torrentVerify or set_location_by_id.
- freeTorrent: contract (`# Safety`): live, Box-allocated, unreferenced, freed once; the block reads the id and takes
  the lock. Callers: the table pointer of a torrent being removed (tr_torrentRemove's step), the test's own torrent.
- peer_msgs `new`: the io read as before; the torrent's session is live and the torrent is registered (the swarm's
  torrent, or a fixture torrent created in run_for_torrent / by tr_torrentNew), so the lookup is the same object.

## Goldens (tests/rw18_regress.rs, appended; filter `rw19b`)
Fixture `rw19b_s7_torrent` (:2181): a two-file torrent (a, b: 16 KiB, one zero piece each) whose data is written
before the add (file a ones when `corrupt_a`), mtimes +1 h so the add verifies (test_fixtures.014); waits until the
verify on add is done (stopped, piece 1 checked) through the safe `torr` accessor. One session-thread closure per test
(one `unsafe` block), snapshot returned, asserts on the test thread; own statics; the completeness callback is set and
reset to None in the closure; the removed torrent is looked up by id only; the session is closed by `rw19_stop`.
| golden | line | steps | expected |
|---|---|---|---|
| G24a `rw19b_start_on_session_thread_is_inline` | 2238 | complete stopped torrent; `date_started_` before, `tr_torrentStart`, after | (true, true) |
| G24k `rw19b_start_completeness_callback_removes_torrent` | 2273 | complete stopped torrent, `completeness_ = TR_LEECH`, counting+removing callback, `tr_torrentStart` | (1 hit, gone) |
| G24h `rw19b_complete_verify_breaks_head` | 2317 | partial torrent (a corrupt), `tr_torrentStart` in the closure, complete-verify on, counting callback, `tr_torrentSetFileDLs(a, false)`; complete-verify off | (running, verify queued, 0 hits) |
All three pass on 5f59e8c8 (before log) and on this commit (after log); under ASan (container, `scripts/asan.sh`'s
flags) they are clean (rc 0) on both trees.

## Mutations (`ci-logs/A95-S7a-mutations.log`; Linux dev container; killed 10/10)
| run | tree | mutation | result |
|---|---|---|---|
| M24a | base | `start`: run_for_torrent -> queue_session_thread | killed: G24a (true, false), rc 101 |
| M24h | base | head: `return None` after `verify_mut()` removed | killed: G24h (true, true, 1), rc 101 (a first attempt did not apply: pattern miss, recorded, void) |
| MF18 | base | freeTorrent: remove_swarm block above the doomed_ emit | killed: bug01 frees_in_emit 1, rc 101 |
| M24k | base, ASan | start_in_session_thread: BUG-86 gone-return removed | killed: heap-use-after-free in emit_pending_signals <- start_in_session_thread |
| M24b | S7a | `start_by_id`: run_for_torrent -> queue_session_thread | killed: G24a (true, false), rc 101 |
| M24h | S7a | `break 'head None` removed | killed: G24h (true, true, 1), rc 101 |
| MF18 | S7a | as base | killed: frees_in_emit 1, rc 101 |
| M5 | S7a | set_location_by_id closure body queued | killed: G5 `rw19_set_location_on_session_thread_is_inline` state 0 (MOVING) vs 1, rc 101 |
| M24k | S7a, ASan | as base | killed: heap-use-after-free, emit_pending_signals <- start_in_session_thread <- start_by_id closure |
Each mutation was applied by `target/s7scratch/mut.py` (exact text); base runs restored with `git checkout --
torrent.rs`, stage runs from a saved stage copy (`cmp` equal). The clean stage ASan run of the goldens together with
tb17 reports a LeakSanitizer leak: all 12 records are allocated in the test harness (`shim::gtest::begin`,
gtest.rs:640-642; harness class), tb17 alone shows the same; the goldens alone are clean (log end).

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist
cache inout move c37 tb17 bug86 bug01 rw10 rw20 c30 c40 rename announcer rpc rs06 rs07b magnet peer_msgs handshake`
(the task's set plus the design's S7a set; `rw19b`, `torrents` are inside `rw19`, `torrent`):
- before (5f59e8c8 + the three goldens): `test result: ok. 583 passed; 0 failed; 3 ignored; 0 measured; 1337 filtered
  out` (`ci-logs/A95-S7a-before.log`).
- after (this commit): `test result: ok. 583 passed; 0 failed; 3 ignored; 0 measured; 1337 filtered out` (`ci-logs/A95-S7a-after.log`). Sorted name lists (ok + ignored) identical, 586 each (583 ok + 3 ignored).

## Checks
`cargo fmt --all --check` rc 0 (`ci-logs/A95-S7a-fmt.log`; rustfmt wrapped the tb17 call over 7 lines);
`python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1879 DEV rows, 295 WITHDRAWN, active 1584, findings
0`); line-check torrent.rs, peer_msgs.rs, peer_mgr.rs OK; `scripts/count-unsafe.sh` rc 0. Output: `ci-logs/A95-S7a-checks.log`.

## Unsafe (scripts/count-unsafe.sh, 5f59e8c8 -> this commit; tests = crates/*/src/tests/**)
- torrent.rs 178 -> 179 (SAFETY 173 -> 174): start_by_id block +1 (its run_for_torrent closure block is `start`'s,
  kept); set_location_in_session_thread -1 (its verify_remove block and the closure's block become one body block);
  freeTorrent `unsafe fn` +1 (the lock block becomes the id+lock block; the callers' Box::from_raw blocks become call
  blocks: 0); head inline 0 (`verify_mut` -> `tr_torrentVerify` inside the existing block). bug01 test (in torrent.rs,
  production count) 0.
- peer_msgs.rs, peer_mgr.rs: 0 (the base block of `new` also returns `tor_`).
- Production 1172 -> 1173: **+1 measured, +2 booked** (design S7a +2 booked, +1 m).
- rw18_regress.rs 72 -> 75 (the three golden closures; design Δt +3); tb17 0. Tests 654 -> 657. TOTAL 1826 -> 1830
  (SAFETY 1883 -> 1887).

## Records
- DEVIATIONS.md (appended): `CORRECTION torrent.557` (start_by_id, set_location by id, head inline), `CORRECTION
  torrent.591` (freeTorrent raw), `DEV peer_msgs.479` and `DEV peer_mgr.685` (16-C3, new tags in the code). Existing
  comments that named the changed callers updated (stop_mut row comment, verify_mut comment).
- No DECISIONS line (COORD).

## Changed lines of existing tests (D-697)
- tests/tb17_regress.rs:149-155 (one statement, rustfmt-wrapped): `(*tor).set_location_in_session_thread(&newdir,
  true, None);` -> `tr_torrent::set_location_in_session_thread((*tor).session, (*tor).id(), &newdir, true, None);`:
  the fn is by id now (design sec. 6 "tb17:149, Δ0"); same torrent, same arguments, same thread; inside the existing
  unsafe closure.
- torrent.rs:8333-8334 (`#[cfg(test)]` bug01 test `SessionTest_bug01_swarm_alive_during_doomed_emit`): the SAFETY
  comment and `start_stop_helpers::freeTorrent(unsafe { Box::from_raw(tor) });` -> `unsafe {
  start_stop_helpers::freeTorrent(tor) };`: freeTorrent takes the raw pointer (F18); same torrent, freed once.
- rw18_regress.rs: additions only (after its last line); no test removed.
