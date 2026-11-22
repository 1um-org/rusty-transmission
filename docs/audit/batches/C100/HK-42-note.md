# HK-42: socket-wake fire-gate tests assumed the 25 ms write lands before the 50 ms deadline (C104-H42, test-only)

Tests (OWNER ruling HK-42, 2026-11-22):
- (a) `tests::rw31f_golden::ev_loop_unit::ev_loop_socket_wake_does_not_fire_timer_early`
  (crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs:864-916 on cfb9794c), panic :904:44 "the socket callback ran".
- (b) golden `tests::rw31f_golden::loop_cases::l12_socket_wake_does_not_fire_a_timer_early`
  (crates/libtransmission/src/tests/rw31f_loop_cases.rs:583-626 on cfb9794c), panic :617:45 "the socket was not served".
Found: (a) once in the HK-38 natural-rate run (run 191, ci-logs/C104-H38-natural/), (b) 3/300 in the C104-R2 group
repeat (ci-logs/C104-R2-group/). Both passed on re-run.

## Cause
- Both tests arm a 50 ms timer whose callback calls `loopexit(NULL)`, and start a writer thread that sleeps 25 ms and
  then writes one byte to the watched socket. They assume the write lands before the deadline.
- Under load (host 1-min load above 20) the writer thread can be scheduled after the 50 ms deadline. The poll then
  returns by timeout with no ready fd; post-poll `now` is past the deadline, so `due` is true (ev_loop.rs:644, the fire
  gate: `st.next_deadline().is_some_and(|d| d <= now)`), `fire` runs (ev_loop.rs:659-661), the timer callback appends
  `Exit`, and the loop returns before the socket is ever readable. `read_at` / `served` stays `None`: the test panics.
- When the socket IS readable when the poll returns, it is served before timers: `dispatch_ready_events` (ev_loop.rs:657)
  runs before `fire` (ev_loop.rs:660). The socket is not lost: the next dispatch serves it (repro below).
- So the product does what the design promises; the test's timing assumption (writer wakes within 25 ms of slack) is
  what fails.

## Design promise (RW-31f-design.md, fire gate F6, the bullet after the `fire` time (G10) bullet, lines 343-351)
> Fire gate (F6): `fire` runs only when the earliest live deadline is at or before `now` after the poll (no slack); its
> own 1 ms `due_by` (timer_ev.rs:721) then applies inside that batch as today. [...] so a timeout wake is never early;
> a socket or work wake before a deadline never runs the timer early. Golden L12.

The promise has two parts: (1) the timer never runs early (always checkable), (2) a socket wake BEFORE the deadline is
served first (checkable only when the wake happened before the deadline). The old tests checked (2) also when the
wake came after the deadline, which the design does not promise.

## Old and new assertions
| | old (cfb9794c) | new (58305b4a) |
|---|---|---|
| runs | one attempt | up to 5 attempts, each with a fresh base, socket pair, events / watch and timer |
| fire gate | `fired >= armed + 49 ms` (a) :907-911; `f >= 49 ms` (b) :621-624, after the read checks | same assertion, same message, in EVERY attempt, unconditional, before the read check: (a) :912-916, (b) :630-633 |
| socket read | `read_at.expect("the socket callback ran")` (a) :904; `served.expect("the socket was not served")` (b) :617 | the attempt is conclusive only if the socket was read and `read < armed + 49 ms` |
| order | `read < fired` (a) :906; `s < f` (b) :620 | same assertion, same message, in the conclusive attempt, which ends the test: (a) :922, (b) :636 |
| no conclusive attempt | (not possible: the expect panicked) | panic "HK-42: inconclusive: writer never landed before the deadline in 5 attempts (written after [..])" (a) :926-928, (b) :640-642; no vacuous pass |
The writer now returns its `written_at` (`Instant` after the write); the offsets from arming are listed in the
inconclusive message. Every assertion of the old test is still made with the same text. [Corrected 2026-11-22, C108-H41d:
this sentence said the socket-first order was made conditional only on "the write landed after the deadline". On 58305b4a
it was not: the gate was the READ time (`read < armed + 49 ms`, (a) :921; served `s < 49 ms`, (b) :635), and since the
unconditional fire-gate assertion already gives `fired >= armed + 49 ms`, `read < fired` could then never fail (the order
check was vacuous), and a socket that was written in time but never read made the attempt "inconclusive" instead of a
failure. Fixed in section "Part 2" below: the gate is the writer's `written_at`.] Nothing else in the files changed, except one dated header line in rw31f_loop_cases.rs (lines 9-10) at
its "This file never changes" marking: `2026-11-22: L12 changed once by OWNER ruling HK-42 ..., see this note`.

## Reproduction (scratch edit, reverted; ci-logs/C104-H42-repro.log + .rc)
Scratch on cfb9794c, line count kept: the writer's `sleep(25 ms)` replaced by
`wait_until(5 s, || timer fired)` (a :896-897, b :607-608), plus, under env `H42_SECOND`, after the failing pass, a
second dispatch `run(base, EVLOOP_ONCE)` with the read/fired times printed (a :903, b :612).
- Run 1 (load 46-53 at start): (a) panicked at rw31f_ev_loop_unit.rs:904:44 "the socket callback ran";
  (b) panicked at rw31f_loop_cases.rs:617:45 "the socket was not served". rc 101.
- Run 2, same scratch, `H42_SECOND=1` (load 30.27 at start, 30.72 at end):
  (a) `after first dispatch: read_at=None fired_at=Some(105.0 ms)`, `after second dispatch (EVLOOP_ONCE):
  read_at=Some(120.6 ms)`; (b) `served=None fired=Some(52.4 ms)`, then `served=Some(56.0 ms)`. The socket is served
  by the next dispatch: nothing is lost. (The old order assertions then fail at :906 / :620, as expected: read after
  fired.) rc 101. Nothing else showed. Reverted; `git diff` empty.

## Fix (commit 58305b4a, test-only)
rw31f_ev_loop_unit.rs and rw31f_loop_cases.rs, these two tests only (+117 / -85, mostly re-indentation into the
attempt loop). fmt --check rc 0 (ci-logs/C104-H42-fmt.log), clippy `-p libtransmission --lib --tests -- -D warnings`
rc 0 (ci-logs/C104-H42-clippy.log), both tests ok (ci-logs/C104-H42-fixed.log).

## Mutation (ci-logs/C104-H42-mutation.log + .rc)
N-L12 (ci-logs/C100-S1b-mutations.py N-L12: fire gate removed + `due_by` 30 ms), applied by hand as scratch on
58305b4a: rc 101, both fixed tests FAIL on the unconditional fire-gate assertion in the first attempt:
(a) :912:13 "timer ran 33.68 ms after arming"; (b) :630:13 "the timer fired early, after 27.64 ms (socket served
after Some(27.02 ms))". Killed. Reverted; `git diff` empty.

## Repeat (docs/audit/batches/C100/hk42-repeat.sh = hk38-repeat.sh with HK-42 SPECS and per-test counts)
Fixed head 58305b4a, one container swc-c104-h42, per-run timeout 120 s. macOS host load 40.46 at start (no wait,
OWNER: same kind of load as the failures), 22.65 at end; inside the container VM 10.40 at start, 4.32 at end; disk
36 GiB free.
| spec | runs | pass | fail | hang |
|---|---|---|---|---|
| hk42a_alone (`--exact` (a)) | 200 | 200 | 0 | 0 |
| hk42a_module (`rw31f_golden::ev_loop_unit`, parallel threads) | 100 | 100 | 0 | 0 |
| hk42b_alone (`--exact` (b)) | 200 | 200 | 0 | 0 |
| hk42b_module (`rw31f_golden::loop_cases`, parallel threads) | 100 | 100 | 0 | 0 |
Per test: (a) ok 300, FAILED 0, inconclusive 0; (b) ok 300, FAILED 0, inconclusive 0.
Logs: ci-logs/C104-H42-repeat.log (+ .rc, .load), ci-logs/C104-H42-repeat/ (summary.txt, runs.log, hk42-lines.txt,
hk42-inconclusive.txt).

## Part 2 (C108-H41d, OWNER ruling B, test-only; commit 58fcd89a)
Both tests: the socket-first order is now gated on the writer's completion time, not on the read/served time.
| | 58305b4a (part 1) | 58fcd89a (part 2) |
|---|---|---|
| gate | socket read/served before armed + 49 ms ((a) :921, (b) :635) | `written_at < armed + 49 ms` ((a) :1031) / `written_at - start < 49 ms` ((b) :667) |
| in a gated attempt | `read < fired`: implied by the gate plus the fire-gate assertion, could not fail | `read.expect("the socket callback ran")` / `s.expect("the socket was not served")` (the old messages), then `read < fired` / `s < f` ((a) :1032-1033, (b) :668-669): both can fail |
| no gated attempt | "HK-42: inconclusive: writer never landed before the deadline ..." | "HK-42: inconclusive: in each of 5 attempts the writer's write completed only at or after armed (start) + 49 ms (written after [..])" ((a) :1037-1040, (b) :673-676) |
Why the gated assertions hold on correct code: the write completed before armed + 49 ms, i.e. before the 50 ms deadline, so the fd is
readable before any poll can return by timeout for that deadline; the post-poll section serves ready fds (`dispatch_ready_events`,
ev_loop.rs:665) before `fire` (:667-669), and the timer's loopexit ends the dispatch only after that. A poll entered late (deadline already
past) has a zero timeout and still reports the readable fd in the same pass.
Mutation (ci-logs/C108-H41d-mutations/summary.txt, cell NL12 = N-L12, fire gate removed + `due_by` 30 ms, the fire-gate mutant of
this note): both tests killed in 5 of 5 runs, (a) :1022 "timer ran 25.4-35.3 ms after arming", (b) :661 "the timer fired early, after
25.9-35.2 ms". Restored identical.
Repeat (hk42-repeat.sh unchanged, ci-logs/C108-H41d-repeat42/): hk42a_alone 200, hk42a_module 100, hk42b_alone 200, hk42b_module 100: all
pass, 0 fail, 0 hang; per test (a) ok 300, (b) ok 300, FAILED 0, inconclusive 0. Container VM load 5.09 -> 10.01; macOS host 7.95 at launch,
32.84 at the end (other work started during the last minutes).
