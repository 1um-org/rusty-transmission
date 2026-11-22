# BUG-102: tr_sessionClose when the session thread has died (review 109-RX102d)

Base: c637cc2f (branch A106-RX102d). Read-only review; no build, no run. All lines are at c637cc2f.
Scope: OWNER ruling D-19064 "tr_sessionClose with a refused post skips the wait and goes to the drop (inside BUG-102)";
the dead-thread case of the explicit drop sequence (BUG-100, `tr_session_drop_fields!`).

## Verdict

**Skip-the-wait is safe: YES, with conditions.** As ruled ("a refused post skips the wait") it does **not** cover the
dead-thread case at c637cc2f. A dead session loop still **accepts** posts, so the closer's post is not refused and the
closer still hangs. The form is safe only with the MUST list below. The worst item is M3: without it the dead-thread close
**aborts** in a debug or test build once D-19064's "a second panicking field drop aborts" lands.

### MUST

- **M1. A dead loop must refuse posts, and the refusal reason must be visible.**
  - The registry entry stays open after the session thread dies. `closed` is set only by `post_final`
    (session_thread.rs:858-866); the entry is removed only by session_thread_'s drop, after the join (session_thread.rs:468).
  - So `SessionLoops::run` (session_thread.rs:882-893) pushes the close closure into a queue that nobody drains, and
    returns true.
  - `tr_session::run_in_session_thread` (session.rs:1648-1651) also throws the bool away, so tr_sessionClose
    (session.rs:6675-6682) waits forever either way.
  - Required: a death mark set by the dying session thread, and a `run` result that tells Dead from Closed and Miss.
    See "Code form" (1) and (2).
- **M2. The wait must also end when the thread dies after the close post was accepted.** Two cases:
  - The thread died after the post was queued but before it ran.
  - closeImplPart1 ran, then a later turn panicked: a timer in the deadline wait, Part2 itself, or a posted closure.
  - Nothing then sets the promise. The save timer that would run Part2 sits on a dead loop and is dropped only after the
    wait. ClosePromiseGuard exists only at the end of Part2 (session.rs:6598, 6623).
  - Skipping the wait only on a refused post leaves this hang in place. The wait must end on "promise set OR loop dead".
    See "Code form" (3).
- **M3. No member drop before field 49 may panic in the dead case.**
  - The closer drops `rpc_server_` (field 6; closeImplPart1 never ran, session.rs:6448). Its drop calls
    `debug_assert_session_thread` (rpc_server.rs:2787 -> 637-650).
  - The registry entry is still present, so `am_in_session_thread` returns `Some(false)` and the `debug_assert!` panics
    on the closer.
  - That becomes `first_panic`. The session thread's own panic, re-raised by field 49's join, is then a second panicking
    field drop: it is discarded at c637cc2f (session.rs:3456-3459), and **aborts** under the D-19064 ruling.
  - `rpc_server_` is always `Some` after init (session.rs:8334), so this hits every dead-thread close in a debug build.
  - Required: a dead loop answers `am_in_session_thread` with `None`, treated "as a miss: nothing runs on it any more",
    which is that function's own rule at rpc_server.rs:643-644.
  - The same applies to `HttpServer`'s R2 check (rpc_conn.rs:267-275, `debug_assert_eq!` on the home thread) when RPC is
    enabled and started. It must also accept a dead home loop, or the dead path must skip only that assertion. With
    rpc-enabled false (upstream default; the test) the server core is `None` and R2 does not fire.
- **M4. BUG-98 lands first (or in the same batch).**
  - A session thread killed by a panicking **timer** callback leaves `running_alive_` pointing at the dead thread's
    `alive` stack cell (timer_ev.rs:360-366: the reset at 366 is skipped by the unwind).
  - The closer's drop of that timer then writes through it (timer_ev.rs:421-425): a write into a dead thread's stack,
    which is UB, and an ASan stack-use-after-return or SEGV.
  - Until BUG-98 is in, the dead-thread test must kill the thread with a panicking posted **closure**, not a panicking
    timer.
- **M5. The closer must do the steps of closeImplPart1/Part2 that the field drops do not cover and that are not safe to
  skip.** Only one such step exists: `tr_utp_close`.
  - `utp_context` (field 17) is a raw pointer, and its field drop frees nothing.
  - `tr_utp_init` always creates the context (tr_utp.rs:351-367). Without `utp_destroy` the context leaks, and LSan
    reports it (scripts/asan.sh:77 `detect_leaks=1`).
  - The destroy must run at Part2's place in the order: after `peer_mgr_` (field 11), before `udp_core_` (field 22). In
    field order that is the slot of `utp_context`. See "Code form" (4).
  - The full list of skipped steps is in section 2.
- **M6. The `# Safety` of tr_sessionClose names a second close as a contract breach.** That text is below.
  - Once a refused post skips the wait, a second close (concurrent, or after the first one freed the session) no longer
    hangs. It drops freed fields: a double free.
  - Only a **Dead** refusal may skip the wait. A **Closed** refusal (a second close while the first is in progress) and a
    **Miss** (the session is already freed, or was never registered) are breaches. They must not reach the drops:
    `TR_ASSERT` fails, which aborts the same way in every build (tr_assert.rs:89-95).

### SHOULD

- **S1. End session_thread_'s 5 s wait on a dead loop.**
  - The destructor waits for `!is_looping_` for up to `Deadline` (session_thread.rs:449). A dead thread never toggles
    it (the toggle is at session_thread.rs:625, skipped by the unwind), so every dead-thread close costs 5 s.
  - Add `|| dead` to the predicate. Do not clear `is_looping_` from the death guard: `TR_ASSERT!(is_looping_)` at
    session_thread.rs:431 would abort.
- **S2. Optionally save stats in the dead path.** `stats().save()` and `torrent_queue_.to_file()` are thread-agnostic
  file writes; the closer could do them. Skipping them is safe: the only effect is that the data is not persisted.
- **S3. Scan the capture types of posted closures for a `Drop` that dereferences the session.**
  - Leftovers of the dead queue are dropped by field 49's glue, after fields 1-48 have been freed. On the Err path they
    are dropped **during** the resume_unwind (session_thread.rs:472-474 skips the drain at 478-485), so a panic in one of
    them is a double panic: an abort.
  - Checked, all inert:
    - `SessionPtr`: Copy, no Drop (session.rs:1613-1631).
    - `LeakUnrun`: forgets (web.rs:80-85).
    - `ClosePromiseGuard`: touches only the closer's local promise, which is alive until the function returns
      (session.rs:6628-6636).
    - The mediator `run` payload: an AssertSend of a FetchDoneFunc and a response (session.rs:4155-4158).
    - The webseed post: an `Arc<Core>` and a byte count (webseed.rs:677-678).
  - Not checked: every other `queue_session_thread` / `run_in_session_thread` caller.

### Accepted in the dead path (documented, not fixed)

- **Live torrents are not freed.** `tr_torrentFreeInSessionThread` asserts the session thread (torrent.rs:4741, 4750;
  `TR_ASSERT` aborts), so the closer cannot run it. `torrents_`'s drop frees the table only, so the torrents leak. The
  dead-thread test therefore uses a session with no torrent.
- **State behind `LeakUnrun` leaks.** This is in-flight done state (e.g. the ip cache query's `Weak`,
  ip_cache.rs:716): if the thread dies with it in flight, the state is leaked (web.rs:60-61). The test waits until the
  web layer is idle before it kills the thread.

## 1. Queue state after the thread died

**Death.** A panic in a closure run by `on_work_available` (session_thread.rs:655-658) or in a timer callback unwinds out
of `call` (ev_loop.rs:531-545). On the way out:
- `RunGuard` clears `running` and notifies (ev_loop.rs:322-328).
- `run_loop` exits; `PollGuard` puts the poll back and clears `running_loop` and `loop_thread` (ev_loop.rs:330-343).
- `session_thread_func` (session_thread.rs:563-627) unwinds without the second loop and without `toggle_looping`, and the
  thread ends with the panic.
- `is_looping_` stays true and `is_shutting_down_` stays false.
- The registry entry stays: it is not closed (`closed` is written only by `post_final`) and not removed (only the
  destructor removes it, session_thread.rs:468).

**Where queued closures go:**
- **The stolen batch** (the local VecDeque of the `on_work_available` that panicked, session_thread.rs:650): the closures
  behind the panicking one are dropped unrun **on the dying thread**, in order, during its unwind. This includes a
  `ClosePromiseGuard`: its drop sets the promise there, and tr_sessionClose then goes on normally.
- **`shared_.work_queue_`** (posted after that batch was stolen, before or after the death): pushed, and the work event
  is activated (`SessionPoster::push`, session_thread.rs:791-796). Nothing runs them. They are dropped unrun **by the
  closer**, at field 49 (`session_thread_`):
  - Err path (the thread panicked): `resume_unwind` at 473 skips the drain. The glue then drops `work_queue_event_`,
    `evbase_` and `shared_`. The last `Arc` of `shared_` drops the VecDeque, during that unwind, inside field 49's
    `catch_unwind`.
  - Ok path: by the drain at 483-485.
- **With the death mark (M1)**, posts made after the mark are refused and dropped **on the posting thread** (`missed`,
  session_thread.rs:825-828): the curl thread, the verify thread, the closer.

**Can a dropped closure touch the session?** Only through a captured `Drop` that dereferences it. The checked types are in
S3 and all are inert. The session thread does nothing after its death, so no closure **runs** while the members drop.
That is the claim of session.rs:6697-6699, which holds in the dead case for a different reason: the thread is dead
instead of being closed by `post_final`.

## 2. The curl thread, and the steps that closeImplPart1/Part2 did not run

**web_ (field 13) is dropped by the closer** (glue order; upstream's `delete session` drops it on the closer too,
session.cc:1533).
- `Drop for tr_web` (web.rs:803-811) calls `startShutdown(0)` (deadline = now) and joins.
- The curl thread's last turns (web.rs:606-665):
  - `deadline_reached` ends every running task as TimedOut. `complete` -> mediator `run` (web.rs:552-558 ->
    session.rs:4148-4158) -> `SessionLoops::run`.
  - Without M1, the closure is pushed into the dead queue and dropped at field 49. With M1, it is refused and dropped on
    the curl thread. Done state behind `LeakUnrun` is leaked in both cases, with no `Rc` count change off thread.
  - Tasks still queued (e.g. from `announcer_`'s `flushCloseMessages`, field 8, announcer.rs:974-987) start once and are
    ended as TimedOut on the next pass: at most about 1 s (the `multi.wait`, web.rs:639).
- **clamp** (web.rs:331 -> session.rs:4119-4130): takes the session lock through the registry (alive until field 49) and
  reads `torrents_` (field 16) by place. That field is dropped only after web_'s join, and nothing the closer drops
  before web_ is read by clamp.
- **Webseed `on_data_received`** (webseed.rs:656-679): uses only `Core`'s `Arc`s and the session mutex `Arc`. Its post
  goes to the dead queue, or is refused (M1).
- No other session field is read by the curl thread (session.rs:663-674). The join is the happens-before for every
  field after 13.

**Steps of closeImplPart1 (session.rs:6432-6517) and closeImplPart2 (6551-6624) that are missing in the dead case:**

| step | dead case | verdict |
|---|---|---|
| `is_closing_ = true` | not set | safe to skip (no reader runs) |
| utp_timer, verifier_, save/queue/now timers, rpc_server_, dht_, lpd_ reset | field drops 1-7, 10, same order | covered. rpc_server_ needs M3; timers need M4. verifier_'s drop polls until its thread stops (verify.rs:685-709); its posts are refused or queued |
| port_forwarding_, bound_ipv6_/v4_ reset (early in Part1) | field drops 19, 23, 24: after web_, ip_cache_, torrents_ | covered by drop. The order differs from Part1 but matches upstream `~tr_session`; the mediator reads were not traced (fixture: port forwarding off) |
| `torrent_queue_.to_file` | skipped | safe; not persisted (S2) |
| torrents freed most active first (`tr_torrentFreeInSessionThread`) | skipped; torrents leak | cannot be done off the thread (asserts); accepted, test has no torrent |
| `announcer_->startShutdown()` | skipped; announcer_ (8) is dropped and `flushCloseMessages` sends the stops through the live web_ | safe |
| `ip_cache_->try_shutdown()` | skipped | safe: the cache is dropped whole at field 15 |
| `web_->startShutdown(10s)`, the Part2 deadline wait | skipped; web_'s drop does `startShutdown(0)` + join | safe: no wait for stop announces, as with an expired deadline |
| `cache = None` | field 12 | covered |
| save_timer_ stop + deferred drop | field 3 (the timer is not running: the thread is dead) | covered |
| announcer_, announcer_udp_ reset | fields 8, 9 | covered |
| `stats().save()` | skipped | safe; not persisted (S2) |
| `peer_mgr_` reset | field 11 | covered |
| `openFiles().close_all()` | field 27's drop closes the files | covered |
| **`tr_utp_close`** (utp_destroy) | **missing** | **the closer must do it (M5)** |
| udp_core_ reset | field 22 | covered, after M5's destroy |
| `web_.take()` on the session thread (BUG-102) | field 13 on the closer | covered (above) |
| `ip_cache_.take()` on the session thread (BUG-99) | field 15 on the closer | see section 3 |
| `post_final(guard)` | never | replaced by the death mark (M1) |

## 3. Thread-affine members released by the closer

The happens-before edge with the dead thread is the registry mutex: the death mark is written under it as the thread's
last session-related act, and the closer reads it under the same mutex (M1/M2). With that edge, the closer is the only
thread that touches these members after the curl join (web_, field 13); before that join the curl thread touches none of
them.
- **`ip_cache_` (`Rc`, field 15).** The normal path takes it on the session thread so that every count change stays
  there (BUG-99). In the dead case the session thread made its last count change before the mark, and every later change
  is on the closer. Its timers' `Weak`s go with it, and its in-flight query state is leaked by `LeakUnrun`, not dropped
  off thread. Safe in the dead case, and accepted as a type-level exception: an `Rc` dropped off its creating thread,
  with no concurrency.
- **`rpc_server_`'s `Rc<Inner>` and the `Weak`s in its timers (BUG-80b), and the peer_io/peer_msgs `shim::WeakPtr`s in
  timers.** Same argument. These need M3 for the debug checks.
- **Timers on the dead base** (`EvTimer` through the Bridge, timer_ev.rs:415-428). `disarm` takes the core mutex, and
  `wait_not_running` does not wait because the unwind cleared `running`. Safe from the closer, except for the dangling
  `running_alive_` (M4).
- **`ActiveEvent` / `EvLoop` of the dead thread** (field 49). `free_event` and `event_base_free` (ev_loop.rs:1020-1044,
  1276-1280) take the mutex and do not wait. No callback is running and no loop is polling.
- **Sockets and watches** (udp_core_, bound sockets, lpd, dht). Deregistration goes through the loop's `mio::Registry`
  (thread-safe, ev_loop.rs:1029) and `close(2)`: safe.

**Order.** The field order is upstream's `~tr_session` order (session.rs:3361, 3428-3440). In the dead case it releases
web_ (13) before ip_cache_ (15), like the normal path (session.rs:6612, 6615). The one order the closer must add is
utp_destroy between fields 11 and 22 (M5).

## 4. Re-raising the session thread's panic

- Field 49's drop (session_thread.rs:427-486) runs as follows:
  - It waits up to 5 s (S1).
  - The join returns Err (458), the entry is removed (468), and `resume_unwind(payload)` runs (473).
  - The glue drops the remaining fields of the thread object; the queue leftovers are dropped here (section 1).
  - The macro's `catch_unwind` for field 49 (session.rs:3456) catches the panic.
- If no earlier field panicked, this payload is `first_panic`. Fields 50-54 drop, the memory is freed, and
  `resume_unwind(first_panic)` runs (session.rs:6704-6706): **the session thread's panic is re-raised by tr_sessionClose,
  as today.**
- Interaction with D-19064 ("a second panicking field drop aborts as today"):
  - In the dead case, every panicking drop before field 49 turns the close into an abort, because the join re-raise is
    then the second panic.
  - M3 removes the only one found that fires on every debug close: the `rpc_server_` check.
  - At c637cc2f (catch and discard) the payload re-raised would be that **assertion's**, not the thread's. So until M3
    lands, the test also fails at c637cc2f on its payload check.
- A panic in a leftover closure's drop at field 49 happens during field 49's own unwind. That is a Rust double panic and
  aborts whatever the macro does (S3).

## 5. Code form

(1) The death mark in session_thread.rs. The guard is the **first** local of `session_thread_func` (563), so it is the
last session-related thing dropped on the unwind; only the spawn closure's `Arc<Shared>` and `SendPtr` drop after it.
```rust
// [deviation: session_thread.018] BUG-102 (dead thread): a session thread that unwinds marks its registry entry dead
// (closed and dead) under the registry lock, so that later posts are refused on the posting thread and tr_sessionClose
// does not wait for a promise that nothing can set any more; the lock is the happens-before edge to the closer
struct DeathMark<'a>(&'a std::sync::Arc<tr_session_thread_impl__Shared>);
impl Drop for DeathMark<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            SessionLoops::mark_dead(self.0);
            self.0.dead_.store(true, Ordering::SeqCst); // S1: ends the destructor's Deadline wait
            let _g = self.0.is_looping_mutex_.lock();
            self.0.is_looping_cv_.notify_one();
        }
    }
}
// in session_thread_func, first statement:
let _death = DeathMark(this);
```
`SessionPoster` gets a `dead: bool` field. `SessionLoops::mark_dead(shared)` sets `closed = true; dead = true` on the
entries whose `shared` is `Arc::ptr_eq`. `am_in_session_thread(addr)` returns `None` for a dead entry (M3).
`session_mutex` and `event_base` stay as they are: the curl thread's clamp still needs the lock until web_'s join.
Destructor predicate at 449: `|| !shared.is_looping_.load(..) || shared.dead_.load(..)`.

(2) `run` reports why it refused:
```rust
pub(crate) enum Posted { Queued, Inline, Closed, Dead, Miss }
pub(crate) fn run(addr: usize, func: tr_session_thread_impl__callback) -> Posted
```
`Some(p) if p.dead => Dead`, checked before `!p.closed`. `post` and `post_final` keep their bool. `tr_session::
run_in_session_thread` gets a `#[must_use]` twin, e.g. `run_in_session_thread_r(...) -> Posted`, so that the many callers
that ignore the result do not change.

(3) tr_sessionClose (replaces session.rs:6674-6682):
```rust
    // [deviation: session.622] BUG-102 (dead thread): a close posted to a dead session loop is refused and goes straight
    // to the member drops; a close accepted and then stranded by the thread's death ends its wait on the death mark
    // (upstream waits on the promise only, session.cc:1531: an exception on the session thread terminates the process
    // there, so it never reaches a close with a dead thread)
    // SAFETY: the pointers wrapped above stay live until the session-thread closure has completed, as upstream
    let posted = unsafe { tr_session::run_in_session_thread_r(session, move || ..closeImplPart1.., ()) };
    match posted {
        Posted::Queued | Posted::Inline => {
            while !closed_future.wait_for(std::time::Duration::from_millis(100)) {
                if crate::session_thread::SessionLoops::is_dead(session as usize) {
                    break;
                }
            }
        }
        Posted::Dead => {}
        // a second close (concurrent, or of a freed session): contract breach (# Safety), never the member drops
        Posted::Closed | Posted::Miss => TR_ASSERT!(false),
    }
```
- `closed_promise` stays a local until the function returns, so a `ClosePromiseGuard` dropped later (at field 49) still
  sets a live promise exactly once.
- The 100 ms poll is a deviation from upstream's untimed wait. An alternative with no timed wake is a closer-side
  condvar that the registry fires from `mark_dead`; it is larger.
- `Inline` cannot occur: the caller asserts that it is not on the session thread (session.rs:6662).

(4) M5, utp_destroy at its slot. A statement before or after the macro expansion cannot keep Part2's order (the
destroy must run between fields 11 and 22). The two ways to keep it are to split the field list at `utp_context`, or to
give the field an owner type:
```rust
// [deviation: tr_utp.009] BUG-102 (dead thread): the context pointer is owned; its drop is utp_destroy when tr_utp_close
// did not run (closeImplPart2 nulls it), at the field's place in the drop order: after peer_mgr_, before udp_core_
pub struct UtpContextOwner(pub *mut tr_libutp_sys::utp_context);
impl Drop for UtpContextOwner { fn drop(&mut self) { if !self.0.is_null() { /* SAFETY: ... */ unsafe { utp_destroy(self.0) } } } }
```
The owner type is the recommended form: the field is the same, normal path unchanged, the dead path frees in Part2's order.

(5) `# Safety` of tr_sessionClose: replace the last sentence of session.rs:6657 with:
> The session is consumed: the call frees it, and a second tr_sessionClose of the same session is a contract breach,
> whether concurrent with the first or after it. It is not a wait: a post refused because the session loop is closed, or
> because no loop is registered, fails a `TR_ASSERT` (abort) instead of reaching the member drops, which would free them
> twice. If the session thread has died (a panic unwound it), the close does not wait: it drops the members on the
> calling thread, frees the session, and re-raises the session thread's panic. Live torrents are then not freed (they
> need the session thread).

### Container test (new file `src/tests/bug102d_regress.rs`, plus one line in `src/tests/mod.rs`; Linux only; plain and `scripts/asan.sh test`)

Common to both tests:
- `SessionTest`, default fixture settings: rpc-enabled false, no torrent, `this.session_ = null` as in bug102b.
- The close runs on a helper thread with `catch_unwind` around `tr_sessionClose(session, 2)`. The test waits on its
  result with `recv_timeout(30 s)`: a hang is a failure, not a hung run.
- Before the kill, poll on the session thread until `web_.is_idle()`, then one round trip. This guarantees no in-flight
  `LeakUnrun` state, so LSan has nothing to report.

- **D1, dead before close (refused post):**
  - Post `panic!("bug102d: session thread dies")` through `run_in_session_thread`.
  - Wait for the mark: a `SessionLoops::is_dead(addr)` test accessor.
  - Then close.
  - Assert: close returns Err; the payload downcasts to that message (re-raised as today); total time under 8 s (S1: well
    under 1 s); `SessionLoops::am_in_session_thread(addr) == None` afterwards; no ASan or LSan report.
- **D2, dies during the close (accepted post, stranded):**
  - Start a fetch to the silent server (copy of bug102b's `silent_server`/`accept_within`), so Part2 keeps waiting until
    the deadline.
  - On the session thread, create a 10 ms repeating timer. Once it reads `is_closing_ == true`, it **posts** a closure
    that panics (a posted closure, not a panicking timer: M4).
  - Close.
  - Assert as in D1. Also assert that the probe in the fetch's done closure is dropped (refused or leftover) and never
    run.
- **Mutations:**
  - No death mark: both tests time out at 30 s.
  - `am_in_session_thread` not None for dead: the payload is BUG-80b's assertion; it aborts under the D-19064 form.
  - No `UtpContextOwner` drop: LSan leak `utp_init` under asan.sh.
  - Wait loop without the dead check: D2 times out.
- Mutations run in the container only (the abort is a crash signal: RULEBOOK-OPS "No deliberate crash on the macOS
  host").

## UPSTREAM note

- Upstream waits the same way: `closed_future.wait();` (libtransmission/session.cc:1531, in tr_sessionClose
  1518-1534), then `delete session;` (1533). Its destructor joins at session-thread.cc:192, after
  `wait_for(lock, Deadline, ...)` at :190.
- Upstream cannot reach a close with a dead session thread. An exception escaping a work closure (`func();`,
  session-thread.cc:218) or a libevent callback leaves the thread function, and `std::terminate` ends the process.
- The dead-thread path is therefore Rust-only: unwinding makes the death survivable. Its rows are deviations
  (session.622, session_thread.018, tr_utp.009), not upstream-bug rows.

## Findings outside the task (not fixed, not numbered)

1. tr_sessionClose ignores `run_in_session_thread`'s result: `tr_session::run_in_session_thread` (session.rs:1648-1651)
   discards `SessionLoops::run`'s bool, so no caller can see a refusal.
2. A dead session loop accepts posts until field 49 (session_thread.rs:833-843, 882-893). Callers that post and wait hang
   on a dead thread: tr_sessionLoadTorrents' T8 path covers only Closed (session.rs:6918).
3. `rpc_server_`'s `debug_assert_session_thread` (rpc_server.rs:643-646) panics when the server is dropped off a
   registered but dead loop.
4. `Drop for tr_session_thread_impl` drops the queue leftovers during `resume_unwind` on the Err path
   (session_thread.rs:472-485), so a panicking leftover drop is a double panic (abort).
