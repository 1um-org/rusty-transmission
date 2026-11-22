# BUG-109 design review (109-RD109, separate opus review)

Reviewed: `docs/audit/batches/A106/BUG-109-design.md` (dd04d38c). Code base c637cc2f; BUG-98 tests at A106-C98 b7bebecd.
Read-only; no build, no run. Lines are at c637cc2f unless a commit is named.

**Verdict: CHANGES REQUIRED (5 MUST).** The boundary catch is in the right place and covers all three callback kinds,
the second-close return is sound, and normal close is unchanged. But the design predates OWNER ruling (2) (it has no
test-build switch), its claim about what runs before the abort is wrong, two test conversions lose an assertion, and
one DEV id is already taken.

## Rulings checked

| ruling | status |
|---|---|
| (1) catch at spawn closure 399-402, one stderr line, abort, 0 unsafe, no ev_loop.rs edit, `//|` above | Met by sec. 2.1 (`//|` :164 stays at 394; `catch_unwind`/`forget`/`writeln!`/`abort` are safe). "Before any other thread observes a dead session" is **not** met: MUST-2. |
| (2) no production switch; `cfg(test)` static flag, re-raise default, child sets abort | **Not in the design**: MUST-1. |
| (3) 6 tests change form, 8 unchanged with reason | 6 + 8 listed (table B: 7 rows, handshake and rw31c share one). RV9 and P98a/b new forms weaken: MUST-3. |
| (4) refused close post: assert + return, `# Safety` text | Met (sec. 3). `# Safety` wording slightly over-claims: SHOULD-3. |
| (5) ClosePromiseGuard no set on unwind: test or argument | Met: code form 2.4 and test G1 (in process, Miri-capable), mutation M3. Test-build interplay: SHOULD-2. |
| (6) 3 child cases + normal close | A1-A3 present (A4 optional); normal close run listed. A3 details: SHOULD-5. |

## MUST

**MUST-1 (ruling 2): add the test-build switch; one abort site.** Code form 2.1 aborts in every build. Required form
(the only read site; the static exists only under `cfg(test)`):

```rust
if let Err(payload) = r {
    // BUG-109 test builds only: the default is today's re-raise (the thread ends with Err, field 49 re-raises);
    // a child-process test sets the flag first and then takes the production line below
    #[cfg(test)]
    if !SESSION_THREAD_PANIC_ABORTS.load(std::sync::atomic::Ordering::SeqCst) {
        std::panic::resume_unwind(payload);
    }
    std::mem::forget(payload);
    session_thread_panicked();
}
...
#[cfg(test)]
pub(crate) static SESSION_THREAD_PANIC_ABORTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
```

- `resume_unwind` does not re-run the hook; the thread then ends with Err exactly as today (the drop of `args` happens
  inside the catch either way).
- The design must say: the flag is set **only** in a child, as its first statement, before `create()` (process-global:
  set in process it would turn any other test's session-thread panic into an abort of the whole binary, on the macOS
  host a crash report). The child test reads its env var (`TR_BUG109_CHILD`) only to know it is the child.
- Record steps to add to sec. 6: `grep -n SESSION_THREAD_PANIC_ABORTS` shows every hit under `#[cfg(test)]`;
  `nm` of a non-test build (release `transmission-daemon` and the lib rlib) has no symbol of that name; the child's
  stderr contains the exact text written by `session_thread_panicked()` (proof that the child reached the production
  line, since there is one call site).
- Integration tests (`crates/libtransmission/tests`) and daemon tests link the non-test lib: they always abort. The
  design's scan says none of them panics on the session thread; state that this is why they need no flag.

**MUST-2 (ruling 1, verify): correct sec. 2.2 "the only drop on that path that could free another thread before the
abort is ClosePromiseGuard".** Wrong. `catch_unwind` at the boundary means unwind phase 1 finds a handler, so phase 2
runs every destructor between the panic and the boundary. Upstream's `std::terminate` from a `std::thread` function runs
none (no handler: terminate before any cleanup). Drops that run on the dying session thread and let another thread go
on before the abort:
1. **Session lock guards** held by the panicking closure (e.g. initImpl's `lock`, session.rs:4659-4677): released on
   unwind; the curl thread (clamp, web.rs:338; webseed, web.rs:346), RPC and daemon threads then read session state
   left mid-update.
2. **mpsc Senders** in the panicking closure or in the unrun rest of the batch (`work_queue` in `on_work_available`,
   session_thread.rs:655-658, dropped by the unwind): `tr_sessionInit` returns a half-initialised session
   (session.rs:4643, 4684, `let _ = done_rx.recv()`), `tr_sessionSet` returns as if applied (5448, 5470), the
   daemon's raw-speed read returns 0.0 (daemon.rs:462-474), and D-19064's form-B add waiter ("a dropped post returns
   the existing error") returns.
3. **ev_loop `RunGuard`** (ev_loop.rs:322-328): `running = None` + `idle.notify_all()`; a thread waiting in a timer or
   event disarm for that callback goes on and frees it.
4. **ev_loop `PollGuard`** (330-343): the loop is marked not running, no loop thread.
5. ClosePromiseGuard (handled by sec. 2.4).

The window ends with the abort, so harm is bounded, but the record must list these and the OWNER must accept the
residual (or rule a pre-unwind abort, i.e. a chained panic hook that aborts on the session thread, which departs from
ruling 1). Cheap partial mitigation in session_thread.rs, 0 unsafe: SHOULD-1.

**MUST-3 (ruling 3, D-697): no weakening in RV9 and P98a/b.**
- RV9: under ruling 2 the default test mode still re-raises, so the Err arm (session_thread.rs:458-474: registry
  removal before re-raise) stays reachable and stays in the code (sec. 2.5 (a)). The design drops RV9's in-process
  assertions (1153-1168: entry gone, payload is the closure's, a later thread registers at the same address) as
  "unobservable". They are observable in the default mode. Keep RV9 in process unchanged and add the child case
  `rv9` (abort) beside it; otherwise list it as a weakening for an OWNER ruling.
- P98a/b new form: "M waits for `started`, joins L, drops the timer". The old test drops the timer **while L unwinds**
  ("the drop waits in its disarm until the unwinding L has left the callback", b7bebecd bug98_panic_regress.rs:49):
  that concurrency (RunningAliveReset before RunGuard's notify) is what BUG-98 is about. Joining L first removes it.
  Required: drop `t` right after `started` (as before), then join L and assert its Err. Also `lp` must outlive `t`
  (the timer holds the base): own `lp` on M and lend it to L (scoped thread) or keep it in an Arc. Alternative under
  ruling 2: leave P98a/b unchanged (default re-raise keeps them passing, Miri included).

**MUST-4: DEV id `session.627` is taken.** Used on A106-C103 (DEVIATIONS.md:2454, session.rs:4791ff.), also A106-R05
and A106-D106; `session.628` is on A106-B104. Use the next free id at commit time (session.629 now). `session_thread.018`
is free on every A106 branch. Change the `[deviation: session.627]` markers in code forms 2.4 and 3 too.

**MUST-5: the child tests' parent must prove the child ran the case.** Add the check of log.rs:889-892: child stdout
contains `running 1 test` (a mistyped `--exact` path runs 0 tests and exits 0; with the SIGABRT assertion it would
still fail, but the message would mislead). TEST_F-made tests: take the exact path from `--list`, not by hand.

## SHOULD

1. **Leftover batch on unwind** (MUST-2 item 2, and the guard's second case 6621-6626): in `on_work_available`,
   iterate the batch through a guard whose Drop, when `std::thread::panicking()` and abort mode (always in production;
   the flag in tests), `mem::forget`s the rest instead of dropping it. Safe code; the process aborts next. It does not
   cover the panicking closure's own captures (item 2's first half, item 1).
2. Guard and test mode: with the guard's `panicking()` return (ruling 5) and the default re-raise, an in-process test
   whose session thread panics during a close now hangs where it returned Err. After the conversions no test does
   this on purpose; say so in sec. 2.4, and note that such a regression shows as a gate timeout, not a failure.
3. `# Safety` text (sec. 3): "Its post to the session loop is refused" holds only after the first close's guard
   (post_final, session_thread.rs:858-866). A second close posted before that is accepted and runs closeImplPart1
   again (undefined, as upstream). Say "if its post is refused ...".
4. S1: TR_ASSERT_MSG is a no-op in release (tr_assert.rs:40-56). S1 must branch on `cfg(debug_assertions)`: debug =
   SIGABRT with `assertion failed: tr_sessionClose: second close`; release = the second close returns within the bound
   and the first close (H1 released) completes. Run M4 in the release form too (ruling 4's release return is otherwise
   untested).
5. A3: `ev_loop::loop_of` takes a `usize` key and returns `Option<Arc<LoopCore>>` (ev_loop.rs:73); `readable_pair` is
   private to rw31f_ev_loop_unit.rs:53 (copy it). A3 pins the Rust `watch_fd` path through K7. Panics in callbacks that
   C calls (`extern "C"`: tr_utp.rs:225; peer_io.rs:2342, 2385, 2408, 2431; tr_dht.rs:392-450, 1032) abort at that
   boundary ("panic in a function that cannot unwind") before reaching the catch, without the BUG-109 line. Still a
   termination; say so in DEV session_thread.018.
6. T2/T3: under ruling 2 the old in-process forms keep passing; `PanicAfterJoin` keeps their assertions (below), so
   either is acceptable; the smaller diff is T2 unchanged + child T2b.
7. Mark `session_thread_panicked` `// [gap: Rust-only]` (house form for Rust-only items, cf. session.rs:6626).

## Verified (no change needed)

- **Coverage of the three callback kinds.** Queued closures: work event `ActiveEvent` closure (session_thread.rs:386-391)
  -> `on_work_available` -> `func()` (655-658), run by ev_loop `call` (ev_loop.rs:531-545) inside `event_base_loop` at
  612/622 inside the spawn closure. Timers: `call` -> handleTimer (b7bebecd timer_ev.rs:~380-410) -> callback. Socket
  callbacks: `dispatch_ready_events` -> K7 `catch_unwind(self.call(turn))` (ev_loop.rs:791) -> `fan_out_unwound` ->
  `resume_unwind` (793). Inline runs nest inside these. Production `catch_unwind` sites: only ev_loop.rs:791 (always
  re-raises) and session.rs:3456 (closer thread, field drops). No panic hook is set. Nothing swallows on the
  session-thread path.
- **cfg placement.** With MUST-1's form, a non-test build has no static and no branch: the `#[cfg(test)]` statement is
  removed, and the Err arm is `forget` + `session_thread_panicked()` only. No env read in production code.
- **Child mechanism.** The lib's tests use the default libtest harness (crates/libtransmission/Cargo.toml has no
  `harness = false`); re-exec with `--exact <path> --nocapture --test-threads=1` + env var is the log.rs:878-905
  precedent; shim/gtest.rs is not touched (TEST_F expands to an ordinary test fn). ASan child: `handle_abort` unset
  (design) gives plain SIGABRT.
- **Closer and ClosePromiseGuard.** With 2.4 the closer stays in `closed_future.wait()` until the abort; the guard is
  never dropped during an unwind on any other thread (a refused post drops it on a posting thread that is not
  unwinding).
- **Second-close return (ruling 4).** The refused closure captures two `SessionPtr`s and an `Instant` (session.rs:
  6671-6680): no Drop, nothing set or freed. The local `closed_promise` drops to Broken with no waiter. The session is
  not dereferenced. Nothing new leaks. TR_ASSERT debug form aborts (tr_assert.rs:89-95), so debug never returns.
- **Normal close.** Catch returns Ok; guard not panicking sets the promise; `posted == true` waits. Same path as today.

## Per-test: does the new form keep what it asserted?

| test | old assertions | new form keeps |
|---|---|---|
| RV9 | re-raise at drop; entry removed; payload identity; re-register at same address | **No** (MUST-3): keep in-process + add child |
| bug100 T2 | Err(`bug100-T2`) from close; config_dir_lock_ released | Yes: T2a (PanicAfterJoin, same field-49 drop path, C100-M1 still fails it) + T2b child |
| bug100 T3 | first panic returned, second caught; lock released | Yes: second panic from PanicAfterJoin |
| bug102 T5 | close released by guard on unwind; Err returned | Reversed on purpose (ruling 5); child: abort, no hang; G1 pins the guard (M3 not caught by T5) |
| P98a | timer drop concurrent with L's unwind is sound; re-raise at drop(st) | **No** as written (MUST-3): drop before join |
| P98b | same, `EvTimerHandle` | **No** as written (MUST-3) |

## Findings outside the task (report only)

- session.rs:4684 and 5470: `let _ = done_rx.recv()` ignores a dropped Sender, so `tr_sessionInit` / `tr_sessionSet`
  return as if done when their closure was dropped unrun or unwound (refused post, or a session-thread panic).
- DEV id collision: `session.627` on A106-C103/R05/D106 vs this design (MUST-4); the design's sec. 6 copied it.
