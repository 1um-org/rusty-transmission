# C84 PORT-02c-timer, timer_ev.rs part: the bridge grows its event array as epoll.c does

Branch C84-T (over 91671424), worker of COORD 84. COORD decision: fix the bridge, not the test. Source of the finding:
`docs/audit/batches/P02/C84-P02c-timer-note.md` on branch C84-PT (test_many_events_one_at_a_time fails 10/10 on the
bridge) and `target/sched/c84-review-PT.md` section B.

## Change (crates/libtransmission/src/timer_ev.rs only)

- New constants `INITIAL_NEVENT = 32` and `MAX_NEVENT = 4096` (epoll.c:129-130).
- `Bridge::for_base`: `mio::Events::with_capacity(INITIAL_NEVENT)` (was 64).
- `Bridge::dispatch_ready`, inside the poll lock: after the poll, when the number of reported events is at least
  `events.capacity()` and the capacity is below MAX_NEVENT, the Events are replaced by a new one of double the
  capacity (capped at MAX_NEVENT) for the next pass (epoll.c:508-518). `>=` because Vec may round the capacity up.
  The array never shrinks, as in libevent.
- There is one poll site only: `Bridge::dispatch_ready` (the review's "~571 and ~739" are the construction and the
  poll of the same Events; both are changed). No other behaviour change; no unsafe added or removed (unsafe count of
  timer_ev.rs unchanged).

## C lines: plain comments, not `//|`

line-check (tools/line-check/src/lib.rs) matches every `//|` line of a `//@ upstream: <path>` section against the
whole upstream file, line by line in order, with "missing lines at end of section" an error; a `//|` line belongs to
the last `//@` section above it (in timer_ev.rs: `libtransmission/timer-ev.cc`, line 71). So epoll.c `//|` lines need a
whole-file `//@ upstream: third-party/libevent/epoll.c` section. Per the task, the epoll.c lines are therefore
ordinary comments `// epoll.c:NNN: <C line>` (129, 130, 508-511, 514-518) directly above the Rust lines.
`git diff 88caea24 | grep '^[-+] *//[|@]'` is empty.

Not added (same reason: they would need whole-file `//@` sections for third-party/libevent/event.c), left for the unit
that declares such sections or plain-comment references:
- Bridge::fire loop head <- event.c:3192-3203 (timeout_process);
- persistent re-arm <- event.c:1598-1608 (event_persist_closure);
- rearm_timer_event <- event.c:3151-3171 (timeout_next);
- wait_not_running <- event.c:2887-2893;
- RunGuard::drop <- event.c:1727-1732.

## Tests (Linux container, rusty-transmission/dev:latest)

- PORT-02c cases taken temporarily from C84-PT 8e6e6e37 (port02c_timer_regress.rs sha1
  0b65913fea7f94d2f1c174c23a329904fab475db, port02c_ev_adapter.rs sha1 972f99bcf451255f6f281bbcba772057eb44ccf3, plus
  the mod line), not committed, removed after: 10 runs x 19 passed, 0 failed, including
  test_many_events_one_at_a_time (was 0/10 on the bridge): ci-logs/gr-C84-T-epollgrow.log (ends with a verbose run of
  both many_events cases).
- tests::timer_test 27 passed (2 ignored, as before), tests::bug83_regress 4, tests::net_test 42, RW31 filter 15:
  ci-logs/gr-C84-T-epollgrow-mods.log.
- ASan (scripts/asan.sh test): tests::timer_test, tests::bug83_regress (LEAK(harness), accepted),
  tests::port02c_timer_regress clean 19 passed; rc 0: ci-logs/asan-C84-T-epollgrow.log.
- cargo fmt --check rc 0, cargo clippy --workspace --all-targets -D warnings rc 0: ci-logs/gr-C84-T-epollgrow-lint.log.
- No existing test changed or removed.

## Record rows needed (paperwork)

- No DEV row (review B: a defect with a 1:1 fix). LEDGER/DECISIONS: bridge bug fixed (RW-31b bridge, PORT-02c
  finding): "Bridge::dispatch_ready reported at most 64 ready fds per libevent pass; now grows its mio Events 32 -> 4096
  on a full poll as epoll.c:508-518".
- Behaviour difference "at most 64 ready sockets per poll, the rest on the next libevent round" is superseded: it is
  listed in docs/audit/batches/C61/RW-31b-fixer-note.md item 7 and docs/audit/batches/C61/RW-31-gonogo.md line 14
  (historical notes, not edited here). New text: "per poll at most the current array size (32, doubled after each full
  poll up to 4096), as libevent's epoll backend; the rest on the next round".
- PORT-02c note (C84-PT) mapping row for dispatch_ready: "no, except the event-array growth: 1:1 with epoll.c:129-130,
  508-518 (plain comments, see above)"; the FINDING is fixed by this commit.
