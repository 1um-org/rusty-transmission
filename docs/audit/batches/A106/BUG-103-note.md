# BUG-103 note (A106 C103, base 18a879c2)

`torrents_` is read on the session thread, without the session lock, by the save and queue timers. Writers push under the lock from other threads.

## Readers (base 18a879c2 line numbers, session.rs)

| Timer | Read | Base lines | Now |
|---|---|---|---|
| `on_queue_timer` | `count_queue_free_slots(dir)`: `for tor in self.torrents__2().iter()` | 4784 | locked inside the function (guard `_lock`, DEV session.627) |
| `on_queue_timer` | `get_next_queued_torrents(&(*this).torrents_, ..)` -> `get_matching` over `by_id_` | 4864 | locked: guard in the existing block, ends with the id vector |
| `on_queue_timer` | `(*this).torrents_.get(id)` before and after `tr_torrentStartNow` | 4870, 4875 | locked: one guard per lookup, neither spans `tr_torrentStartNow` |
| `on_save_timer` | snapshot `(*this).torrents_.iter().copied().collect()` | 4919 | locked: guard in the existing block, ends with the snapshot |
| `on_save_timer` | `torrent_queue_.to_file(&QueueMediator::new(.., &(*this).torrents_))` -> `store_filename` -> `torrents_.get(id)` | 4933 | locked: guard in the existing block |
| `on_save_timer` | `session_stats_.save_if_dirty()` | 4928-4930 | not a `torrents_` read (the stats object only); not changed |

Also on the session thread without the lock and out of this unit's scope (reported, not fixed): `onAdvertisedPeerPortChanged` snapshot (session.rs 5814), `closeImplPart1/2` `get_all` and `to_file` (6457, 6464; the session is closing and the timers are stopped by then).

## Writers

- `tr_session::addTorrent` (session.rs ~8333): `torrents_.add(tor)` (`by_id_.push`, `by_hash_.insert`), `set_bandwidth_share`. Called from `tr_torrent::init` (torrent.rs 5241) which holds the session lock (`init_dirs_` returns the guard that `init` keeps to the end).
- Callers of `tr_torrentNew` off the session thread: the daemon's watch-dir handler (daemon.rs 359, main thread), `tr_torrentNew` from the C-style API (utils), the rpc torrent-add (rpcimpl.rs 1421, session thread, under the lock `init` takes). Removal (`tr_torrentRemove`) runs on the session thread.

## Lock-order argument

- The session lock is `RecursiveMutex` (`session_lock()` / `tr_sessionLock`): the session thread re-enters it freely. The timers are called with no lock held, or with it held by the same thread (the timers' tests call them inside `run_in_session_thread`).
- Under the lock the new scopes call only: slice iteration of the table, `tor.activity()` / `idle_seconds()` / `is_queued()` (field reads), `Vec` building and sorting, `queueEnabled()`/`queueSize()` (settings reads), and in `to_file` the file write plus `torrents_.get(id)` / `store_filename()`. None takes another mutex, none calls into the announcer or peer manager, none runs a callback.
- No lock is held across `save_resume_file`, `tr_torrentStartNow` or the `queue_start_callback_`: the guards end with the snapshot, the candidate vector, each by-id lookup and the `to_file` call. A callback that takes the lock would only re-enter on the same thread anyway.
- The other direction (a lock holder waiting on the session thread while the timer waits for the lock) cannot happen: off-thread callers of `tr_torrentNew` hold the lock during `init`, and `init` posts its session-thread work with `run_in_session_thread`, which from another thread only queues (session_thread.rs `SessionLoops::run`) and never blocks on a result; `tr_sessionLoadTorrents` runs on the caller's thread (daemon main, daemon.rs:924) and waits for the posted `session_load_torrents` without holding the lock (review S1; the earlier text said it ran on the session thread, which was wrong). So a thread holding the lock never waits for the session thread, and the timer's wait for the lock ends when that thread leaves `init`.
- A new lock-order edge exists only for `count_queue_free_slots` called from torrent.rs 4243 on a thread that does not hold the lock: it takes the session lock and nothing else, so it adds no cycle.

## Not changed

`session_stats_.save_if_dirty()` (not a `torrents_` read) and the three off-scope readers listed above. The two by-id lookups around `tr_torrentStartNow` are locked too (one guard each, DEV session.627): a single indexed read of `by_id_` can still race a reallocation, so it is the same class as the walks.

## Upstream

session.cc 665-690 (`count_queue_free_slots`), 710-735 (`on_queue_timer`), 738-751 (`on_save_timer`): no `unique_lock()`. UPSTREAM_BUGS UB-session-555.

## Review follow-ups (A106 I4, from BUG-103-code-review.md)

- S1: lock-order text corrected above; UB-session-555 now says five reads.
- S2: the SAFETY lines above the candidate walk, the two lookups, the save snapshot and `to_file` now say the table read runs under the session lock, which excludes the off-thread push (addTorrent).
- S3: `torrent_queue_` coverage (the `queue_` walk in `to_file`, `queue_position` in the candidate sort, pushed at `torrent_queue_.add`) recorded in DEV session.627.
- S4 (test for the two by-id lookups around `tr_torrentStartNow`): skipped here; it comes with the joint BUG-103/BUG-106 work.
- S5: lock-form consistency (`(*this).session_lock()` vs `tr_session::unique_lock(this)`) recorded in DEV session.627; code not changed.
- S6: the `.inspect` test hooks recorded as a nit in DEV session.627; code not changed.
- Part B (the other session-thread readers of `torrents_`): not touched; OWNER, joint design later.
