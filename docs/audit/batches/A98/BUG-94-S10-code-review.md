# BUG-94 S10 code review and BUG-91/S8c merge check (A98, reviewer 98-27 opus; reading only, no cargo, no docker)

Reviewed at d80c823a (worktree A98-S8r, detached). A: `git diff eb82a3f9 d80c823a` (327f2b7b tests, 5e37df57 code,
d80c823a note), `BUG-94-S10-design.md`, `-design-review.md`, `-note.md`, `ci-logs/A98-S10-*`. B: torrent.rs:2894-2933
`drain_pending_signals_` as rebased in 8f108a24 (S8c, from 45005da7) on top of bc4c3110 (BUG-91), and
`tests/bug91_regress.rs`. Upstream: `upstream/libtransmission/webseed.cc`, `peer-mgr.cc` (4.1.4).

## Verdicts
- **A (S10 / BUG-94): ACCEPT WITH CHANGES.** Form Q1h is sound (production Δp 0). Findings A1-A6: High 0, Medium 0,
  Low 3 (A1-A3), Info 3 (A4-A6). Must fix: A1 (a false record line). A2 and A3 are text, may ride with A1.
- **A, R3:** the coder's argument holds. R3 is not fixable in S10 by a shared-receiver read with 0 new unsafe; it goes
  to A91 RS-04 per D-10404.
- **B (merge in `drain_pending_signals_`): ACCEPT.** Correct and sound; no change. Findings B1-B2: Info only.

## A. S10 (BUG-94)

### Checked, no change asked
| # | point | checked against | result |
|---|---|---|---|
| 1 | Captures and `Send` | webseed.rs:676-677: the closure captures `core2: Arc<Core>` and `n_bytes: usize`; the `tr_peer_event` (raw pointers, not `Send`) is built inside it. `Core` (webseed.rs:235-247) is auto `Send + Sync`: `AtomicPtr`, `Mutex<Shared>`, `Mutex<Option<SendBandwidth>>` (existing `unsafe impl Send`, :224), `fn` pointer, `usize`s, `Arc<RecursiveMutex>`. No new `unsafe impl`; the bound `FnOnce() + Send + 'static` on the helper (:282) is compiler-checked. The Block closure (:304) owns `Arc<Core>`, a block index and a `Vec<u8>` | sound |
| 2 | Webseed/torrent lifetime when the item runs | the item touches only `Core`: `publish` (:273-278) loads `peer`, which `Drop` (:624-626) nulls under the session lock, so after the drop it calls nothing; `GotData` touches `Core.shared` only. While `peer` is non-null the webseed is live, so its swarm and torrent are (the swarm owns it), and the handler (peer_mgr.rs on_client_got_piece_data) runs on the session thread under the swarm lock, as upstream's peer-mgr.cc:869. `got_data`'s `TR_ASSERT(n_tasks_ > 0)` (:87) holds: this task's `task_finished` is in its done item, which is queued after (point 5), and `Drop`/`stop` never lower `n_tasks_` | sound |
| 3 | The one `unsafe` call (:289), who calls it | production `Core` is built only in `tr_webseed_impl::new` (:390-400) with `session = tor.session`, dereferenced at :389, so non-null. On the curl thread the helper is reached only from `on_data_received` after `task_live` under the session lock; `Drop` clears `live` (`stop`, :460) under the same lock, so a call implies a live webseed, hence a live session whose teardown has not dropped `peer_mgr_`. On the session thread it is reached from `Step::Block`, whose steps come from `with_peer` (live webseed). `tr_session::run_in_session_thread` (session.rs:1958-1961) uses only the `session_thread_` field through a place | sound (text: A2) |
| 4 | Shutdown with queued items | `web_` (session.rs:3695) drops, joining the curl thread, before `session_thread_` (:3746); `peer_mgr_` (:3693) drops before both, so by then every webseed is gone and an item that still runs on the session thread (the loop runs until `tr_session_thread_impl::drop`'s loopexit) publishes nothing. Items left after the join are dropped unrun (session_thread.rs:533-539); dropping one drops an `Arc<Core>` only | sound |
| 5 | Order vs upstream | upstream `got_piece_data` (webseed.cc:250-257): bandwidth, publish GotPieceData, `got_data`, all under the lock on the curl thread. S10: bandwidth under the lock on the curl thread (:667-670), then one item `[Publish(GotPieceData(n)), GotData]` in that order. The done function is queued by the web mediator from the same curl thread after the task's last write callback, into the same `work_queue_`; `on_work_available` (session_thread.rs:701-708) swaps the queue out and runs it in order, so every piece-data item of a task runs before its done item, hence before its `Step::Block`, `Step::CacheWrite` (S8a, inside the Block closure's `on_block` steps) and `GotBlock`. Session-thread readers see the counters at item boundaries only (a subset of upstream's interleavings); the timing and the "freed webseed: not counted" cases are in DEV webseed.015 | kept |
| 6 | Lock order | curl thread: session lock, then `work_queue_` (statement-scoped, :586 area) and libevent's base lock in `event_active`. Session thread: `on_work_available` releases the queue mutex before running items (:701); libevent runs callbacks without the base lock. No cycle | sound |
| 7 | `#[cfg(test)]` inline branch (:284-287) | not compiled in production; production has no `session == 0` (point 3). In a test build every `Core` from `new` has a real session; only `rw10_slab_tests::test_core` (:856-868) has 0, and those tests never produce a `Block` step. Precedents for statement-level test branches in production functions exist (announcer.rs:844, :933). Without it the two existing unit tests would dereference a null session; with it no existing test line changes | acceptable |
| 8 | Tests | R94a (bug72_regress.rs:113-161): records only `ClientGotPieceData` (idle-timer events cannot disturb it), the probe runs on a spawned thread as the curl thread, the snapshot closure is FIFO behind the probe's item; fails on base with the probe's thread id (tests-base.log), kills M94a/b/c. G94b: order anchor at the running sum 32768 (independent of later tasks), kills M94c. G94c: reads d0 before `ws_start`, waits for done; done implies all piece-data items ran (point 5), so the counters are final; kills M94b/M94e. Test unsafe +3 with true SAFETY texts (`SendBox94` moved only while untouched, dropped on the session thread) | adequate |
| 9 | SAFETY / doc texts | helper SAFETY true (A2 adds one clause); `RootCell::get`/`get_mut` and `tr_peer_callback_webseed`/`Shared`/`Drop` texts drop the curl-thread publish correctly; anchors `[deviation: webseed.015]` and `[upstream-bug: UB-peer_mgr-001]` on the hand-off, UB-webseed-001 kept | true |
| 10 | Row texts | DEV webseed.015, CORRECTION webseed.010/.013, UB-peer_mgr-001 (status "fixed in port", second race named), UPSTREAM_BUGS BUG-72 note: match the code and design-review F7. Upstream cites checked: webseed.cc:250-257 and :408-417, peer-mgr.cc:869 (lock) and the on_client_got_piece_data writes | accurate |

### Findings

**A1 (Low, must-fix, record). The note's M94f row is wrong: M94f is killed by an existing test.**
The mutation run filtered to the three new tests ("2019 filtered out", A98-S10-mutations.log). But
`rw10_slab_tests::data_received_races_with_task_insert_and_remove_on_the_session_thread` (webseed.rs:906-908) calls
`on_data_received(&core, stable, 1)` and asserts `paused_until_ == 0`. Through the inline branch it runs the very
closure M94f edits (:677), so dropping `Step::GotData` fails it. The queued path runs the same closure, and R94a covers
the hand-off itself, so no new test for `got_data` on the session path is needed.
Change:
- Rerun M94f with the filter `webseed::rw10_slab_tests` added (container), append to `ci-logs/A98-S10-mutations.log`.
- Note line 81, M94f row, result: "**killed** by `rw10_slab_tests::data_received_races_with_task_insert_and_remove_on_the_session_thread`
  (asserts the limiter reset through the inline branch, which runs the same closure as the queued path)".
- Note line 127: "the `#[cfg(test)]` inline branch is the only test-only path **this change adds** to production code"
  (announcer.rs and session.rs already have others).

**A2 (Low, text). Helper SAFETY (webseed.rs:288): name the inline-mediator case and the webseed-live fact.**
`run_steps` runs on the curl thread with an inline test mediator (P10; `with_peer`'s SAFETY says so); the curl-thread
clause then covers it, but the text says "`run_steps` runs on the session thread" without the exception. Also
"the session is live" is stronger than needed during teardown; what every call has is a live webseed.
Change: after "`run_steps` runs on the session thread (from a done function, a queued closure or the idle timer, ...)"
insert "(an inline test mediator, P10, would run it on the curl thread: the next clause)", and after the
`on_data_received` clause insert "; every call is made while the webseed is live (`on_data_received` after `task_live`
under the session lock, which `Drop` clears under the same lock; `Step::Block` from steps `with_peer` returned), so
before the session's teardown drops `peer_mgr_`".

**A3 (Low, cosmetic). Broken comment line in `on_data_received`'s doc (webseed.rs:651-652).**
"`... (BUG-94). Lock`" / "`/// order: ...`": join "Lock order:" onto one line and reflow the paragraph.

**A4 (Info). R1 grows in frequency.** Every curl write callback now reaches `(*session).session_thread_.as_deref_mut().unwrap()`
(session.rs:1961, `&mut dyn tr_session_thread` formed on the curl thread while the session thread forms its own). Same
shape as the done hand-off (session.603); recorded under RW-31f. No change in S10.

**A5 (Info). M94g is equivalent** (disjoint state on one thread; the callback never reads the limiter): agree.

**A6 (Info). Cost.** One boxed item and one `event_active` per write callback (documented in the doc and DEV row). A soak
note, not a gate.

### R3 (WebMediator::clamp `&mut tr_torrent` on the curl thread): verdict

The coder's argument holds; R3 goes to A91 RS-04.
- `WebMediator::clamp` (session.rs:4405-4415) calls `(*tor).bandwidth()`, `bandwidth(&mut self)` (torrent.rs:514): a
  whole-torrent Unique retag on the curl thread. That is the bug.
- The two 0-unsafe shared-receiver reads are `bandwidth__2()` (torrent.rs:523, `&tr_torrent`) and the place
  `(*tor).bandwidth_` (field :3064, `&tr_bandwidth`). Both read bytes that the session thread covers concurrently with
  `&mut`: whole-torrent `&mut` (save_resume_file, RPC setters) and `tor.bandwidth()` for `set_limited` /
  `set_desired_speed` / `honor_parent_limits`.
- Under Stacked Borrows a read through the curl thread's raw-derived tag pops the session thread's Unique items above it.
  That is UB when the item is protected (a `&mut self` argument mid-call), and the session thread's next use is UB
  otherwise. A session-thread `&mut` retag (a write in SB) likewise invalidates the curl thread's `&` mid-`clamp`.
- The coder's Tree Borrows remark is right in substance. The field's handle bytes are not written after construction, so
  a foreign read leaves the session thread's protected Reserved/Active tags non-Disabled. But D-10404 asks for a sound
  fix, and the project's Miri runs use SB, so a one-model fix is not it.
- No deterministic test can exercise it either: Miri cannot drive the curl/libevent path, so D-10404's "and a test" part
  also fails.
- Real fixes need new state or API outside S10's files: an `Arc` of the torrent's node handed to the mediator, or
  `&self` setters on `tr_bandwidth` (its state is already mutex-protected) plus the place read.
- Agree: open under A91 RS-04, with the note's fix ideas. R1 stays with RW-31f.

## B. Merge in `drain_pending_signals_` (torrent.rs:2894-2933)

Resolved form (8f108a24 = 45005da7 rebased onto bc4c3110):
`let registered = reresolve && !session.is_null() && unsafe { let _lock = tr_session::unique_lock(session); (*session).torrents_.get(id) } == tor;`

| # | point | result |
|---|---|---|
| 1 | Parse | `==` binds tighter than `&&`, and the block is in operand position, so it is `reresolve && !is_null && (block == tor)`. Short-circuit: with `reresolve == false` (S8c's `emit_pending_signals_own`, torrent.rs:2889-2891) neither the lock nor the table is touched, as S8c intends; with a null session no dereference | correct |
| 2 | Lock scope | `_lock` is a block local; it drops at the block's end, after `get` has returned a `*mut tr_torrent` (Copy). No borrow of the session or the table escapes (any `&tr_torrents` autoref temporary is dead after `get`). The guard owns an `Arc` clone taken through `addr_of!` (session.rs:2021-2024), so it borrows nothing. The lock is never held across an emit (:2909-2921) | correct |
| 3 | Self-deadlock | `session_mutex_` is a `RecursiveMutex` (`RecursiveRawGuard`), so a caller that already holds the session lock on this thread (session-thread paths under the swarm lock) re-enters. The guard is the only lock taken in the statement, so it adds no ordering edge | none |
| 4 | S8c own-pointer drain | `registered == false` ⇒ the loop's re-resolve block (:2922-2931) never runs; `tor` stays the caller's pointer; pops and emits go through it. Identical to 45005da7's logic | intact |
| 5 | In-loop re-read (:2924-2927) | unchanged from bc4c3110 (locked, statement-scoped, null ⇒ return) | correct |
| 6 | Tests | `bug91_emit_pending_signals_reads_table_under_session_lock` (bug91_regress.rs:69-90) calls `emit_pending_signals` (reresolve true) with the lock held elsewhere: it still waits for the lock, so the first read's lock is covered as before. The other two BUG-91 tests cover `registration`/`registered_torrent_gone` (unaffected by the merge). S8c's G27d (cache_session_thread_test.rs:444) covers the own-pointer init drain | covered |

**B1 (Info).** The `reresolve &&` term is not observable by a functional test (with it removed, the own drain would
re-resolve to the same pointer); it is an aliasing property of S8c (D2), as recorded there. No change.

**B2 (Info).** No test observes the lock of the in-loop re-read: any lock-blocking test blocks at the first read already.
This was so on bc4c3110 too. No change.

## Summary for the COORD
- A: ACCEPT WITH CHANGES; must fix A1 (note row M94f -> killed by the existing `data_received_races...` test, rerun
  logged; note line 127 wording); A2, A3 text. R3: not fixable in S10 as ruled (SB UB for both shared forms, no test
  possible) -> A91 RS-04; R1 -> RW-31f.
- B: ACCEPT, no change.
