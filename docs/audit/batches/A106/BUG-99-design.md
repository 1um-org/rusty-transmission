# BUG-99 design: ip_cache_ Rc dropped on the closer thread while the session thread upgrades its Weak (F-2)

Worker 106-D99, design only (no product code, no build). Base C100-R 15212a09 (+ BUG-95 design and review, A106-RD95).
Line numbers are those of 15212a09. Finding: F-2 in BUG-95-design-review.md sec. 3.

## 1. Upstream comparison

Upstream 4.1.4:
- `tr_sessionClose` (session.cc:1518-1534) runs on the caller thread. It posts `closeImplPart1` to the session thread,
  waits on `closed_future` (1531), then calls `delete session` (1533) on the caller thread.
- `~tr_session` has no body. The members are destroyed in reverse declaration order on the caller thread
  (session.h:1356-1508). `session_thread_` (1356) is declared first, so it is destroyed last. The session thread keeps
  running through the whole member destruction and is stopped only by `~tr_session_thread_impl`
  (session-thread.cc:176-195).
- `web_` (session.h:1460) is declared after `ip_cache_` (1456), so it is destroyed first. `~Impl` (web.cc:227-231)
  calls `startShutdown(0ms)` and joins the curl thread. The curl thread times out the running tasks (web.cc:734-741).
  `Task::done` (web.cc:379-388) then calls `WebMediator::run` (session.cc:359-362), which posts the done function to the
  session thread.
- Next, `ip_cache_`, a `std::shared_ptr`, is reset on the caller thread. The done lambda (ip-cache.cc:256-262) holds a
  `weak_ptr` and runs `weak.lock()` on the session thread.

**Verdict: port-only.** Upstream's `shared_ptr`/`weak_ptr` counts are atomic, so the same interleaving has no count
race and no use-after-free:
- If `lock()` wins, the cache stays alive and is destroyed later on the session thread when `ptr` drops.
- If the reset wins, `lock()` returns null.

The port brought in the hazard when it changed the member to `Option<Rc<tr_ip_cache>>` (DEV session.606) with an
`rc::Weak` self handle (DEV ip_cache.018, UNS-14). `Rc` and `Weak` counts are plain integers.

Latent upstream residue (no UPSTREAM_BUGS row proposed):
- When `lock()` wins, `on_response_ip_query` (ip-cache.cc:321-363) runs on the session thread during `~tr_session`.
- With one service per family (IPQueryServices has one URL each), the TimedOut response takes the
  `unset_global_addr` / `set_interval` / `unset_is_updating` branch. That branch touches only the cache's own members,
  and the upkeep timer is already stopped, so `set_interval` does not restart it.
- A second service URL would make it call `update_global_addr` -> `mediator_.fetch` -> `session->fetch` -> the
  destroyed `web_`. That is not reachable in 4.1.4. The COORD may record it as an UPSTREAM_BUGS note; I do not number
  it.

## 2. Reach (confirmed), with lines

### 2.1 Deadline exit (the bug)

1. **Who sets the deadline.** `tr_sessionClose(session, timeout_secs)` sets
   `deadline = now + timeout_secs` (session.rs:6486) on the caller thread ("closer"). It posts `closeImplPart1` to the
   session thread (6492-6496) and blocks on `closed_future.wait()` (6499).
2. **Session thread, closeImplPart1.**
   - `try_shutdown()` (6373, ip_cache.rs:577-595) stops both upkeep timers. It returns false while an IP query is in
     flight (`is_updating_[t] == YES`).
   - `web_.startShutdown(10 s)` (6377) sets the web deadline.
   - save_timer_ becomes the 50 ms closeImplPart2 tick (6383-6386).
3. **Session thread, closeImplPart2 (6419).**
   - While `!web_.is_idle() || !announcer_udp_.is_idle() || !try_shutdown()`, it returns until `now >= deadline`
     (6423-6430).
   - At the deadline it falls through even though `web_` is busy and the query is still YES.
   - It resets save_timer_, announcer_, announcer_udp_, peer_mgr_ and udp_core_ (6433-6449), then sets the promise
     (6452).
   - The query's done closure still sits in the curl thread's running task. Its `LeakUnrun<rc::Weak>` was cloned at
     ip_cache.rs:715 on the session thread.
4. **Closer.** `wait()` returns, then `drop(Box::from_raw(session))` (6503). The fields drop in declaration order
   (struct at 3313, in reverse of the C++ order, so the C++ destruction order is kept): ..., `web_` (3327),
   `web_mediator_` (3328), **`ip_cache_` (3330)**, ..., `session_thread_` (3370, last).
5. **Closer, in `web_`'s drop.** `tr_web::drop` (web.rs:802-810) calls `startShutdown(0)` and joins the curl thread.
   - Curl thread: `deadline_reached()` is true, so `end(token, End::TimedOut)` runs for each running task
     (web.rs:616-619).
   - `end` calls `complete` (589, 559-562), and that calls `WebMediator::run` (session.rs:4062-4071).
   - `run_in_session_thread` goes through `SessionLoops::run` (1606). The curl thread is not the session thread, so
     this **posts** the done closure to the session thread, which is still running.
   - The curl thread then sees idle plus deadline and exits, and the join returns.
6. **Two threads in parallel.**
   - Closer: drops `web_mediator_`, then the `Rc` in `ip_cache_`. Strong goes 1 -> 0 and `drop_in_place` runs
     `tr_ip_cache::drop` plus the field drops: the two EvTimers with their callback closures, each holding a
     `rc::Weak` (ip_cache.rs:523-528), the mediator Box, `weak_this`, and so on. Each of these Weak drops, and the
     implicit weak released after the contents, changes the weak count.
   - Session thread: runs the posted closure: `weak.take()`, `w.upgrade()` (ip_cache.rs:720), then on success
     `on_response_ip_query` (830 ff.: state mutex, `upkeep_timers_` set_interval, log), then drops `ptr` and `w`.
7. **Results** (no happens-before edge exists between 5/6 on the closer and 6 on the session thread):
   - **(a)** A data race on the strong and weak counts in every interleaving, even one separated in time.
   - **(b)** `upgrade` reads strong == 1 before the closer's decrement. Then `on_response_ip_query` runs on contents
     that the closer is dropping or has dropped: a use-after-free on the timer boxes, mutex and mediator. A
     lost-update count can also give a double `drop_in_place` or a double free.
   - **(c)** `upgrade` fails, but `drop(w)` races the closer's implicit-weak decrement. The result is a lost update:
     a leak, or a double dealloc of the RcBox.

The reviewer's sequence is **confirmed**. One addition: the upkeep-timer closures' `Weak`s, dropped by the closer
inside the cache's drop, are a second set of closer-side weak decrements in the same race. The same fix closes them.

**Who stops the session thread.** Only `session_thread_`'s drop, the last field (session_thread.rs:426-458: loopexit,
wait for `is_looping_`, second loopexit, join). The session thread therefore runs through every field drop in step 4.
The posted closure normally runs in the first loop, and at the latest in the second (draining) loop.

**Production reach.**
- The default `timeout_secs` is 15 (daemon.rs:100, transmission.h:258). The web deadline is 10 s after Part1, and the
  curl loop's granularity is 1 s. So an in-flight IP query is normally ended by the web itself, and its closure has
  run, before the session deadline, which makes the exit a non-deadline one.
- Reach in production therefore needs `timeout_secs < ~11`. That holds for the daemon's contended-config-dir path,
  which calls `tr_sessionClose(session, 1)` right after init (daemon.rs:856, daemon.cc:899) while init's IP queries
  are typically in flight. It also holds for embedders that pass a short timeout, and for the in-tree tests
  (session.rs:8269/8287/8327, tr_lpd.rs:1642, tr_udp.rs:317 use 5 s).

### 2.2 Non-deadline exit (for comparison: sound)

- closeImplPart2 falls through only when `try_shutdown()` returned true: no type is YES, both timers are stopped, and
  `is_updating_` is ABORT.
- `is_updating_` goes back from YES only inside the done closure on the session thread (`unset_is_updating`,
  ip_cache.rs:911). `tr_web` decrements `running` only after `mediator.run` has posted (web.rs:561-564). So at this
  exit no ip-cache done closure is queued or running.
- The closer's later Rc drop happens-after `set_value` (promise = mutex and condvar), and the session thread touches
  no count after it. This is BUG-95 sec. 3.1 clause (c), which holds on this exit only.

### 2.3 Other objects on the close path that cross threads (each a separate item; not folded into BUG-99)

| # | object | threads | verdict |
|---|---|---|---|
| X1 | late announcer and scrape done closures (announcer.rs:3410-3419, 3561; announcer_http.rs:550-611, 1118) posted during `web_`'s drop | session thread reads `(*session).announcer_` (already None since Part2) while the closer runs `drop_in_place` over other session fields | Reads only. The field is None and never written after Part2, so there is no data race on the bytes. It is a read of a dropped field during the session's drop. Upstream: same (reads a destroyed member during `~tr_session`). This belongs to **BUG-100** (the whole-object drop while the session thread runs), not to BUG-99. |
| X2 | curl-thread WebMediator calls during `web_`'s drop (`clamp`, `notifyBandwidthConsumed`, `now`; session.rs ~4030-4090) | curl thread reads `torrents_` (empty since Part1) and the clock; the closer is blocked in `join` | No race: the closer does nothing while it joins, and the session thread's late closures do not write these fields. `bind_address` is read only in `tr_web::fetch` on the caller's thread (web.rs:746), never on the curl thread. Upstream: same. |
| X3 | save_timer_ (the running closeImplPart2 timer) | deferred drop posted to the session thread (6436-6441, DEV session.560) | Session thread only. Fine. |
| X4 | other timers: utp, now, queue, save (Part1); peer_mgr's three (Part2); announcer upkeep (Part2); port_forwarding (Part1); dht and lpd (Part1) | all dropped on the session thread | Fine on the close path. Their construction-window races are F-1, **BUG-98**. |
| X5 | ip_cache upkeep timers and their `rc::Weak` closures | dropped by the closer inside the Rc drop (step 6) | Part of BUG-99 (same Rc). Closed by the same fix. |
| X6 | port_forwarding upnp discover thread (port_forwarding_upnp.rs:502-519) | detached thread, shared Arc state (BUG-43d) | It does not touch the session. Not this class. |
| X7 | the closer's field drops of `web_mediator_`, `torrents_`, `settings_`, ... while the session thread runs X1 and BUG-99's closure | closer `&mut` via `drop_in_place` vs session-thread reads | **BUG-100's** subject (session.rs:6503). With BUG-99 fixed, the session thread's late work no longer touches `ip_cache_`. X1 is the remaining reader. |

## 3. Fix (reviewer's proposal confirmed)

In closeImplPart2, after `(*this).udp_core_ = None;` (6449) and before `// tada we are done!` / `set_value` (6451-6452):

```rust
    (*this).udp_core_ = None;
    // [deviation: session.617] BUG-99: the ip cache is dropped here, on the session thread, not with the session's members on the tr_sessionClose caller thread; on the deadline exit its in-flight query's done closure runs on this thread after web_'s shutdown and then finds its Weak dead, so every Rc/Weak count change stays on this thread
    drop((*this).ip_cache_.take());

    // tada we are done!
    (*closed_promise).set_value(());
```

- **Unconditional, on both exits.** It is simpler. On the non-deadline exit it only moves the drop a few microseconds
  earlier, to the session thread. `ip_cache_` stays an `Option` (session.rs:3330), so the closer's field drop becomes a
  no-op (None).
- **Why after `udp_core_`.** Part1's comment (6370-6372) says the cache is kept "so that udp_core_ can continue".
  `udp_core_` and `tr_utp_close` are gone by this point, and `announcer_` / `announcer_udp_` (the remaining
  `global_addr`/`set_global_addr` users) are reset above.
- **Order of effects vs upstream.**
  - Upstream: Part2 resets ... `udp_core_`, then `set_value`. The closer then destroys ... `web_` (joins curl; the
    ip-query done closure is posted), then `ip_cache_` (its destructor and its "Destructed while some global IP queries
    were pending." debug log run on the closer, or on the session thread if `lock()` won).
  - Port after the fix: Part2 resets ... `udp_core_`, then **`ip_cache_` (Drop plus the same debug log, on the session
    thread)**, then `set_value`. The closer destroys `web_` (joins curl; the done closure is posted), then the session
    thread runs the closure: `weak.take()` -> `upgrade()` is None -> `drop(w)` frees the RcBox, all on the session
    thread.
  - Observable difference: on the deadline exit the late TimedOut response is never applied. Upstream may apply it
    during `~tr_session`, which is unobservable since the session is being destroyed. The debug log moves to the session
    thread.
- **After the deadline.**
  - The session thread keeps running until `session_thread_`'s drop (2.1).
  - The queued closure can run after `ip_cache_` is gone, and it does so safely: strong is 0, so `upgrade` returns
    None, and `drop(w)` runs on the same thread that dropped the strong count.
  - If the closure is ever dropped unrun (a registry miss after the session loop is gone, DEV session.616), `LeakUnrun`
    forgets the Weak: a leak, no count touched off-thread. This was already so (BUG-75-unrun), and it cannot happen
    here, because `web_` is joined before `session_thread_` is dropped.
- **`web_`'s drop on the closer thread** is unchanged and stays faithful. After the fix the closures it posts no longer
  reach the cache. X1 remains as BUG-100's.
- **New None readers.** After the take, `ip_cache_.expect("ip_cache_")` (session.rs:2619, 2633, 2643, 2654, 4234)
  would panic if called. Their callers are `udp_core_`, announcer, announcer_udp, peer_mgr, dht, lpd, bound sockets,
  rpc, and `tr_web::fetch` via `bind_address_V4`/`V6` (web.rs:746). All of those objects are gone by then, and the late
  closures do not fetch (X1 is gated on `announcer_` None; the ip-cache closure upgrades to None).
  - Only a contract-violating `tr_sessionFetch` after close could reach `web.rs:746`, and upstream would also be UB
    there.
  - Optional hardening, outside BUG-99's files (web.rs), so it is the COORD's call: return early in `tr_web::fetch` when
    `deadline_exists()` before reading the mediator. That is upstream's own order (web.cc:245-252); the port moved the
    mediator reads first (DEV web.611).
- **`//|` shape.** No upstream line is added or moved. The `//|` block above closeImplPart2 (6388-6415) is unchanged.
  The two Rust lines go between the existing `//|`-mapped `udp_core_` reset and the `// tada` comment, under the
  `[deviation: session.617]` tag. line-check is unaffected (Rust-only lines carry the tag).
- **DEV row** (next free number; the last is session.616):
  `DEV session.617 | crates/libtransmission/src/session.rs | <line of the drop> | p6-fix | libtransmission/session.cc:1490-1516, libtransmission/session.h:1456 | BUG-99: closeImplPart2 drops ip_cache_ on the session thread just before set_value; upstream destroys the shared_ptr member in ~tr_session on the tr_sessionClose caller thread, after web_. On the deadline exit an IP query is still in flight: web_'s destruction ends it TimedOut and posts its done closure to the still-running session thread, whose Weak upgrade raced the caller's Rc drop on non-atomic counts (port-only: upstream's counts are atomic; a use-after-free or double free when the upgrade wins). Now the closure finds its Weak dead and does nothing; the "Destructed while some global IP queries were pending" debug line is logged on the session thread. Test tests::bug99_regress.`
- **Unsafe delta: product 0.** The line sits in the body of the existing `unsafe fn closeImplPart2`, like its
  neighbours, with no new block. The test file adds about 4 blocks, each with its own SAFETY line: `tr_sessionClose`,
  `run_in_session_thread`, and the `(*s).ip_cache_` access inside the posted closure.

## 4. Test first: src/tests/bug99_regress.rs (new file, plus one appended `pub mod bug99_regress;` in src/tests/mod.rs)

No product hook is needed. The test replaces the session's cache with one whose mediator redirects the query to a
local silent server and records threads.

```text
TEST_F!(SessionTest, bug99_deadline_close_drops_ip_cache_on_session_thread, |this| {
  listener = TcpListener::bind("127.0.0.1:0")            // silent: accepts (backlog), never answers (bug54 pattern)
  probe = Arc<Probe{ drop_thread, done_thread: Mutex<Option<ThreadId>>, cache_gone_at_done: AtomicBool, dropped: AtomicBool }>
  struct Redirect { inner: tr_session__IPCacheMediator, url: Vec<u8>, probe }   // impl tr_ip_cache__Mediator:
     fetch(o): o.url = url; wrap o.done_func in a closure that records done_thread and cache_gone_at_done = dropped,
               then calls the original (the LeakUnrun<Weak> closure); inner.fetch(o)
     settings_bind_addr / timer_maker: delegate to inner (real EvTimers on the session base)
  impl Drop for Redirect { record drop_thread = current; dropped = true }   // runs inside tr_ip_cache's drop
  session = this.session_; this.session_ = null (as bug54)
  run_in_session_thread(session, move || {
     sid = current thread id
     new = tr_ip_cache::create(Box::new(Redirect{ inner: tr_session__IPCacheMediator::new(s), .. }))
     drop((*s).ip_cache_.replace(new.clone()))   // the init cache is dropped on the session thread
     new.update_global_addr(TR_AF_INET)          // is_updating YES, task to http://127.0.0.1:<port>/
     drop(new); tx.send(sid) })
  sid = rx.recv_timeout(10 s); accept() on the listener (non-blocking poll, 10 s bound) -> the query is in flight
  t0; tr_sessionClose(session, 1); took = t0.elapsed()
  assert took >= 900 ms                              // the deadline exit was taken (the web deadline is 10 s)
  assert probe.drop_thread == Some(sid)              // PRIMARY: fails on the base (= the test thread), deterministic
  assert probe.done_thread == Some(sid)              // the closure ran, on the session thread
  assert probe.cache_gone_at_done                    // after the fix the cache is gone first (ordered by set_value ->
                                                     // wait -> web_ drop -> curl post); racy on the base
})
```

- **Signal and reliability.**
  - The primary signal is a plain assertion on the thread that dropped the cache's mediator, which is the thread of
    the cache's `drop_in_place`. On the base it is the test thread (the closer) every time, so the assertion fails
    100%. After the fix it is the session thread every time. The reviewer's R95e is the same idea.
  - `cache_gone_at_done` is deterministic after the fix and racy on the base, so it is a secondary signal.
  - An ASan `heap-use-after-free` (case 7b) needs `upgrade` to interleave within a few instructions of the closer's
    `Rc` drop. It is expected to be rare to never in practice, so it is not claimed as the signal. A delay in the
    wrapper would only serialize the two sides (no report).
  - A TSan run (nightly, `-Zsanitizer=thread -Zbuild-std`) would flag case 7a deterministically. That is optional and
    heavy; not proposed for the gate.
- **Where to run.** Dev container (Linux): `scripts/dev.sh cargo test -p libtransmission --lib tests::bug99_regress`,
  then under ASan via `scripts/asan.sh test tests` (the group is `tests`; the test leaks nothing on either build: the
  closure runs, so `LeakUnrun` never forgets). There is no crash simulation and no host crash signal. A base failure is
  an assertion panic.
- **Base and setup notes.**
  - The fresh cache has `has_ip_protocol_ == [true, true]` (ip_cache.rs:499), so `update_global_addr`'s TR_ASSERT
    holds.
  - `try_shutdown` stops the real EvTimers and then returns false (YES), which is exactly the deadline exit.
  - The run takes about 1.1 s. No outbound network.
- **Hang-loop set.** The gate uses docs/audit/batches/A91/hang-loop.sh (A105 GATE.md row "Hang loops"; groups at
  lines 44-50, format `id|crate|filter|kind|serial|parallel|`). It fits: about 1 s, deterministic, no network, and a
  close-path test with a 10 s accept bound and a 1 s session deadline.
  - Proposed A106 copy row: `"bug99_regress|libtransmission|tests::bug99_regress|--lib|15|8|"`.
  - A hang here would mean a closeImplPart2 or session_thread drop that does not finish.

## 5. Relation to BUG-95 and BUG-98, commit order

- **BUG-95 sec. 3.1 (row 5, ip_cache AssertSend proof).** Clause (c) is false on the deadline exit until BUG-99 lands.
  After BUG-99, row 5's SAFETY text replaces (c) with: "(c) drop: closeImplPart2 drops ip_cache_ on the session thread
  before set_value on both exits (BUG-99), and the timer closures and any late done closure's Weak are dropped or
  upgraded on that thread too".
  - So **BUG-99 lands before BUG-95's row 5**, in the same batch: BUG-99 first, then BUG-95 cites it.
  - If BUG-95 must land first, row 5 cites F-2/BUG-99 as an open gap (review sec. 3, last bullet).
  - The PLAN entries of both say so (OWNER note).
- **BUG-98 (F-1, EvTimer field race, construction window).** It is independent of BUG-99's fix. BUG-99 only moves where
  the cache, including its two EvTimers, is dropped: from the closer to the loop thread itself. That removes a
  closer-side EvTimer drop (disarm from a foreign thread), so it does not add any BUG-98 window.
  - The two touch different lines of session.rs: BUG-98 ~8086-8104, BUG-99 ~6449-6451. Use the D-647 pattern: whoever
    integrates second rebases. No ordering is required between them.
  - BUG-98's test should not assume the ip cache timers drop on the closer thread.
- **BUG-100** (session.rs:6503, the whole-object drop while the session thread runs) shares this close-path analysis:
  X1 and X7 are its items. Proposed order: BUG-99, then BUG-100, then BUG-95 (row 5 text).

## Questions for the COORD

1. The optional web.rs hardening in sec. 3 (return before the mediator reads in `tr_web::fetch` once the deadline
   exists) is outside BUG-99's files. Take it, file it, or drop it?
2. Upstream residue (sec. 1, a second IP service would make the late `lock()` path fetch on a destroyed `web_`): add
   an UPSTREAM_BUGS note, or design only?
