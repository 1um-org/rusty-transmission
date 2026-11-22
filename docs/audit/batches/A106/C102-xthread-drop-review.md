# C102 cross-thread drop review (BUG-101, BUG-102, F-102a)

Reviewer 107-RX102 (opus, read-only, no builds), COORD 107, cell A106. Branch A106-C102, diff d0e7acab..2193e455.
Line numbers are at 2193e455 unless marked "base". Upstream: upstream/libtransmission/session.{h,cc}, web.cc.
Out of scope: BUG-100 (per-field drop after RW-19c S4), cross-referenced only.

## Verdict

**PASS, no MUST item.** Every drop that moved has a single dropping thread, and every other thread that can reach the
object is joined, finished, or only queues work that runs after the drop and handles the object being gone. The curl
join on the session thread cannot deadlock while the `tr_sessionClose` contract holds. The remaining limit is stated
correctly but not completely (R-4). Four SHOULD/NIT items are wording only (R-1, R-2, R-4, R-6). One INFO item is a
changed failure mode on a panic that cannot happen today (R-3).

## Sequence after the change (session thread = S, curl thread = C, tr_sessionClose caller = X)

1. X: `run_in_session_thread(closeImplPart1)`, then `closed_future.wait()` (session.rs:6583-6590). X holds no lock.
2. S, Part1 (6350-6435): `is_closing_ = true`, timers/rpc/dht/lpd/port forwarding/sockets/verifier dropped (the verifier
   waits for its thread, verify.rs:702), torrents freed, `web_.startShutdown(10 s)`, the save timer re-armed as Part2.
3. S, Part2 turns (6469-6534, save-timer callback, no lock held: timer_ev.rs:549, ev_loop.rs:738/880 call after the
   state guard is released). On idle or the deadline, the tail runs: the save timer is queued for drop (6489-6495), then
   `announcer_`, `announcer_udp_`, `peer_mgr_`, open files, uTP, `udp_core_`; **`web_.take()` dropped (6522): startShutdown(0)
   and the join of C**; `ip_cache_.take()` dropped (6525); the guard closure queued (6531-6533).
4. C, last turn (web.rs:613-630): on the deadline path `end(TimedOut)` for every running task, `complete` ->
   `mediator.run` -> a non-blocking post to S (web.rs:561, session.rs:4074, session_thread.rs:851); then break. The
   Worker (easy handles, TaskHandler `Arc<Shared>`, the multi) is dropped on C before the join returns.
5. S, one batch (session_thread.rs:654-660): [save-timer drop, every done function C posted, ClosePromiseGuard]. FIFO
   order; the guard is last because it is pushed after the join returns and only clients can push after it.
6. Guard drop -> `set_value` -> X wakes. H1 (test only). X: `Box::from_raw(session)` drops the fields in declaration
   order (session.rs:3317-3380). S keeps looping until `session_thread_`'s drop (loopexit, at most 5 s wait, join).

## Tables per object

Columns: who drops it; who may hold a reference, Weak or raw pointer at that moment; what runs after the drop and what it reads.

### web_ (`Box<tr_web>`, with `Arc<Shared>` and the `MediatorRef` raw pointer to `web_mediator_`)

| case | drops it | holders at the drop | runs after, reads |
|---|---|---|---|
| normal exit | S, Part2 tail (session.rs:6522). Before: X, in `Box::from_raw` member drops | S: field place only (no whole-session `&mut`). C: `Arc<Shared>` (in Worker/TaskHandler) until its loop breaks, then none; `MediatorRef` -> `web_mediator_` (session field, alive until X's drops). Clients: none (contract) | S: done functions posted just before idle (S1) and the guard. A refetch reads `web_` = None (session.rs:2757) and does nothing; `options` dropped on S (done state in `LeakUnrun` leaks). `web_mediator_` is dropped later by X with no reader left |
| deadline exit | same | as above; C may be inside `multi.wait` (<= 1 s) + 100 ms sleep + `perform` (write callbacks) before it sees the deadline | as above. Every running task's done function (408) runs on S before the guard (T3/T4) |
| panic in a late closure | same (the drop is already done) | C joined | the batch unwinds; the rest of the batch is dropped unrun on S, the guard last; S dies; X proceeds |
| panic in the join | C's panic is swallowed (web.rs:815 `let _ = thread.join()`); the drop goes on, `Shared` freed on S | C dead; its in-flight done functions were dropped on C during its unwind (LeakUnrun: state leaked, ip_cache.rs:715-716) | unchanged by C102 (running count stays >0, so Part2 waits for the deadline; pre-existing) |

Upstream: `~tr_session` (implicit; session.h:1454-1460 declares `ip_cache_` before `web_`) destroys `web_` on X,
after `announcer_` and before `ip_cache_`; `~Impl` = `startShutdown(0ms)` + `join` (web.cc:227-231). The port keeps the
order (web_ before ip_cache_) and moves the thread from X to S. Inside BUG-102.

### Curl thread state (Worker: multi, pool, running map with done functions; `TaskHandler`)

| case | drops it | holders | runs after, reads |
|---|---|---|---|
| normal / deadline | C, when `Worker::run` returns (web.rs:736), before the join returns | none other: `Arc<Shared>` clones are inside the Worker | nothing on C; S runs the posted done functions |
| panic in a late closure | (already dropped) | | |
| curl panic | C, during unwinding: running done functions dropped unrun on C | none | `LeakUnrun` keeps non-Send state from being dropped on C (ip_cache, webseed); unchanged by C102 |

Curl-thread calls into session state during its last turns, and whether any can wait on S (question 2):

| call (curl thread) | site | waits on |
|---|---|---|
| `deadline_reached` -> `now()` | web.rs:294 -> session.rs:4082-4086 | nothing |
| write cb -> `clamp` | web.rs:338 -> session.rs:4037-4046 | registry `SESSION_LOOPS` (short, never held across a callback or wait), then the session `RecursiveMutex`; reads `torrents_` by place (alive: X drops it later) |
| write cb -> webseed `on_data_received` (**not in the note/DEV/SAFETY text, R-1**) | web.rs:346 -> webseed.rs:663 (session lock), :678 (post) | the session `RecursiveMutex` (Arc clone, no session read); `task_live` is false once `peer_mgr_` is dropped (Part2, before the join), so no post |
| `complete` -> `mediator.run` | web.rs:561 -> session.rs:4074 -> session_thread.rs:851 | registry mutex, work-queue mutex, loop `state` mutex in `activate` (ev_loop.rs:903-925); S holds none of them across a callback; non-blocking |

**Answer: no curl callback can block on S while S joins C**, provided (i) S holds no session lock across the tail
(true: Part1 is a queued closure, Part2 a timer turn, neither locks; the note's condition on BUG-103/RW-19d stands) and
(ii) no other thread holds the session `RecursiveMutex` while it waits for S. (ii) is the tr_sessionClose contract;
the one in-crate way to break it is the public `tr_sessionLock` (session.rs:4277) held by X across `tr_sessionClose`
(R-5). In-crate synchronous waits on S do not hold the lock (tr_sessionInit drops it at 4601, tr_sessionSet 5377-5388,
tr_sessionLoadTorrents 6810-6816). The daemon holds none (daemon.rs:96-101).

### Close promise and `ClosePromiseGuard`

| case | sets it | holders | runs after, reads |
|---|---|---|---|
| normal / deadline | S, guard closure (session.rs:6533 -> 6540-6544), after every done function C posted | X: `closed_promise` on its stack (not touched until return) and `closed_future` (Arc state); S: `SessionPtr` to the promise | X: H1, then the member drops. The promise's stack slot outlives `set_value`'s `&mut self` because X returns only after `session_thread_`'s join (R-2) |
| registry miss | S inline (guard dropped by `SessionLoops::missed`) | as above | as above |
| panic in a late closure | S, during unwinding: `for func in work_queue` unwinds and drops the remaining closures, the guard last (session_thread.rs:658-660); no `catch_unwind` on the work-event path (ev_loop.rs:738) | as above | X drops the fields while S finishes unwinding through loop frames that touch only `session_thread_`'s objects (alive until the join); `RunGuard` clears the running mark (ev_loop.rs:532). `session_thread_`'s drop waits 5 s, joins, re-raises (session_thread.rs:472-474); later fields are dropped during the unwind. As T5 |
| panic in Part2's tail before 6531 | **nobody**: S dies, the promise on X's stack is never set or broken, X waits forever (R-3) | | |
| panic in the `session_thread_` join | n/a (promise already set); the join's `resume_unwind` leaves `tr_sessionClose` by unwinding after the fields | | the daemon's `SessionGuard::drop` then panics inside a drop (pre-existing) |

### ip_cache_ (`Rc<tr_ip_cache>`, BUG-99)

| case | drops it | holders | runs after, reads |
|---|---|---|---|
| normal / deadline | S, Part2 (session.rs:6525), **now after C's join** (before C102: while C was still running; `web_` was dropped later by X) | strong: the field only. Weak: the cache's upkeep timer closures (dropped with it, EvTimer drop waits for a running turn); in-flight query done closures (`LeakUnrun<Weak>`), now all already posted to S by C | the queued done closure upgrades its Weak on S after the drop and finds it dead. Readers of the field after the drop: `has_ip_protocol`, `source_address`, `bind_address`, the two `if let Some` at 5166/5178 handle None. `global_address`/`set_global_address` still `expect` (2635, 2645): their callers need an announcer tier or a peer, both gone before the tail, so not reachable (existing BUG-99, unchanged; R-7) |
| panic paths | as for web_ | | |

The change makes BUG-99 stronger: no Weak count change can happen on C after the cache drop, even on a curl panic.

### Torrents added late (F-102a)

| case | where | holders / reads | effect |
|---|---|---|---|
| late done function on S (torrent-add by URL, rpcimpl.rs onMetadataFetched -> tr_torrentNew) or a client callback calling tr_torrentNew | torrent.rs:5340 reads `is_closing_` by place | writer: S at Part1 start (6352); late callers run on S, so no race. A client thread calling tr_torrentNew during the close breaks the contract (the SAFETY line says so) | null, no duplicate; rpc gets CORRUPT_TORRENT; the ctor (metainfo not stolen yet) stays with the caller. No torrent exists after Part1's free loop, so no torrent timer or queued torrent work can land behind the guard |
| before Part1 | | | added, then freed by Part1's loop (as before) |

Upstream: torrent.cc:1029 dereferences the reset `announcer_` (null) or leaks the torrent (UB-torrent-002). Inside F-102a.

### The session Box (BUG-101 constructor lineage)

| phase | pointer holders | notes |
|---|---|---|
| construction | `this_ptr` of `Box::into_raw` (session.rs:8143); now/queue/save timer closures (`SessionPtr`, 8229-8233); `web_mediator_.session_`; registry key (address) | returned as is (8274); no `Box::from_raw` round trip, so one lineage (DEV session.619). The post-arm read is `config_dir_lock_.status()` by place (8266). The construction window after the arm stays BUG-98/F-1 |
| at X's `Box::from_raw` (6600) | C: none (joined in Part2; before C102 C could still read through `web_mediator_` until `web_`'s drop inside this very drop). Timers: none (Part1 drops now/queue, Part2 queues the save timer's drop ahead of the guard). S: only closures that clients queued behind the guard (the limit). Registry: address only | **the curl half of BUG-100 (D-19061: "the curl thread may still read through the older pointer before the `web_` join") no longer exists**; what is left of BUG-100 is S's behind-guard work under the whole-session retag. Cross-reference only |
| freeing | X; S joined inside the drop (`session_thread_` field) before the Box memory is freed | fields declared after `session_thread_` (dirs, config dir lock) are dropped after the join |

## Remaining limit (question 1)

Stated: "a late client callback that queues session-thread work leaves that work behind the promise, and that work can
run during the member drops."

**Right.** No internal poster can queue behind the guard: `queue_session_thread` callers need a live webseed
(webseed.rs:764), torrent (torrent_magnet.rs:751) or `cache` (session.rs:7934), all gone before the tail.
`run_in_session_thread` on S runs inline. No internal thread is left to post: verifier waited (Part1), C joined, UPnP
discovery and the subprocess reaper never touch the session. No timer or watcher stays armed on the session base after
the tail. **Not complete** (R-4). Suggested wording:
"Work that reaches the session thread behind the close promise (queued by a late client callback, or posted by any
client thread during tr_sessionClose, both outside its contract) can run while tr_sessionClose drops the members:
it may see fields already dropped, and it runs under the whole-session `Box::from_raw` retag (BUG-100). It runs until
`session_thread_`'s drop ends the loop; what is still queued then is dropped unrun on the closer
(session_thread.rs:480-483). A late closure that never returns hangs tr_sessionClose before any member drop."

## Findings

| id | sev | where | finding | home |
|---|---|---|---|---|
| R-1 | SHOULD (wording) | session.rs:6517-6521 SAFETY; DEV session.621 "Condition"; BUG-102-note.md Q1 table | "the curl thread only posts ... and takes the session lock in clamp" leaves out webseed `on_data_received` (web.rs:346 -> webseed.rs:663 session lock, :678 post). Same lock, same conclusion (no deadlock); the text should name both callers | inside BUG-102 |
| R-2 | NIT (wording) | session.rs:6541-6542 | "the promise lives on tr_sessionClose's stack until its wait returns" is not what makes the `&mut` sound: the wait returns while `set_value` is still on S's stack. The fact is that X keeps `closed_promise` until after `session_thread_`'s join in the Box drop | inside BUG-102 |
| R-3 | INFO | session.rs:6489-6531 | a panic in Part2's tail before the guard is built leaves the promise unset and X waits forever. Pre-existing for every step before the old inline `set_value`; C102 moves `web_`'s drop and the curl join into this window (before, a panic there ran on X and propagated). `tr_web::drop` has no panicking step (web.rs:811-816: poison absorbed, join result ignored), so not reachable today. Optional: build the guard at the start of the tail, which turns the hang into a propagated panic (the late done functions are then dropped unrun at the drain) | inside BUG-102 (changed failure mode) |
| R-4 | SHOULD (wording) | DEV session.621 "Remaining limit"; session.rs:6598-6599; BUG-102-note.md; handover | limit right but incomplete: other client threads posting during close, "fields already dropped" (not only "during"), the BUG-100 retag, and the drain on X. Wording above | inside BUG-102 |
| R-5 | INFO (contract text) | session.rs:6565 `# Safety` of tr_sessionClose; session.rs:4277 | X holding the public `tr_sessionLock` across tr_sessionClose deadlocks: C waits on the lock in clamp/`on_data_received`, S waits on C's join, X waits on the promise. Before C102 the same cycle ran with X joining C directly; upstream same. Not new behaviour, but the `# Safety` text could say "the caller does not hold the session lock" | NEW (doc only) |
| R-6 | NIT | session.rs:6518 | "the curl thread holds only its Arc of the web's shared state": it also holds the `MediatorRef` raw pointer to `web_mediator_` and reads `torrents_` by place in clamp; both stay valid (session fields, dropped later by X) | inside BUG-102 |
| R-7 | INFO | session.rs:2635, 2645 | `expect("ip_cache_")` in `global_address`/`set_global_address`, against D-19062 ruling (c) as written; no caller reachable after the tail (needs an announcer tier or a peer). C102 does not change it | existing BUG-99 |

No NEW code defect found. Cross-reference BUG-100: after C102, C is joined before `Box::from_raw`, so BUG-100 is left
with only the session thread's behind-guard work.

## Checked and fine (no finding)

- FIFO and one batch: the guard and every C-posted done function are in the same swapped-out batch (Part2 is a timer
  turn, never inside `on_work_available`), so a panic anywhere in that batch drops the guard.
- `ev_loop` runs turns with no lock held; `activate` from C takes only the `state` mutex briefly.
- Normal exit: `complete` posts before it lowers the running count (web.rs:559-565), so a done function seen as idle
  is already queued ahead of the guard.
- Late announce/scrape done functions find `announcer_` None through `announcer_impl_of` (announcer.rs:1924-1927).
- BUG-101: the only constructor caller is tr_sessionInit (session.rs:4554); no Box is dropped elsewhere.
- Promise/future: `shim::Promise` (shim/conc.rs:446-466); the shared state is an Arc, so X's wake does not depend on S's frame.
