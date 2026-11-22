# BUG-100, BUG-101, BUG-102: the session's drop sequence (one design)

Worker 107-D102 (opus, designer), COORD 107, cell A106. Design only: no product code, no build, nothing run.
Base: A106-D102 = e5712829 (BUG-99 head: `ip_cache_.take()` on the session thread in closeImplPart2). Line numbers are
those of e5712829 unless marked. Inputs: DECISIONS D-19061, D-19062; BUG-100-design.md (A106-D100 69e566ef, "D100");
its review (A106-RD100 0ede0e53, "RD100", M1-M4, S1-S4); handover/coord-106.md (A106); RW-19c wave 2 design (A106-D19
90a564fd, S4) and review (A106-RD19 96fe1d19); COORD 107's note from the cross-thread review A106-RX99 4848477f (F1, F6).
Model: `docs/audit/batches/A106/BUG-100-miri-model.rs` (updated here; **written, not run**).

## 0. Answers

- **Real race: yes.** On the deadline exit, a late done closure on the session thread runs while the tr_sessionClose
  caller drops the session's members. Concretely: `onBlocklistFetched_owned` (rpcimpl.rs:1359) -> `tr_blocklistSetContent`
  (rpcimpl.rs:1403) writes `blocklists_` at session.rs:7253/7257 and reads `settings_` at 7247 (via 1946), while the
  closer drops `blocklists_` (field 3346) and `settings_` (3372) in `drop(Box::from_raw(session))` at session.rs:6565.
  The two sides have no happens-before edge: an unsynchronised write against a drop, then a use after free. A second
  real case is COORD 107's F1: a client done callback that calls `tr_sessionFetch` reads `web_` at session.rs:2757 while
  `tr_web::drop` runs or after the Box is freed (dropping the field leaves a dangling `Some`). Upstream has the same
  shape (sec. 4).
- **BUG-102 fix:** the explicit order puts the web_ join and the session-queue drain before every member drop.
  closeImplPart2's tail drops `web_` on the session thread, just before BUG-99's `ip_cache_.take()`. Then it does not
  set `closed_promise` inline: it queues a closure that sets it. That closure sits behind every done closure the curl
  thread posted during the join, because the queue is FIFO. When `closed_future.wait()` returns, the curl thread is
  joined and every late closure has run. No member has been dropped yet. A set-on-drop guard keeps today's panic
  behaviour (sec. 5.3). No closed flag is used.
- **F-100a: RW-19c S4 removes it.** After S4 the curl thread reads only its own boxed `tr_session__WebMediatorSend`,
  which holds the raw constructor pointer (T0). The transmute (web.rs:733) and the borrowed field address
  (session.rs:8150) are gone. No F-100a commit is needed if S4 lands in this cell before BUG-100's gate. Fallback if S4
  is dropped: sec. 7.3.
- BUG-100 and BUG-101 stay as the OWNER ruled them. Only the line numbers move. Sec. 7 and 8 give the macro,
  catch_unwind and test details.

## 1. Close path at e5712829 (what already runs before the closer's drops)

- closeImplPart1 (session.rs:6349-6440, session thread): sets `is_closing_`. Then it empties `utp_timer`, `verifier_`,
  `save_timer_`, `queue_timer_`, `now_timer_`, `rpc_server_`, `dht_`, `lpd_`, `port_forwarding_` and `bound_ipv6_/v4_`.
  It frees every torrent and calls `announcer_.startShutdown`, `ip_cache_.try_shutdown` and `web_.startShutdown(10 s)`.
  It sets `cache = None` and arms the closeImplPart2 timer.
- closeImplPart2 (6464-6515, session thread, every 50 ms): it waits until web, udp announcer and ip cache are idle, or
  until the deadline passes. Then: `save_timer_` taken (drop queued, 6489); `announcer_ = None`; `announcer_udp_ = None`;
  stats saved; `peer_mgr_` null; files closed; utp closed; `udp_core_ = None` (6507); `ip_cache_.take()` (6510, BUG-99);
  `set_value` (6514).
- tr_sessionClose (6538-6566, caller thread): `closed_future.wait()` (6561), then `drop(Box::from_raw(session))` (6565).
- So when the closer starts, fields 1-12 (utp_timer .. cache, 3318-3330) and `ip_cache_` are empty (None/null).
  `web_` is the first field whose drop does anything.

## 2. The class: closures that can run on the session thread between the start of the drop and the session_thread_ join

Sources on the deadline exit. (a) The curl thread's last turn inside `tr_web::drop` (web.rs:810-818): `deadline_reached`
(web.rs:615) -> `end(TimedOut)` -> `complete` -> `mediator.run` (web.rs:561) -> `WebMediator::run` (session.rs:4066-4076)
-> `SessionLoops::run` by address (session.rs:1604-1607). It posts every running task's done closure (status 408). (b) A
task that finished normally (200) between Part2's last deadline check and the curl thread's last turn: its done closure
is posted in the same way. Web's own deadline is 10 s (6415) and the session's is `timeout_secs`, so with a short
close timeout this window is long. (c) Anything already queued when Part2 sets the promise. Posting reads no session
memory (RW-31f S4c). The session thread runs the queue in FIFO order (session_thread.rs:518 push_back, 650 swap, 655
in order).

Done closures that can be in flight (every `tr_session::fetch` caller, grep at e5712829):

| # | closure (lines) | fields read / written on the session thread | verdict today (base) | after BUG-102 |
|---|---|---|---|---|
| C1 | announce done: announcer_http.rs:295 onAnnounceDone -> announcer.rs:3559-3564 | reads `announcer_` (field 8, 3325) only; None since Part2 -> skip | no byte race (read of a None that the drop glue does not write). Formally a read during `drop_in_place` of that field once BUG-100's form lands | runs before any drop |
| C2 | scrape done: announcer_http.rs:1121-1125 onScrapeDone (1008) -> announcer.rs:3415-3420 | same as C1 | same as C1 | same |
| C3 | announcer stop-event closure announcer.rs:979 | none (empty body) | none | same |
| C4 | ip cache query done (ip_cache.rs:720, BUG-99) | none: its Weak is dead (cache taken at 6510) | closed by BUG-99 | same |
| C5 | webseed done (webseed.rs:639-646) | `core.session_mutex` (an Arc clone, not the field), `with_peer` -> None (webseed freed with its torrent in Part1) | none | same |
| C6 | onPortTested (rpcimpl.rs:1301) -> tr_rpc_idle_done (232) -> rpc_server reply (rpc_server.rs:1545-1572) | none: the reply checks its `ReplyToken` (BUG-21), and the server is gone, so it returns. It does not read `rpc_server_` | none | same |
| C7 | onBlocklistFetched_owned (rpcimpl.rs:1359), status 200 | whole-object `session_ref(session)` (1384, reads `config_dir_`); `tr_blocklistSetContent` (7240-7263): session lock via the registry (7243), reads `settings_` (7247), **writes `blocklists_`** (7253, 7257), emits to its observers | **REAL RACE** with the drops of `blocklists_` (3346) and `settings_` (3372) at 6565; plus a whole-object `&tr_session` against the closer's writes | runs before any drop |
| C7' | the same, status != 200 (the 408 path) | tr_rpc_idle_done only (C6) | none | same |
| C8 | onMetadataFetched (rpcimpl.rs:1459), status 200/221 | `tr_torrentNew` -> init writes `torrents_`, reads `settings_`, `timer_maker_`, `session_thread_` (event base), and calls `announcer_.as_mut().unwrap()` (torrent.rs:5173) | **REAL RACE** like C7 (many fields), and a panic on the None announcer | runs before any drop; the panic stays (finding F-102a, sec. 12) |
| C9 | `tr_sessionFetch` client done callbacks (session.rs:4096, C API, tests) | anything a client calls. COORD F1: a nested `tr_sessionFetch` reads `web_` (2757) | **REAL RACE** with `web_`'s drop and a **use after free** after it. The dangling `Some` is read; web.rs:747's early return only helps while the Box is alive | runs before any drop; `web_` is None by then, so a nested fetch is a no-op (2757 `if let Some`, upstream `if (web_)`) |
| C10 | `tr_rpc_request_exec` client callbacks (rpcimpl.rs:2372, C API) via C6-C8 | as C9 | as C9 | same |
| C11 | Part2's own queued timer drop (6489) | none (drops the stopped timer) | none | queued before the promise |

Corrections to D100's table (sec. 3), as COORD 107 asked. **`web_` is read by others**: by C9/C10 through
`tr_session::fetch` (2757), on the session thread, during and after its drop. So `web_` belongs in BUG-102's field
list. **`blocklists_`, `settings_`, `torrents_`, `timer_maker_`, `session_thread_`** are read or written late by C7/C8
(D100 listed only `announcer_` and `ip_cache_`). RD100 asked whether any late closure reads `session_thread_`. Only C8
does (the event base for the new torrent's timers, through `tr_session::event_base`, session.rs:1611-1614), and only
before BUG-102. Posting never reads it (registry by address).

Other session-thread posters after the drop starts (by reasoning): the curl thread is joined; Part2 queues only C11.
`cache_read` (7872) needs `cache` (None). webseed.rs:764 and torrent_magnet.rs:751 need a live torrent (all freed in
Part1). Client threads may not call the API concurrently with tr_sessionClose (its `# Safety`, upstream contract).

## 3. Upstream comparison

- `tr_sessionClose` (session.cc:1518-1534): `closed_future.wait(); delete session;`. ~tr_session destroys the members
  in reverse declaration order (session.h:1340-1510): `announcer_` (1487) before `web_` (1460), `web_` before
  `web_mediator_` (1459), `blocklists_`, `torrents_`, ..., then `session_thread_` (1356) nearly last.
- `~tr_web` -> `~Impl` (web.cc:227-231): startShutdown(0), then join. On its last turn the curl thread runs
  `timeout_task` -> `remove_task` -> `done()` -> `mediator.run` (web.cc:733-741, 704-716, 379-387). That posts every
  running task's done function to the still-running session thread (session.h:1179-style `run_in_session_thread`).
- So upstream has the same class. C7 there: `onBlocklistFetched` -> `session->blocklist...` writes the blocklists
  member while ~tr_session destroys it. C8: `tr_torrentNew` with `announcer_` reset is a null dereference. C9: `fetch`
  reads a `web_` that `~unique_ptr` has reset or is resetting. C6: the reply lambda uses the freed `server`. That one
  is fixed in the port by BUG-21. A formal C++ data race even for C1/C2 (RD100 (7): libstdc++'s `~unique_ptr` stores
  nullptr). All of this is upstream-same and only on the deadline exit, or with a normal completion inside the close
  window.
- Upstream row proposed in sec. 10. The port's fix deviates in thread and order (sec. 5.4).

## 4. Why not a closed flag

A flag that done closures (or `WebMediator::run`) check is not enough alone. A check-then-run on the session thread
races with the closer's flag-set-then-drop unless the closer also waits for the running closure, and that wait is the
drain. Dropping the late done functions unrun also changes behaviour that callers see. Clients and rpc replies would
no longer get their 408 callback (today and upstream they do), and BUG-99/BUG-100's test expects `did_timeout` on the
session thread. The drain keeps every callback, keeps upstream's order of callbacks, and needs no new state.

## 5. BUG-102 fix

### 5.1 Edits (session.rs, e5712829)

1. closeImplPart2, between 6507 (`udp_core_ = None`) and BUG-99's block (6508-6510), insert:
   ```rust
   // [deviation: session.621] BUG-102: web_ is dropped here, on the session thread, before the ip cache and before
   // any member drop on the tr_sessionClose caller (~tr_session drops it there, session.cc:1533). Its drop joins the
   // curl thread, whose last turn queues the remaining done functions behind this call; the promise below is queued
   // after them, so they all run before tr_sessionClose drops a member. A later fetch sees no web_ (fetch's `if (web_)`)
   // SAFETY: `this` is the live session (`# Safety` contract of closeImplPart2); this is the session thread, so no late
   // done function runs while the field is written; the curl thread holds only its Arc of the web's shared state
   drop(unsafe { (*this).web_.take() });
   ```
   The relative order web_ then ip_cache_ is upstream's (web_ 1460 is destroyed before ip_cache_). BUG-99's argument
   still holds: the ip query's done closure is queued during this join and runs after the take, so its Weak is dead.
2. Replace 6512-6514 (`// tada we are done!`, SAFETY, `set_value`) with:
   ```rust
   // tada we are done!
   //|     closed_promise->set_value();
   // [deviation: session.621] the promise is set by a closure queued behind the done functions that web_'s drop
   // queued, so that they have all run when tr_sessionClose starts to drop the members (BUG-102); the guard also sets
   // it if that closure is dropped unrun (a panic on the session thread), as a finished closeImplPart2 did before
   let guard = ClosePromiseGuard(SessionPtr::new(closed_promise));
   // SAFETY: `this` is the live session (only the registry key, session.616); the closure only drops the guard
   unsafe { tr_session::queue_session_thread(this, move || drop(guard)) };
   ```
   and, next to closeImplPart2 (Rust-only, `[gap: Rust-only]`):
   ```rust
   /// Sets tr_sessionClose's promise when dropped (run or dropped unrun on the session thread).
   struct ClosePromiseGuard(SessionPtr<shim::Promise<()>>);
   impl Drop for ClosePromiseGuard {
       fn drop(&mut self) {
           // SAFETY: the promise lives on tr_sessionClose's stack until its wait returns, which needs this set; set once
           unsafe { (*self.0.get()).set_value(()) };
       }
   }
   ```
3. The `# Safety` text of tr_sessionClose (6535) and the SAFETY line of BUG-100's drop block: after BUG-102 no other
   thread touches session memory while the members drop. The curl thread is joined, the session thread's queue is
   drained and it idles in its loop (its loop state is the heap object behind `session_thread_`, not session bytes),
   until field 49 (`session_thread_`) stops and joins it.
4. Nothing else changes: `tr_session::fetch` (2757) already tolerates `web_ == None`, as upstream's `if (web_)`.
   `tr_web::fetch`'s early return (web.rs:747) stays.

### 5.2 Why this closes the class

The curl thread posts only before its join returns (happens-before through the join). The guard closure is queued
after the join on the same FIFO queue, so every C1-C10 done closure runs before it. Their effects happen-before
`set_value` -> `closed_future.wait()` -> the first member drop. Nothing internal queues behind the guard (sec. 2, last
paragraph). Every field in the table is therefore read or written only before the closer's first drop. **C7, C8 and C9
are closed**, and C1/C2's "read during drop_in_place" goes away with them.

### 5.3 Panic behaviour (kept)

Today a panic in a late closure ends the session thread. It is re-raised at `session_thread_`'s join
(session_thread.rs:472-474) after the other members were dropped. With the queued promise, if a late closure panics,
the unwinding loop drops the rest of its swapped-out batch (session_thread.rs:650-657), the guard closure included, and
so the guard sets the promise. Without the guard the closer would hang in `wait()`. The panic then surfaces at the same
join as today, through BUG-100's catch_unwind. Reasoning only. The test in 9.3 (T5) shows it.

### 5.4 Cost and deviation

- tr_web's drop (the curl join, at most one `multi.wait` of 1 s, web.rs:648) moves from the caller to the session
  thread. Nothing else runs there by then. While curl's `clamp` runs, it takes the session lock through the registry.
  The save-timer callback that runs closeImplPart2 holds no session lock (6423-6425, upstream 1486): checked at e5712829.
  The coder must keep this true; BUG-103/RW-19d must not wrap closeImplPart2 in the lock.
- Bonus: web's never-started tasks (`State.queued`) are now dropped on the session thread. That includes ip cache
  closures that hold a `Weak`, which UNS-14's note wants off other threads.
- Order: the effects of fields 1-12 are no-ops (all empty, sec. 1), so "web_ before them" changes no effect. web_
  before ip_cache_ is upstream's order.

## 6. The drop sequence after BUG-101, BUG-100, BUG-102 (deadline exit; the normal exit is the same with nothing late)

On the session thread, in closeImplPart2's tail (after 6507):

1. `web_` (3331), session thread: `tr_web::drop` does startShutdown(0) and joins the curl thread. While it runs, the
   curl thread may post C1-C10 (it reads its own mediator after S4; before S4 it reads `web_mediator_` and, via
   clamp, `torrents_`, which are both live). Sound: no other thread touches session memory. The session thread is
   inside this call, and the closer is blocked in `wait()`.
2. `ip_cache_` (3334), session thread, BUG-99 (unchanged).
3. Guard closure queued. The session thread returns from the timer, runs C1-C10 (fields as in sec. 2, all live), then
   the guard, which sets the promise.

On the caller of tr_sessionClose, after `closed_future.wait()`, BUG-100's per-field drops in declaration order. Each
field is under its own catch_unwind, then `dealloc`, then the first panic is re-raised. For every step below: curl
thread already joined; session thread idle in its loop (it touches only the heap object behind field 49).

4. Fields 1-12 `utp_timer` .. `cache` (3318-3330): all already None/null (Part1/Part2), so no effect. Sound: nothing
   reads them any more (C1/C2 ran in step 3).
5. Field 13 `web_` (None after step 1), 14 `web_mediator_` (raw pointer, no glue), 15 `ip_cache_` (None).
6. Fields 16-30 `torrents_`, `utp_context`, `alt_speeds_` (its mediator Box), `port_forwarding_` (None),
   `bandwidth_groups_`, `top_bandwidth_`, `udp_core_` (None), `bound_ipv6_`/`bound_ipv4_` (None), `torrent_queue_`,
   `blocklists_`, `open_files_`, `session_id_`, `default_trackers_`, `session_stats_`: plain drops. Sound: C7/C8 ran
   in step 3. That is the BUG-102 race, closed here.
7. Fields 31-47 `session_mutex_` (Arc; the registry holds its own clone until step 9's removal) .. `settings_`:
   plain values, callbacks (fn + pointer), C strings, settings. Sound: no reader left.
8. Field 48 `timer_maker_`: no timer remains on the loop (all session timers were emptied in Part1/Part2; torrents'
   are gone).
9. Field 49 `session_thread_` (3374), caller thread: loopexit, wait (Deadline 5 s), loopexit, join, registry removal,
   queue leftovers dropped unrun (session_thread.rs:427-486). A late panic is re-raised here (5.3). After this no
   other thread exists for this session.
10. Fields 50-54 `blocklist_dir_`, `torrent_dir_`, `resume_dir_`, `config_dir_lock_` (releases the lock file),
    `config_dir_`. These are still dropped when step 9 panicked (BUG-100 M1).
11. `dealloc(session, Layout::new::<tr_session>())` (the layout of `Box::new` at 8078); then `resume_unwind` of the
    first caught panic, if any.

## 7. BUG-100 (as ruled; details for the coder)

### 7.1 Form (session.rs 6563-6565 and after the struct, 3380)

One field list feeds both the drop statements and the exhaustive guard, as RD100 S1 asked:
```rust
// [deviation: session.618] BUG-100: one list of tr_session's fields in declaration order (= ~tr_session's order)
macro_rules! with_tr_session_fields {
    ($m:ident!($($a:tt)*)) => { $m!(($($a)*) utp_timer verifier_ save_timer_ /* ... the 54 fields, 3318-3379 ... */ config_dir_) };
}
macro_rules! tr_session_field_guard {
    (() $($f:ident)*) => {
        // a field added to or removed from tr_session without this list fails to build (E0027); a field listed twice
        // fails too (E0025); the order is checked by review
        #[allow(dead_code)]
        fn _tr_session_field_guard(s: tr_session) { let tr_session { $($f: _),* } = s; }
    };
}
with_tr_session_fields!(tr_session_field_guard!());
macro_rules! tr_session_drop_fields {
    (($s:ident, $first:ident) $($f:ident)*) => {$(
        if let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| std::ptr::drop_in_place(std::ptr::addr_of_mut!((*$s).$f)))) {
            $first.get_or_insert(p);
        }
    )*};
}
```
In tr_sessionClose, replacing 6563-6565:
```rust
//|     delete session;
// [deviation: session.618] BUG-100: ...(row text, sec. 10)
let mut first_panic: Option<Box<dyn std::any::Any + Send>> = None;
// SAFETY: session is the live session from tr_sessionInit (Box::new layout, 8078); every field is dropped exactly once,
// in declaration order, through its own place, so no whole-object Box or &mut is formed; <after BUG-102: no other
// thread touches session memory now (curl thread joined, session queue drained in closeImplPart2); before BUG-102:
// the late done functions of BUG-102 are the known exception>; dealloc runs after the last field, then the panic
unsafe {
    with_tr_session_fields!(tr_session_drop_fields!(session, first_panic));
    std::alloc::dealloc(session.cast::<u8>(), std::alloc::Layout::new::<tr_session>());
}
if let Some(p) = first_panic {
    std::panic::resume_unwind(p);
}
```
The unsafe operations come from the macro expansion and closures inside the one block, so this is one block. It
replaces the Box block, so the delta is 0. Struct comment 3317: add "tr_sessionClose drops them in this order by hand
(BUG-100)". The `# Safety` of tr_sessionClose (6535): "frees the session (field by field, then dealloc)".
Panic=abort profiles: same as today (no unwinding).

### 7.2 Tests (OWNER order)

- **T1 `bug100_box_drop_keeps_dropping_after_a_panicking_field`** (portable, `src/tests/bug100_regress.rs`). It is a
  plain struct `{ a: Counted, p: Panics, b: Counted }` in a `Box`. `catch_unwind(|| drop(boxed))` returns Err, and
  both `Counted` drops ran (Arc counters). This shows today's glue behaviour. "Memory freed" is shown only by LSan in
  the container ASan run (detect_leaks=1, scripts/asan.sh:77); on the host it is reasoning only. It passes on base and
  after; it pins the behaviour the per-field form must copy.
- **T2 `bug100_close_with_panicking_session_thread_releases_config_dir_lock`** (`#[cfg(target_os = "linux")]`,
  container only: a mistake here could abort). The session is created in a temp config dir. Before close, the test
  posts a self-requeuing closure `R` with `tr_session::queue_session_thread`. `R` reads no session memory: each run it
  checks a test-only flag that hook H1 (9.1) sets. H1 is introduced in BUG-100's commit, for this test, and BUG-102's
  tests reuse it. If the flag is not set, `R` sleeps 1 ms and requeues itself; once set it panics with `"bug100-T2"`.
  H1 fires after the promise, so the session thread
  panics after the promise and before `session_thread_`'s join. `catch_unwind(|| tr_sessionClose(s, 1))` is Err with
  that payload, and a new session `tr_sessionInit` in the same config dir has a lock status that is not `Contended`
  (then it is closed). LSan, in the container: no leak of the session allocation. On base this already passes (the
  glue keeps dropping). **Mutation that must fail:** the per-field list without catch_unwind (field 53 is not
  dropped, the lock is held, and the new session reports Contended). Hang-loop row:
  `"bug100_regress|libtransmission|tests::bug100_regress|--lib|15|8|"`.
- D100's silent-server close test stays as the non-regression guard (`tr_sessionFetch` to the silent listener, close
  1 s, done ran once on the session thread with `did_timeout`).

### 7.3 F-100a

- **S4 removes it.** S4's edit list (RW-19c-wave2-design.md sec. 2.2): `MediatorRef(Box<dyn tr_web__Mediator + Send +
  Sync>)`; the transmute at web.rs:733 is deleted; session.rs:8150 becomes
  `tr_web::create(Box::new(tr_session__WebMediatorSend(tr_session__WebMediator::new(this))))`. `this` is the
  constructor's raw pointer (8140), T0. No reference into `web_mediator_` remains on the curl thread. A whole-session
  retag can no longer pop the curl thread's tag (RD19 agrees). Model: `fa_transmute` FAIL, `fa_owned` PASS.
- Condition: S4 lands in this cell before BUG-100's gate (BUG-100's SB claim depends on it). S4's record says it
  removes F-100a.
- Fallback, only if S4 is dropped or deferred: its own commit inside BUG-100 with its own DEV row
  `DEV web.614` (next free after S4's web.613; COORD confirms). `tr_web::create(mediator: *mut (dyn tr_web__Mediator +
  Send + Sync))`; session.rs:8150 passes `std::ptr::addr_of_mut!((*this).web_mediator_)` as `*mut dyn`; web.rs:733
  stores it as is (no transmute; same unsafe count: the transmute block is gone, and the deref in `get` stays). The
  other `create` callers (web_test, bug40, bug54, uns06b, show.rs) pass `&mut m as *mut _`. Model: `fa_raw` PASS.
  `ptr::from_mut` is rejected (RD100 (6)).

## 8. BUG-101 (accepted; relocated lines)

`new` (8052) and `new_with_rpc_func` (8058) return `*mut Self`. 8204-8205 return `this_ptr` (the `Box::from_raw` block
goes, -1). 4553 becomes `let session = tr_session::new_with_rpc_func(...)`. 8196 `(*this_ptr).configDirLockStatus()`
becomes `(*this_ptr).config_dir_lock_.status()`, the getter's body (1708-1713) on the field place. The timers are still
started first (8173-8177, upstream 2291-2293 before 2299). Wording (RD100 S3): "SB sees no conflict between the
constructor's pointer and tr_sessionInit's pointer". Whole-object `&mut self` calls on the session thread that overlap
curl-thread reads remain the RW-19d class (D-19061), not closed here. DEV session.619 as D100 sec. 8, with lines
4553, 8052, 8058, 8196, 8204. Evidence: model `ctor_roundtrip` FAIL / `ctor_raw` PASS; the existing session tests
are the non-regression set.

## 9. BUG-102 tests (`src/tests/bug102_regress.rs`, one `pub mod` line in src/tests/mod.rs)

### 9.1 Hook (product, `#[cfg(test)]` only, no unsafe)

- **H1** in tr_sessionClose, right after `closed_future.wait()` (6561) and before the drops: take and run the test
  closure registered for this session's address. The registry is
  `static CLOSE_HOOKS: Mutex<Vec<(usize, Box<dyn FnOnce() + Send>)>>`, keyed by address because tests run in
  parallel. Precedent: `after_join_hook_` (session_thread.rs:460-463). H1 marks "the closer is about to drop the
  first member". It is the same place on base and after the fix. It lands in BUG-100's commit (T2), and BUG-102's
  tests reuse it.
- The silent listener (accepts, never answers) is shared with BUG-99's tests (bug99_regress.rs).

### 9.2 Tests

- **T3 `bug102_late_done_runs_before_member_drops`** (portable; on base it records and does not crash). Session with
  defaults. H1 sends on channel `hk`. On the session thread: `tr_sessionFetch(silent_url, done, 30 s)`. `done`
  records `(thread id, did_timeout, n_calls)` and then `hk_rx.recv_timeout(2 s)`. `Ok` means the closer started the
  member drops while `done` ran, and the test stores `dropped_during_done = true`. Then `tr_sessionClose(s, 1)`.
  Asserts: `done` ran exactly once, on the session thread, `did_timeout`, and **`dropped_during_done == false`**.
  - Base: Part2 exits on the 1 s deadline with the task running. The promise is set, H1 fires and sends. web_'s
    drop then posts `done`, which finds the message waiting and stores true. **FAILS** deterministically: H1 always
    fires before `done` can run, because `done` is posted only inside web_'s drop, which follows H1.
  - Fixed: web_ is dropped in Part2, `done` is queued before the guard, and H1 cannot fire until `done` returned. The
    2 s wait times out, so the flag stays false: **PASSES**. Cost 2 s.
- **T4 `bug102_late_refetch_after_web_drop_is_a_no_op`** (`#[cfg(target_os = "linux")]`, run only in the container,
  normal and ASan: on base this is a use after free). As T3, but after `hk_rx.recv_timeout(2 s)` returns `Ok`, `done`
  sleeps 300 ms and then calls `tr_sessionFetch(s, silent_url2, done2)`. The sleep is a timing margin, not a hook. On
  base the closer, after H1, finishes web_'s drop and drops fields 14-48 without blocking, then waits in field 49.
  Asserts: `done2` never runs (it is dropped unrun: no web) and the process exits clean.
  - Base: `(*session).web_` is a dangling `Some`, and `web.fetch` reads the freed tr_web. ASan reports
    heap-use-after-free, so `scripts/asan.sh` rc != 0 (COORD F1). Without ASan the result is undefined: container
    only.
  - Fixed: H1's wait times out, so the refetch runs before any drop with `web_ == None`, which is a no-op.
- **T5 `bug102_panicking_late_done_still_releases_close`** (`#[cfg(target_os = "linux")]`, container). As T3, but
  `done` panics. `catch_unwind(|| tr_sessionClose(s, 1))` returns Err within 10 s, with no hang (the guard of 5.3).
  Base: same result (the promise was inline). The mutation that must fail: the promise closure without the guard,
  which hangs, so the test times out.
- Hang-loop row: `"bug102_regress|libtransmission|tests::bug102_regress|--lib|15|8|"`. These tests go into the full
  ASan cell gate.

### 9.3 Not tested (reasoning only)

C7 and C8 with status 200 need a 200 completion timed inside the close window. They are covered by T3's mechanism
(any late done closure runs before the drops) and by the model's `late_old`/`late_drained`.

## 10. Unsafe count and records

| unit | production blocks | note (D-685) |
|---|---|---|
| BUG-101 | -1 | the 8205 `Box::from_raw` block goes; 8196 stays in its block |
| BUG-100 | 0 | one block replaced by one block (macro expansion inside it); guard has none |
| F-100a | 0 (only if needed) | transmute block removed, raw pass-through added in the existing session block |
| BUG-102 | +2 | `web_.take()` in Part2 (+1); `queue_session_thread` of the guard (+1); `set_value` moved into the guard's Drop (0) |
| tests | T3-T5 about 4 blocks (session pointer, close); T1-T2 about 3 | each with its SAFETY line |

Rows (COORD confirms numbers; RW-19d's design uses session.620; S4's design reuses session.617, which BUG-99 holds:
see sec. 12):
- `DEV session.619` BUG-101: D100 text, lines 4553, 8052, 8058, 8196, 8204.
- `DEV session.618` BUG-100: D100 text, plus: "... dropped one by one through their field places, each under
  catch_unwind; after the last field the allocation is freed and the first panic, if any, is re-raised (the drop glue's
  behaviour); one macro list feeds the drops and an exhaustive-pattern guard, so adding or removing a field without the
  list fails to build; after BUG-102 no other thread touches the session while the fields drop". DEV session.357
  amended: "frees it field by field (session.618)".
- `DEV session.621` BUG-102: `crates/libtransmission/src/session.rs | <Part2 web_ line>, <guard lines> | p6-fix |
  libtransmission/session.cc:1490-1514, libtransmission/session.cc:1533 | BUG-102: closeImplPart2 drops web_ on the
  session thread (upstream: ~tr_session on the closer, after announcer_ and before ip_cache_) and sets the close
  promise from a closure queued behind the done functions that web_'s drop posts, through a guard that also sets it if
  the closure is dropped unrun; so every late done function (announcer/scrape, rpc port test, blocklist update and
  torrent-add-by-URL, tr_sessionFetch and tr_rpc_request_exec client callbacks) runs before tr_sessionClose drops a
  member. It ran while the members were dropped: the blocklist update wrote blocklists_ during its drop (a data race
  and use after free) and a nested fetch read a freed web_. Same callbacks, same order among them. Tests
  tests::bug102_regress; model BUG-100-miri-model.rs late_old/late_drained.`
- `DEV web.614`: only for the F-100a fallback.
- UPSTREAM_BUGS (next free id, `UB-session-554` if free): "On the close deadline exit, ~tr_web's last curl turn posts
  every running task's done function to the session thread, which runs them while ~tr_session destroys the remaining
  members (session.cc:1533; web.cc:227-231, 733-741). onBlocklistFetched writes the blocklists member during its
  destruction; a torrent-add-by-URL done (200) calls tr_torrentNew with announcer_ reset (null dereference); a client
  done function that fetches again reads web_ during or after its reset; ~unique_ptr's null store races the
  announcer closures' read. Fixed in port (BUG-102, DEV session.621)." Plus RD100's X1 note folded into the same row.
- PLAN-units-bugs.md entry (COORD writes): "BUG-102: late session-thread closures during ~tr_session; fixed by the
  web_ join in closeImplPart2 + promise queued behind the done functions (design
  BUG-100-101-102-drop-design.md); Status: designed".

## 11. Evidence split

- **Test shows (once run):** T3 the order (fails on base, deterministic); T4 the use after free on base (ASan, in
  the container); T5 no hang on a panicking late closure; T1 the glue's panic behaviour; T2 the lock release under a
  panicking join; model cases `close_*`, `ctor_*`, `fa_*`, `late_*` under SB and TB (**written, not run**: expected
  results in the model's header; run by scripts/miri.sh SB and MIRI_TREE=1, logs committed before landing).
- **Reasoning only:** the closure table (sec. 2) and that no internal poster queues behind the guard; that fields
  1-12 are empty at the drop (Part1/Part2 code read); that no timer or event other than the work event remains on the
  loop at step 8; that the save-timer callback holds no session lock; that the unwinding loop drops the guard (5.3);
  the C7/C8 200-path races (code read, same mechanism as T3); upstream's shape (code read); that the real code has the
  model's pointer patterns.

## 12. Files, lines, commit order, findings, questions

Files the coder touches:
- session.rs: 3317 (struct comment), 3380 (macros + guard), 4553 (BUG-101), 6464-6515 (Part2: web_ line, guard,
  struct `ClosePromiseGuard`), 6535-6566 (tr_sessionClose: `# Safety`, H1, the drop block), 8052/8058/8196/8204-8205
  (BUG-101), and 8150 only in the F-100a fallback.
- web.rs: only in the F-100a fallback (209-222, 701-703, 732-733).
- new: src/tests/bug100_regress.rs, src/tests/bug102_regress.rs, src/tests/bug100_miri_model.rs (the model's cases);
  src/tests/mod.rs (+3 `pub mod` lines; the cell's grant covers appends).
- DEVIATIONS.md, UPSTREAM_BUGS.md, the hang-loop rows file.

Commit order: **BUG-101**, then **BUG-100** (after S4, or with the F-100a commit right after it), then **BUG-102**.
BUG-102's commit rewords BUG-100's SAFETY line to the post-drain claim. Neighbours: BUG-98 (8086-8104 constructor),
S4 (8150), RS-05 rest 1 (`web_` readers 2757, 6415, 6470, 8150), BUG-103/RW-19d (lock wrappers). The second lander
rebases (D-647).

Findings for COORD 107 (not numbered, not fixed here):
- **F-102a** rpcimpl.rs:1472-1474 -> 1421 -> torrent.rs:5173: a torrent-add-by-URL whose 200 response is posted in
  the close window runs `tr_torrentNew` on a closed session. It panics on `announcer_.as_mut().unwrap()` (announcer_ is
  None after Part2), or, if it runs between Part1 and Part2's tail, adds a torrent that Part1 has already passed over.
  Upstream: null dereference. BUG-102 moves it before the drops but does not remove it.
- **F-102b** DEV id clash: S4's design (A106-D19, sec. 2.6) names `DEV session.617`, which BUG-99 holds (commit
  b2025159).
- **F-102c** RS-05 rest 1 plans to make `web_` a non-`Option` field (RW-19c wave 2 design sec. 2.6, "Some(..)" at
  8150). BUG-102 needs `web_` to be `None` after closeImplPart2, like upstream's reset `unique_ptr` and `fetch`'s
  `if (web_)`. RS-05 must leave `web_` an Option.

Open questions for the OWNER:
1. Is moving tr_web's drop (the curl join) to the session thread acceptable as DEV session.621? The alternative is a
   closer-side join, which needs a new `&mut tr_web` while late closures form `&tr_web` on the session thread. That
   is an aliasing conflict, so I reject it.
2. H1 is a `#[cfg(test)]` hook in tr_sessionClose (registry keyed by address). Accept it, or require a hook-free T3?
   Without it, T3's base failure depends on timing.
3. F-102a: own unit, or folded into BUG-102 with an `is_closing_` check in onMetadataFetched? Upstream has no such
   check.
