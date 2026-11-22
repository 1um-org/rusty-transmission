# BUG-100 / BUG-101 / BUG-102 / F-102a: cross-thread drop review of the whole close sequence

Reviewer 109-RX100 (opus, read only, no builds), COORD 109, track A, cell A106. Head reviewed: c637cc2f (UNBUILT; a
compile-fix commit may follow). Base for "before": 15212a09. Every line number is at c637cc2f unless marked "base".
Inputs: BUG-100-101-102-drop-design.md, BUG-100-101-102-drop-review.md, BUG-102-closed-flag-addendum.md (e9af8afe),
C102-xthread-drop-review.md (RX102, d566503b), BUG-102-closed-flag-addendum-review.md (RA102, 58d90a23),
BUG-100-note.md, D-19061/D-19062 (DECISIONS.md on port).

Threads: **S** session thread, **C** curl thread, **X** caller of tr_sessionClose (the daemon main thread or a test).
Others checked: verify worker, UPnP discover, announcer UDP DNS (`async_launch`), subprocess reaper, daemon signal
thread, client threads.

## Verdict

**ACCEPT WITH CHANGES: one MUST (M1), three SHOULD, one finding outside the cell.**

On every reachable path, each object dropped during the close has one dropping thread. Every other thread that could
reach it is joined first, or runs on the same thread and is ordered before the drop by the FIFO queue and the close
promise, or is refused by the closed flag. After `closed_future.wait()` (session.rs:6682), no thread other than X reads
session memory until `session_thread_`'s drop joins S. No lock is held across any of the joins. The normal path has no
new hang, and its close time is unchanged apart from one extra work-event turn.

M1 concerns a panic path that cannot happen today. Building the guard early (R-3, session.rs:6595-6598) turns what used
to be a hang into a use-after-free. The DEV comment there claims that this path is sound, and it is not.

## The sequence (c637cc2f)

1. X: `run_in_session_thread(closeImplPart1)` (6674-6681), then `closed_future.wait()` (6682). X holds no lock: the
   `# Safety` of tr_sessionClose (6657) forbids holding `tr_sessionLock` across the call.
2. S, Part1 (6432-6517): `is_closing_` is set (6434). Then the following are dropped: `utp_timer`, `verifier_` (its drop
   waits for the verify thread, verify.rs:715 -> destructor), the three session timers, `rpc_server_`, `dht_`, `lpd_`,
   `port_forwarding_` and the bound sockets (6438-6459). Every torrent is freed (6479-6481). Then
   `announcer_.startShutdown`, `ip_cache_.try_shutdown`, `web_.startShutdown(10 s)` (6488-6498) and `cache = None`
   (6500). The Part2 timer is armed (6509-6516).
3. S, Part2 turns (6551-6567), save-timer callback. A turn holds no lock: `EvLoop::call` runs "with no lock held"
   (ev_loop.rs:529-531, 880).
4. S, Part2 tail: the save timer is queued for drop (C11, 6571-6576). Then `announcer_`, `announcer_udp_` (6580-6582),
   stats save, `peer_mgr_` (6588), files closed, uTP closed, `udp_core_` (6594). **The guard is built (6598).** `web_` is
   dropped (6612): `startShutdown(0)` and the join of C (web.rs:803-810). `ip_cache_` is dropped (6615). Then
   `post_final(guard)` (6623 -> session_thread.rs:858-866) pushes the guard and closes the registry entry in one span
   under the registry lock.
5. S, one batch (session_thread.rs:650-656) runs in FIFO order: [C11, every done function that C posted during the join,
   guard]. Running the guard calls `set_value` (6634), which wakes X.
6. X: H1 (test builds, 6685). Then fields 1-48 are dropped by place, each under `catch_unwind` (6701; macro
   3454-3461). Field 49, `session_thread_`, does loopexit, a wait of at most 5 s, loopexit, the join of S, and the
   registry removal (session_thread.rs:426-486). Then fields 50-54, then `dealloc` (6702), then `resume_unwind` of the
   first panic (6704-6706).

## Table: drop site / other threads that can still reach it / exclusion

| # | object | dropped by, where | other thread that can hold a pointer or reference at that moment | exclusion (file:line) |
|---|---|---|---|---|
| 1 | `utp_timer`, `save_timer_` (original), `queue_timer_`, `now_timer_` | S, Part1 session.rs:6438, 6442-6446 | none. Their closures (`SessionPtr`, 8338-8342) fire only on S | same thread. EvTimer drop disarms (timer_ev.rs:418-420) |
| 2 | `verifier_` | S, 6440 | verify thread (torrent pointers, posts to S) | its drop waits for the thread (verify.rs:715 -> destructor). Its posts are queued before the guard |
| 3 | `rpc_server_`, `dht_`, `lpd_`, bound sockets | S, 6448-6459 | none: their listeners, timers and socket events are on the session base (rpc_server.rs:2142, 2250; tr_lpd.rs:564-568; tr_dht.rs:552-556). Late rpc replies check their `ReplyToken` (rpc_server.rs:569-575) | same thread |
| 4 | `port_forwarding_` | S, 6455 | UPnP discover thread (port_forwarding_upnp.rs:519-522): only the `handoff` and `mpc` Arcs, no session pointer | it touches no session memory |
| 5 | torrents | S, Part1 loop 6479-6481 | C: `clamp` reads `torrents_` by place (session.rs:4122-4126). Webseed `on_data_received` (webseed.rs:663-664) | the session lock, taken by both C readers and by the table's writers (4125). `task_live` is read under that lock |
| 6 | Part1's re-armed save timer (`t`, C11) | S, queued at 6576, dropped in the final batch | none | runs on S before the guard (FIFO) |
| 7 | `announcer_`, `announcer_udp_` | S, 6580, 6582 | DNS thread of `async_launch` (announcer_udp.rs:917): owned inputs only. Late announce/scrape done functions (C1/C2) on S | the DNS thread is joined by `AsyncFuture`'s drop. C1/C2 run on S after the write and find None |
| 8 | `peer_mgr_` | S, 6588 | C: webseed `on_data_received` | `task_live` is false after the drop, read under the session lock (webseed.rs:663-664). Nothing is posted |
| 9 | `udp_core_` | S, 6594 | none (socket events on the session base, tr_udp.rs:68) | same thread |
| 10 | **`web_`** (Box\<tr_web\>, `Arc<Shared>`, the owned `MediatorRef` Box) | **S, 6612** | C, until the join: its own mediator Box (web.rs:210-214, holding the raw session pointer, session.rs:8324). Through it C calls `now` (no session memory, 4164-4169), `clamp` (registry lock, session lock, `torrents_` by place) and `run` (a post by address, 4148-4156) | the join (web.rs:806-808). C's posts and reads happen-before the join's return. Everything C reads (`torrents_`, the registry's session mutex clone) is dropped by X only after the promise, which comes after the join |
| 11 | `ip_cache_` | S, 6615, after C's join | query done closures (`LeakUnrun<Weak>`), all already posted to S | S is the only thread that changes the count. The Weak is dead when the closure runs in the final batch (BUG-99) |
| 12 | late done functions C1-C10 (design sec. 2) | run on S in the final batch, before the guard | X: blocked in `wait()` (6682) | FIFO (session_thread.rs:650-656). The guard is pushed after the join returns, so it runs after every post C made. Their reads (`blocklists_`, `settings_`, `web_` == None, `announcer_` == None, `is_closing_`) all happen before any member drop |
| 13 | work posted by a late callback (W) | refused, and dropped on the posting thread (S, before the promise) | none | `post`/`run`/`post_final` closed arms (session_thread.rs:838, 862-864, 888). `missed` drops the closure after the lock is released (825-828) |
| 14 | F-102a: torrent added by a late done function | not created (torrent.rs:5340) | none | `is_closing_` is written by S at 6434. The reader is on S, or is a client thread excluded by the contract |
| 15 | close promise (`closed_promise` on X's stack) | set by S in the guard's `Drop` (6629-6635) | S: `SessionPtr` to it | X keeps the frame until it returns, which is after `session_thread_`'s join (comment 6631-6633: R-2 done) |
| 16 | fields 1-48 (utp_timer .. timer_maker_) | X, 6701 (3454-3461) | S: idle in its loop. No post is accepted (row 13). No session-owned timer or socket event is left on the base (their owners are rows 1-11, and `timerMaker()` users are announcer, handshake, ip_cache, peer_io, peer_msgs, port_forwarding, peer_mgr, tr_utp, tr_lpd, tr_dht, webseed and the session timers, all gone). C joined. Verify thread joined | the close promise is the happens-before edge from S's last session access to X's first drop. The registry's session mutex is a separate Arc clone (session_thread.rs:907), which field 31's drop does not affect |
| 17 | `session_thread_` (field 49) | X, 6701 -> session_thread.rs:426-486 | S itself: its loop frames touch only the `Shared` Arc and the loop state | `thread_.join()` (458). `is_looping_mutex_` is released before it (452, BUG-84). The registry lock is not held (removal after the join, 468) |
| 18 | fields 50-54, then the allocation | X, 6701-6702 | none (S joined) | join in row 17 |
| 19 | session Box lineage (BUG-101) | constructor returns `this_ptr` (8383), and tr_sessionInit keeps it (4636) | C (spawned at 8324, web.rs:729) and the timers (armed 8349-8353) hold the same raw pointer | one lineage. The post-arm read is `config_dir_lock_`/`config_dir_` by place (8375-8378), and S never writes either field. The construction window stays BUG-98/F-1 |

Daemon: `Live` drops `watchdir` and the status timer before the session (daemon.rs:891-895). Both are on the daemon's own
base (daemon.rs:914-916), and so is X. The RPC stop callback only stores a flag in `DaemonRt`, which outlives S
(daemon.rs:665-666). The signal thread touches no daemon object (daemon_posix.rs:57-75). The subprocess reaper holds no
session pointer.

## Locks across joins (none)

- S joins C (6612): no session lock (Part2 is a timer turn, ev_loop.rs:880 calls it with no lock held). No registry lock.
  The web state lock is released before the join: `startShutdown`'s `_st` scope (web.rs:790-793) ends before 806. C
  needs the registry lock and the work-queue and loop-state locks (post), and the session lock (clamp, webseed). S holds
  none of them. The only way to deadlock is X holding `tr_sessionLock`, which 6657 forbids (R-5).
- X joins S (session_thread.rs:458): `is_looping_mutex_` is released at 452. CLOSE_HOOKS is released before the hook runs
  (6726-6731). No `catch_unwind` holds a lock.
- `post_final` takes the registry lock, then the work-queue and loop-state locks inside `push`. This is the order `post`
  already uses, so there is no new edge. The guard closure is dropped after the lock is released.
- The verify join in Part1 and the DNS join in Part2 (announcer_udp_) are unchanged and hold no lock.

## Hangs and close time on the normal path

- **No new hang.**
  - `post_final` activates the work event like `post` does.
  - A miss drops the guard, which sets the promise.
  - The only waiters on a refused post are tr_sessionInit and tr_sessionSet: their mpsc `recv` gets an error
    (session.rs:4684, 5470).
  - tr_sessionLoadTorrents returns 0 (6918-6923).
  - A second tr_sessionClose is excluded by contract (6657).
  - A late closure that never returns still hangs, as before.
- **Close time unchanged.** On the normal path the tail runs only once `web_.is_idle()` (6557). At that point C has
  nothing running and `deadline_exists()` is true, so C leaves its loop at web.rs:622-623 after at most one
  `multi.wait(1 s)` plus a 100 ms sleep (639-644). The same join, of the same length, ran on X before the change: base
  session.rs:6503 `Box::from_raw` dropped `web_` after the inline `set_value` at base 6452. It now runs on S just before
  the promise, and X waits for it through `wait()`. The only addition is that the promise is set by a queued closure
  (one work-event turn, 6623) instead of inline. The per-field drop does the same work as the drop glue, in the same
  order (the list at 3431-3438 equals the struct at 3362-3423, field by field). `session_thread_`'s 5 s wait bound is
  unchanged.

## Panicking field drop (D-19062)

- One panicking field, in practice `session_thread_` re-raising a panic from S (session_thread.rs:472-473): the
  remaining fields are dropped, then `dealloc`, then the panic continues (6704-6706). This is D-19062's "remaining
  fields dropped, memory freed, panic continues".
- A second panicking field is caught and discarded (3457-3459). The drop glue aborted in that case. DEV session.618 and
  BUG-100-note.md state this (review S5). D-19062 rules "keeps today's behaviour", and today's behaviour for a second
  panic is abort. See S2.
- On a panic on S, `toggle_looping` is skipped (session_thread.rs:625 is not reached on unwind), so
  `session_thread_`'s drop waits the full 5 s Deadline before the join. This was already so before the change.

## Findings

### MUST

**M1. Building the guard before `web_`'s drop turns the hang into a use-after-free (session.rs:6595-6598, 6612-6615).**
The DEV comment at 6595-6597 claims that a panic in `web_`'s or `ip_cache_`'s drop "sets the promise during the
unwind (tr_sessionClose goes on and re-raises ...)". That is not sound:

- **(a) A panic in `tr_web::drop` before the join** (`startShutdown` -> `mediator.now()`, web.rs:805, 792). The drop
  glue then drops `curl_thread: Option<JoinHandle>` (web.rs:685), which detaches C. The guard sets the promise during
  S's unwind, and X frees every field while C keeps running. C's next `clamp` reads `torrents_` and the session mutex
  through the freed session (session.rs:4122-4126), and its `run` posts by a stale address. Before R-3, this path left
  X waiting in `wait()` with all memory alive: a hang, not UB.
- **(b) A panic in `ip_cache_`'s drop (6615).** C is joined, but C11's EvTimer (the save timer whose callback is
  unwinding, queued at 6576) keeps `running_alive_` pointing at the dead `alive` slot of `handleTimer` (timer_ev.rs:360-363;
  no reset on unwind). S dies, C11 never runs, and the queue is dropped on X by the glue after
  `session_thread_`'s join (the drain at session_thread.rs:478-485 is skipped by the `resume_unwind` at 473).
  `EvTimer::drop` then writes through the dangling pointer (timer_ev.rs:421-425): UB on X. See finding N1.

Neither drop can panic today: `tr_web::drop` absorbs poison and ignores the join result (web.rs:804-809), and `now` is
`shim::time_now()`. So this is not reachable. But the comment states a soundness property that does not hold, and
correctness first prefers the hang. **Change:** build the guard after `drop(ip_cache_.take())`, just before
`post_final` (RX102's original place). A panic in the tail then hangs as before, without UB. Alternatively, keep it
after the curl join at the least (fixes (a)) and add N1's fix for (b). Either way, reword 6595-6597 to what actually
holds. Unsafe count: 0 (one line moves). No test is possible: the panic is not reachable. Home: inside BUG-102 (R-3).

### SHOULD

- **S1 (wording), session.rs:6696-6699 (the BUG-100 SAFETY line), DEV session.618/621.** "so no closure runs on the
  session thread while the members drop" holds for posts (the closed flag) and for every session-owned event (row 16).
  It does not hold for events a client registered on the session base: `SessionLoops::event_base` (rpc_server.rs:2142
  pattern) and `tr_session::event_base` (1660). The closed flag does not gate them, and BUG-100's T2 relies on exactly
  that. Suggested wording: "no post is accepted after the close guard (session_thread.017) and no session-owned timer
  or socket event is left on the loop (their owners were dropped on the session thread in closeImplPart1/2); an event a
  client put on the session base is the client's to remove before tr_sessionClose (contract)". Add the same sentence to
  the `# Safety` at 6656-6657.
- **S2 (record), session.rs:3454-3461, DEV session.618.** The second panicking field is now caught instead of aborting.
  D-19062 says "keeps today's behaviour". This is a deviation from the ruling, so it should be acknowledged in its own
  D- line (OWNER), not only in the DEV row. The behaviour itself is fine: it matches the ruling's parenthesis applied per
  field.
- **S3 (wording), session.rs:666-670.** "for a session dropped without a close, web_ is declared before torrents_ ... so
  the join precedes their drop". No such path exists any more: tr_sessionClose is the only free, and
  `_tr_session_field_guard` (3446) is never called. Either drop the clause or say "(no such path; the field order still
  gives it)".

### Checked, no finding

- `post_final` pushes and closes in one registry span (session_thread.rs:858-866). C's posts happen-before the join's
  return, which happens-before `post_final`. So the batch is [C11, posts from C, guard] and the guard is last. A panic in
  any closure of that batch drops the rest of the batch on S, the guard last (`for func in work_queue`, 655). The guard
  then sets the promise (T5).
- After the guard runs, S only finishes `on_work_available` (no session memory) and goes back to the loop. The loop
  frames touch only `session_thread_`'s heap (`RunGuard`, ev_loop.rs:532).
- `unique_lock` takes the registry's clone first (session.rs:1714). The fallback field read (1718) only happens on a
  miss, which cannot occur before field 49's removal.
- F-102a reads `is_closing_` by place (torrent.rs:5340). Every writer and reader during the close is on S.
- BUG-101: `new`/`new_with_rpc_func` return `*mut Self` (8222, 8231, 8383). There is no `Box::from_raw` round trip, and
  tr_sessionClose is the only free (grep: 6659 and the tests at 8509-8567).
- R-7 (`expect("ip_cache_")` at 2679/2689) is unchanged and unreachable after the tail: its callers are announcer,
  peer_msgs and peer_mgr, all gone.

## New finding outside the cell's units (not fixed, not numbered)

- **N1. timer_ev.rs:341-376 (`handleTimer`) and 415-427 (`EvTimer::drop`).** `running_alive_ = &alive` (362) is reset
  only when `callback()` (363) returns normally with `alive` still true (365-372). If the callback unwinds, the pointer
  is left dangling. A later drop of that timer writes `alive.set(false)` through it (423-425), into a dead stack frame
  (on another thread's freed or reused stack, if the timer is dropped elsewhere). The SAFETY text at 421 ("handleTimer
  resets it to null before its frame ends whenever the timer is still alive") is false on unwind.
  - Reachable by any panicking timer callback whose timer outlives the unwind. In the close path this is M1 (b).
  - BUG-100's T2 avoids it by dropping its own timer first (BUG-100-note.md "T2 redesign").
  - Fix shape: a small guard local in `handleTimer` that nulls `(*this).running_alive_` on drop if `alive` is still
    true.
