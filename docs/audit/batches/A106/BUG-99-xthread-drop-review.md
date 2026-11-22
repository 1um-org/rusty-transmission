# BUG-99 cross-thread drop review (107-RX99)

Reviewer 107-RX99 (opus, read only, no build). Subject: the close path after BUG-99, branch A106-C99 head e5712829
(diff d3b104db..e5712829). Line numbers are of e5712829. Upstream: upstream/libtransmission (session.cc closeImplPart1/2
and `delete session` 1533, session.h member order, web.cc ~Impl 227-231 and fetch 246-257, ip-cache.cc 162, 179, 256-262).
Prior reviews read: A106-RD99 (design + appendix 00faeac3), BUG-100 design (A106-D100 69e566ef, sec. 3 table), COORD 106
handover notes on RX95/RC95.

Threads: **S** = session thread (loop), **C** = the `tr_sessionClose` caller (drops the session Box at session.rs:6565),
**U** = curl thread (joined inside `tr_web::drop`, web.rs:810-818).

## Verdict: ACCEPT. No MUST item inside BUG-99.

- `ip_cache_`: every strong/weak count change of the cache now happens on S, on both exits. The drop moves from C (after
  the `web_` join) to S (session.rs:6510, inside save_timer_'s callback, before `set_value` at 6514). The race the bug
  names (S's `Weak::upgrade` at ip_cache.rs:720 vs C's `Rc` drop) is gone. C only runs the drop glue of a `None`, and the
  promise orders S's write before C reads it.
- `web_`: BUG-99 does not change its drop (C, join of U, same as upstream web.cc:227-231). The early return at
  web.rs:747 makes a late `fetch` during the drop read one atomic and nothing else (no mediator, no lock).
- Queued done closures: the ip-query closure reads only its own `Weak` (the RcBox header). It runs on S, or it is dropped
  unrun and leaked (`LeakUnrun`). It never reaches a session field, and `on_response_ip_query` can no longer run after
  Part2. That is stricter than upstream.
- Remaining cross-thread drop hazards on this path belong to existing units: BUG-100 (aliasing), BUG-102 (late closures
  reading fields that were already dropped, including `web_`, see F1), BUG-98 and BUG-95 (timers, construction window).

## 1. `web_` (`Option<Box<tr_web>>`, its `Arc<Shared>`, the curl thread's `Worker`)

| exit | dropped by | holders at the drop | runs during/after the drop, and what it reads |
|---|---|---|---|
| normal | C, field drop in `Box::from_raw` (session.rs:6565). Field order: after `cache`, before `web_mediator_` (3331-3332) | U: `Arc<Shared>` in `Worker` and in each `TaskHandler`. Web is idle, so U has left its loop (web.rs:630) or leaves it on `startShutdown(0)`. S: no reference, only raw `this` in late closures | U, during the join: `deadline_reached`, then `WebMediator::now` (session.rs:4081 ff, no session read). Nothing is posted (idle). S: a late closure that calls `tr_session::fetch` reads the `web_` field (session.rs:2757). During the drop it reaches `tr_web::fetch` and returns at web.rs:747 (one atomic). **After the Box is freed, the field is a dangling `Some`: F1** |
| deadline | C, same place | as above, plus running tasks on U (`Running.done_func`), possibly tasks still queued in `State.queued` | U, during the join: `end(TimedOut)` (web.rs:618), then `complete`, then `WebMediator::run` (session.rs:4074). That run posts through the loop registry using the session address only (1604-1607). `clamp` from the write callbacks reads the registry mutex and `torrents_` (4040-4044). `torrents_` is declared after `web_`, so it is still alive. The aliasing is BUG-100. Queued tasks start with their pre-read bind/proxy values (web.rs:250-266) and call no `bind_address`. After the join, the last `Arc<Shared>` drops leftover `Task`s on C or U. Their done functions are `Send` (UNS-06), and the ip-cache one leaks its `Weak` (web.rs:80-84). S: same as the normal row (F1) |

Upstream: `~Impl` calls `startShutdown(0ms)`, then `curl_thread->join()` (web.cc:227-231), on C, during `delete session`
(session.cc:1533). `web_` (session.h:1460) is destroyed before `ip_cache_` (1456) and `session_thread_` (1356). The port
keeps the same thread and the same order.

## 2. `ip_cache_` (`Option<Rc<tr_ip_cache>>`: RcBox, two upkeep `EvTimer`s, the owned `IPCacheMediator` box)

| exit | dropped by | holders at the drop | runs after the drop, and what it reads |
|---|---|---|---|
| normal | S, `drop((*this).ip_cache_.take())` (session.rs:6510). This is the last statement before `set_value` (6514) and runs inside save_timer_'s callback | Strong: the field only. The `clone()`s in setSettings (5165/5177) are transient and on S. `on_response_ip_query`'s `ptr` cannot be on the stack, because Part2 is a timer callback and the loop is not re-entered. Weak: `weak_this` (inside the object), the two timer closures (ip_cache.rs:525-526; dropped with the timers inside this drop, on S). No in-flight query: `try_shutdown()` was true, so no type is YES, and a posted-but-unrun done closure keeps YES (ip_cache.rs:577-598) | Getters on S only: `has_ip_protocol` 2621 returns `true`, `source_address` 2658 returns `None`, `bind_address` v4 4240-4243 computes from `settings_`. Callers of `global_address`/`set_global_address` are gone (readers doc rows 7-8). C: drop glue of `None` (3334), ordered after the take by the promise. U: never reads the field (web.rs:250-266 pre-read) |
| deadline | S, same place | As in the normal row, plus the in-flight query's `LeakUnrun<Weak>` (ip_cache.rs:715). It sits in U's `Running`, in a queued `Task`, or in a posted closure. U only moves it. Its unrun drop forgets it (web.rs:80-84), so no count change happens off S | The posted closure runs on S during C's field drops or in loop 2 of `session_thread_`'s drop (session_thread.rs:426-486). It reads only the `Weak`: `upgrade()` gives None (strong 0), `w` drops on S, and the last weak frees the RcBox on S (ip_cache.rs:720). If it is drained unrun on C (session_thread.rs:484), it is forgotten and only the RcBox bytes leak (F5) |

Upstream: C resets the `shared_ptr` in `~tr_session` after `web_` (session.h:1456 vs 1460). The counts are atomic, so
there is no race. A late lambda can still win `weak.lock()` (ip-cache.cc:256-262) and run `on_response_ip_query` during
`~tr_session`. That is latent (RD99 sec. 6). The port's order differs only in debug log lines (RD99 sec. 3).

## 3. Queued closures that can run after Part2 or during the deadline exit

| closure | posted by / when | runs on | reads | verdict |
|---|---|---|---|---|
| ip-query done (`WebMediator::run` wrapper of ip_cache.rs:716-723) | U, at `end()`. On the deadline exit this happens inside C's `web_` join, or earlier if curl finished first | S. Loop 1 is still running (posted before `session_thread_`'s drop starts), or loop 2. Drained unrun on C only if loop 2 ends early | its `Weak` (RcBox header). No session field | safe (inside BUG-99) |
| save_timer_ deferred drop (session.rs:6489, BUG-16a), both exits | S, in Part2 before `set_value` | S. It is queued before C starts dropping, so loop 1 or loop 2 runs it | the `EvTimer` it owns (`bridge_` Arc, `id_`; timer_ev.rs:413-425). The raw `this`/`closed_promise` captured in the callback are not dereferenced on drop. `closed_promise` dangles only after `tr_sessionClose` returns, which is after the `session_thread_` join | safe; not changed by BUG-99. The drained-unrun case is an off-loop `EvTimer` drop after the loop has ended: BUG-98 class (F4) |
| announcer/scrape done, rpc done fns, `tr_sessionFetch` client callbacks | U during the join, or earlier | S, while C drops fields | `announcer_` (None), `rpc_server_`, `blocklists_`, and `web_` when one of them fetches again (F1) | existing BUG-102 |

## Findings

| # | where | class | text |
|---|---|---|---|
| F1 | session.rs:2757 (`tr_session::fetch` reads `(*this).web_`); BUG-100-design.md sec. 3, row `web_` | existing BUG-102 (row missing) | A closure that runs on S during the session's drop can re-enter `tr_session::fetch` (a `tr_sessionFetch` client callback that fetches again). It reads the `web_` field while `tr_web::drop` runs on C (aliasing, BUG-100) or after the Box is freed: drop glue does not reset the field to `None`, so this is a **use-after-free**. BUG-100's table says "`web_` ... not read by others", which misses this S read. BUG-102's field list should add `web_` (read by S through 2757; dropped by C at 6565 field order). In-library closures do not reach it any more: the ip-cache retry needs a live cache (gone since 6510), announcer closures are gated on `announcer_`, and the rpc and webseed fetches are not issued from done closures. Upstream has the same latent read (`if (web_)`, session.h:1179, on a destroyed `unique_ptr` member during `~tr_session`). BUG-99's early return (web.rs:747) makes the in-drop window read only the atomic. It does not cover the time after the free |
| F2 | session.rs:5163-5165, 5175-5177 | inside BUG-99 (nit) | The `// SAFETY:` line is not directly above the unsafe block: the `[deviation: session.617]` line sits between them (worker rule 11). Its text does not say the handle may now be `None` (dropped in Part2). Suggest swapping the two lines and appending "or None after closeImplPart2's take (BUG-99)". No behaviour change |
| F3 | session.rs:6509 SAFETY ("owns every Rc/Weak count") vs session.rs:8148 | existing BUG-95 (construction window) | The counts are created on the init thread (`tr_ip_cache::create` at 8148, including the timer `Weak`s at ip_cache.rs:525) before S first touches them. That is ordered by the registry registration and the loop, as BUG-95 clauses (a)/(b) state. The wording is right for the close path. BUG-95's ip_cache.rs ~523 SAFETY (c) should name session.rs:6510 as the drop site when it rebases (COORD 106 handover item 2) |
| F4 | BUG-98 design row 6 (A106-D98); session_thread.rs:484 drain | existing BUG-98 | Still owed: drop `ip_cache_` from BUG-98's off-loop timer-drop row (RD99 S2). Its two `EvTimer`s are now dropped on S at 6510, inside save_timer_'s callback. Both timers are stopped and their ids differ from save_timer_'s, so the BUG-83 disarm cannot self-wait. The save_timer_ deferred-drop closure, if drained unrun on C, is an off-loop `EvTimer` drop after the loop has ended. It is not reachable in practice (activated before `set_value`) and belongs to BUG-98's class |
| F5 | web.rs:80-84, 747, 758; session_thread.rs:484 | inside BUG-99 (accepted, note) | An ip-query done closure that is dropped unrun leaks the `Weak`, and with it the RcBox allocation. The inner value was already dropped on S, so only the bytes leak. This happens when a fetch is rejected after `startShutdown`, or when the closure is drained at the `session_thread_` drop. The first case is reachable only through the ip-cache retry (unreachable: one URL per family, ip-cache.cc:39-40) or through `update_addr` after Part1 (stopped by ABORT in `set_is_updating`). Same as the UNS-06/BUG-75 design. No action. If an ASan LEAK in bug99_regress is ever attributed to this, it is this class |
| F6 | web.rs:219, session.rs:4040-4044 (U reads `web_mediator_` and `torrents_` during C's Box drop) | existing BUG-100 / F-100a | Aliasing only. No byte race: both fields are declared after `web_` and are dropped after the join. BUG-99 does not change it |

No NEW finding outside existing units. F1 is a missing row in BUG-102/BUG-100 (same class, existing unit), not a new bug
number.
