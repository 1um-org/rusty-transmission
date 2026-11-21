# RW-19b S7a code review (95-RS7a): commits 5f59e8c8 (S6 review fix) and 2dceb5d6 (S7a)

Reviewer 95-RS7a (read-only, no builds). Inputs: `git show 5f59e8c8 2dceb5d6`; `RW-19b-code-review-S6.md` (F1/F2);
design `RW-19b-S7-design.md` r3 (sec. 0, 1, 2 rows 1/4/5/14/15, sec. 2.1, sec. 4 row S7a and F9, sec. 5 G24a/G24k/G24h,
MF18, M5, sec. 6); note `RW-19b-S7a-note.md`; DECISIONS D-685, D-19045, D-19050; upstream `torrent.h`/`torrent.cc`;
logs `ci-logs/A95-S6F-*.log`, `ci-logs/A95-S7a-{before,after,checks,mutations}.log`, base full ASan
`ci-logs/asan-C90g-full.log` (commit c4fc9827).

## Verdict: ACCEPT. No blocking finding; three non-blocking notes (N1-N3).

## 1. S6 review fix (5f59e8c8)
- F1: `tr_torrent::set_metainfo` is back under upstream's name (torrent.h:194, torrent.cc:1052) at its place before
  `set_metainfo_raw`, as `pub unsafe fn set_metainfo(this: *mut tr_torrent, tm) -> bool` with `# Safety` (live,
  registered, unreferenced, session thread) and one block forwarding to `set_metainfo_raw`, exactly the text the review
  asked for; both callers (torrent_magnet.rs:639, torrent.rs:3407) call it; the comments at torrent.rs:3390/5138/5157
  and torrent_magnet.rs:402/420/423/524/602/622 name it. No safe `&mut self` entry that may free remains.
- F2: `CORRECTION torrent.590 | RW-19b S6 (items 15/15b) ..` appended after the S5 line (DEVIATIONS.md:2309); the note
  names it (S6 note :114-117).
- Count (`A95-S6F-count-unsafe.log`): torrent.rs 178 (SAFETY 173), TOTAL 1826/1883: production 1170 -> 1172, tests
  654, as the review computed. Tests `A95-S6F-tests.log` 130 passed, 0 failed.

## 2. Soundness of the S7a fns (accepted)
- **start_by_id** (torrent.rs:4244, `pub(crate) fn`, one block): `tr_session::unique_lock(session)` is the mutex
  `session_lock` took (both clone `session_mutex_`, torrent.rs:475, session.rs:2020); the lookup runs under it; every
  `(*tor)` / `&*tor` / `&mut *tor` (`set_local_error_if_files_disappeared`, :3456, no re-entry) ends with its statement;
  no reference is live at `run_for_torrent` (:4339), which may free the torrent inline (K1). `pub(crate)` for a safe fn
  over a caller's `*mut tr_session` follows the stop_by_id / verify_by_id / set_location_by_id precedent (design (b), C10).
- Callers: init_start_decision_ :5105 and on_verify_done :6496 are raw-pointer frames, statement-scoped reads before
  the call: sound. tr_torrentStart :6097, tr_torrentStartNow :6111 (`&mut` entries) and on_metainfo_completed :4839
  (`&mut self`): see N1.
- **set_location_in_session_thread** (:5284, `pub(crate) fn`, one body block): asserted session thread, lookup, null ->
  `return` before any store (the base had no store before the receiver either); body on statement-scoped reborrows;
  `tr_torrentStop(tor)` (:5340) and `tr_torrentVerify(tor)` (:5367) are the raw entries with the same steps as
  `stop_mut` / `verify_mut` (`tr_isTorrent_ptr`, lock + `start_when_stable_` + `set_dirty` + `stop_by_id`; `tr_isTorrent`
  + `verify_by_id`); `(*tor).set_download_dir(path, false)` (:5353) is a call-scoped `&mut` whose body does not re-enter
  with `is_new_torrent == false` (torrent.rs:7480-7500: only `set_local_error_if_files_disappeared`), K4. The closure
  (:5445-5447) ignores the resolved pointer and passes `SessionPtr` + id; `run_for_torrent_with` resolved the same id on
  the same thread with no code between (and filtered `is_deleting_`), so the lookup cannot fail there.
- **recheck head inline** (:6660-6751): the `'head` block holds RW-27's head statements on `(*this)`; the status closure
  borrows one `&*this` that ends with `status`; `tr_torrentVerify(this); break 'head None;` and `set_location_by_id(..,
  (*this).download_dir().sv(), ..)` (the interned string is a by-value temporary, not a borrow of the torrent) run with
  no reference live. The lock is dropped on `break 'head None` / fall-through `None` as it was on the helper's return,
  and is carried out on `Some((was_running, lock))` as before. `recheck_completeness_head_` was an RW-27 helper, not an
  upstream function: inlining it is D-19050 "inlines for private helpers".
- **freeTorrent** (:4180, F18): `pub unsafe fn(tor: *mut)` with `# Safety`; `(id, lock)` read in one block (base order:
  id, then lock); the Box is rebuilt only for the final drop (:4231). Caller tr_torrentFreeInSessionThread :4708 holds no
  live reference (`tor_ref` locals end in their `if` blocks); bug01 test :8334 see N2.
- **16-C3**: peer_mgr.rs:4299 passes `&*(*swarm).tor`; create / create_for_swarm / create_with_sink /
  tr_peerMsgsImpl::new take `&tr_torrent`; `tor_` is the table pointer (root provenance), so later writes through
  `tor_` are not writes under a shared borrow. Precondition re-checked: during the build only reads reach the torrent
  (`tr_peerMsgs::new`, `send_ltep_handshake` :2938, `protocol_send_bitfield` :2528, `update_desired_request_count`
  :1649, `update_active` :1513 -> `calculate_active` all via `tor_ref()`); writes go to the peer, its io, the swarm
  (separate allocation) and the session. All three create sites run on the session thread with a registered torrent
  (peer_mgr.rs:4299; peer_msgs_test.rs:65/:291 inside `run_for_torrent`; difftest session_modes.rs:440 inside
  `on_session`, `tor` not used after the create), so the lookup is the same object and not an off-thread table read.

## 3. Order of effects and function structure (accepted)
- Step by step against the base: start (lock, switch/queue, files-disappeared, seed ratio, `is_running_`, `set_dirty`,
  `run_for_torrent`, unlock), set_location_in_session_thread (assert, MOVING store, close files, verify_remove, move,
  error + stop, set_download_dir, dir fields, BUG-64 re-verify, final store), recheck head, freeTorrent and the 16-C3
  chain run the same statements in the same order; only receivers and the two lookups are new. In
  tr_peerMsgsImpl::new the `base` constructor now runs before the field initializers (it ran in the middle of the
  struct literal); the fields it moved ahead of are pure constructors (`false`, `0`, `VecDeque::new`, `None`,
  `tr_incoming::new`), and base-first is upstream's C++ construction order: no observable change.
- By-id lookups: `start_by_id` runs only with a registered torrent (design (a): Start/StartNow pass a user pointer that
  passed `tr_isTorrent`; on_metainfo_completed and init_start_decision_ run after addTorrent; on_verify_done looked it up
  by id); a torrent leaves the table only in freeTorrent under the lock. The set_location lookup is covered above.
  Neither `return` can fire on a traced path; both are early exits before any effect (the base would have used the
  torrent), not a changed path.
- Name: `start` is upstream's `tr_torrent::start` (torrent.h:812, torrent.cc). The rename to `start_by_id` is acceptable:
  the function is kept (not dropped or split) with the same body and the `//| void tr_torrent::start(..)` line above it;
  the `_by_id` name follows the established by-id renames of upstream members (`set_location` -> `set_location_by_id`,
  tr_torrentStop's step `stop_by_id`, `verify_by_id`); it is the form the accepted r3 design names (row 1, sec. 2.1)
  under D-19050, and `CORRECTION torrent.557` records it. Unlike S6 F1 (a dropped upstream function), nothing to restore.
- `set_location_in_session_thread` keeps upstream's name; `recheck_completeness_queued` keeps RW-27's.

## 4. Unsafe counts and SAFETY texts (accepted)
- My own count from the diff (count-unsafe.sh keywords): torrent.rs freeTorrent +1 (`unsafe fn`; lock block -> id+lock
  block 0), start_by_id +1 (its closure block unchanged), set_location -1 (+1 body block, -1 verify_remove block, -1
  closure block), head inline 0 (head call block -> `'head` block), Remove step and bug01 call 0: **178 -> 179**.
  peer_msgs.rs, peer_mgr.rs 0. rw18_regress.rs 72 -> 75. Matches `A95-S7a-checks.log` (TOTAL 1826 -> 1830, SAFETY
  1883 -> 1887): production **1172 -> 1173** (+1 measured, +2 booked, design S7a row), tests **654 -> 657** (D-685: no
  unsafe moved into a macro or helper). Every new `unsafe` has a SAFETY line; `freeTorrent` has a `# Safety` contract.
- SAFETY texts match the code (statement-scoped reborrows; none live at run_for_torrent / tr_torrentStop /
  tr_torrentVerify / set_location_by_id). Wording only: set_location's "none is live at .. set_download_dir's return"
  means its call-scoped `&mut` ends with the call.

## 5. Goldens, mutations, tb17 leak
- G24a (rw18_regress.rs:2238): `date_started_` 0 before, set on return of `tr_torrentStart` (set only in
  start_in_session_thread): pins inline start; M24a (base) / M24b (S7a) `run_for_torrent` -> queue: (true, false),
  killed at the probe assert (:2250). Design row matches.
- G24k (:2273): complete stopped torrent, `completeness_ = TR_LEECH`, counting+removing callback, `tr_torrentStart`,
  then only `torrents_.get(id)`: (1, gone). M24k (gone-return removed) killed by ASan heap-use-after-free in
  emit_pending_signals <- start_in_session_thread <- start_by_id closure (mutations.log :445-461): the right reason.
- G24h (:2317): leech torrent started, complete-verify on, file a unwanted -> partial seed, was running -> verify, head
  stops: (running, verify queued, 0 hits). M24h base (after the void first attempt, recorded) and at S7a: (true, true, 1)
  at :2342: the callback runs once the break is gone. Right reason.
- MF18 (remove_swarm above the doomed_ emit) killed by bug01 `frees_in_emit` 1 at torrent.rs:8312 (base and S7a); M5
  (set_location closure queued) killed by G5 state 0 vs 1 (:975). 10/10 killed for the effect each reorders.
- Tests: before/after 583 passed, 3 ignored, sorted name lists identical (586 each).
- **tb17 leak: not new, an artefact of the targeted run's raw rc.** In the base full gate `asan-C90g-full.log`
  (c4fc9827, rc file 0) the group `tests::tb17_regress` is `rc=1 LEAK-EXIT+LEAK(harness) 7 passed`, the harness class
  that `scripts/asan.sh` accepts (asan.sh:24, :43-46); the coder's tb17-alone run shows the same 7 passed with all 12
  records in `shim::gtest::begin` (gtest.rs:640-642), i.e. the harness class. The goldens alone are clean (rc 0), so
  rw18_regress gains no leak (base `LEAK(harness-test:14)` unchanged by them). The full ASan gate will classify tb17 as
  before; it will not fail on it.

## 6. Changed existing test lines and records (accepted)
- tb17_regress.rs:149-155 (one statement, rustfmt-wrapped; fn is by id, same torrent/arguments/thread, inside the
  existing closure block) and torrent.rs:8333-8334 (bug01: SAFETY text and `unsafe { freeTorrent(tor) }` for
  `freeTorrent(unsafe { Box::from_raw(tor) })`) are the only changed test lines; both listed with reasons (note
  :120-128). rw18_regress.rs: appended only. No test removed.
- DEVIATIONS: `CORRECTION torrent.557` (start_by_id, set_location by id, head inline) and `CORRECTION torrent.591`
  (freeTorrent raw) match the `[deviation: torrent.557]` tags at :4243, :4838, :5104, :5283, :6096, :6110, :6495,
  :6657 (RW-27 tag, S7a text :6658) and `[deviation: torrent.591]` at :4175; `DEV peer_msgs.479` (peer_msgs.rs 1108, 5070) and `DEV peer_mgr.685`
  (peer_mgr.rs 4102) are new ids (last were 478, 684) with tags at exactly those lines; category p6-fix fits. The
  stop_mut / verify_mut comments were updated to the new callers.

## Notes (non-blocking)
- **N1 (F9 rest, accepted by design sec. 4 until S7b/S7d).** tr_torrentStart / tr_torrentStartNow (torrent.rs:6089,
  :6103, `tor: &mut tr_torrent`) and on_metainfo_completed (:4839, `&mut self`) now call `start_by_id`, which writes the
  torrent through the table pointer while the caller's protected `&mut` is live; with the base `self.start()` those
  writes were a child reborrow. So S7a adds a formal aliasing violation on these three paths (besides the existing
  protector-across-free), not only keeps one. The goldens carry it in their call lines (rw18_regress.rs:2247, :2289,
  :2325, and :2333 for SetFileDLs, S7e). Acceptable only because S7b and S7d land in this wave before the batch gate;
  the batch must not land with S7a alone.
- **N2.** freeTorrent's `# Safety` (torrent.rs:4176-4177) says "the pointer the session table holds" and "Session
  thread"; the bug01 test (:8334) passes its own `Box::into_raw` pointer from the test thread after draining the session
  thread, as the base did. The essential conditions (Box-allocated, live, unreferenced, freed once, no concurrent
  session-thread use) hold; a wording tweak ("e.g. the pointer the session table holds") would make the test a clean
  fit. Optional.
- **N3 (S7b input).** on_metainfo_completed returns `false` after `start_by_id` (:4839-4849), and init_start_decision_
  reads `(*this).is_done()` after it (:5117); if a start ever freed the torrent there, both callers would go on with a
  freed pointer. Pre-existing (base `start`), not reached on a traced path (init sets `completeness_` from status
  first, upstream torrent.cc:957, and on_metainfo_completed ran the recheck just before), and upstream has the same
  shape; S7b's raw `on_metainfo_completed` is the place to state that trace or add the gone check.
