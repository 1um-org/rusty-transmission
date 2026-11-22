# BUG-94 S10 design review (A98, reviewer 98-13 opus; reading only, no cargo, no docker)

Reviewed: `docs/audit/batches/A98/BUG-94-S10-design.md` (4443e8c1). Code: 91609e5c, `crates/libtransmission/src/`.
Upstream: `upstream/libtransmission/` 4.1.4. Also read: `RW-19b-S9-design.md`, `RW-19b-S9-design-review.md` (F2, F3, F5),
`RW-19b-S8-design-review.md` F2 (A98-D8 worktree), `tests/bug72_regress.rs`, `tests/rw10_webseed_golden.rs`, web.rs,
session_thread.rs.

## Verdict: ACCEPT WITH CHANGES

Form Q1 is sound, keeps the observable order of effects on the session thread, books +1 production unsafe (well inside
the OWNER's +6), and keeps upstream's function structure. Findings: 9. High 0. Medium 4 (F1-F4). Low 5 (F5-F9).
Must fix before the OWNER packet: F1, F2, F3, F4. None of them changes the Q1 hunk's logic. F2 can lower the count to 0.

## Claims verified (no change asked)

| # | claim | checked against | result |
|---|---|---|---|
| 1 | Curl thread runs the GotPieceData arm under the session lock only, writing `bytes_downloaded_`, `date_active_`/`date_changed_`/`is_dirty_` (whole-torrent `&mut`) and the session stats (whole-session `&mut`) | webseed.rs:598-614, :262-267; peer_mgr.rs:3032, :3040, :3189-3193; torrent.rs:1489-1497; session.rs:2663 | correct |
| 2 | Session-thread readers/writers hold no session lock | save and queue timer closures session.rs:8448, :8450 (no lock); `on_save_timer` :5220-5248 -> `save_resume_file(&mut self)` torrent.rs:6590-6604; `count_queue_free_slots` :5071 -> `idle_seconds` torrent.rs:1796; `on_idle` webseed.rs:302-319 -> peer_mgr.rs:4079-4084 | correct: T9a (aliasing), T9b and T9c (data races), T9d (SB) hold |
| 3 | Upstream has the same race; new row UB-peer_mgr-001 | webseed.cc:408-417 (`unique_lock` :415, `got_piece_data` :416), :250-257; peer-mgr.cc:865-880 (`s->unique_lock()` :869), :922-927; session.cc:738-751 (no lock), :691 | correct. The id is unused in UPSTREAM_BUGS.md (only `UB-peer_mgr_wishlist-001` exists) |
| 4 | The hand-off is FIFO-ordered ahead of the task's done function | both pushes come from the one curl thread (web.rs:736): data callback web.rs:345-346, done `complete` web.rs:559-561 -> `WebMediator::run` session.rs:4433-4444 -> `run_in_session_thread` -> `run` session_thread.rs (not on the session thread -> `queue`, one `work_queue_`) | correct |
| 5 | The closure is `Send` with no new `unsafe impl` | it captures `Arc<Core>` and a `usize`; `Arc<Core>` already crosses threads inside `Box<dyn FnMut(usize) + Send>` (web.rs:115) and the `Step::Block` closure (webseed.rs:279-290); the event is built inside the closure | correct |
| 6 | Webseed dropped or torrent removed before the item runs | `Drop` clears `Core.peer` (webseed.rs:575) under the session lock; `publish` (:262-267) then calls nothing; `got_data` touches only `Core.shared`, whose `n_tasks_` `stop()` never lowers, so `TR_ASSERT` (:81) holds. A live webseed implies a live swarm and torrent (swarm owns it; with S9 through the `RootCell` Box) | correct |
| 7 | Shutdown with queued items | the curl thread is joined when `web_` drops (session.rs:3694), before `session_thread_` (:3745; reverse-C++ order note at :3680); `tr_session_thread_impl::drop` drops unrun items after the join (session_thread.rs:535-539); dropping an item drops an `Arc<Core>` whose bandwidth node `Drop` already took | correct |
| 8 | S8a (`Step::CacheWrite`) and S9 (W2) unaffected | the item is a top-level queue item; `Step::Block` runs inline on the session thread (`run` is inline there), so no `on_block` borrow, `CacheWrite` step or `RootCell::get`/`get_mut` borrow is live when it runs; P8 unaffected | correct |
| 9 | Order of effects kept | upstream: bandwidth, counters, `got_data` on the curl thread under the lock, then the done queued; S10: bandwidth on the curl thread, then one item (publish, `got_data`), then the done item. The counters are still written under the session lock (peer_mgr.rs:3032), so client-API readers that take the lock stay ordered. Session-thread readers now see the counters at item boundaries only: a subset of upstream's interleavings | correct (timing note F7) |
| 10 | P10 | `tr_web__Mediator::run` default is inline (web.rs:172-174); with it the done (task_finished) runs on the curl thread before the queued `got_data`. Only web_test.rs uses `on_data_received` with a test mediator, and no webseed test does | correct |
| 11 | bug72 still passes unchanged | after S10 the probe queues; `slow_publish` runs on the session thread, sends ENTERED, sleeps; the test's drop closure queues behind it, so `DROPPED_DURING_PUBLISH` stays false | correct; R94a is the right replacement regression |
| 12 | Mutation kills M94a-e | M94a: wrong thread id in R94a. M94b/M94d: no event / (0, 0, false). M94c: `Step::Block` runs inline on the session thread (session_thread.rs `run`), so a `Publish` pushed after the Block steps comes after GotBlock and G94b's order assert fails. M94c' likewise on the base. M94e: `set_date_active` has no other caller on the download path (peer_mgr.rs:2481 is the upload arm), so (0, 0, false) | killed |

## Findings

**F1 (Medium, must-fix, text and record). Sec. 0 and sec. 4.2 overclaim: the curl thread still forms a whole-torrent
`&mut` after S10.**
Sec. 0 says "After S10 the curl thread forms no reference to and makes no access to the swarm, the torrent, the session's
counters or the webseed object". Sec. 4.2 says "T9a-T9d lose their curl-thread side". Both are true for the data
callback only.

On every write callback, before the data callback runs, web.rs:337 calls `mediator.clamp(tag, bytes_used)`. The webseed
always sets `speed_limit_tag` (webseed.rs:482). That reaches `WebMediator::clamp` session.rs:4404-4413, which:
- reads `torrents_` through the session pointer;
- calls `(*tor).bandwidth()`. `tr_torrents::get` returns `*mut tr_torrent` (torrents.rs:64), so this resolves to
  `bandwidth(&mut self)` (torrent.rs:514): a whole-torrent Unique retag formed on the curl thread.

The session thread can hold a protected whole-torrent `&mut` or `&` at the same moment (`save_resume_file`,
torrent.rs:6590; `idle_seconds`). That is a T9a/T9d-shaped aliasing violation under SB. There is no data race: only the
`bandwidth_` node is read. Upstream has no equivalent UB (it uses the const overload, and C++ has no aliasing model). The
path is not S10's.

Changes:
- Sec. 0, third bullet, and the first bullet of sec. 4.2: "the curl thread's **data callback** forms no reference ...".
- Add residual **R3** to sec. 8: "`WebMediator::clamp` (web.rs:337 -> session.rs:4404-4413) forms a whole-torrent
  `&mut` (`bandwidth(&mut self)`, torrent.rs:514) on the curl thread for every webseed write callback (SB; pre-existing,
  not S10). Fix idea: `bandwidth__2()` (the const overload upstream uses, torrent.rs:523) or a place access
  `(*tor).bandwidth_.clamp(..)` (0 unsafe)."
- The COORD opens R3 next to R1.

**F2 (Medium, must-fix, costing). A Δp 0 form is not costed (D-19050 R1: lowest count among the sound forms).**
`run_steps`' `Step::Block` arm (webseed.rs:279-290) already has one `unsafe` block around the same call,
`tr_session::run_in_session_thread(core.session as *mut tr_session, ..)`. A private safe helper,
`fn Core::run_in_session_thread(&self, f: impl FnOnce() + Send + 'static)`, would hold that one block. `Step::Block` and
`on_data_received` would both call it, so the webseed.rs count stays at S9's 13 (**Δp 0**).

The invariant the helper needs is "a `Core` is never used after its session is freed". It holds: every `Core` holder
(idle timer, fetch closures, queued items) is dropped or joined before `session_thread_` and the session go (claims 6
and 7 above). UNS-02's `tr_swarm::session_lock` (peer_mgr.rs:2134-2139) sets the precedent for this kind of safe wrapper.
The cost is that it touches `run_steps` :279-290, which sec. 7 lists as S8a's lines.

Change: add a row **Q1h** to sec. 3: "Q1 with one safe `Core` helper shared with `Step::Block`; Δp 0; sound; structure
kept (the call sites keep upstream's `run_in_session_thread` shape); touches :279-290 (S8a)". Then do one of:
- take it, landing after S8a; or
- keep Q1 and say why the +1 is preferred.

Q1 in sec. 9 then names both options for the OWNER.

**F3 (Medium, must-fix, SAFETY text). The prescribed SAFETY comment does not state the call's own precondition.**
The text (sec. 4.1) argues that the session outlives the queued **closure**. The `unsafe` call, however, runs on the
**curl thread** and dereferences `core.session` there, through `(*this).session_thread_.as_deref_mut().unwrap()`
(session.rs:1960). Its precondition is "the session, and its `session_thread_`, are live while the curl thread runs".
That holds because the curl thread is joined when `web_` drops, before `session_thread_` drops and before the session is
freed (field order session.rs:3694 < :3745, note at :3680).

Change: rewrite the SAFETY line in sec. 4.1 to:

"// SAFETY: this runs on the curl thread, which is joined when the session's `web_` drops, before its `session_thread_`
and before the session is freed (field order), so `core.session` and its session thread are live for the call; the
field is used through a place (session.052, as the done hand-off session.603); the closure owns an `Arc<Core>` and a
byte count, runs on the session thread or is dropped unrun after the join, and reaches the webseed only through
`Core::publish`, which finds nothing once `Drop` has cleared the address"

If F2's helper is taken, the helper's SAFETY names both callers' threads.

**F4 (Medium, must-fix, test determinism). R94a can see idle-timer events.**
`bug72_create` builds a real webseed, so its idle timer is armed: 2 s, webseed.rs:371. On the fixture torrent (started,
not done) with `n_tasks_ = 1` (seam :697), the timer can fire `on_idle`. That goes through the wishlist,
`request_spans` and SentRequest published to `b94_record`, plus a refused fetch to `127.0.0.1:1` and its GotRej events.
All of them would be recorded before closure 2 drops the webseed. A slow CI run (over 2 s between closure 1 and
closure 2) then fails `== [(ClientGotPieceData, 1, session_tid)]`.

Change in sec. 5, R94a row:
- `b94_record` records only `ClientGotPieceData`, or the assert filters on it;
- the assert reads "exactly one ClientGotPieceData entry, (1, session_tid)".

M94a and M94b are still killed.

**F5 (Low). Name the surviving mutants.**
- **M94f**: the closure runs only `Step::Publish` and drops `Step::GotData`. No test kills it. The limiter's
  failure/pause reset is not observed by R94a, G94b or G94c, and on the base no test observes `got_data` either. Record
  M94f in the note as surviving, with that reason. Optionally kill it: a `#[cfg(test)]` seam beside `bug72_create` that
  calls `task_failed()` before the probe, and closure 2 snapshots `max_connections() == MaxConnections` (Δt +1).
- **M94g**: `Step::GotData` before `Step::Publish`. This is an equivalent mutant: disjoint state on one thread, and the
  callback never reads the limiter. Record it as equivalent.
- Q2 as a mutant is likewise unobservable by the set. Sec. 3 already rejects it on order grounds only.

**F6 (Low). Lock order and cost text in sec. 4.1.**
The curl thread now holds the session lock across `queue`, which takes the work-queue mutex and then calls
`event_active`. `event_active` takes libevent's base lock when evthread is on (session_thread.rs:568-577).

Add: "and libevent's base lock in `event_active`; libevent runs callbacks with the base lock released, so no session-thread
path holds the base lock and then takes the session lock".

Add one cost line as well: one boxed queue item and one loop wake-up per curl write callback (upstream: none). This is
not a gate; it is a soak note.

**F7 (Low). Records (sec. 6).**
- **DEV webseed.015**: add the timing consequence. "The counters move at the session thread's next queue turn, so they
  can land after a session-thread step that followed the arrival (for example a stop's resume save); the dirty mark set
  then keeps them for the next save."
- **UPSTREAM_BUGS UB-peer_mgr-001**: `translated-as` says "fixed in audit" while `status` says `open`. When the row is
  written at landing, use `status: fixed in port (BUG-94, S10)`, as UB-session_alt_speeds/BUG-86 rows do. Optionally add
  to `what` the second race the section names (`connection_limiter.got_data` on the curl thread against
  `slots_available` in `on_idle`).
- **UPSTREAM_BUGS.md:1088** (the BUG-72 note) says `on_data_received` "calls `publish(this)` from the curl thread".
  Append "(port: no longer, since BUG-94 S10; the publish runs on the session thread)", next to CORRECTION webseed.013.

**F8 (Low). Residual R1 wording and citations.**
- R1 (sec. 8): also name the concurrent `&mut tr_session_thread_impl`. `run(&mut self)`/`queue(&mut self)`
  (session_thread.rs:568, :586) are reached from the curl thread while the session thread makes its own `&mut self` calls
  (`run` from session-thread code). Same fix (cross-thread queue handle).
- Sec. 1: the swarm lock is at peer_mgr.rs:**3032** (not :3033; also in sec. 4.1).
- "Timer callbacks run with no lock" cites timer_ev.rs:480-482, :756-758. Those lines are about the bridge's own mutex.
  Cite the timer closures that take no session lock (session.rs:8448, :8450) alongside them.

**F9 (Low, optional). G94b anchor.**
G94b reuses the throughput setup, so its snapshot contains exactly one task's Pieces: the existing test's
`total == 32768` and `ranges.len() == 1` on the same setup show that. Writing the order assert as "the index at which the
running Piece sum reaches 32768 < the first Block index" makes it independent of a later task. It also keeps the kill of
M94c and M94c'.

## Answers to the designer's questions (reviewer's view)
- Q1: Q1's semantics are confirmed. The count choice between Q1 (+1) and Q1h (Δp 0, touches S8a's lines) goes to the
  OWNER (F2).
- Q2: UB-peer_mgr-001, anchored in webseed.rs: agree. The writes are in peer-mgr.cc:924-926 and the hand-off fix is in
  webseed.rs.
- Q3: agree. R1 (and the new R3, F1) belong to the session rework, not S10.

## For the S10 code review (checklist)
- No `got_data`/`publish` left on the curl thread. `on_data_received` keeps the `task_live` check and the bandwidth
  booking under the session lock.
- `// [deviation: webseed.015]` and `// [upstream-bug: UB-peer_mgr-001]` are on the hand-off line. S9's
  UB-webseed-001 anchor is kept.
- The SAFETY text is as F3 (or the helper's, F2). S9's `with_peer`, `RootCell` and `tr_peer_callback_webseed` texts drop
  the curl-thread GotPieceData clause.
- R94a fails on the base, with the F4 filter. G94b and G94c pass on the base. The mutation log
  `ci-logs/A98-S10-mutations.log` lists M94a-e killed and M94f/M94g with their F5 status.
- bug72, rw10 (6), rw15a and rw19b_s9_* pass unchanged.
