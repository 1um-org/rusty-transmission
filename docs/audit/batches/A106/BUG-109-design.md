# BUG-109: a panic on the session thread terminates the process (OWNER option U): design (109-D109), revision r3

Base: c637cc2f (branch A106-D109). Also read: A106-C98 b7bebecd (BUG-98, `RunningAliveReset`, `bug98_panic_regress.rs`),
the dead-thread review `5e33b343:docs/audit/batches/A106/BUG-102-dead-thread-close-review.md` and the design review
`75cdd9f9:docs/audit/batches/A106/BUG-109-design-review.md` (109-RD109). Read-only scan and design; no build, no run.
All lines are at c637cc2f unless a commit is named. The code is written on A106 after C100 is integrated: every place
is named by its function as well as its line, and the coder re-finds the line by the function.

## Revision r2 (OWNER rulings)

r1 (dd04d38c) had a catch at the spawn closure only. The review (75cdd9f9) asked for 5 MUSTs. The OWNER ruled:

1. **Review MUST-2: option (b) with (a) behind it.** (b) A panic hook, installed once (`std::sync::Once`) when the first
   session thread starts, chained AFTER the hook that was in place (that hook prints first), calls
   `std::process::abort` when the panicking thread carries the session-thread mark (a thread-local set at the top of
   the spawn closure). The abort happens inside the hook, before any unwinding: no destructor runs and no other thread
   goes on with a dying session. Panics on other threads are untouched. (a) The `catch_unwind` at the spawn closure
   stays as the backstop, for the case where the hook has been replaced later; it aborts too, with the same one line
   (one abort function). Record sentence: **this is the port's form of upstream's terminate (session-thread.cc:218).**
   0 unsafe. Sections 2.1, 2.2, 2.8.
2. **Review MUST-1: no switch in production.** In `cfg(test)` builds only, a static flag; the default is today's
   behaviour (re-raise; the hook is NOT installed). Only a child-process test sets the flag, as its first statement;
   the child knows it is the child from an env var read in test code only. The parent asserts death by SIGABRT and that
   the child printed `running 1 test`. Record steps: grep/nm show no flag symbol in a non-test build; the child cases go
   through the same abort function production uses. Sections 2.1, 5, 6.
3. **Review MUSTs 3-5.** RV9's in-process assertions (`session_thread.rs:1153-1168`) stay; P98a/P98b drop the timer
   before L is joined (`b7bebecd:bug98_panic_regress.rs:49`); the DEV id is `session.629`; the parent checks
   `running 1 test`. Section 1, 5, 6.
4. **Folded in: `tr_sessionInit` and `tr_sessionSet` ignore `done_rx.recv()` errors** (session.rs:4684, 5470). Own
   commit pair: an `Err` is handled with `TR_ASSERT_MSG` plus the function's existing error form. Section 3.2.
5. **Kept from r1:** ClosePromiseGuard does not set the promise during an unwind (section 2.4); tr_sessionClose's
   refused post is `TR_ASSERT_MSG` + return without drops, with the new `# Safety` text (section 3.1); three abort child
   cases (queued closure, timer callback, socket callback), a non-session-thread panic case, normal close unchanged
   (section 5).
6. Commit plan with tests first, files, DEV/PLAN text: section 6.

**What r2 changes against r1, in short:**
- The abort moves from the boundary (after the unwind) into the panic hook (before it). The boundary catch stays as the
  backstop. Review MUST-2's list of drops that ran before the abort (session lock guards, mpsc Senders, ev_loop
  `RunGuard`/`PollGuard`, ClosePromiseGuard) no longer runs on the production path (2.2).
- Test builds keep today's behaviour by default, so **no existing test changes form** (r1 converted 6). The track B
  blocker of r1 (5 tests in held files) is gone: the coder edits no file under `tests/` except one appended line in
  `src/tests/mod.rs` and the new test file (section 1).
- The ClosePromiseGuard no-set applies when the abort mode is on (production always; test builds only in a child).
  In a default test build the guard behaves as today (bug102 T5 keeps passing unchanged).
- r1's review SHOULD-1 (forget the rest of the batch on unwind) is not needed: in production nothing unwinds.
- The review's finding (`let _ = done_rx.recv()`) is folded in (section 3.2).

## Revision r3 (OWNER rulings Q1, Q2)

r3 is r2 plus the two rulings below and the complete list of unwind sites (r3.3). Line numbers: `c637cc2f` (the base
named above) and `A106` = `refs/heads/A106` at c68e8895 (the head the coder works on); where they differ both are given.

### r3.1 Q1: the `cfg(test)`-only test hook H2 (`init_hooks`) is accepted

H2 stays as in section 3.2: `#[cfg(test)] pub(crate) mod init_hooks` in `session.rs` (after `close_hooks`) and the one
`#[cfg(test)] init_hooks::run(&data.config_dir);` statement in initImpl's closure. Record steps (commit 5, output in
`BUG-109-note.md`):
- **Absent from non-test builds.** `grep -rn "init_hooks" crates/` : every hit is the `#[cfg(test)]` module, the
  `#[cfg(test)]` call statement, or `src/tests/bug109_regress.rs`. In the container, on a release build:
  `nm -C target/release/transmission-daemon | grep -c "init_hooks"` and
  `nm -A target/release/deps/liblibtransmission-*.rlib 2>/dev/null | grep -c "init_hooks"` both print 0 (same lines as
  the existing nm step for `SESSION_THREAD_PANIC_ABORTS`, section 6).
- **The tr_sessionInit `Err` test runs.** I1 (`tests::bug109_regress::i1_*`) is Linux-only, so it runs in the
  container: `cargo test -p libtransmission --lib tests::bug109_regress -- --list` lists it, and the run log shows
  `test tests::bug109_regress::i1_... ok` (head) after the base-of-commit-4 log shows it failing (debug: exit 0, no
  SIGABRT). The parent asserts `running 1 test` in the child's stdout, so a filtered-out child cannot pass.

### r3.2 Q2: the re-raise of a DNS task's panic on the session thread takes the same abort path

**Where.** `announcer_udp.rs:874` (same line at c637cc2f and at A106), in `tau_tracker::upkeep`:
`let addr = self.addr_pending_dns_[i].take().unwrap().get();`. `get()` is `shim::AsyncFuture::get`, which re-raises the
DNS task's panic with `std::panic::resume_unwind` at `shim/conc.rs:558` (A106; 550 at c637cc2f). The task was started
at `announcer_udp.rs:917` (`shim::async_launch`). `tau_tracker::upkeep` runs on the session thread (announcer upkeep
timer). `resume_unwind` does **not** call the panic hook, so under r2 this unwind passes the hook and reaches the
backstop: the drops between 874 and the spawn closure run before the abort (r2 section 4, row 4). r3 closes that path.

**Upstream (the rethrow, and where it reaches terminate).**
- `upstream/libtransmission/announcer-udp.cc:465-467`
  `dns = std::async(std::launch::async, [this, ipp_enum] { return mediator_.dns_lookup(ipp_enum, host_lookup, port.host(), log_name()); });`
  : an exception thrown by the lookup is stored in the future's shared state.
- `upstream/libtransmission/announcer-udp.cc:442` `if (auto const& addr = dns->get(); addr.has_value())`
  : `std::future::get` rethrows the stored exception ([futures.unique.future] `get`: "Throws: the stored exception, if
  an exception was stored in the shared state").
- The path to the thread function, with no `try`/`catch` on it (`grep -n "catch *(" libtransmission/session-thread.cc
  libtransmission/announcer-udp.cc libtransmission/announcer.cc libtransmission/timer-ev.cc`: no hit):
  `announcer-udp.cc:432` `tau_tracker::upkeep` <- `:714` `tracker.upkeep();` in `tr_announcer_udp_impl::upkeep` (`:710`)
  <- `announcer.cc:1626` `announcer_udp_.upkeep();` in `tr_announcer_impl::upkeep` (`:1611`) <- `announcer.cc:128`
  `upkeep_timer_->set_callback([this]() { this->upkeep(); });` <- `timer-ev.cc:141-143`
  `static void onTimer(evutil_socket_t, short, void* vself) { static_cast<EvTimer*>(vself)->handleTimer(); }` (a libevent
  C callback, `event_new` at `timer-ev.cc:165`) <- `event_base_loop(evbase, EVLOOP_NO_EXIT_ON_EMPTY);`
  (`session-thread.cc:253`) in `session_thread_func`, the function of `thread_ = std::thread(...)` (`session-thread.cc:164`).
- An exception leaving a `std::thread`'s function calls `std::terminate` ([thread.thread.constr]); with no matching
  handler anywhere "whether or not the stack is unwound before this invocation of std::terminate is
  implementation-defined" ([except.handle]/9), and libstdc++/libc++ terminate in the search phase, without unwinding
  (an exception that meets libevent's C frames, built without unwind tables, ends the same way). So upstream's rethrow at
  `announcer-udp.cc:442` terminates the process at the throw, before any destructor of the session thread runs: the same
  end as the hook path of r2, not the backstop path.

**Code form (0 unsafe).** One new function in `session_thread.rs`, next to `session_thread_panicked`; the one
`resume_unwind` in `shim/conc.rs` calls it:

```rust
// [gap: Rust-only] BUG-109 (r3): `resume_unwind` does not run the panic hook. A payload re-raised on the marked session
// thread in abort mode takes the hook's path instead (no unwind, the one abort function); any other thread, or a test
// build with the flag off: `resume_unwind` as before
pub(crate) fn resume_unwind_or_abort(payload: Box<dyn std::any::Any + Send>) -> ! {
    if session_thread_panic_aborts() && SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {
        // the payload is never dropped (its Drop could panic again), as at the backstop
        std::mem::forget(payload);
        session_thread_panicked();
    }
    std::panic::resume_unwind(payload)
}
```

`shim/conc.rs:558` (`AsyncFuture::get`), the line becomes
`.unwrap_or_else(|payload| crate::session_thread::resume_unwind_or_abort(payload))`; its comment `SHIM-B6: rethrow the
task's own panic payload (as C++ future::get rethrows the exception)` gets "; on the session thread the rethrow ends the
process at once, as upstream's rethrow reaches std::terminate (BUG-109, DEV session_thread.018)". Notes:
- The mark check is needed here (the hook checks only the mark because it is installed only in abort mode; this
  function runs in every mode). `session_thread_panic_aborts()` is the constant `true` in a non-test build.
- Fixing it in `AsyncFuture::get` rather than at `announcer_udp.rs:874` covers every `get()` on the session thread with
  one line; 874 is the only such call in production code today (r3.3). `announcer_udp.rs` is not edited.
- The DNS task's own panic runs the hook on the DNS worker thread (no mark): the previous hook prints its message and
  the worker ends as before; the abort happens when the session thread calls `get()`.
- Default test builds: unchanged (`resume_unwind`). The shim tests `future_get_rethrows_task_panic_payload`
  (conc.rs:593-598) and `async_get_rethrows_task_panic` (conc.rs:803-806) run on test threads and keep passing.
- Off the session thread (makemeta `get()` in `transmission-create`, `utils/src/create.rs:638`, and in tests): no
  mark, `resume_unwind` as before.

**New child test D1** and an N1 extension (table in section 5); mutations M8, M9.

### r3.3 The complete list of unwind sites (refs/heads/A106 at c68e8895)

Grep (exact): `git grep -n -E 'resume_unwind|catch_unwind|AssertUnwindSafe' refs/heads/A106 -- crates tools`
(`panic::catch_unwind` is matched by `catch_unwind`). 77 lines: 14 in `tools/advisory-db/` (RustSec advisory text,
not code), 63 in code. Comment-only and `use` lines are counted in the 63 and named below. "After BUG-109" means after
r3's code.

**Production code (compiled into non-test builds): 5 sites in `crates/`, 3 in `tools/difftest/` (8 sites, 11 lines).**

| # | site (A106 file:line) | thread that runs it | after BUG-109 |
|---|---|---|---|
| P1 | `ev_loop.rs:804` `catch_unwind` + `:806` `resume_unwind` (K7, fd fan-out in `dispatch_ready_events`; 791/793 at c637cc2f) | The thread that runs the loop: in production the session thread (also test threads running a bare `EvLoop`) | Unchanged (track C file). On the session thread in abort mode the panic already ran the hook, which aborted, so the catch is never reached. Reached only on the backstop path (hook replaced): the re-raise unwinds to the spawn closure's backstop, which aborts (r2 2.2 residual, B1). Not a "re-raise past the hook" of a fresh payload. No fix. |
| P2 | `session.rs:3467` `catch_unwind` in `tr_session_drop_fields!` (per-field drops; comment at `:3462`) | The closer (the thread in `tr_sessionClose`; `TR_ASSERT(!session->am_in_session_thread())` at `session.rs:6741`) | Unchanged. Not the session thread; no mark. |
| P3 | `session.rs:6815` `resume_unwind` of the first field-drop panic (comment at `:6790`; 6705 at c637cc2f) | The closer | Unchanged. In production a session-thread panic never reaches it (aborted); a panicking field drop still does. |
| P4 | `session_thread.rs:473` `resume_unwind` in `Drop for tr_session_thread_impl` (the join result) | The thread that drops `session_thread_`: the closer at field 49, or a test thread | Unchanged. In production unreachable from a session-thread panic (the process aborted); default test builds keep it (RV9, bug100 T2/T3). |
| P5 | `shim/conc.rs:558` `resume_unwind` in `AsyncFuture::get` (550 at c637cc2f) | The caller of `get()`: **the session thread at `announcer_udp.rs:874`** (DNS of UDP trackers); the main thread of `transmission-create` (`utils/src/create.rs:638`, makemeta); test threads (`makemeta_test.rs`, `p6_ue_regress.rs:45`, `daemon/tests/rw31e_daemon.rs:506`, conc.rs tests) | **Fixed in this unit (r3.2):** `resume_unwind_or_abort`. On the marked session thread in abort mode: forget + `session_thread_panicked()` (abort, no unwind). Every other thread: `resume_unwind` as before. Child test D1. |
| P6 | `tools/difftest/src/main.rs:226` `catch_unwind` per input file | Main thread of `difftest`; no session | Unchanged. |
| P7 | `tools/difftest/src/bin/difftest-lib.rs:397` `catch_unwind` per input line | Main thread of `difftest-lib`; no session (mode `dht` only calls `tr_evthread_init`) | Unchanged. |
| P8 | `tools/difftest/src/bin/difftest-peer.rs:489` `catch_unwind` per input file | Main thread of `difftest-peer`. In session mode the work is posted to the session thread by `on_session` (`difftest_peer/session_modes.rs:85-108`), which waits with a timeout and then `harness_abort`s | The main thread's catch is unchanged. A panic inside a posted closure (session thread) now aborts at once with the BUG-109 line (after the difftest hook, common.rs:37-42, recorded it) instead of timing out into `harness_abort`: same end (process abort), sooner; the C++ driver (`driver_peer_session.inc:19`) terminates there too. No `STATUS PANIC` record is produced for it, before or after. No fix. |

By thread (production): session thread 2 (P1, P5 via 874), closer 3 (P2, P3, P4), main thread of a tool 4 (P5 via
create.rs, P6, P7, P8; P8 also posts to a session thread), curl thread 0, verify thread 0, daemon threads 0.
**Sites that re-raise on the session thread past the hook: P5 only** (fixed here). P1 re-raises on the session thread
only a payload that has already run the hook. The new backstop in the spawn closure (r2 2.1) has a `#[cfg(test)]`
`resume_unwind` for the default test mode only.

**Test-only code (`#[cfg(test)]` modules, `src/tests/` under `#[cfg(test)] mod tests` at lib.rs:543-545,
`shim::gtest` under `#[cfg(test)]` at shim/mod.rs:11): 52 lines.** In a test build the flag is off and the hook is not
installed, so all of these behave as today; none sets the flag (only `bug109_regress.rs` does).

| file (A106) | lines | thread |
|---|---|---|
| `session_thread.rs` (tests module from 924) | 1150 catch (RV9 `drop(st)`) | test thread |
| `shim/conc.rs` (tests from 571) | 595 catch | test thread |
| `shim/fmt.rs` (tests from 1605) | 1754, 1763, 1780 catch | test thread |
| `shim/fmt_libtests.rs` (`#[cfg(test)]` at fmt.rs:2006) | 7 `use`, 24 catch | test thread |
| `shim/gtest.rs` (harness) | 10 `use`, 626 catch, 668 resume, 863 catch, 1185 catch, 1197 catch | test thread (harness) |
| `tests/b67_sh_golden.rs` | 13 `use`, 111, 642, 1126, 1131, 1137, 1252, 1257, 1280 catch | test thread |
| `tests/bug95_regress.rs` | 117 catch | a plain spawned thread |
| `tests/bug97_regress.rs` | 45 catch | **session thread** (inside a posted closure) |
| | 72 resume | test thread |
| `tests/bug98_panic_regress.rs` | 2 comment; 52, 79 catch (`drop(st)`) | test thread |
| `tests/bug99_regress.rs` | 172 catch, 226 catch, 237 resume (inside 172's catch) | **session thread** (posted closure) |
| `tests/bug100_regress.rs` | 58, 160 catch (model drops); 242 catch (closer); 280 comment | test thread / spawned closer |
| `tests/bug102_regress.rs` | 242 catch (spawned closer), 365 catch | spawned closer / test thread |
| `tests/handshake_test.rs` | 1000 catch | **session thread** (posted closure) |
| | 1003 resume | test thread |
| `tests/rw31c_peer_io.rs` | 93 catch | **session thread** (posted closure) |
| | 102 resume | test thread |
| `tests/rw31f_ev_loop_unit.rs` | 37 resume (watchdog join) | test thread |
| | 91 catch (in `extern "C" on_ctx`) | case thread running a bare `EvLoop` (no mark) |
| | 137, 189 catch | case thread |
| `tests/rw31f_loop_cases.rs` | 51 resume (watchdog join) | test thread |
| `tests/shim_demo.rs` | 96 catch | test thread |
| `tests/utils_test.rs` | 801 catch | test thread |
| `tests/p02f_rapidjson_prettywritertest.rs` | 13 `use`, 60 catch | test thread |
| `tests/p02f_rapidjson_writertest.rs` | 19 `use`, 85 catch | test thread |

The four session-thread catches (bug97:45, bug99:172/226/237, handshake:1000, rw31c:93) would be pre-empted by the
hook in abort mode; they never run in abort mode (flag off in their test process), as r2 section 1 states.
Count check: 11 production lines + 52 test lines = 63.

## Upstream

- `libtransmission/session-thread.cc:164` `thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());`
- The thread function runs `event_base_loop` (`:253`, `:259`), and the loop runs the queued closures (`func();` at
  `:281` in `on_work_available`; `:218` is the inline `run`), the timers and the socket callbacks.
- In C++, an exception that leaves the function of a `std::thread` calls `std::terminate` ([thread.thread.constr]/4).
  An exception that reaches libevent's C frames terminates too. With no handler on the way, the implementation may (and
  libstdc++/libc++ do) call terminate without unwinding: no destructor runs. Upstream never has a dead session thread and
  a live process, and never runs the session thread's destructors after an escaping exception. The hook of r2 gives the
  same: abort at the panic, before the unwind.

## 1. Scan: tests that panic on the session thread on purpose, or rely on its panic being re-raised

Searched: every `catch_unwind` / `resume_unwind` / `should_panic` / `panic!(` / `set_hook` / `take_hook` in
`crates/*/src`, `crates/*/tests`, `*_test.rs`, the rw31f/rw31d goldens and the daemon tests, plus the BUG-98 branch.
No code under `crates/` sets or takes a panic hook (shim/gtest.rs included); `tools/difftest/src/common.rs:37-42` (`install_panic_hook`) does, without chaining (r4 M2: it records the message for `STATUS PANIC` records; called first in `main` at `difftest-peer.rs:460`, `difftest-lib.rs:371`, `main.rs:209`, so it is the hook in place before any session thread exists and ours chains after it). No `panic =` profile exists in any Cargo.toml.

**r2: no existing test changes form.** In a test build the flag is off by default: the hook is not installed, the
boundary catch re-raises (`resume_unwind`), the thread ends with `Err` as today, and ClosePromiseGuard sets the
promise during an unwind as today. Every test below keeps passing as it is:

| test (file:lines) | why unchanged under r2 |
|---|---|
| RV9 `rw31f_s4c_rv9_panicked_session_thread_is_removed_from_the_registry`, `session_thread.rs:1124-1172` | Default mode: the closure's panic unwinds to the boundary, is re-raised, the thread ends with Err, `Drop for tr_session_thread_impl` removes the entry and re-raises (458, 472-474). All in-process assertions (1150-1168: re-raise, entry gone, payload identity, re-register at the same address) stay and keep their meaning (review MUST-3). The abort form is pinned beside it by A1 (section 5). |
| bug100 T2 `bug100_close_with_panicking_session_thread_releases_config_dir_lock`, `bug100_regress.rs:207-237` | Default mode: the timer panics after the close promise; the field-49 join re-raises as today. |
| bug100 T3 `bug100_second_panicking_field_is_caught_not_aborted`, `bug100_regress.rs:239-287` | Same path as T2. (D-19064's later "a second panicking field drop aborts" belongs to that unit, not to BUG-109.) |
| bug102 T5 `bug102_panicking_late_done_still_releases_close`, `bug102_regress.rs:222-268` | Default mode: the guard is dropped during the unwind and sets the promise as today (2.4 applies the no-set only in abort mode). The abort-mode form is pinned by G1 and A4 (section 5). |
| P98a `p98a_drop_of_a_timer_whose_callback_panicked`, `b7bebecd:bug98_panic_regress.rs:31-58` | Default mode, as on A106-C98. The timer is dropped at :49, while L (the session thread) unwinds, before L is joined by `drop(st)` at :51: the BUG-98 concurrency stays under test, Miri (SB and TB) included (review MUST-3, OWNER ruling 3). |
| P98b `p98b_handle_drop_after_a_panicking_callback`, `b7bebecd:bug98_panic_regress.rs:60-84` | Same: `drop(t)` at :78, before `drop(st)` at :79. |
| bug97, bug99 `with_cache_taken`, handshake `rw32_on_loop`, rw31c `on_loop` | Catch inside the posted closure, re-raise on the test thread. In a test build the hook is not installed, so the inner catch works as today. (In a production build the hook would abort at such a panic; no production code catches on the session thread: 2.8.) |
| rw31f `ev_loop_poll_restored_after_panicking_callback`, `rw31f_ev_loop_unit.rs:125-200` | Loop run by a test thread (not marked); K7 (ev_loop.rs:791-794) unchanged. |
| f102a, R1 (`session_thread.rs:1185-1232`), `bug100_miri_model.rs` | No panic on the passing path; no session thread (model). r1's finding F5 (a failing assertion in a session-thread closure aborts the test binary) is void under r2: in a test build it unwinds as today. |

Integration tests (`crates/libtransmission/tests/log_queue.rs`) and daemon tests (`crates/daemon/tests/*`) link the
non-test library, i.e. the production form: the hook is installed at their first session thread. None of them panics
on a session thread or catches on one (grep: no `catch_unwind`/`should_panic` under either `tests/` directory), so they
need no flag. A regression that panics there now aborts the test binary instead of hanging it: still a failure, found
sooner.

Order with BUG-98: independent. P98a/b need no change whether A106-C98 lands before or after BUG-109.

## 2. The code form

### 2.1 Session thread: mark, hook, backstop, one abort function (`session_thread.rs`)

Place: `tr_session_thread_impl::new` (358), the spawn at 394-402 (`//|` :164 at 394 stays above the code). New items
sit next to `session_thread_func` (563) in the same file. Code after:

```rust
//|         thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());
        let evbase = this.event_base();
        // [deviation: session_thread.004]
        // the event base is only used by the new thread; the shared state behind the Arc is used by it only through its locks and atomics
        let args = (std::sync::Arc::clone(&shared), shim::SendPtr::new(evbase));
        // [deviation: session_thread.018] BUG-109 (OWNER, option U): this is the port's form of upstream's terminate
        // (session-thread.cc:218): an exception that leaves the session thread's function, or a libevent callback, ends
        // the process. The thread is marked first; the panic hook (installed once) aborts on a marked thread before any
        // unwind, so no destructor runs and no other thread goes on with a dying session. The catch below is the
        // backstop for a hook replaced later: it aborts with the same line.
        this.thread_ = Some(std::thread::spawn(move || {
            install_session_thread_panic_hook();
            SESSION_THREAD_MARK.with(|m| m.set(true));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let (p, e) = args;
                tr_session_thread_impl::session_thread_func(&p, e.get())
            }));
            if let Err(payload) = r {
                // BUG-109 test builds only: the default is today's re-raise (the thread ends with Err, the destructor's
                // join re-raises); a child-process test turns the flag on first and then reaches the line below
                #[cfg(test)]
                if !session_thread_panic_aborts() {
                    std::panic::resume_unwind(payload);
                }
                // the payload is never dropped (its Drop could panic again, outside this catch)
                std::mem::forget(payload);
                session_thread_panicked();
            }
        }));
```

New items (same file, after `impl tr_session_thread_impl { fn session_thread_func .. }`):

```rust
// [gap: Rust-only] BUG-109: set at the top of the session thread's spawn closure; read by the panic hook only
thread_local! {
    static SESSION_THREAD_MARK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// [gap: Rust-only] BUG-109 test builds only: off by default (today's re-raise, no hook). Set only by a child-process
// test, as its first statement, before it creates a session thread (process-global: set in the test process it would
// make any other test's session-thread panic abort the whole binary). Absent from a non-test build.
#[cfg(test)]
pub(crate) static SESSION_THREAD_PANIC_ABORTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// [gap: Rust-only] BUG-109: whether a session-thread panic ends the process. Always true in a non-test build (no
// switch in production); the test flag above in a test build.
// (two definitions: a `#[cfg]` on a tail expression does not compile)
#[cfg(not(test))]
#[inline(always)]
pub(crate) fn session_thread_panic_aborts() -> bool {
    true
}
#[cfg(test)]
pub(crate) fn session_thread_panic_aborts() -> bool {
    SESSION_THREAD_PANIC_ABORTS.load(std::sync::atomic::Ordering::SeqCst)
}

// [gap: Rust-only] BUG-109: chains a hook after the one in place (which prints the panic message first); on a thread
// with the session-thread mark it aborts before the unwind. Other threads: the previous hook only, then the unwind goes
// on as before. Installed once per process; in a test build only once the flag is on (the Once is not consumed before).
fn install_session_thread_panic_hook() {
    static HOOK: std::sync::Once = std::sync::Once::new();
    if !session_thread_panic_aborts() {
        return;
    }
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            previous(info);
            // try_with: false while the thread's locals are being destroyed (a panic there aborts in std anyway)
            if SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {
                session_thread_panicked();
            }
        }));
    });
}

// [gap: Rust-only] BUG-109: the one line naming the session thread, then abort (std::terminate's default handler is
// std::abort). The only abort of BUG-109: the hook and the backstop both call it. The write error is ignored on purpose
// (eprintln! would panic on a closed stderr); the process aborts next (as D-1612).
fn session_thread_panicked() -> ! {
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr(),
        "transmission: a panic on the session thread ({:?}); aborting the process (upstream: std::terminate)",
        std::thread::current().id()
    );
    std::process::abort()
}
```

- **0 unsafe**: `thread_local!`, `Once`, `take_hook`/`set_hook`, `catch_unwind`, `forget`, `writeln!`, `abort` are safe.
- `set_hook`/`take_hook` panic only when called from a panicking thread; the install runs first thing on a new thread,
  which is not panicking. That is why it is in the spawned closure, not on the constructing thread (a constructor
  called from a `Drop` during an unwind would otherwise panic there).
- `resume_unwind` does not run the hook again. In the default test mode the drop of `args` still happens inside the
  catch, as in r1; the thread then ends with `Err` exactly as today.
- In a non-test build the `#[cfg(test)]` statement is removed: the `Err` arm is `forget` + `session_thread_panicked()`
  only, and `session_thread_panic_aborts()` is the constant `true` (the install's early return folds away). No env read
  in production code.
- Install race (recorded only): `take_hook` + `set_hook` is not one atomic step; a hook set by another thread between
  the two is overwritten. No code in `crates/` sets a hook (section 1); `tools/difftest` replaces the hook (without chaining) once, first in `main`, before any session thread exists, so ours chains after it (r4 M2). If `install_panic_hook` were called after a session exists, the backstop path applies (B1).
- Option (SHOULD NOT, recorded only): name the thread (`thread::Builder::new().name("tr-session")`). Builder's spawn
  returns `io::Result`, which changes the constructor's failure form. The `ThreadId` in the line is enough.

### 2.2 Timers, socket callbacks, inline runs: covered by the mark

Everything the session thread runs is on the marked thread: `tr_evthread_init` (576), the ToggleLooping once (602), the
steady loop (612) and the shutdown loop (622) of `session_thread_func`, the final `toggle_looping` (625), the queued
closures (`on_work_available`, 655-658, as the work event's callback), every timer (`EvTimer::handleTimer` via ev_loop
`call`, ev_loop.rs:531-545), every socket/fd callback (`dispatch_ready_events`, ev_loop.rs:744-805), and inline runs
nested in any of them (ev_loop.rs:537-539; `SessionLoops::run` inline, session_thread.rs:895-897). A panic in any of
them calls the hook at the `panic!` itself, before the first frame unwinds.

**What runs before the abort (review MUST-2), r2:** on the production path (hook in place) only the previous hook (the
message) and the BUG-109 line. None of the review's list runs: no session lock guard is released (e.g. initImpl's
`lock`, session.rs:4659-4677), no mpsc Sender in the closure or in the rest of the batch (`work_queue` in
`on_work_available`) is dropped, ev_loop's `RunGuard` (ev_loop.rs:322-328) and `PollGuard` (330-343) are not dropped,
ClosePromiseGuard is not dropped. Waiters on other threads (`tr_sessionInit`, `tr_sessionSet`, the daemon's raw-speed
read daemon.rs:462-474, D-19064's form-B add waiter, the curl thread's clamp/webseed session lock) stay blocked until
the abort ends the process.

Panics in callbacks that C calls through `extern "C"` (tr_utp.rs:225; peer_io.rs:2342, 2385, 2408, 2431;
tr_dht.rs:392-450, 1032): the hook runs at the `panic!`, before the unwind reaches the non-unwinding boundary, so these
too abort with the BUG-109 line (r1's review SHOULD-5: they no longer abort silently with "panic in a function that
cannot unwind").

**Residual (backstop path only):** if user code replaces the hook after the first session thread started
(`set_hook` without chaining the one it replaces), a session-thread panic unwinds to the backstop. The drops of the
review's MUST-2 list then run on the dying thread before the abort, as in r1. ClosePromiseGuard still does not release
the closer (2.4). Nothing in the crates replaces the hook; B1 (section 5) pins the backstop.

### 2.3 BUG-98's `RunningAliveReset` (A106-C98 timer_ev.rs:364-377, 404-406): kept

Still needed: loops not run by the session thread still unwind out of handleTimer (`EvLoop`s driven by test threads,
`rw31f_ev_loop_unit.rs`), and in a default test build the session thread itself still unwinds (P98a/b). On the
production session thread the hook aborts before handleTimer is left, so the reset does not run there.

### 2.4 ClosePromiseGuard (session.rs:6628-6636; made at 6598 in `closeImplPart2`, posted at 6623): no set during an unwind in abort mode

Who can drop the guard while panicking: only the session thread, unwinding (a panic in web_'s or ip_cache_'s drop in
`closeImplPart2`'s tail, 6598-6619, or the guard's queued closure dropped unrun with an unwinding batch). A refused
post drops it on the posting thread, which is not unwinding.

- **Production:** the session thread never unwinds when the hook is in place, so the guard is never dropped during an
  unwind. On the backstop path (2.2) it is, and setting the promise would let `tr_sessionClose` start the member drops
  on the closer while the session thread still unwinds (a data race until the abort). Hence the no-set.
- **Test builds:** default mode keeps today's set (bug102 T5 unchanged, section 1). In abort mode (child) the no-set
  applies (G1, A4).

```rust
impl Drop for ClosePromiseGuard {
    fn drop(&mut self) {
        // [deviation: session.629] BUG-109: dropped during an unwind, the guard is on the session thread, which aborts
        // next (the backstop of session_thread.018); the promise stays unset, so tr_sessionClose never starts the member
        // drops beside the unwind. Test builds with the abort flag off keep the set (today's re-raise path).
        if std::thread::panicking() && crate::session_thread::session_thread_panic_aborts() {
            return;
        }
        // SAFETY: (unchanged)
        unsafe { (*self.0.get()).set_value(()) };
    }
}
```

For G1 (section 5) the struct gets a test-only constructor (no visibility change in production):
`#[cfg(test)] impl ClosePromiseGuard { pub(crate) fn new_for_test(p: *mut shim::Promise<()>) -> Self { Self(SessionPtr::new(p)) } }`
and `struct ClosePromiseGuard` becomes `pub(crate) struct` (the field stays private).

The comments at 6595-6597 (`[deviation: session.621] ... sets the promise during the unwind (tr_sessionClose goes on and
re-raises the panic at session_thread_'s join)`) and 6620-6622 (`the guard also sets it if that closure is dropped unrun
(a panic on the session thread)`) get: "in production a panic there aborts the process (BUG-109); the set during an
unwind remains for test builds with the abort flag off". The refused-post path (bug102b T6/T7) and the drain at field 49
(session_thread.rs:483-485) do not unwind and are unchanged.

Second-guess check, the default test mode plus the no-set: they never meet, because the no-set needs the flag. A future
test that turns the flag on in process would make a closing session hang where it returned Err (review SHOULD-2); the
flag's comment forbids that, and only `bug109_regress.rs` sets it (grep step, section 6).

### 2.5 BUG-100's per-field drop (session.rs:3452-3461, 6687-6707): kept

In production the field-49 join re-raise (`Drop for tr_session_thread_impl`, session_thread.rs:458, 472-474) is
unreachable from a session-thread panic (the process has aborted). It stays reachable in default test builds (T2, T3,
RV9) and stays in the code: `JoinHandle::join` returns `Result`; the per-field `catch_unwind` serves the other fields
(`rpc_server_`'s debug assertion rpc_server.rs:637-650, T3's maker); D-697. DEV row session.618 gets one sentence: "in a
production build a panic on the session thread no longer reaches field 49: it aborts the process (BUG-109); the
re-raise remains for a panicking field drop and for test builds".

### 2.6 ev_loop.rs catch at 791-794 (K7, fd fan-out): no ev_loop.rs edit

On the production session thread the hook aborts before K7's catch is reached. On other loops (tests) K7 is what
`rw31f_ev_loop_unit.rs:155-196` pins. **No ev_loop.rs edit**; the file stays with track C.

### 2.7 What the BUG-102 dead-thread review becomes under U

There is no dead session thread with a live process in production. M1-M5, S1 and S3 of that review are not built.
M6 (the second close) survives as section 3.1.

### 2.8 The hook is process-global: what it does not change

- **Non-session threads** (the caller's threads, the curl and verify threads, test threads, `async_launch` workers):
  the mark is false (thread-locals start false; only the session spawn closure sets it). The hook calls the previous
  hook and returns; the unwind and every `catch_unwind` on that thread behave as before. N1 (section 5) runs this in a
  child with the hook installed.
- **Production code that catches on the session thread:** none would be defeated. The production `catch_unwind` sites
  are ev_loop.rs:791 (K7, re-raises at once: the abort comes sooner, same end) and session.rs:3456 (`tr_sessionClose`'s
  per-field drops, on the closer: `tr_sessionClose` asserts it is not on the session thread, 6662). The remaining
  `catch_unwind`s under `src/` are test code (shim/fmt_libtests.rs, shim/fmt.rs tests, shim/conc.rs:587 test,
  shim/gtest.rs). r3: the complete list, with `resume_unwind` and the tools, is r3.3.
- **The test harness:** in a unit-test build the hook is never installed in the test process (flag off), so libtest and
  shim/gtest.rs (`catch` at gtest.rs:626, 863, 1185, 1197) see exactly the hook they see today; shim/gtest.rs is not
  touched. In a child (flag on) the chained previous hook is libtest's default hook, so the panic message still goes
  to the test's output (with `--nocapture`, stderr). In integration and daemon test binaries (production form) the hook
  is chained the same way and changes nothing for their test threads.
- **A user hook installed later:** `set_hook` replaces ours; a session-thread panic then unwinds to the backstop, which
  aborts with the same line (2.2 residual; B1). A user hook that chains the previous one (`take_hook` first) keeps ours
  in the chain and the abort happens before the unwind.
- **A user hook installed earlier:** it is the "previous" hook; it runs first for every panic, as before. `tools/difftest`'s `install_panic_hook` (common.rs:37-42, non-chaining `set_hook`) is such a hook: a main-thread panic (unmarked) still reaches its recorder, so the `STATUS PANIC`/`PANICMSG` records are kept because ours chains after it; a session-thread panic records, then prints our line, then aborts. The difftest-peer differential gate checks the chain (a non-chaining install of ours would break its `PANICMSG` records).

## 3. Wait results of session-thread posts

### 3.1 tr_sessionClose: a refused post is only a second close

In production a session loop never dies with the process alive, so `SessionLoops::run` (session_thread.rs:882-905)
returns false off the session thread only for:
- **Closed**: the entry was closed by `SessionLoops::post_final` (858-866), i.e. a second tr_sessionClose after the first
  close's guard was posted;
- **Miss**: no entry, i.e. a close of a freed or never-registered session.

Both are contract breaches. **Neither may reach the member drops** (double free). D-19064's ruling "a refused post skips
the wait and goes to the drop" (made for the dead-thread case) becomes "a refused post skips the wait and returns
without touching the session" (OWNER ruling 5). `TR_ASSERT_MSG` is a no-op in release (tr_assert.rs:47-56, finding F1),
hence the assert plus an early return:

- `session.rs:1645-1651`, next to `tr_session::run_in_session_thread`: a twin that keeps the bool (the callers that
  ignore it do not change):
  ```rust
  // [deviation: session.629] BUG-109: run_in_session_thread that returns whether the closure ran or was queued
  #[must_use]
  pub(crate) unsafe fn run_in_session_thread_r<Func: Send + 'static, Args: crate::session_thread::tr_session_thread__Args<Func> + Send + 'static>(this: *mut tr_session, func: Func, args: Args) -> bool {
      crate::session_thread::SessionLoops::run(this as usize, Box::new(move || Args::apply(func, args)))
  }
  ```
- `tr_sessionClose` (6659), the post and the wait (6669-6682):
  ```rust
    // [deviation: session.629] BUG-109: a session loop never dies with the process alive (session_thread.018), so a
    // refused post is a second tr_sessionClose of the same session (closed by the first close's guard, or freed): a
    // contract breach (# Safety). It never reaches the member drops (a double free): debug builds abort, release
    // builds return without touching the session (upstream would use the freed session_thread_)
    // SAFETY: the pointers wrapped above stay live until the session-thread closure has completed, as upstream
    let posted = unsafe { tr_session::run_in_session_thread_r(session, move || ..closeImplPart1.., ()) };
    TR_ASSERT_MSG!(posted, b"tr_sessionClose: second close of the same session");
    if !posted {
        return;
    }
    closed_future.wait();
  ```
  A refused closure is dropped on the caller (`SessionLoops::missed`, session_thread.rs:825-828). Its captures are two
  `SessionPtr`s and an `Instant`: no `Drop`, nothing set or freed. The local `closed_promise` drops unset with no waiter.
- `# Safety` (doc comment above `tr_sessionClose`, 6657): replace the last sentence ("A second, concurrent
  tr_sessionClose is excluded: its post is refused after the first close's guard and it would wait forever.") with
  (review SHOULD-3 wording):
  > The session is consumed: a second tr_sessionClose of the same session, concurrent with the first or after it, is a
  > contract breach. If its post to the session loop is refused (the first close's guard has closed the loop, or the
  > session is gone), a debug build aborts (assertion) and a release build returns at once without touching the
  > session; a second close posted before the first close's guard is undefined, as upstream. A panic on the session
  > thread aborts the process (BUG-109), so a close never meets a dead session thread.

### 3.2 Folded in: tr_sessionInit and tr_sessionSet ignore a dropped done Sender (own commit pair)

Today, and their existing error forms:
- **`tr_sessionInitWithRPCCallback`** (4594; `tr_sessionInit` 4586 delegates to it): posts initImpl (4652-4677,
  `run_in_session_thread`), then `let _ = done_rx.recv();` (4684) and `return session;` (4687). Its only error form is
  `TR_ASSERT!(client_settings.holds_alternative::<tr_variant__Map>())` (4599): debug abort, release nothing. It has no
  null or error return (upstream neither); callers use the pointer at once (daemon.rs:846, test fixtures). On `Err` today
  it returns a session whose initImpl never ran or stopped half way.
- **`tr_sessionSet`** (5443): posts `setSettings` (5455-5468), then `let _ = done_rx.recv();` (5470), returns `()`. No error
  form beyond the `# Safety` contract (no assert, no return value). On `Err` today it returns as if the settings had been
  applied.

When `recv` returns `Err`: the closure was dropped without sending, i.e. refused and dropped on the caller
(`SessionLoops::missed`), or dropped by an unwind on the session thread. In production the unwind case cannot happen
with the hook in place (the process aborts first; on the backstop path it aborts right after). A refusal of
tr_sessionInit's post cannot happen (the loop was registered by the constructor, session.rs:8315, and nothing closed
it). A refusal of tr_sessionSet's post is a contract breach (a session whose close has begun).

Form (assert, then the function's existing return):
```rust
    // tr_sessionInitWithRPCCallback, at 4684:
    drop(lock);
    // [deviation: session.630] BUG-109 (folded in): `done` is dropped unsent only if initImpl's closure was refused or
    // unwound (a panic on the session thread: in production the process has aborted); upstream's wait has no such case.
    // Debug builds abort; release builds return the session as before (the function has no error return)
    let done = done_rx.recv().is_ok();
    TR_ASSERT_MSG!(done, b"tr_sessionInit: initImpl's closure was dropped without running to its end");
    return session;

    // tr_sessionSet, at 5470:
    // [deviation: session.630] BUG-109 (folded in): `done_tx` is dropped unsent only if the closure was refused (the
    // session's close has begun: a contract breach) or unwound; debug builds abort, release builds return (as before)
    let done = done_rx.recv().is_ok();
    TR_ASSERT_MSG!(done, b"tr_sessionSet: the settings closure was dropped without running");
```
The `//|` lines (`data.done_cv.wait(lock);`, `done_future.wait();`) stay above. 0 unsafe.

How a test produces each `Err` deterministically (section 5, I1 and T1):
- **tr_sessionSet, refused post:** the BUG-102 test hook H1 (`close_hooks::set`, session.rs:6714-6734) runs on the
  closer after `closed_future.wait()`, i.e. after `post_final` closed the entry. A `tr_sessionSet(session, &settings)`
  from inside the H1 closure is refused on that thread (`SessionLoops::run` -> `missed`), the closure and its
  `done_tx` are dropped there, and `recv` returns `Err` at once. The session's memory is still live at H1 (before the
  first member drop). No timing involved.
- **tr_sessionInit, dropped post:** a refusal is impossible (above), so the closure is unwound instead, in the default
  test mode (flag off: no hook, the session thread unwinds and drops `data`, hence `done`). New test hook H2, the same
  shape as `close_hooks` and also `#[cfg(test)]` only: `pub(crate) mod init_hooks` with `set(config_dir: &[u8], f)` and
  `run(config_dir: &[u8])`, keyed by the config dir (tests run in parallel; a sandbox dir is unique), entry removed when
  taken; called as the first statement of initImpl's closure in `tr_sessionInitWithRPCCallback` (after `let session = session_p.get();` at 4653, before
  `initImpl_head`): `#[cfg(test)] init_hooks::run(&data.config_dir);`. The test's H2 closure panics.

## 4. Other threads the library and the daemon start (production code only)

Unchanged from r1, except row 1. A panic on any of rows 2-9 is untouched by the hook (no mark).

| # | thread (spawn file:line) | panic today | upstream | proposal |
|---|---|---|---|---|
| 1 | session thread, `session_thread.rs:399` | Not caught. The thread dies, the loop still accepts posts, close and every post-and-wait hang, and the re-raise happens at field 49 (BUG-109). | `std::thread` (session-thread.cc:164): terminate | **This unit (U, r2: hook + backstop).** |
| 2 | curl thread, `web.rs:729` (`Worker::new(..).run()`, run at 606) | Not caught; the thread ends. `Drop for tr_web` discards the join result (`let _ = thread.join()`, web.rs:803-808). New fetches queue and never run; callers that post and wait on a fetch hang. | `std::thread` (web.cc curl thread): terminate | Same form (mark + hook check), separate unit. |
| 3 | verify thread, `verify.rs:624` (detached; `verify_thread_func` 548) | Not caught. `verify_thread_id_` stays `Some`, `tr_verify_worker::destructor` polls forever (verify.rs:702-706): tr_sessionClose hangs. | `std::thread`, detached: terminate | Same form, separate unit. |
| 4 | DNS lookups for UDP trackers, `shim::async_launch` (`shim/conc.rs:533`), started at `announcer_udp.rs:917` | Re-raised by `get()` (conc.rs:545-550) at `announcer_udp.rs:874` on the session thread: `resume_unwind` does not call the hook, so this unwinds to the backstop, which aborts (2.2 residual drops apply). | `std::async` stores the exception; `get()` rethrows it in a libevent callback: terminate (announcer-udp.cc:442, r3.2) | **r3 (OWNER Q2): this unit.** `AsyncFuture::get` re-raises through `resume_unwind_or_abort`: on the session thread it aborts with no unwind (r3.2, test D1). |
| 5 | makemeta checksum worker, `shim::async_launch` at `makemeta.rs:83` | Re-raised by `get()` on the caller. | `std::async`: the same | No change. |
| 6 | UPnP discovery, `port_forwarding_upnp.rs:519` | Promise Broken; `finish_discover`'s `get()` panics "broken promise" (conc.rs:476) on the session thread: under r2 the hook aborts there. | `std::thread`: terminate | Optional: same form at 519. |
| 7 | daemon signal thread `tr-signals`, `daemon/src/daemon_posix.rs:62` | Only the `debug_assert!` at 68 can panic; signals stay blocked; the daemon stops only on SIGKILL. | No counterpart | Abort on that panic, or make the check non-panicking. |
| 8 | child reaper, `subprocess_posix.rs:46` | `child.wait()` only. | No thread | No change. |
| 9 | shim `packaged_task`, `shim/conc.rs:507` | Breaks the promise; `get()` panics (as C++). No production caller. | `std::packaged_task` | No change. |

Run on the session loop, so covered by U with no thread of their own: NAT-PMP, the UPnP state machine (apart from
discovery), DHT, LPD, uTP/UDP, the RPC server, the watch dir, and the timers of every subsystem. Every other spawn under
`crates/` is `#[cfg(test)]` code (list in r1, dd04d38c section 4).

Note on row 4 (new in r2): `resume_unwind` re-raises without the hook, so a payload re-raised on the session thread
reaches the backstop, not the hook. Within the session thread's own code that happens only at announcer_udp.rs:874 (and
in K7, which the hook pre-empts because K7's catch sees a panic that already ran the hook). Recorded in DEV
session_thread.018. r3: that path is closed by `resume_unwind_or_abort` (r3.2); r3.3 confirms 874 (via conc.rs:558) is
the only re-raise on the session thread past the hook.

## 5. Tests for the fix

New file `crates/libtransmission/src/tests/bug109_regress.rs`, plus one line `pub mod bug109_regress;` appended at the
end of `src/tests/mod.rs` (after 470). Not translated from upstream: no `//|` lines, no ledger row.

**Child helper** (in the new file; precedent `log.rs:878-905`):
- `const CHILD_ENV: &str = "TR_BUG109_CHILD";` read with `std::env::var_os` in this test file only.
- Each child-form `#[test]` fn: if `CHILD_ENV` is set, run the child body (first statement, where the case needs it:
  `crate::session_thread::SESSION_THREAD_PANIC_ABORTS.store(true, SeqCst)`, before any `create()`); else run the parent.
- Parent: `Command::new(current_exe()).args(["--exact", <path>, "--nocapture", "--test-threads=1"]).env(CHILD_ENV, <case>)`,
  stdout and stderr to files in a temp dir (no pipe can fill), `try_wait` polled for at most 60 s, then `child.kill()`
  (SIGKILL) and fail "hung". `<path>` is `concat!(module_path!() minus the crate name, "::", <fn name>)`, i.e.
  `tests::bug109_regress::<fn>`; it is checked by the `running 1 test` assertion.
- Parent assertions, every child case: stdout contains `running 1 test` (review MUST-5). Abort cases: status
  `ExitStatusExt::signal() == Some(libc::SIGABRT)`, stdout has no `test result:`, plus the case's stderr checks.
  Passing cases: status success and stdout contains `1 passed`.
- `BUG109_LINE` = `"transmission: a panic on the session thread ("`: the prefix of `session_thread_panicked()`'s line,
  the only place that writes it (one abort function).
- Child cases are `#[cfg(all(target_os = "linux", not(miri)))]`: they never run on the macOS host (RULEBOOK-OPS "No
  deliberate crash"; worker rules item 7). Under `scripts/asan.sh` the child is the same ASan binary; ASAN_OPTIONS
  (asan.sh:77) does not set `handle_abort`, so the status is SIGABRT and LSan does not run on an abort.

`Unwound(&'static str)`: a test type whose `Drop` writes `"<tag>-unwound"` to stderr (`writeln!`, error ignored).

| id | form | child body (after setting the flag where marked F) | parent asserts |
|---|---|---|---|
| A1 queued closure | child, F | `let st = <dyn tr_session_thread>::create()`; `let (tx, rx) = mpsc::channel::<()>()`; `st.queue(move \|\| { let _u = Unwound("bug109-A1"); let _tx = tx; panic!("bug109-A1") })`; `if rx.recv().is_err() { eprintln!("bug109-A1-main-proceeded") }`; `drop(st)`. | SIGABRT; stderr has `bug109-A1` (panic message) before `BUG109_LINE`; stderr has neither `bug109-A1-unwound` (no destructor ran) nor `bug109-A1-main-proceeded` (no other thread went on). |
| A2 timer callback | child, F | `EvTimerMaker::new(st.event_base()).create()`, callback `{ let _u = Unwound("bug109-A2"); panic!("bug109-A2") }`, `start_single_shot(0)`; the timer is held by the child's main thread, which then waits 10 s and prints `bug109-A2-main-proceeded`. | As A1 with A2's tags. |
| A3 socket callback | child, F | In a queued closure (on the session thread): `crate::ev_loop::loop_of(base as usize).unwrap().watch_fd(a.as_raw_fd(), Box::new(\|_\| { let _u = Unwound("bug109-A3"); panic!("bug109-A3") }))` on a readable socketpair (copy `readable_pair` of `rw31f_ev_loop_unit.rs:53-59`; it is private there; the pair is kept alive by the child's main thread). Main waits 10 s, prints `bug109-A3-main-proceeded`. | As A1 with A3's tags (the hook pre-empts K7, ev_loop.rs:791). |
| A4 close during the unwind's place | child, F | bug102 T5's scenario (`bug102_regress.rs:222-268`, `Late::Panic`): a late done function panics on the session thread during the close. | SIGABRT within 60 s (no hang); `bug102-T5`-like tag then `BUG109_LINE`; no `-unwound`. |
| B1 backstop | child, F | `create()` (installs the hook); then `std::panic::set_hook(Box::new(\|i\| eprintln!("bug109-user-hook: {i}")))`; queue `{ let _u = Unwound("bug109-B1"); panic!("bug109-B1") }`; main waits 10 s, prints `bug109-B1-main-proceeded`. | SIGABRT; stderr has `bug109-user-hook`, `bug109-B1-unwound` (the unwind reached the backstop) and `BUG109_LINE`. |
| N1 non-session threads | child, F | `create()` (hook installed); `assert!(std::thread::spawn(\|\| panic!("bug109-N1-thread")).join().is_err())`; `assert!(std::panic::catch_unwind(\|\| panic!("bug109-N1-caught")).is_err())` on the test thread; an `EvLoop::new()` run once by a plain thread whose timer panics (`rw31f_ev_loop_unit.rs:125-145` pattern), that thread's `catch_unwind` returns Err; `eprintln!("bug109-N1: 4 caught")`; then queue `panic!("bug109-N1-session")`; main waits 10 s. | SIGABRT; stderr has both N1 panic messages (the previous hook still prints for other threads), then `bug109-N1: 4 caught`, then `bug109-N1-session` and `BUG109_LINE` (in that order); no `BUG109_LINE` before `4 caught`. **r3:** before the `eprintln!`, a 4th case: `catch_unwind(\|\| shim::async_launch(\|\| -> i32 { panic!("bug109-N1-task") }).get())` on the test thread returns `Err` whose payload downcasts to `"bug109-N1-task"` (off the session thread `get()` still re-raises); the line becomes `bug109-N1: 4 caught` and the parent checks `4 caught`. |
| D1 DNS future re-raise (r3, Q2) | child, F | `create()`; queue on the session thread `{ let _u = Unwound("bug109-D1"); let v = shim::async_launch(\|\| -> i32 { panic!("bug109-D1-task") }).get(); eprintln!("bug109-D1-returned {v}") }` (the call form of `announcer_udp.rs:874`: `AsyncFuture::get` on the session thread); main waits 10 s, prints `bug109-D1-main-proceeded`. | SIGABRT; stderr has `bug109-D1-task` (the task's panic, printed by the previous hook on the unmarked worker thread) before `BUG109_LINE`; stderr has none of `bug109-D1-unwound` (no unwind on the session thread: the abort is in `get()`, not at the backstop), `bug109-D1-returned`, `bug109-D1-main-proceeded`. On the base: exit 101 (the re-raise unwinds, the child's `drop(st)` re-raises). |
| G0 guard, default mode | in process, all platforms, Miri | flag off (default). `shim::Promise<()>`, `ClosePromiseGuard::new_for_test(&mut p)`; `catch_unwind(\|\| { let _g = guard; panic!("g0") })`; the future is ready (`wait_for(0)` true). | (in process) today's set during an unwind is kept for default test builds. Passes before and after the fix. |
| G1 guard, abort mode | child, F | On a plain thread (not marked: unwinds normally): as G0, the future is NOT ready; a second guard on a second promise dropped normally sets it. | Success, `1 passed` (no abort: the panicking thread is not the session thread). |
| S1 second close | child | `tr_sessionInit` on a sandbox dir; `close_hooks::set(session as usize, move \|\| tr_sessionClose(session, 0))` (H1: the second close runs on the closer after `post_final`); `tr_sessionClose(session, 5)`. Debug: aborts in the nested call. Release: the nested call returns at once (`eprintln!("bug109-S1: second close returned")`), then the first close completes. | Debug (`cfg!(debug_assertions)` in the parent): SIGABRT, stderr has `assertion failed: tr_sessionClose: second close of the same session`. Release: success, `1 passed`, stderr has `bug109-S1: second close returned`. |
| T1 tr_sessionSet refused | child | `tr_sessionInit`; `close_hooks::set(session as usize, move \|\| { tr_sessionSet(session, &settings); eprintln!("bug109-T1: returned") })`; `tr_sessionClose(session, 5)`. | Debug: SIGABRT, `assertion failed: tr_sessionSet: the settings closure was dropped without running`, no `bug109-T1: returned`. Release: success, `1 passed`, `bug109-T1: returned`. |
| I1 tr_sessionInit dropped | child (flag OFF: the init closure must unwind, not abort in the hook) | `init_hooks::set(dir, \|\| panic!("bug109-I1"))`; `let s = tr_sessionInit(dir, false, &settings)`; release only: `eprintln!("bug109-I1: returned")` then `std::process::exit(0)` (the session thread is dead: no close). | Debug: SIGABRT, stderr has `bug109-I1` then `assertion failed: tr_sessionInit: initImpl's closure was dropped without running to its end`, and no `BUG109_LINE` (flag off: the hook is not installed). Release: exit 0, `bug109-I1: returned`. |

**Normal close unchanged:** the touched modules' tests: `session_thread::` (T9, T10, R1, RV9), `tests::bug102_regress`
(T3, T4, T5, f102a), `tests::bug102b_regress` (T6-T8), `tests::bug100_regress` (T0-T3), `tests::bug99_regress`,
`tests::bug98_panic_regress` (if A106-C98 is in), the SessionTest-based suites (every TEST_F closes its session in the
fixture drop), `session::` tests at session.rs:8500-8570 (they call tr_sessionInit/tr_sessionSet), and the daemon's
close loops `cargo test -p daemon --test rw31e_daemon --test rw25_daemon` (SIGTERM shutdown; production form, hook
installed) in the container. The cell gate's G0 and full `scripts/asan.sh test` cover the rest.

**Mutations** (container only; each a one-line patch, recorded like C100-M1):
- **M1** `install_session_thread_panic_hook` returns at once (backstop only): A1-A3 fail (`-unwound` and
  `-main-proceeded` appear; still SIGABRT).
- **M2** the backstop returns instead of aborting: B1 fails (no SIGABRT; the child's `drop(st)` hangs or returns).
- **M3** the hook without the mark check (aborts on every thread): N1 fails (abort before `4 caught`).
- **M4** the guard without the `panicking() && aborts()` check: G1 fails. **M4b** the guard with `panicking()` only:
  G0 fails (and bug102 T5 hangs).
- **M5** tr_sessionClose without the early return: S1 release form fails (double drop / crash or hang).
- **M6** `let _ = done_rx.recv()` back in tr_sessionSet: T1 debug fails (exit 0). **M7** the same in tr_sessionInit:
  I1 debug fails.
- **M8** (r3) `shim/conc.rs:558` back to `std::panic::resume_unwind(payload)`: D1 fails (`bug109-D1-unwound` appears:
  the unwind reached the backstop; still SIGABRT).
- **M9** (r3) `resume_unwind_or_abort` without the mark check: N1 fails (abort at the 4th case, before `4 caught`).

## 6. Commit plan and record text

One fixer (sonnet) on `crates/libtransmission/src/session_thread.rs`, `crates/libtransmission/src/session.rs`,
`crates/libtransmission/src/shim/conc.rs` (r3: one line and its comment, in `AsyncFuture::get`), the
new `crates/libtransmission/src/tests/bug109_regress.rs` and one appended line in `src/tests/mod.rs`. **Not touched:
ev_loop.rs, announcer_udp.rs, shim/gtest.rs, any existing file under `tests/` or `*_test.rs`.** (r3: the COORD adds
`shim/conc.rs` to the in-flight file list before the fixer starts.) Heavy slot for the container runs. No
co-author line, no signature. Tests first; each commit compiles on its own.

1. **Tests BUG-109 (+ test-only scaffolding):**
   - `session_thread.rs`: the `#[cfg(test)]` static `SESSION_THREAD_PANIC_ABORTS` and `session_thread_panic_aborts()`
     (2.1), so the tests compile on the base (on the base nothing reads them yet);
   - `session.rs`: `pub(crate) struct ClosePromiseGuard` + `#[cfg(test)] fn new_for_test` (2.4);
   - `bug109_regress.rs` with A1-A4, B1, N1 (r3: 4 cases), D1 (r3), G0, G1, S1; the `mod.rs` line.
   - Evidence on the base (container): A1-A4, B1, N1, D1 fail (exit 101: the child's `drop(st)` re-raises, or A4 hangs
     and is killed); G1 fails (promise set); S1 debug hangs, killed at 60 s; G0 passes. Log
     `docs/audit/batches/A106/C109-base-bug109.log`.
2. **Fix BUG-109:**
   - `session_thread.rs`: in `tr_session_thread_impl::new`, the spawn closure (2.1); new `SESSION_THREAD_MARK`,
     `install_session_thread_panic_hook`, `session_thread_panicked`, `resume_unwind_or_abort` (r3.2);
   - `shim/conc.rs:558`: `AsyncFuture::get` re-raises through `crate::session_thread::resume_unwind_or_abort` (r3.2);
   - `session.rs`: `Drop for ClosePromiseGuard` (2.4); `run_in_session_thread_r`; `tr_sessionClose` refused-post
     return and `# Safety` text (3.1); reworded comments in `closeImplPart2` (6595-6597, 6620-6622).
   - rustfmt on the touched files; `scripts/count-unsafe.sh`: production unsafe unchanged.
   - Evidence: the head run of the new tests, the touched-module tests (2x; r3: plus `shim::conc::tests`), mutations
     M1-M5, M8, M9, Miri of G0 and P98a/b.
3. **Tests for the folded-in finding:** `session.rs`: `#[cfg(test)] pub(crate) mod init_hooks` (after `close_hooks`) and
   its call in initImpl's closure (3.2); T1 and I1 in `bug109_regress.rs`. Evidence on the base of this commit: T1 and
   I1 debug fail (exit 0, no SIGABRT).
4. **Fix tr_sessionInit / tr_sessionSet** (3.2): `tr_sessionInitWithRPCCallback` 4684, `tr_sessionSet` 5470. Evidence:
   T1, I1 pass; M6, M7; `session::` tests at 8500-8570.
5. **Records:** DEV rows below, the session.618 sentence (2.5), the PLAN entry, a DECISIONS line (COORD range), the
   steps below with their output in `docs/audit/batches/A106/BUG-109-note.md`.

**Record steps (ruling 2):**
- `grep -rn "SESSION_THREAD_PANIC_ABORTS\|init_hooks\|new_for_test" crates/` : every definition is under
  `#[cfg(test)]`; the only non-test-file read is inside the `#[cfg(test)]` arm of `session_thread_panic_aborts()`; the
  only store is in `bug109_regress.rs`.
- `grep -rn "TR_BUG109_CHILD" crates/` : only `src/tests/bug109_regress.rs`.
- `nm -C` on a release `transmission-daemon` and on the release `libtransmission` rlib (`nm -A <rlib> 2>/dev/null`):
  `grep -c "SESSION_THREAD_PANIC_ABORTS\|init_hooks"` prints 0 for both. (In the container.)
- `grep -n "process::abort" crates/libtransmission/src/session_thread.rs` : one hit, in `session_thread_panicked`. Every
  abort child case asserts `BUG109_LINE` in stderr (A1-A4, B1, N1, D1): the hook path, the backstop path and (r3) the
  `resume_unwind_or_abort` path all reached that function, the same one production calls.
- (r3, Q1) `init_hooks` absent from non-test builds, and I1 run and listed: r3.1.
- (r3, Q2) the site list re-run at the fixer's head: `git grep -n -E 'resume_unwind|catch_unwind|AssertUnwindSafe' HEAD
  -- crates tools`; every production hit is P1-P8 of r3.3 (plus the backstop's `#[cfg(test)]` re-raise and the
  `resume_unwind` inside `resume_unwind_or_abort`), with no new re-raise on the session thread.

**DEV session_thread.018** | crates/libtransmission/src/session_thread.rs | `tr_session_thread_impl::new` spawn closure
(399-410), `SESSION_THREAD_MARK`, `install_session_thread_panic_hook`, `session_thread_panicked`,
`session_thread_panic_aborts`, `resume_unwind_or_abort`; crates/libtransmission/src/shim/conc.rs `AsyncFuture::get` | p6-fix | libtransmission/session-thread.cc:164, :218, :253, :259, :281; announcer-udp.cc:442 | BUG-109 (A106,
OWNER option U, r2): this is the port's form of upstream's terminate (session-thread.cc:218). The session thread marks
itself (a thread-local) and installs, once per process, a panic hook chained after the previous one: on a marked thread
it calls `session_thread_panicked`, which prints one line naming the session thread and calls `std::process::abort`,
before any unwind, so no destructor runs and no other thread goes on with a dying session. Other threads: the previous
hook only, as before. Backstop: the thread function runs under `catch_unwind` at the spawn closure; a panic that
reaches it (the hook was replaced) is forgotten and the same function aborts. A payload re-raised on the session thread
(`AsyncFuture::get` at announcer_udp.rs:874, upstream's rethrow at announcer-udp.cc:442) goes through
`resume_unwind_or_abort`, which aborts with the same function before any unwind (r3). Test builds only: a `cfg(test)` flag, off by default (today's re-raise, no hook), set
only by child-process tests; no switch in a production build. Before, the thread died, its loop kept accepting posts,
tr_sessionClose and every post-and-wait hung, and the panic was re-raised only at session_thread_'s join (field 49).
Residual (backstop path only): the drops between the panic and the boundary run before the abort. Tests:
tests::bug109_regress A1-A4, B1, N1, D1 (Linux, child process). (The BUG-102 dead-thread review's proposed
session_thread.018 "DeathMark" is not built; the number is reused.)

**DEV session.629** | crates/libtransmission/src/session.rs | `run_in_session_thread_r` (after 1651),
`ClosePromiseGuard` (6628-6636), `tr_sessionClose` `# Safety` (6657) and post (6669-6686) | p6-fix |
libtransmission/session.cc:1518-1534 | BUG-109 (A106): (1) ClosePromiseGuard does not set the close promise when it is
dropped during an unwind in abort mode (production always; test builds only with the BUG-109 flag): only the session
thread, about to abort, can drop it so, and tr_sessionClose must not start the member drops beside an unwinding session
thread. (2) tr_sessionClose checks the result of its post: a refusal (the loop closed by a first close's guard, or the
session gone) is a second close of the same session, a contract breach: `TR_ASSERT_MSG` (debug: abort), then return
without the wait and without the member drops (release). Before: it waited forever. Upstream: the second close uses a
freed session_thread_. Supersedes D-19064's "a refused post skips the wait and goes to the drop" (made for a dead
thread, which U removes). Tests: tests::bug109_regress G0, G1, A4, S1.

**DEV session.630** | crates/libtransmission/src/session.rs | `tr_sessionInitWithRPCCallback` (4684), `tr_sessionSet`
(5470), `init_hooks` (test builds only) | p6-fix | libtransmission/session.cc (tr_sessionInit `done_cv.wait`,
tr_sessionSet `done_future.wait()`) | BUG-109 (A106, folded in): the wait on the session-thread closure's `done` checks
for a dropped Sender (the closure refused or unwound): `TR_ASSERT_MSG` (debug: abort), then the function's existing
return (tr_sessionInit: the session; tr_sessionSet: nothing). Before: the error was ignored and the caller went on as if
the closure had run. Upstream's promise/condition wait has no such case. Tests: tests::bug109_regress T1, I1.

(Ids: session.629 and session.630 are free on every A106 branch at db10184f; session_thread.018 too. Take the next free
ids at commit time if that changed.)

**PLAN entry** (`docs/audit/PLAN-units-bugs.md`, after BUG-108):
```
### BUG-109 a panic on the session thread left a dead session that still accepted posts (close and every post-and-wait hung) (A106, OWNER option U)
- What: a panic in a queued closure, timer or socket callback killed the session thread; its registry entry stayed open, posts were queued to a loop nobody ran, tr_sessionClose waited forever (or, after the close promise, re-raised the panic at session_thread_'s join). Folded in: tr_sessionInit and tr_sessionSet ignored a dropped done Sender.
- Where: `crates/libtransmission/src/session_thread.rs` `tr_session_thread_impl::new` spawn closure, panic hook, `session_thread_panicked`, `resume_unwind_or_abort`, and `shim/conc.rs` `AsyncFuture::get` (DEV session_thread.018); `crates/libtransmission/src/session.rs` ClosePromiseGuard, tr_sessionClose, run_in_session_thread_r (DEV session.629); tr_sessionInitWithRPCCallback, tr_sessionSet (DEV session.630).
- Upstream: an exception leaving the session thread's function (session-thread.cc:164; closures :218/:281, loops :253/:259) calls std::terminate.
- Fix: the port's form of upstream's terminate (session-thread.cc:218): a panic hook chained after the previous one aborts on the marked session thread before any unwind (one line naming the session thread, then std::process::abort); a catch at the spawn closure is the backstop and aborts the same way; test builds keep today's re-raise unless a child-process test turns the cfg(test) flag on. The close guard does not release the closer during an unwind; a refused close post is a second close (assert, return); the done waits of tr_sessionInit/tr_sessionSet assert. ev_loop.rs and shim/gtest.rs unchanged. A task panic re-raised by `AsyncFuture::get` on the session thread (announcer_udp.rs:874; upstream rethrows at announcer-udp.cc:442 and terminates) aborts the same way. Design: docs/audit/batches/A106/BUG-109-design.md (r3).
- Tests: `tests::bug109_regress` A1 closure, A2 timer, A3 socket, A4 close, B1 backstop, N1 non-session threads, D1 DNS future re-raise on the session thread (Linux, child process), G0/G1 guard, S1 second close, T1 tr_sessionSet, I1 tr_sessionInit. No existing test changed.
- Other threads: curl (web.rs:729) and verify (verify.rs:624) hang on a panic today; separate units proposed (design sec. 4).
- Status: designed (109-D109 r3); not fixed.
```

## Findings outside the task (not fixed, not numbered)

- **F1.** `TR_ASSERT` is a no-op in release builds (`tr_assert.rs:47-56`). The BUG-102 dead-thread review (5e33b343,
  M6 and Code form (3)) relies on "TR_ASSERT aborts the same way in every build", which is wrong.
- **F2.** The curl thread's panic is discarded at `web.rs:805-808`; a dead curl thread leaves every later fetch queued
  forever (section 4, row 2).
- **F3.** A panicking verify thread makes `tr_verify_worker::destructor` poll forever (`verify.rs:624`, `702-706`), and
  tr_sessionClose hangs with it (section 4, row 3).
- **F4.** A panic of the daemon's `tr-signals` thread (`daemon_posix.rs:62-75`, `debug_assert!` at 68) leaves
  SIGTERM/SIGINT/SIGHUP blocked in every thread (section 4, row 7).
- **F5.** (r1) void under r2: in a test build a failing assertion in a session-thread closure unwinds as today.
- **F6.** D-19064's ruling "tr_sessionClose with a refused post skips the wait and goes to the drop" is a double free
  under U (section 3.1); restated by OWNER ruling 5.
- **F7.** (from the review) Other waits that ignore a dropped Sender: the daemon's raw-speed read (`daemon.rs:462-474`,
  returns 0.0) and D-19064's form-B add waiter. With the hook they are unreachable from a panic in production; a refusal
  needs a contract breach. Not in this unit.

## Revision r4 (review 5f0cfc5a, 109-RD109b: 3 MUST, 8 SHOULD; coder C109)

Applied by the coder (A106-C109). The in-place text fixes (M2, SHOULD 5) are made above; the rest is here. Written, not
run: the run plan is `docs/audit/batches/A106/BUG-109-run-plan.md`.

- **M1 (0 unsafe).** `run_in_session_thread_r` is a SAFE `pub(crate) fn` (`SessionLoops::run` is safe; `this as usize`
  is safe). The `unsafe` block around the post in `tr_sessionClose` and its SAFETY line go; the closure's own
  `unsafe { closeImplPart1 }` keeps a SAFETY line. Production unsafe for BUG-109: -1. The code form in section 3.1
  (`pub(crate) unsafe fn`) is replaced by `pub(crate) fn`; commit 2's "production unsafe unchanged" reads "-1".
- **M2 (hook text).** `tools/difftest/src/common.rs:37-42` replaces the hook without chaining; it runs first in `main`,
  so it is the previous hook and ours chains after it. Text corrected in sections 1, 2.1, 2.8 and r3.3 P8 above. The
  difftest-peer gate (run by the COORD, not this unit) checks the chain.
- **M3 (release).** The run plan runs `cargo test -p libtransmission --release --lib tests::bug109_regress` in the
  container (S1, T1, I1 have a release form: `cfg!(debug_assertions)` in the parent), and names the profile of every
  mutation: M5 in release (no debug killer: `TR_ASSERT_MSG` aborts first in debug), M6/M7 in debug, the others debug.
- **SHOULD 1.** r3.3, vendor re-raise sites: `vendor/curl/src/panic.rs:32` (`propagate`), `vendor/openssl/src/ssl/mod.rs:4008`
  and `vendor/openssl/src/util.rs:33` also call `resume_unwind`; none runs on the session thread (curl's is reached only
  from `Multi::perform`/`messages` on the curl thread, `web.rs:639-654`; the crates use no openssl `SslStream` or PEM
  password callback).
- **SHOULD 2.** Mutation **M10**: the hook does not call `previous(info)`, or calls it after `session_thread_panicked()`:
  A1 fails (the panic message must come before `BUG109_LINE`). Mutation **M11**: `SESSION_THREAD_MARK` is not set: A1-A3
  fail (`-unwound` appears, from the backstop path; the process still aborts).
- **SHOULD 3 (A4, as implemented).** A4 does not copy bug102's web scenario (its helpers are private in a locked file and
  need a curl round trip). Body: abort mode on; `tr_sessionInit` on a fresh dir; `run_in_session_thread` of a closure
  that holds an `Unwound("bug109-A4")` and panics; then `tr_sessionClose(session, 5)` on the child's main thread; then
  `eprintln!("bug109-A4-main-proceeded")`. Assertions: SIGABRT within 60 s (no hang), `bug109-A4` before `BUG109_LINE`,
  no `bug109-A4-unwound`, no `bug109-A4-main-proceeded`. On the base (flag exists, no hook): the session thread dies, the
  close waits forever, the parent kills the child at 60 s ("hung"). No mutation is unique to A4; the guard's no-set
  (M4) is killed only by G1, because the hook aborts before the guard could be dropped.
- **SHOULD 4 (nm).** The nm step has a positive control: `grep -c "session_thread_panicked\|install_session_thread_panic_hook"`
  must print at least 1 on the same binary and rlib where `SESSION_THREAD_PANIC_ABORTS\|init_hooks\|new_for_test`
  prints 0. The compile is the real proof: a non-test `cargo build`/clippy fails on any reference to a `#[cfg(test)]`
  item.
- **SHOULD 5.** N1 text is `4 caught` throughout (done above).
- **SHOULD 6 (hook edge cases, recorded in the code comments).** (a) `take_hook` puts the default hook in place until
  `set_hook`: a panic on another thread in that window prints through the default hook, not the previous one. (b) If
  `previous(info)` panics, std aborts ("panicked while processing panic"): no unwind, no BUG-109 line. (c)
  `std::thread::current()` in `session_thread_panicked` can panic during the thread's TLS teardown: a nested abort,
  accepted (the `const` `Cell<bool>` mark has no destructor and stays readable).
- **SHOULD 7.** Optional B2 (a chaining user hook keeps ours) and a child through an `extern "C"` callback are NOT built;
  the claims in 2.8 and 2.2 rest on reading.
- **SHOULD 8 (G0 under Miri).** `scripts/miri.sh` is locked. The run plan gives a direct command
  (`cargo miri test -p libtransmission --lib tests::bug109_regress::g0_`; Stacked Borrows and `MIRIFLAGS=-Zmiri-tree-borrows`).
  G0 takes the future before forming the raw pointer for `new_for_test` and does not touch `p` while the guard lives.
- **Coder notes.** UPSTREAM_BUGS: the spec names no row, none written. `init_hooks` is keyed by the config dir bytes. The
  child cases are `#[cfg(all(target_os = "linux", not(miri)))]` per item through a local macro (test paths stay
  `tests::bug109_regress::<fn>`); G0 is all platforms. The test file has its own `unsafe` blocks (tr_sessionClose,
  tr_sessionSet, `run_in_session_thread`, `EvLoop::run`), each with a SAFETY line.
