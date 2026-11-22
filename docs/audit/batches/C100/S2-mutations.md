# RW-31f S2: new-loop mutations of the T goldens, R1-R15 and K10 (C100, worker 100-S2m)

OWNER ruling D-10610 (d). Head: branch C100-S2 daf0d8d5 (S2 flip). Every mutation was applied alone to the worktree as an
exact text replacement (unique match checked), the filter run in the Linux container (`scripts/dev.sh cargo test -p
libtransmission --lib <filter>`), then reverted. Each log starts with the mutation's `git diff` and ends with
`reverted: clean vs index` (ev_loop.rs, session_thread.rs, timer_ev.rs). Filters: T and K10
`tests::rw31f_golden::thread_cases` (T1-T9, T11; 10 tests), R `tests::rw31f_migrated::regress` (R1-R15; 15 tests).
Line numbers are those of the head daf0d8d5.

Unmutated rw31f filter (`scripts/dev.sh cargo test -p libtransmission --lib rw31f`): start 85 passed / 0 failed
(ci-logs/C100-S2m-base-start.log), end 85 passed / 0 failed (ci-logs/C100-S2m-base-end.log).

## T goldens (design r4 sec. 3.2 thread table, N column)
| golden | mutation (file:line, change) | killed | also failed | log |
|---|---|---|---|---|
| T1 | N-T1 session_thread.rs:620 `for func in work_queue` -> `work_queue.into_iter().rev()` (work steal reversed) | y (FIFO order of thread 0) | T3, T4 | ci-logs/C100-S2m-mut-N-T1.log |
| T2 | N-T2 ev_loop.rs:108 (+ field `next_pass`), 914-917 (`activate`: an activation made on the loop thread goes to `next_pass`), 607 (`busy` counts `next_pass`), 647 (`next_pass` joins the queue after the pre-poll snapshot, so it runs after `fire`): same-thread activate appended to a next-pass list | y (`["A","timer","B"]`) | - | ci-logs/C100-S2m-mut-N-T2.log |
| T3 | N-T3 session_thread.rs:615 `mem::take` of the queue -> `pop_front()` only (drain takes one entry) | y (`[0]` vs 0..20) | T1 ("not all 400 closures ran"), T4 | ci-logs/C100-S2m-mut-N-T3.log |
| T4 | N-T4 session_thread.rs:587 second `event_base_loop(evbase, 0)` removed | y (no "timer") | T5 (Drop returned before the Deadline) | ci-logs/C100-S2m-mut-N-T4.log |
| T5 | N-T5 session_thread.rs:441 second `self.evbase_.loopexit()` removed | y (watchdog 13 s) | - | ci-logs/C100-S2m-mut-N-T5.log |
| T6 | N-T6 ev_loop.rs:115 `wake_needed`: `d < s` -> `d > s` (deadline < sleep_until inverted) | y ("the 50 ms timer did not fire") | T11 (round 0) | ci-logs/C100-S2m-mut-N-T6.log |
| T7 | N-T7 ev_loop.rs:1099 `watch_fd` off the loop thread only attaches the entry (no epoll call); 601-603 the loop registers pending fd entries at the top of its next pass (off-loop `sync_fd` deferred to the next pass) | y ("the readable fd was not served") | - | ci-logs/C100-S2m-mut-N-T7.log |
| T8 | N-T8 ev_loop.rs:858 `deadline + every` -> `now + every` (design: the same line on the S2 head, where the persistent re-arm of every timer now lives; reason recorded in design sec. 3.2: the new loop has no other re-arm code that could drift) | y (20th fire after 1330 ms > 1150 ms) | - | ci-logs/C100-S2m-mut-N-T8.log |
| T9 | K10b ev_loop.rs:641 post-poll `wake_pending = false` removed (wake_pending never cleared) | y ("round 1: did not run") | T1, T2, T4, T5, T6, T7, T11 (watchdogs) | ci-logs/C100-S2m-mut-K10b.log |
| T11 | K10a ev_loop.rs:620-621 `polling` / `sleep_until` written in a second `state` section (lock dropped, `yield_now`, re-taken) after the section that read the heap top and the queue | y ("round 39: the 0ns timer did not fire within 1 s x k") | - | ci-logs/C100-S2m-mut-K10a.log |

T: 10/10 killed, each by its planned N (T9 and T11: their planned N are the two K10 mutations, as design sec. 3.2 says).

K10a form: the design text is "`sleep_until` written outside the critical section". Moving only the `sleep_until` write
into a second section is not a lost wake-up on this code: the post-poll section sets `sleep_until = None`, and
`wake_needed` treats None as "any deadline is earlier", so a producer that lands between the sections sees `polling` and
wakes. The bug class the design names (design-review-1 F6: an arm between the heap-top read and the write of the poll
state is lost) is the run form: heap top read in one section, `polling`/`sleep_until` written in another; a producer in
between sees `polling == false`, does not wake, and the loop sleeps to the stale 30 s deadline.

## K10 (design 2.3) against T6, T9, T11
| mutation | T6 | T9 | T11 | log |
|---|---|---|---|---|
| K10a (as above) | n (one arm after 100 ms idle: the loop is in its poll, the window is never hit) | n (each post follows a 2 ms idle: the loop is in its poll) | y (round 39) | ci-logs/C100-S2m-mut-K10a.log |
| K10b (as above) | y (the far timer's arm used the one wake; the 50 ms arm does not wake) | y (round 1) | y (round 1) | ci-logs/C100-S2m-mut-K10b.log |
K10: 4/6 cells killed; K10a is a race that only the stress golden (T11) reaches, which is what the design assigns it to.

## R1-R15 (migrated regress.c tests; no N in the design: one distinct mutation each, a real instance of what the test pins)
| test | mutation (file:line, change) | killed | also failed | log |
|---|---|---|---|---|
| R1 test_event_base_new | N-R1 ev_loop.rs:506-509 `take_turn`: a persistent fd event's fd part is deleted at its turn (EV_PERSIST ignored) | y (loop returned 1, "unsuccessful exit") | - | ci-logs/C100-S2m-mut-N-R1.log |
| R2 test_loopexit | N-R2 ev_loop.rs:522 the timed loopexit's turn does not append `Activation::Exit` | y (watchdog 10 s) | R3, R5, R14 | ci-logs/C100-S2m-mut-N-R2.log |
| R3 test_loopexit_multiple | N-R3 ev_loop.rs:279 `have_events`: armed exit timers do not count (the base does not run on exit timers only) | y (`got_exit == 0`) | - | ci-logs/C100-S2m-mut-N-R3.log |
| R4 test_event_once | planned: N-R4 ev_loop.rs:1576 bad combination `-1` -> `0` | **n**: equivalent for R4: its bad call passes a NULL callback, refused by the NULL-callback check (ev_loop.rs:1532) before the combination check | - | ci-logs/C100-S2m-mut-N-R4.log |
| R4 test_event_once | substitute N-R4b ev_loop.rs:1568 an fd once is made with `WRITE` whatever direction was asked (fd-once direction lost) | y (`fails` non-empty: read callback got EV_WRITE) | - | ci-logs/C100-S2m-mut-N-R4b.log |
| R5 test_event_once_never | N-R5 ev_loop.rs:1559 a once with a non-zero tv armed with delay 0 | y (`called` 100) | - | ci-logs/C100-S2m-mut-N-R5.log |
| R6 test_want_only_once | N-R6 ev_loop.rs:507 the fd part of a one-shot is not deleted at its turn | y (test_ok 0, called twice) | R4, R8, R9, R15 | ci-logs/C100-S2m-mut-N-R6.log |
| R7 test_multiple_events_for_same_fd | N-R7 ev_loop.rs:395 `sync_fd`: the fd's interest is its first inserted event's, not the union (`.next()` for `.reduce(a\|b)`) | y (watchdog 10 s: WRITE never registered) | - | ci-logs/C100-S2m-mut-N-R7.log |
| R8 test_simpleread_multiple | N-R8 ev_loop.rs:778 a ready fd runs only its newest-armed event (`order.truncate(1)`) | y (watchdog 10 s) | - | ci-logs/C100-S2m-mut-N-R8.log |
| R9 test_nonpersist_readd | N-R9 ev_loop.rs:1002-1004 `event_pending` drops the inserted EV_READ/EV_WRITE bits | y (pending assertion) | - | ci-logs/C100-S2m-mut-N-R9.log |
| R10 test_bad_reentrant | N-R10 ev_loop.rs:576-578 a re-entrant run returns 0 instead of -1 | y (`inner_r` Some(0)) | - | ci-logs/C100-S2m-mut-N-R10.log |
| R11 test_manipulate_active_events | N-R11 ev_loop.rs:909 a second `event_active` replaces the result bits (`=` for `\|=`) | y (WRITE vs READ\|WRITE) | - | ci-logs/C100-S2m-mut-N-R11.log |
| R12 test_simpletimeout | N-R12 ev_loop.rs:349 `duration_of` ignores `tv_usec` | y (fired at once vs 200 ms) | R2, R3 | ci-logs/C100-S2m-mut-N-R12.log |
| R13 test_persistent_timeout | N-R13 ev_loop.rs:964 a persistent evcompat timeout is armed with no repeat | y (test_ok 0) | - | ci-logs/C100-S2m-mut-N-R13.log |
| R14 test_persistent_timeout_jump | N-R14 ev_loop.rs:859-861 the catch-up `if next < now { next = now + every }` removed | y (count != 1) | - | ci-logs/C100-S2m-mut-N-R14.log |
| R15 test_multiple | N-R15 ev_loop.rs:949 `add` is a no-op for the event whose callback runs now (re-add from its own callback lost) | y ("roff 128 woff 128") | - | ci-logs/C100-S2m-mut-N-R15.log |

R: 15/15 killed (14 by the first mutation; R4 by the substitute N-R4b after N-R4 survived as an equivalent mutant).

## Distinctness
The 26 mutations run (N-T1..N-T8, K10a, K10b, N-R1..N-R15, N-R4b) are pairwise different text; each golden above is
killed by its own one (T9 = K10b and T11 = K10a, the design's assignment; no mutation is the killer of two goldens in
these tables). None is one of the S1b N mutations of the L/F goldens (docs/audit/batches/C100/S1-native.md sec. 4) or
the S2 N-L7/N-F1a runs: N-T6 (comparison) is not N-L6 (`push_activation` never wakes); N-R6 (only the fd-part removal at
the turn) is not N-F1g-full (three changes incl. the whole lazy deletion); N-R7 (first event's interest) is not N-F1a
(last-inserted entry's interest). Golden without a killing mutation: none.
