# C84 review: PORT-02c-timer (branch C84-PT, 8e6e6e37 over 88caea24)

Reviewer: separate opus reviewer. Read-only: no builds, no edits on the branch.
Read: RULEBOOK-OPS "Migrations and third-party C", D-695, D-697, D-19021 (answer 2), the note, both adapters, the cases
file (all 1220 lines), timer_ev.rs 460-820, libevent epoll.c / event.c / test/regress.c, and the three logs.

## Verdict: FIX (small, test-only items 1-3, plus note item 4). The cases and the FINDING stand as written.

The bridge fix (section B) is a separate change in timer_ev.rs, which C84-T holds; it is not a condition of this unit.

## A. Checks

1. Intent and assertions. All 19 cases keep the C assertion they cite, with the C lines above each case:
   simpletimeout (200 +-50 ms, once), persistent_timeout (count 6, stop in the callback in place of loopexit),
   persistent_timeout_jump (count 1), event_remove_timeout (ev1_fired 0), event_once (2101), simpleread (called 2,
   test_ok), simplewrite, persistent (roff == woff, bytes equal), combined (8192 / 4096), simpleclose_rw (read seen,
   EV_WRITE, no premature event), edgetriggered level branch (called 2), many_events (1 each and MANY - i + 1),
   del_wait (300 ms, test_ok 1). Each change from the C text is stated in the case comment and none makes a case easier
   to pass. The changes: read events are persistent with a self-delete (FdWatch has no one-shot mode). many_events reads
   a queued datagram where C used EV_WRITE on fresh UDP sockets (the watch API is read-only, and the socket stays ready
   the same way). The C 30 ms sleep in del_wait becomes a wait for the callback to start. simpleclose_rw checks a flag
   for the read side, because the watch callback gets no `what`.
   test_event_closed_fd_epoll is a new assertion, not the C one: C's test is poll-only, skipped on epoll, and expects a
   callback. The name and comment say so; keep it as an added test.
   Required behaviours are all covered: one-shot, repeating, re-arm inside a callback (timer), delete inside a callback
   (timer, other timer, fd watch self-delete), zero-timeout order, readable, writable, and close while armed (timer
   drop, peer close, own fd close).
   Writable events are raw libevent on both builds, so they never go through the bridge. That is correct, because
   peer_io.rs does the same, but it means test_simplewrite pins libevent and not the bridge.
   The in/out list is reasonable. event_active, event_base_once and EV_TIMEOUT are used only in session_thread.rs
   (checked), so "not used through timer_ev/FdWatch" holds.
2. Adapters. The bridge adapter is 16 lines and delegates to FdWatch::new. The LEV adapter's sha1 (acc967f8) matches
   the docs file and is printed in the lev log. The LEV adapter is faithful to 4c4da3c4: tr_udp.rs:422/424 and
   tr_lpd.rs:897 call event_new(base, sock, EV_READ|EV_PERSIST, cb, arg) and event_add(ev, NULL), and the handle's
   drop frees the event.
   Semantics match on both builds:
   - callback gets the fd;
   - persistent and level-triggered (the bridge re-registers after each callback);
   - deleting from inside the callback does not wait (bridge: the thread-id check; libevent: EVBASE_IN_THREAD);
   - deleting from another thread waits (bridge: Condvar; libevent: event.c:2888-2894);
   - the callback box stays alive while it runs (the Arc is cloned before the call on both);
   - EPOLLHUP/ERR reach the read callback on both.
   One difference: a second watch on the same fd is refused on the bridge. It is documented and never used, and the
   adapters do not hide it.
3. Timing and parallel safety.
   - Upper bounds and run_until deadlines are scaled by k; lower bounds are unscaled, as in C. That is fine.
   - Each test has its own base, socketpairs and UDP sockets bound to port 0, so no fds or ports are shared.
   - The bridge registry cannot alias a reused base address: evbase_unique_ptr's drop calls Bridge::release_base
     (utils_ev.rs:182).
   - Count: 24 new unsafe sites, each with a SAFETY comment. Two of those comments are incomplete (items 1 and 2).
   - Logs agree with the note: lev 10 x 19 passed; bridge 10 x 18 passed / 1 failed; ASan 0 reports.
4. FINDING: the cause is confirmed (section B). The case is a fair port: same counts and assertions, and C's own
   comment says it exists to "exercise the resize code on most of the backends", which is exactly the code the bridge
   lacks.
5. 1:1 table: the "no 1:1" reasons are sound. The bridge is our own design over mio, a client of libevent with
   two events, not a port of event.c. The cited event.c lines are right; I checked 1562-1608, 3143-3203, 2880-2894
   and 1725-1733. See item 4 for the lines that should get `//|`.

## FIX items

1. Box aliasing in two test cases (crates/libtransmission/src/tests/port02c_timer_regress.rs).
   - test_persistent, 696-698: `let warg: *mut Writer = &mut *w;` followed by `w.ev = unsafe { event_new(..) }`. The
     write through the Box invalidates `warg` under Stacked and Tree Borrows. multiple_write_cb then writes through
     `warg`, and line 742 reads `w.woff`.
   - test_combined, 849-852: the same pattern with `arg` and `w.ev = ...`.
   Exact change: make the raw pointer the only path for the lifetime of the event.
   - Take it with `Box::into_raw(Box::new(Writer{..}))` (and the same for `Both`).
   - Set `(*warg).ev = event_new(...)` through it.
   - Read `woff` / `ev` through it.
   - Rebuild the box with `Box::from_raw(warg)` after `event_free`.
   - Say so in the SAFETY comments. The site count does not change.
   Not a miscompile today; the SAFETY claims are what is wrong.
2. Panic path frees the base under a running thread.
   - test_del_wait_fd, 1163-1178: if `assert!(in_cb...)` at 1174 fails, unwinding drops `base` while the spawned
     thread is still in event_base_dispatch. The SAFETY comment at 1165 ("joined below, before the base is freed")
     does not hold on that path.
     Change: `let started = in_cb.load(SeqCst);`, then `drop(ev)`, `thread.join()`, and only then
     `assert!(started)` and the timing asserts.
   - test_del_wait_timer, 439-461: the deleter's `while !in2.load(..)` loop has no deadline, and the main thread's
     `assert!(run_until(..))` at 456 can unwind before the join.
     Change: bound the deleter loop with the same `5000 * k()` deadline, keep run_until's result in a bool, join, then
     assert.
   Failure paths only; passing runs are unaffected.
3. test_simpleclose_rw, line 985: the result of run_until is discarded. Keep it in a variable and assert it after the
   three C assertions (or fold it into one assert with the state printed), so a timeout reports as a timeout. This is
   cosmetic and does not change what passes.
4. Note (docs/audit/batches/P02/C84-P02c-timer-note.md), mapping table:
   - The dispatch_ready row should read "no, except the event-array growth: 1:1 with epoll.c:129-130, 508-518 once the
     section B fix lands".
   - Recommended `//|` reference lines in timer_ev.rs (for the unit that holds the file; line numbers at 88caea24):
     - Bridge::fire loop head 644-655 <- event.c:3192-3203 (timeout_process);
     - persistent re-arm 660-668 <- event.c:1598-1608 (event_persist_closure run_at / "missed at least one
       invocation");
     - rearm_timer_event 623-635 <- event.c:3151-3171 (timeout_next; `None` is `*tv_p = NULL`);
     - wait_not_running 598-604 <- event.c:2887-2893;
     - RunGuard::drop 552-556 <- event.c:1727-1732 (current_event = NULL; broadcast current_event_cond);
     - the new growth block and its constants (section B) <- epoll.c:129-130, 508-518. These are true 1:1 lines.
   - The others are reference lines, as the note says.

## B. Bridge fix for the FINDING (timer_ev.rs; holder C84-T or the next unit on the file)

Cause, confirmed by reading both sides:
- timer_ev.rs:571 makes `mio::Events::with_capacity(64)` once.
- timer_ev.rs:739 polls into it once per libevent pass. mio passes `events.capacity()` as epoll_wait's maxevents, so
  one pass reports at most 64 fds.
- epoll.c:129-130/169-175 start at INITIAL_NEVENT 32. At epoll.c:508-518, when `res == nevents && nevents < 4096`, the
  array is doubled for the next pass.
- In the one-at-a-time case the ready count grows by 1 per pass. libevent fills its array exactly at 32 and 64 ready
  and grows each time, so it never reports fewer fds than are ready.
- The bridge reports 64 of r for r = 65..70 and for the final 70: 1+2+3+4+5+6+6 = 27 missing calls, one each on
  sockets 43..69, which is the logged failure.
- Nothing is lost: mio is EPOLLET, and epoll_wait leaves the undelivered items on the ready list, so they come in the
  next pass. That is why the plain case (EVLOOP_NONBLOCK loops until idle) passes.

Fix (1:1 with epoll.c):
```rust
//| #define INITIAL_NEVENT 32
const INITIAL_NEVENT: usize = 32;
//| #define MAX_NEVENT 4096
const MAX_NEVENT: usize = 4096;
// timer_ev.rs:571
poll: Mutex::new((poll, mio::Events::with_capacity(INITIAL_NEVENT))),
// dispatch_ready, replacing 742 (inside the poll lock):
let ready: Vec<usize> = events.iter().map(|e| e.token().0).collect();
//| 	if (res == epollop->nevents && epollop->nevents < MAX_NEVENT) {
//| 		/* We used all of the event space this time.  We should
//| 		   be ready for more events next time. */
//| 		int new_nevents = epollop->nevents * 2;
if ready.len() >= events.capacity() && events.capacity() < MAX_NEVENT {
    //| 		new_events = mm_realloc(epollop->events,
    //| 		    new_nevents * sizeof(struct epoll_event));
    //| 		if (new_events) {
    //| 			epollop->events = new_events;
    //| 			epollop->nevents = new_nevents;
    *events = mio::Events::with_capacity((events.capacity() * 2).min(MAX_NEVENT));
}
ready
```
Notes on the code:
- It uses `>=` and `capacity()` because Vec may round the capacity up.
- Keeping 64 as the start would also pass the case; 32 is the 1:1 value.
- Regression test: test_many_events_one_at_a_time itself, which must then pass 10/10 and under ASan.
- Record it in LEDGER/DEC as a bridge bug fixed, not as a DEV row.

Risks:
- Memory: at most 4096 x 12 B (x86_64) or 16 B (aarch64), about 48-64 KiB per base. It is only reached after a full
  pass and never shrinks, the same as libevent.
- The swap happens under the poll mutex, which only dispatch_ready takes (the registry is a separate clone), so
  locking does not change.
- Bigger batches mean one on_poll runs more callbacks per pass, the same as libevent.
- A pass with more than 4096 ready fds still splits, the same as libevent.
- Production impact is none: at most 4 watched sockets per base.
- Behaviour of kqueue (macOS host) is the same: mio's kqueue selector also uses capacity().

Rejected alternatives:
- Polling again while the poll comes back full, before the callbacks: this reports more per pass than libevent while
  the array grows, so it is not 1:1.
- Polling again after the callbacks: the re-registered fds would be reported twice in one pass, which is wrong.
- A DEV row: this is a defect with a 10-line 1:1 fix, so a DEV row is not justified.
