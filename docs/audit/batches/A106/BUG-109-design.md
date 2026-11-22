# BUG-109: a panic on the session thread terminates the process (OWNER option U): design (109-D109)

Base: c637cc2f (branch A106-D109). Also read: A106-C98 b7bebecd (BUG-98, `RunningAliveReset`, `bug98_panic_regress.rs`)
and the dead-thread review `5e33b343:docs/audit/batches/A106/BUG-102-dead-thread-close-review.md`. Read-only scan and
design; no build, no run. All lines are at c637cc2f unless a commit is named.

**Scan count: 6 tests change form (more than 5).** Plus 1 new guard test and 4 new abort cases (section 5). 8 more
tests were checked and stay as they are (section 1, table B).

**Blocker for the test commit: 5 of the 6 tests are in files that track B holds** (worker rules item 10: every existing
file under a `tests/` directory): `src/tests/bug100_regress.rs` (T2, T3), `src/tests/bug102_regress.rs` (T5), and
`src/tests/bug98_panic_regress.rs` (P98a, P98b, branch A106-C98). Only RV9 (`session_thread.rs`, in-file test module) is
outside track B. The conversions need track B's release of these files, or an OWNER ruling, before the fix lands. Without
them the fix makes those tests abort the whole test binary.

## Upstream

- `libtransmission/session-thread.cc:164` `thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());`
- The thread function runs `event_base_loop` (`:253`, `:259`), and the loop runs the queued closures (`func();` at
  `:281` in `on_work_available`; `:218` is the inline `run`), the timers and the socket callbacks.
- In C++, an exception that leaves the function of a `std::thread` calls `std::terminate` ([thread.thread.constr]/4).
  An exception that reaches libevent's C frames terminates too. Either way, upstream never has a dead session thread and
  a live process. U restores this: unwinding no longer lets the process outlive its session thread.

## 1. Scan: tests that panic on the session thread on purpose, or rely on its panic being re-raised

Searched: every `catch_unwind` / `resume_unwind` / `should_panic` / `panic!(` in `crates/*/src`, `crates/*/tests`,
`*_test.rs`, the rw31f/rw31d goldens and the daemon tests, plus the BUG-98 branch. Daemon tests (`crates/daemon/tests`)
inject no panic. No code sets a panic hook. No `panic =` profile exists in any Cargo.toml.

### A. Tests that change form (6)

Child form (used below as **CHILD**). The test re-executes its own binary:
`Command::new(current_exe()).args(["--exact", <path>, "--nocapture", "--test-threads=1"]).env("TR_BUG109_CHILD", <case>)`.
This is the pattern of `log.rs:878-905`.
- stdout and stderr go to files in a temporary directory, so a full pipe cannot block the child.
- The parent polls `try_wait` for at most 60 s. On a timeout it calls `child.kill()` (SIGKILL) and fails with "hung".
- The parent asserts:
  - `ExitStatusExt::signal() == Some(libc::SIGABRT)`;
  - stderr contains the case's panic message (printed by the default hook) and the one BUG-109 line;
  - stdout does not contain `test result:` (the child never finished its test).
- In the child (env var set), the test body runs the panicking scenario and then does what the old test did after the
  panic. Under the mutation "no catch" that is reached, and it exits normally or with 101, never with SIGABRT.
- The child tests are `#[cfg(all(target_os = "linux", not(miri)))]`. They never run on the macOS host (RULEBOOK-OPS "No
  deliberate crash"). Under `scripts/asan.sh` the child is the same ASan binary. ASAN_OPTIONS (asan.sh:77) does not set
  `handle_abort`, so the status is SIGABRT, and LSan does not run on an abort.

| # | test (file:lines) | old form | new form |
|---|---|---|---|
| 1 | RV9 `rw31f_s4c_rv9_panicked_session_thread_is_removed_from_the_registry`, `session_thread.rs:1124-1172` | A posted closure panics on the session thread. Then `catch_unwind(drop(st))` expects the panic to be re-raised by the destructor (1150-1151). The entry is removed (1153-1157), the payload is the closure's own (1159), and a later thread registers at the same address (1161-1168). | CHILD case `rv9`: the same post, then the child drops `st` as the old test did. Parent: SIGABRT, stderr has `rw31f_s4c_rv9: the session thread's loop panics` and the BUG-109 line. Changed lines (record): 1150-1168. Under U a panicked session thread never joins with Err, so the registry-after-panic assertions cannot be observed. They are replaced by the abort assertion. The removal-before-re-raise order (session_thread.rs:458-474) stays in the code and becomes unreachable from a session-thread panic (section 2.5). Registry removal on a normal drop stays covered by T9/T10 (`session_thread.rs:1071-1078`, `1084-1122`). |
| 2 | bug100 T2 `bug100_close_with_panicking_session_thread_releases_config_dir_lock`, `bug100_regress.rs:207-237` (helpers 104-146, 167-205) | A repeating timer on the session base panics after the close promise (H1 `go`). The closer's field-49 join re-raises `bug100-T2`. Asserts that tr_sessionClose returns `Err("bug100-T2")` and that `config_dir_lock_` (field 53) is released. | **Two tests.** (a) In process, same purpose ("a panicking field-49 drop still releases field 53 and the panic comes back"). On the session thread, `session_thread_` is swapped for a test wrapper `PanicAfterJoin(Box<dyn tr_session_thread>)`: it delegates the 5 trait methods (`event_base`, `am_in_session_thread`, `queue`, `run`, `register_session_loop`; `session_thread.rs:79-118`), and its `Drop` drops the inner thread (a normal join), then panics with `bug100-T2`. The swap is the R1 pattern (`session_thread.rs:1191-1199`). Asserts as before. Mutation C100-M1 (no `catch_unwind` per field) still fails it. (b) CHILD case `t2-abort`: the old scenario unchanged (the timer panics after the close promise). Parent: SIGABRT, `bug100-T2`, BUG-109 line, no hang. |
| 3 | bug100 T3 `bug100_second_panicking_field_is_caught_not_aborted`, `bug100_regress.rs:239-287` | First panic: `PanicOnDropTimerMaker` (field 48). Second: the session-thread join (field 49, from the panicking timer). Expects `Err("bug100-T3-maker")` and the lock released. | In process: the second panic is `PanicAfterJoin` on field 49 (as in 2a) instead of a session-thread panic. Expected result unchanged at c637cc2f (second caught and discarded). Note: D-19064 rules "a second panicking field drop aborts as today". Once that lands, T3 becomes a CHILD test (SIGABRT, `bug100-T3-maker` printed, BUG-109 line absent). That change belongs to the D-19064 unit, not to BUG-109. |
| 4 | bug102 T5 `bug102_panicking_late_done_still_releases_close`, `bug102_regress.rs:222-268` (`Late::Panic` at 113-114) | A late done function panics on the session thread. The ClosePromiseGuard, dropped unrun during the unwind, releases the close. tr_sessionClose returns `Err("bug102-T5")`. | CHILD case `t5`: same scenario. Parent: SIGABRT, `bug102-T5`, BUG-109 line, within 60 s (no hang). The guard's unrun-drop path stays covered by bug102b T6/T7 (refused posts, not panicking). Its unwind path changes on purpose (section 2.4) and is tested by G1 (section 5). |
| 5 | P98a `p98a_drop_of_a_timer_whose_callback_panicked`, `A106-C98:bug98_panic_regress.rs:31-58` | The timer on a `tr_session_thread` base panics. M drops the timer, then `catch_unwind(drop(st))` expects the re-raise (51-56). Also a Miri test (SB and TB): it pins `RunningAliveReset`. | In process, **not** a child, so Miri keeps it: the base is a plain `EvLoop::new()` run by a test thread L (`lp.run(EVLOOP_ONCE)` under `catch_unwind`, the pattern of `rw31f_ev_loop_unit.rs:125-145`) instead of a session thread. M waits for `started`, joins L (`Err`: the panic reached L's caller), drops the timer, and asserts the join result. The property under test (handleTimer leaves `running_alive_` null on the unwind) does not depend on whose loop it is. Changed lines: 35, 51-56. |
| 6 | P98b `p98b_handle_drop_after_a_panicking_callback`, `A106-C98:bug98_panic_regress.rs:60-84` | The same with `EvTimerHandle::new(st.event_base())`. | As P98a, with `EvTimerHandle::new(lp.base())`. Changed lines: 64, 78-82. |

Order: if BUG-98 (A106-C98) lands before BUG-109, rows 5-6 are BUG-109's test commit. If it lands after, C98 must take
the new form before it lands, or it aborts its own binary once U is in.

### B. Checked, unchanged (8)

| test (file:lines) | why unchanged |
|---|---|
| bug97 `bug97_did_write_callback_empties_queue_does_not_panic`, `bug97_regress.rs:29-76` | Catches inside the posted closure (45) and re-raises on the test thread (72). The session thread never unwinds past the closure. |
| bug99 `with_cache_taken` users, `bug99_regress.rs:157-245` | Same: catch inside the closure (172, 226-237). |
| handshake `rw32_on_loop`, `handshake_test.rs:994-1006`; rw31c `on_loop`, `rw31c_peer_io.rs:80-105` | Same: catch inside the closure, re-raise on the test thread. |
| rw31f `ev_loop_poll_restored_after_panicking_callback`, `rw31f_ev_loop_unit.rs:125-200` | The loop is an `EvLoop` run by the test thread, not the session thread. It pins the K7 catch-and-re-raise of ev_loop.rs:791-794, which stays (section 2.6). |
| f102a `f102a_torrent_add_fetched_after_close_began_adds_nothing`, `bug102_regress.rs:300-391` | Asserts `closed.is_ok()` (370). No panic on the passing path. A regression now aborts instead of returning Err: still a failure. |
| R1 `rw31fS4cR1CurlLikeThreadQueuesWhileTheSessionThreadHoldsTheSession`, `session_thread.rs:1185-1232` | `assert_eq!` inside session-thread closures (1209, 1211). No panic on the passing path. A failing assertion there now aborts the binary (finding F5). |
| `bug100_miri_model.rs` (all cases) | The model has its own threads (36, 151, 201, 292). No session thread is involved. |

## 2. The code form

### 2.1 Where the loop boundary is

The spawn closure, `session_thread.rs:399-402`. Everything the session thread ever runs is below it:
- `tr_evthread_init` (576) and the ToggleLooping once (602);
- the steady loop (612) and the shutdown loop (622) of `session_thread_func`, and the final `toggle_looping` (625);
- the drops of the closure's own captures (`args`).

Through those loops it covers the queued closures (`on_work_available`, 655-658, run as the work event's callback), every
timer (`EvTimer::handleTimer` via ev_loop `call`, ev_loop.rs:531-545), every socket/fd callback
(`dispatch_ready_events`, ev_loop.rs:744-805), and inline `run`s nested in any of them (537-539; `SessionLoops::run`
inline, 895-897). There is one catch for all of them, at one place. Code at `session_thread.rs:394-402`, after:

```rust
//|         thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());
        let evbase = this.event_base();
        // [deviation: session_thread.004]
        // the event base is only used by the new thread; the shared state behind the Arc is used by it only through its locks and atomics
        let args = (std::sync::Arc::clone(&shared), shim::SendPtr::new(evbase));
        // [deviation: session_thread.018] BUG-109 (OWNER, option U): an exception that leaves a std::thread's function
        // calls std::terminate (session-thread.cc:164; the closures at :218/:281, the timers and socket callbacks of the
        // loops at :253/:259 all run inside it). A panic that unwinds to this boundary ends the process the same way,
        // instead of leaving a dead session that still accepts posts (close and every post-and-wait would hang). The
        // panic message is already printed by the panic hook. Everything the thread runs, including the drop of `args`,
        // is inside the catch, so the thread never ends with Err.
        this.thread_ = Some(std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let (p, e) = args;
                tr_session_thread_impl::session_thread_func(&p, e.get())
            }));
            if let Err(payload) = r {
                // the payload is never dropped (its Drop could panic again, outside this catch)
                std::mem::forget(payload);
                session_thread_panicked();
            }
        }));
```

and a private helper in the same file (next to `session_thread_func`):

```rust
// BUG-109: the one line naming the session thread, then abort (std::terminate's default handler is std::abort). The
// write error is ignored on purpose (eprintln! would panic on a closed stderr); the process aborts next (as D-1612).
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

- `catch_unwind` in safe code, `forget`, `writeln!` and `abort` need **0 unsafe**.
- The `//|` line 164 already stands at 394, above the code. The DEV comment sits between that line and the code, as at
  395-398.
- Option (SHOULD NOT, recorded only): name the thread (`thread::Builder::new().name("tr-session")`) so that the hook's
  own line also names it. Builder's spawn returns `io::Result`, which changes the constructor's failure form. The
  `ThreadId` in the BUG-109 line is enough.

### 2.2 Timers and socket callbacks: same catch

Yes. Both run inside `event_base_loop`, called from `session_thread_func` at 612 and 622, inside the closure above. A
panicking timer callback unwinds through `RunningAliveReset` (BUG-98), handleTimer, `RunGuard` (ev_loop.rs:322-328),
`run_loop` and `PollGuard` (330-343), then `session_thread_func`, and is caught at the boundary. A panicking fd callback
is first caught by K7 (ev_loop.rs:791), which re-queues its siblings and re-raises (793), then caught at the boundary.
Tests A2 and A3 (section 5) pin both paths.

Accepted: the drops that run during the unwind, between the panic and the boundary, run on the dying session thread
before the abort. Upstream's terminate does not unwind at all. The only drop on that path that could free another thread
before the abort is ClosePromiseGuard (2.4). The rest are loop bookkeeping, or captures dropped on their own thread.

### 2.3 BUG-98's `RunningAliveReset` (A106-C98 timer_ev.rs:364-377, 404-406): kept

It is still needed:
- Loops not run by the session thread still unwind out of handleTimer: `EvLoop`s driven by test threads (P98's new form,
  `rw31f_ev_loop_unit.rs`), and any loop whose runner catches.
- On the session thread, the unwind up to the boundary still passes through handleTimer. The reset keeps that unwind
  free of a dangling `running_alive_`, until the abort.

What becomes moot under U is only the dead-thread close review's M4 ("the closer drops a timer of a dead loop").

### 2.4 ClosePromiseGuard (session.rs:6595-6598, 6628-6636): no promise set during an unwind (part of the fix, MUST)

Today the guard sets the close promise when it is dropped during an unwind. Two cases:
- a panic in web_'s or ip_cache_'s drop in closeImplPart2's tail, which runs as the save timer's callback (6595-6598);
- the guard's queued closure is dropped unrun with an unwinding batch (6621-6626).

Under U that wakes tr_sessionClose, which starts the member drops on the closer **while the session thread is still
unwinding** toward the boundary: a data-race window that ends only with the abort. Form:

```rust
impl Drop for ClosePromiseGuard {
    fn drop(&mut self) {
        // [deviation: session.627] BUG-109: dropped during an unwind, the guard is on the session thread that is about to
        // abort (option U: no other thread drops it while panicking: a refused post drops it on a posting thread that is
        // not unwinding); the promise stays unset, so tr_sessionClose never starts the member drops beside the unwind
        if std::thread::panicking() {
            return;
        }
        // SAFETY: (unchanged)
        unsafe { (*self.0.get()).set_value(()) };
    }
}
```

The comments at 6595-6597 and 6623-6624 ("sets the promise during the unwind ... re-raises the panic at
session_thread_'s join") are reworded to "a panic there aborts the process (BUG-109)". The refused-post path (bug102b
T6/T7) and the drain path at field 49 (session_thread.rs:483-485) do not unwind, and they are unchanged.

### 2.5 BUG-100's per-field drop (session.rs:3452-3461, 6687-6707): kept

The field-49 join re-raise (session_thread.rs:458, 472-474) becomes unreachable from a session-thread panic. The spawn
closure now returns normally or aborts. It cannot end with `Err`: the payload is forgotten and the drop of `args` is
inside the catch.

Why the code is kept:
- (a) `JoinHandle::join` still returns `Result`. The `Err` arm stays the correct and cheap handling (removal before
  re-raise, 104-RV9), not an `unwrap` that could panic in a drop.
- (b) The per-field `catch_unwind` still serves the other fields: e.g. `rpc_server_`'s debug assertion
  (rpc_server.rs:637-650), T3's maker, and any field whose drop panics.
- (c) D-697: no weakening of a tested path. T2a/T3 (section 1) keep it under test through `PanicAfterJoin`.

The DEV row session.618 gets one sentence: "a panic on the session thread no longer reaches field 49: it aborts the
process (BUG-109); the re-raise remains for a panicking field drop".

### 2.6 ev_loop.rs catch at 791-794 (K7, fd fan-out): no ev_loop.rs edit

It catches only to re-queue the rest of the fan-out (`fan_out_unwound`, 812ff.) and re-raises at once (793). On the
session thread, the re-raised panic reaches the boundary and aborts. The re-queue is then harmless and unused. On other
loops (tests) it is what `rw31f_ev_loop_unit.rs:155-196` pins. **The form needs no ev_loop.rs edit.** The file stays
with track C (COORD 108). The edits are in `session_thread.rs` (2.1) and `session.rs` (2.4, section 3) only.

### 2.7 What the BUG-102 dead-thread review becomes under U

There is no dead session thread with a live process. M1 (death mark), M2 (wait ends on death), M3 (`am_in_session_thread`
None for dead), M4 (in 2.3), M5 (`UtpContextOwner`), S1 and S3 are not built. M6 (the second close) survives as section 3.

## 3. tr_sessionClose: a refused post is only a second close

With U, `SessionLoops::run` (session_thread.rs:882-905) returns false off the session thread only for:
- **Closed**: the entry was closed by `post_final` (session_thread.rs:858-866), i.e. a second tr_sessionClose while the
  first is between its guard and field 49;
- **Miss**: no entry, i.e. a close of a freed or never-registered session.

Both are contract breaches. **Neither may reach the member drops**: they would free the fields a second time (double
free). D-19064's ruling "a refused post skips the wait and goes to the drop" was made for the dead-thread case. Under U it
must become "a refused post skips the wait and returns without touching the session" (OWNER, to restate in BUG-109's
ruling).

Also: `TR_ASSERT` is a **no-op in release builds** (tr_assert.rs:47-53). The review's "TR_ASSERT aborts the same way in
every build" (5e33b343, M6) is wrong (finding F1). The form is therefore an assert plus an early return, safe in both
builds:

- `session.rs:1645-1651`: add a twin that keeps the bool. The many callers that ignore it do not change.
  ```rust
  #[must_use]
  pub(crate) unsafe fn run_in_session_thread_r<Func: ..., Args: ...>(this: *mut tr_session, func: Func, args: Args) -> bool {
      crate::session_thread::SessionLoops::run(this as usize, Box::new(move || Args::apply(func, args)))
  }
  ```
- `session.rs:6672-6682` (the post and `closed_future.wait()`):
  ```rust
    // [deviation: session.627] BUG-109: with option U a session loop never dies with the process alive, so a refused
    // post is a second tr_sessionClose of the same session (closed by the first close's guard, or already freed): a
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
  A refused closure is dropped on the caller (session_thread.rs:825-828, 899-903). Its captures are a `SessionPtr` and
  a promise pointer, with no `Drop`, so nothing is set or freed.
- `# Safety`, `session.rs:6657`: replace the last sentence ("A second, concurrent tr_sessionClose is excluded: its post
  is refused after the first close's guard and it would wait forever.") with:
  > The session is consumed: a second tr_sessionClose of the same session, concurrent with the first or after it, is a
  > contract breach. Its post to the session loop is refused (the loop is closed or gone). A debug build then aborts
  > (assertion), and a release build returns at once without touching the session. A panic on the session thread aborts
  > the process (BUG-109), so a close never meets a dead session thread.

## 4. Other threads the library and the daemon start (production code only)

| # | thread (spawn file:line) | panic today | upstream | proposal |
|---|---|---|---|---|
| 1 | session thread, `session_thread.rs:399` | Not caught. The thread dies, the loop still accepts posts, close and every post-and-wait hang, and the re-raise happens at field 49 (BUG-109). | `std::thread` (session-thread.cc:164): terminate | **This unit (U).** |
| 2 | curl thread, `web.rs:729` (`Worker::new(..).run()`, run at 606) | Not caught; the thread ends. `Drop for tr_web` discards the join result (`let _ = thread.join()`, web.rs:803-808). Until then, new fetches queue and never run, done functions never come, and in-flight `LeakUnrun` state leaks. Callers that post and wait on a fetch hang. The close itself goes on (deadline). | `std::thread` (web.cc curl thread): terminate | Same form: catch at the closure boundary of web.rs:729, one line naming the curl thread, abort. web.rs:803-808 then stays as is (unreachable Err). |
| 3 | verify thread, `verify.rs:624` (detached; `verify_thread_func` 548) | Not caught. `verify_thread_id_` stays `Some`, so `tr_verify_worker::destructor` polls forever (verify.rs:702-706): closeImplPart1's `verifier_` reset hangs on the session thread, and tr_sessionClose with it. The torrent's verify never completes. | `std::thread`, detached: terminate | Same form at the spawn closure of verify.rs:624. |
| 4 | DNS lookups for UDP trackers, `shim::async_launch` (`shim/conc.rs:533`), started at `announcer_udp.rs:917` | Kept in the JoinHandle. Re-raised by `get()` (conc.rs:545-550) at `announcer_udp.rs:874` on the session thread (the announcer's upkeep timer). Under U this aborts through the boundary. Dropped unread: discarded (conc.rs:555-559). | `std::async` stores the exception. `get()` rethrows it inside a libevent callback: terminate | No change (U covers the re-raise). |
| 5 | makemeta checksum worker, `shim::async_launch` at `makemeta.rs:83` | Re-raised by `get()` on the caller (transmission-create, or the builder's user). Discarded if dropped unread. | `std::async`: the same (stored, rethrown at get) | No change: matches upstream. |
| 6 | UPnP discovery, `port_forwarding_upnp.rs:519` | Not caught. The promise is dropped unset and becomes Broken (`shim/conc.rs:461-468`). `finish_discover`'s `get()` panics "broken promise" (conc.rs:476) on the session thread, and under U that aborts with that message instead of the root one. `close_discover` (806-813) does not wait (`delivered` false): no hang. | `std::thread` (port-forwarding-upnp.cc): terminate | Optional: the same form at 519, so that the abort names the upnp thread first. Low priority: U already ends the process. |
| 7 | daemon signal thread `tr-signals`, `daemon/src/daemon_posix.rs:62` | Only the `debug_assert!` at 68 can panic. The thread ends, and its signals stay blocked in every other thread: SIGTERM/SIGINT/SIGHUP stay pending, and the daemon stops only on SIGKILL. | No counterpart (upstream daemon uses a libevent signal event on its loop) | Abort on that panic (same form), or make the check non-panicking (the rc is documented as unable to fail). |
| 8 | child reaper, `subprocess_posix.rs:46` | `child.wait()` only; a panic is not expected. If one happened: a zombie child, nothing waits on it. | No thread (upstream reaps differently) | No change. |
| 9 | shim `packaged_task`, `shim/conc.rs:507` | Breaks the promise; `get()` panics (as C++). No production caller found. | `std::packaged_task`: stored, rethrown | No change. |

Run on the session loop, so covered by U with no thread of their own: NAT-PMP, the UPnP state machine (apart from
discovery), DHT, LPD, uTP/UDP, the RPC server (rw31d listener and connections), the watch dir (watchdir.rs: no spawn),
and the timers of every subsystem. The daemon's main thread runs the daemon loop. A panic there ends `main`, and the
process exits with 101 after main's unwind (no hang found; the unwind's drops were not traced). Every other
`thread::spawn` / `Builder` / `thread::scope` under `crates/` is in `#[cfg(test)]` code (daemon.rs:1097, 1134, 1189;
daemon_posix.rs:352; file_capacity.rs:640; ip_cache.rs:1025; rpc_server.rs:2826-2857; rpcimpl.rs:2435; webseed.rs:883,
926; utils.rs:2232; shim/sys.rs:38; shim/slice.rs:213; completion.rs:945-1074; remote.rs:2928).

**9 threads. Proposals:**
- U form for the session thread (this unit), the curl thread and the verify thread: a separate unit each, both hang
  today.
- Abort or make the check non-panicking for the daemon signal thread.
- Optional for UPnP discovery.
- No change for the two `async_launch` users, `packaged_task` and the reaper: they match upstream or cannot hang.

## 5. Tests for the fix

New file `crates/libtransmission/src/tests/bug109_regress.rs`, plus one line `pub mod bug109_regress;` in
`src/tests/mod.rs` (after 395). It is not translated from upstream: no line format, no ledger row. The CHILD helper is
as in section 1. In each case the child builds `let mut st = <dyn tr_session_thread>::create()`, triggers the panic, waits
for a `started` flag, then sleeps for 2 s and drops `st`. On the base, or under mutation M1, that drop re-raises the panic,
so the child's test fails with exit 101: not SIGABRT, and the parent fails.

- **A1, a panicking queued closure:** `st.queue(Box::new(|| panic!("bug109-A1")))`. Parent: SIGABRT; stderr has
  `bug109-A1` and `a panic on the session thread`.
- **A2, a panicking timer callback:** `EvTimerMaker::new(st.event_base()).create()`, then
  `set_callback(|| panic!("bug109-A2"))`, then `start_single_shot(0)`. The timer is held by the child's main thread.
  Parent: as A1.
- **A3, a panicking socket callback:** inside a queued closure (on the session thread),
  `ev_loop::loop_of(base).watch_fd(a.as_raw_fd(), Box::new(|_| panic!("bug109-A3")))` on a readable socketpair (the
  `readable_pair` of `rw31f_ev_loop_unit.rs:53-59`; the pair is kept alive by the child). This goes through the K7 catch
  (ev_loop.rs:791-794) and then the boundary. Parent: as A1.
- **A4, a panic in the shutdown loop (second `event_base_loop`, session_thread.rs:622):** a queued closure that sleeps
  until `is_shutting_down_` is observed through a test flag set by the child just before `drop(st)`. Simpler and
  deterministic: in the child, call `drop(st)` on a helper thread while a 1 ms repeating timer panics once the child sets
  `go` after starting the drop. Parent: SIGABRT and the BUG-109 line (the child never returns from the drop). SHOULD;
  A1-A3 are the three required cases.
- **G1, the guard during an unwind (in process, also under Miri):** a `shim::Promise<()>` and a `ClosePromiseGuard` on
  it (`pub(crate)` for the test, or a `#[cfg(test)]` constructor). On a plain thread, `catch_unwind(|| { let _g = guard;
  panic!("g1") })`, then `future.wait_for(0)` must be false. A second guard dropped normally sets it. This pins 2.4. It
  fails before the fix: the unwind sets the promise.
- **S1, the second close (Linux, debug):** CHILD case `second-close`: a SessionTest whose close is started on helper
  thread C1 and held at H1 (close_hooks), and a second `tr_sessionClose` from the test thread. The child aborts with
  `assertion failed: tr_sessionClose: second close`. Without the assert the child hangs, and the parent kills it at 60 s
  and fails.
- **Normal close unchanged:** run the touched modules' tests: `session_thread::` (T9, T10, R1), `tests::bug102_regress`
  T3/T4/f102a, `tests::bug102b_regress` (T6-T8), `tests::bug100_regress` (T0, T1, T2a, T3), `tests::bug99_regress`, the
  SessionTest-based suites that close the fixture session (every TEST_F closes in its fixture drop), and the daemon's
  close loops: `cargo test -p daemon --test rw31e_daemon --test rw25_daemon` (SIGTERM shutdown) in the container. The
  cell gate's G0 and full `scripts/asan.sh test` cover the rest.

Mutations (container only; each is a one-line patch, recorded like C100-M1):
- **M1**, no catch (the spawn closure back to the bare call): A1-A3 fail (exit 101, not SIGABRT).
- **M2**, a catch that does not abort (returns): A1-A3 fail (exit 0 or 101), and RV9's old payload check would pass again.
- **M3**, the guard without the `panicking()` check: G1 fails.
- **M4**, tr_sessionClose without the early return: S1 hangs, and the parent kills the child at 60 s.

## 6. Commit plan and record text

Branch: one fixer (sonnet) on `session_thread.rs` + `session.rs` + the new test file, after track B releases the three
held test files (section 1). Heavy slot for the container runs. No co-author line, no signature.

1. **Tests:**
   - `src/tests/bug109_regress.rs` (A1-A4, G1, S1) and the `mod.rs` line;
   - the 6 conversions of section 1 (RV9 in session_thread.rs's test module; T2a/T2b/T3 in bug100_regress.rs; T5 in
     bug102_regress.rs; P98a/b in bug98_panic_regress.rs if BUG-98 is already in);
   - every changed line of an existing test, with its reason, in `docs/audit/batches/A106/BUG-109-note.md` (RULEBOOK-OPS
     "Migrations").
   - Evidence on the base: A1-A3 and G1 fail; S1 hangs, then is killed. Container log
     `docs/audit/batches/A106/C109-base-bug109.log`.
2. **Fix:**
   - `session_thread.rs`: spawn closure (2.1) and `session_thread_panicked`;
   - `session.rs`: ClosePromiseGuard (2.4), `run_in_session_thread_r`, tr_sessionClose refused-post return and `# Safety`
     text (section 3), reworded comments at 6595-6597 and 6623-6624.
   - Production unsafe 0 added (`scripts/count-unsafe.sh` unchanged count). rustfmt on the touched files.
   - Evidence: the head run of the new tests, the touched-module tests (2 x), the mutations M1-M4, and a Miri run of G1
     and P98a/b.
3. **Records:** DEV rows below, the session.618 sentence (2.5), the PLAN entry, a DECISIONS line (COORD range), and the
   note.

**DEV session_thread.018** | crates/libtransmission/src/session_thread.rs | 399-410 (spawn closure), helper | p6-fix |
libtransmission/session-thread.cc:164, :218, :253, :259, :281 | BUG-109 (A106, OWNER option U): the session thread's
function runs under `catch_unwind` at the spawn closure. A panic that reaches it, from a queued closure, a timer
callback, a socket callback (after ev_loop's K7 re-raise) or an inline run, prints one line naming the session thread
(after the panic hook's own message) and calls `std::process::abort`. The payload is forgotten, never dropped. Upstream:
an exception leaving a `std::thread`'s function, or a libevent callback, calls `std::terminate`. Before, the thread died,
its loop kept accepting posts, tr_sessionClose and every post-and-wait hung, and the panic was re-raised only at
session_thread_'s join (field 49). Unchanged: drops on the unwind path before the boundary (BUG-98 RunningAliveReset,
ev_loop RunGuard/PollGuard) still run on the dying thread. Tests: tests::bug109_regress A1-A4 (Linux, child process),
session_thread RV9 (child form). (The BUG-102 dead-thread review's proposed session_thread.018 "DeathMark" is not built
under U; the number is reused.)

**DEV session.627** | crates/libtransmission/src/session.rs | 1645-1655 (run_in_session_thread_r), 6628-6636
(ClosePromiseGuard), 6655-6658 (# Safety), 6672-6686 (refused post) | p6-fix | libtransmission/session.cc:1518-1534 |
BUG-109 (A106): (1) ClosePromiseGuard does not set the close promise when it is dropped during an unwind (only the
session thread, about to abort, can drop it so), so tr_sessionClose never starts the member drops beside an unwinding
session thread. (2) tr_sessionClose checks the result of its post: a refusal (the loop is closed by a first close's guard,
or the session is gone) is a second close of the same session, a contract breach. It fails `TR_ASSERT_MSG` (debug:
abort) and returns without the wait and without the member drops (release). Before: it waited forever. Upstream: the
second close uses a freed session_thread_. Supersedes D-19064's "a refused post skips the wait and goes to the drop"
(made for a dead thread, which U removes). Tests: tests::bug109_regress G1, S1.

**PLAN entry** (`docs/audit/PLAN-units-bugs.md`, after BUG-108):
```
### BUG-109 a panic on the session thread left a dead session that still accepted posts (close and every post-and-wait hung) (A106, OWNER option U)
- What: a panic in a queued closure, timer or socket callback killed the session thread; its registry entry stayed open, posts were queued to a loop nobody ran, tr_sessionClose waited forever (or, after the close promise, re-raised the panic at session_thread_'s join).
- Where: `crates/libtransmission/src/session_thread.rs` spawn closure 399-402 (DEV session_thread.018); `crates/libtransmission/src/session.rs` ClosePromiseGuard 6628-6636, tr_sessionClose 6655-6686, run_in_session_thread_r (DEV session.627).
- Upstream: an exception leaving the session thread's function (session-thread.cc:164; closures :218/:281, loops :253/:259) calls std::terminate.
- Fix: catch_unwind at the spawn closure; on a panic one line naming the session thread, then std::process::abort; the close guard does not release the closer during an unwind; a refused close post is a second close (assert, return). ev_loop.rs unchanged. Design: docs/audit/batches/A106/BUG-109-design.md.
- Tests: `tests::bug109_regress` A1 closure, A2 timer, A3 socket, A4 shutdown loop (Linux, child process, SIGABRT), G1 guard, S1 second close; converted: session_thread RV9, bug100 T2 (T2a in process, T2b child), T3, bug102 T5, bug98 P98a/b (plain EvLoop).
- Other threads: curl (web.rs:729) and verify (verify.rs:624) hang on a panic today; separate units proposed (design sec. 4).
- Status: designed (109-D109); not fixed.
```

## Findings outside the task (not fixed, not numbered)

- **F1.** `TR_ASSERT` is a no-op in release builds (`tr_assert.rs:47-53`). The BUG-102 dead-thread review (5e33b343,
  M6 and Code form (3)) relies on "TR_ASSERT aborts the same way in every build", which is wrong.
- **F2.** The curl thread's panic is discarded at `web.rs:805-808`. A dead curl thread leaves every later fetch queued
  forever (section 4, row 2).
- **F3.** A panicking verify thread makes `tr_verify_worker::destructor` poll forever (`verify.rs:624`, `702-706`), and
  tr_sessionClose hangs with it (section 4, row 3).
- **F4.** A panic of the daemon's `tr-signals` thread (`daemon_posix.rs:62-75`, `debug_assert!` at 68) leaves
  SIGTERM/SIGINT/SIGHUP blocked in every thread (section 4, row 7).
- **F5.** Under U, a failing assertion inside a session-thread closure (e.g. `session_thread.rs:1209`, `1211`, and every
  test closure that asserts on the session thread without its own catch) aborts the whole test binary. On the macOS host
  that is a SIGABRT crash report (RULEBOOK-OPS "No deliberate crash"). Session-thread tests should then run in the
  container only, or wrap their closures in the catch-and-re-raise helper of bug97/rw31c.
- **F6.** D-19064's ruling "tr_sessionClose with a refused post skips the wait and goes to the drop" is a double free
  under U (section 3). It needs an OWNER restatement.
