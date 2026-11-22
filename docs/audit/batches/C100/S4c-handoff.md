# RW-31f S4c hand-off (worker 104-S4c2), for the code review and the cross-thread drop review

State: branch C100-S4c, code commit afb5d286 on dce32b87. Record: S4c-record.md (hunks with line ranges, unsafe per
file, miss rules, tests, mutations, departures D1-D5). Production unsafe -7 (session -3, rpc_server -3, peer_io -1),
tests +5. Own tests, fmt, clippy `--workspace --all-targets -D warnings`, devcheck all rc 0.

## Objects across threads

Threads: constructor/dropping thread (the session owner: main, a test, or tr_sessionClose's caller), session thread
(runs the loop), curl thread (web.rs; posts by session address since BUG-94 S10), any other poster (tests).

| object | created | used | dropped | crosses threads? |
|---|---|---|---|---|
| `SESSION_LOOPS` entry `(addr, SessionPoster)` | `register_session_loop` in `new_with_rpc_func`, constructing thread, before web/announcer/rpc server exist | looked up under the registry lock by any thread (post, run, session_mutex, event_base, am_in_session_thread) | taken out by `SessionLoops::remove` in `tr_session_thread_impl::drop` after the join; dropped after the registry lock is released, on the dropping thread | yes: `static Mutex`; never cloned out whole |
| `Arc<Shared>` clone in the entry | registration | `push` (work_queue_ mutex) and `am_in_session_thread` (thread id) | with the removed entry, before `get_mut` | Send + Sync (locks, atomics, OnceLock) |
| `Arc<ActiveEvent>` (work event; field + entry clone) | `ActiveEvent::new` in the constructor; clone at registration | `activate()` under the registry lock (any thread) and from `queue` | entry clone with the removal (refcount only), then `self.work_queue_event_ = None` = `event_free` on the dropping thread after the join | `ActiveEvent` = `Arc<LoopCore>` + id, Send + Sync; its closure holds a `Weak<Shared>` |
| `Arc<RecursiveMutex>` (session mutex clone) | registration (clone of `session_mutex_`) | `unique_lock`: cloned under the registry lock, locked after it is released | with the removed entry; the session still holds its own Arc | yes, as before (the field's Arc) |
| queued closure (`Box<dyn FnOnce() + Send>`) | caller of post/run | runs on the session thread (`on_work_available`) or inline (run on the loop thread) | after it runs (session thread); on a miss: on the posting thread after the registry lock is released; if it landed after the loop ended (between the join and the removal): by the drain on the dropping thread (T10) | yes, `Send` bound unchanged |
| base key (`usize`) | `EvLoop::base()` at registration | rpc_server timer/server, peer_io IoWatch, tr_udp FdWatch (each via `Bridge::find`) | with the entry | Copy value, never dereferenced |

## Shutdown order (tr_session_thread_impl::drop)

1. `is_shutting_down_ = true`; `loopexit`; wait for `!is_looping_` up to Deadline; unlock (BUG-84); second `loopexit`.
2. join the session thread.
3. `#[cfg(test)]` after-join hook (T10 only).
4. `SessionLoops::remove(&self.shared_)` under the registry lock; the removed entries are dropped after it is released.
   From here every post by the address misses (closure dropped on the poster, unrun).
5. `self.work_queue_event_ = None` (the last Arc: `event_free`).
6. drop the local `Arc<Shared>`; `Arc::get_mut` holds (debug_assert); drain: leftovers dropped unrun on this thread.
7. field drops: `evbase_` (`event_base_free`), `shared_`.

Within tr_session: `web_` (joins the curl thread) is dropped before `session_thread_` (field order, R4.7), and
`verifier_` waits for its thread in closeImplPart1; so no thread that can post by address outlives step 4 except
through a miss, and the address cannot be reused before the entry is gone (record sec. 6).

## Points for the reviewers

1. Lock order: registry -> `work_queue_` mutex -> bridge `state`. Nothing in `push`/`activate` takes the registry lock;
   `on_work_available` takes `work_queue_` only for `mem::take`. No closure runs and no entry is dropped under the
   registry lock; `run`'s inline call happens after release (std Mutex is not re-entrant; an inline closure that posts
   takes the lock again; covered by the session-less test).
2. Session mutex -> registry is allowed (a holder of the session lock may queue); `unique_lock` never holds the
   registry lock while locking the session mutex (clone under the lock, lock after).
3. The registration statement runs inside the existing constructor `unsafe` block (session.rs 8502-8503): it forms
   `&*session_thread_` and clones `session_mutex_` while no other thread knows the session.
4. tr_udp: the `unsafe` block moved into the watch closure (`on_readable` call); same SAFETY text.
5. rpc_server start_retry_timer now uses a fresh `EvTimerMaker` on the registry's base (F12); grep: no test replaces
   the session's `timer_maker_`.
6. Test-only code: `after_join_hook_` field and its call are `#[cfg(test)]`; R1 test takes `session_thread_` out of the
   session on the session thread for the duration of one callback (restored before it returns).

Open (S5): DEV rows of design sec. 6 for session_thread/session/rpc_server; stale rpc_server.rs:635 doc comment
(outside the grant); Miri command in record sec. 5 (not run).
