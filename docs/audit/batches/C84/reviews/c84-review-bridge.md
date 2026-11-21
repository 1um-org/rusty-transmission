# C84 review: PORT-02c-timer bridge fix (branch C84-T, 6fd8e8da over 91671424)

Reviewer: separate opus reviewer. Read-only: no builds, edits or docker.
Read: the diff, timer_ev.rs 560-800, the bridge note, upstream/third-party/libevent/epoll.c 129-130, 165-175 and 465-522,
mio 1.2.5 (selector/epoll.rs:63-72, selector/kqueue.rs:110-121, event/events.rs), tools/line-check/src/lib.rs,
c84-review-PT.md section B, the three gr logs and the ASan log, and the C84-PT diff 8e6e6e37..40d63350.

## Verdict: ACCEPT

There are no FIX items. Two remarks at the end are paperwork only and do not block.

## Checks

1. **Growth condition and limit match epoll.c.**
   - INITIAL_NEVENT 32 (epoll.c:129, used at 169/175) and MAX_NEVENT 4096 (epoll.c:130) are correct.
   - The condition `ready.len() >= events.capacity() && events.capacity() < MAX_NEVENT` is epoll.c:508
     `res == nevents && nevents < MAX_NEVENT`. mio 1.2.5 passes `events.capacity()` as maxevents (epoll.rs:66,
     kqueue.rs:115) and sets len to n (epoll.rs:72), so `ready.len()` is `res` and `capacity()` is `nevents`.
     The `>=` only covers a rounded-up Vec capacity and is otherwise equal to `==`.
   - The new size `(cap*2).min(4096)` matches epoll.c:511/518. The min only matters for a rounded capacity.
   - The array never shrinks, as in C. The realloc-failure branch (516) has no Rust counterpart: with_capacity
     aborts on OOM. That is acceptable.
   - All 11 quoted C lines (129, 130, 508-511, 514-518) match upstream byte for byte, tabs included. I checked each
     one with a script.
2. **Swapping the Events is safe.**
   - The tokens are copied into the owned `ready` Vec before `*events = ...`. The `events.iter()` borrow ends at
     `collect()`, so nothing borrows the old Events when it is dropped.
   - No event is lost. The old buffer held only events that were already copied. Events not yet delivered stay on
     the kernel ready list (mio is EPOLLET), and the outer EV_READ|EV_PERSIST on the epoll fd fires again. That path
     is unchanged.
   - No event is delivered twice. Each token is collected once, and the next pass polls into the new buffer.
3. **Poll sites.** There is exactly one poll site, timer_ev.rs:769. The other place that touches the Events is its
   construction at :601. Both are changed. `lk(&self.poll)` occurs only at :767. No other mio Poll or
   Events::with_capacity exists in crates/ or tools/.
4. **Locks, threading and allocation.**
   - The allocation and the free of the old buffer happen under the `poll` mutex. That mutex is taken only by
     dispatch_ready, and it is released before any callback runs, as before.
   - No callback can need that mutex: `registry` is a separate clone, and `state` is not held at that point.
   - The lock order, the RunGuard/running marking and the re-register are unchanged. The `ready` Vec was already
     allocated under the same lock before this change.
5. **No other behaviour change.** The diff touches only the constants, :601 and :772-786.
   - The timer path is untouched: fire, rearm_timer_event, the heap and the persistent re-arm. So timer order and
     DEV timer_ev.004/.005 are unaffected.
   - Logs: timer_test 27 passed (2 ignored, as before), including the RW31 tests (15) that pin .005;
     bug83_regress 4; net_test 42.
   - The batch size per pass now follows libevent: 32 at first, growing to 4096 (it was a fixed 64). Production
     uses at most 4 watched sockets per base.
6. **C-line comment form: the claim is verified.**
   - line-check `compare()` (lib.rs:122-170) matches a section's `//|` lines against the whole upstream file, from
     line 1, in order, and reports "missing lines at end of section".
   - A `//|` line belongs to the last `//@` above it. Here that is `libtransmission/timer-ev.cc` (timer_ev.rs:71),
     so `//|` epoll.c lines would break that section.
   - A second section on epoll.c would have to carry the whole file. `check_source` (lib.rs:~199-206) also refuses
     two sections on the same upstream file.
   - So plain `// epoll.c:NNN: <line>` comments are the correct form here. This overrides the `//|` sketch in
     c84-review-PT.md section B and item 4.
7. **Evidence.**
   - The bridge is the default build on C84-T, and the lev build lives on the separate C84-lev branch.
   - gr-C84-T-epollgrow.log: 10 x 19 passed, including test_many_events_one_at_a_time, which failed 10/10
     before the fix.
   - ASan: port02c_timer_regress is clean (19 passed); timer_test and bug83_regress show only the harness leak.
   - fmt and clippy rc 0.
8. **Cases file 0b65913f vs the final 36e4032e: this does not matter for this change.**
   - Between 8e6e6e37 and 40d63350, the cases file changes only in test_del_wait_timer, test_persistent,
     test_combined, test_simpleclose_rw and test_del_wait_fd. Those are the review-PT items 1-3: Box aliasing,
     the join before the asserts on the panic path, and keeping the run_until result.
   - many_events / test_many_events_one_at_a_time (lines 1056-1132) and port02c_ev_adapter.rs (972f99bc) are
     unchanged. On 36e4032e the bridge still fails only that case (gr-C84-PT-fix-bridge.log, 18/1).
   - The final file on the fixed bridge is covered by the post-batch gate, as usual. No re-run is needed for this
     review.

## Remarks (non-blocking, paperwork)

- ci-logs/asan-C84-T-epollgrow.log is 693 lines. Lines 1-689 are older runs from 2026-11-15/16, apparently
  appended to an existing file. Only lines 690-693 (2026-11-20T18:34:04Z) are this change's run. The note should
  cite "lines 690-693" when the records are written.
- The record rows listed in the note (LEDGER/DEC entry; superseding RW-31b note item 7 and RW-31-gonogo line 14;
  the PORT-02c mapping row for dispatch_ready) are still to be written by the paperwork step.
