# B54 UNS-02 + BUG-15a rest: fixer note

## Changes
- shim/conc.rs: `RecursiveRawGuard` holds `sync::Arc<RecursiveMutex>`; `new(Arc)` is now a safe fn (was `unsafe new(*const)`); unlock/relock use the Arc (3 unsafe blocks + 1 unsafe fn gone). `lock_raw`/`unlock_raw`/`try_lock_raw` unchanged (unsafe, until RW-17).
- session.rs: `session_mutex_: Arc<RecursiveMutex>`; new safe `tr_session::session_lock(&self)`; the existing `unsafe fn unique_lock(*const tr_session)` stays (compat entry for peer_io, rpc_server, webseed, rpcimpl, announcer) and clones the Arc through `addr_of!`. initImpl uses `self.session_lock()`. BUG-15a rest: `allowsUTP`, `useIncompleteDir`, `shouldPauseAddedTorrents` take the session lock around the read; `useIncompleteDir__2` (setter, called off-thread by `tr_sessionSetIncompleteDirEnabled`) takes it around the write. Signatures unchanged. The recursive mutex makes the session-thread callers (which already hold it) safe.
- torrent.rs: new safe `tr_torrent::session_lock(&self)` (one deref of `self.session` inside); 9 `&self`/`&mut self` sites converted (set_files_wanted__2_queued, start, init, IsStalled-site, recheck_completeness_queued, set_labels, set_bandwidth_group, set_file_priorities_queued, set_announce_list).
- peer_mgr.rs: new safe `tr_swarm::session_lock(&self)`; 6 swarm `self` sites converted (former lines 2263, 2309, 2785, 2858, 2890, 4720).
- Name note: the plan's `unique_lock(&self)` cannot coexist with the raw `unique_lock(*const)` that files I may not edit call by path, so the safe forms are named `session_lock`.

## Unsafe (scripts/count-unsafe.sh)
Total 3332 -> 3321 (-11). peer_mgr 253 -> 248, session 466 -> 465, torrent 234 -> 226, bug15a_regress 13 -> 16 (+3, the new test's fixture-pointer views and lock; unavoidable for a test that holds the lock and calls the getters). conc.rs not counted by the script (3 blocks + 1 unsafe fn removed by grep). Removed (not just concentrated): 6 peer_mgr + 9 torrent + 1 session call-site blocks; concentrated: one deref each in `tr_torrent::session_lock` and `tr_swarm::session_lock`.

## BUG-15a rest
Cause: those three getters (and the incomplete-dir setter) read/wrote `settings_` with no lock while other threads (C-API callers; the RPC thread) can run concurrently with session-thread `setSettings`, which writes under the session lock: a data race on a plain struct. Upstream-inherited: yes, C++ `allowsUTP`/`useIncompleteDir`/`shouldPauseAddedTorrents` read `settings_` unlocked as well; the port fixes it. Fix: take the (recursive) session lock in the accessors.
Test: `bug15aRestGettersTakeSessionLock` holds the session lock on one thread and asserts each getter and the setter, called from another thread, blocks. Before: FAILED (7 failures in the first version, ci-logs/gr-B54-BUG15a-before.log; the final version drops the 3 C-API wrapper cases, which only call the same methods). After: 4 passed (ci-logs/gr-B54-BUG15a-after.log). A true data-race detector is not available here; the lock-ordering test is the strongest that fails at runtime.
SESSION-B13 lock callbacks (`lock_lock`/`lock_unlock` in session_thread.rs): left unchanged, they operate on libevent-owned `Box<RecursiveMutex>` across separate C calls, which needs `lock_raw`/`unlock_raw`: go to RW-17.

## Tests
`cargo test -p libtransmission --lib` filters (ci-logs/gr-B54-UNS02-after.log): session 34 ok, torrent 59 ok, peer_mgr 43 ok, conc 29 ok, session_thread 4 ok, bug15a 4 ok. `cargo build --workspace --all-targets` ok; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean (rustfmt applied to tests/bug15a_regress.rs).

## Leftover sites (raw `unsafe unique_lock`)
Files not mine: announcer.rs:3514, peer_io.rs:949/1119/1447, rpc_server.rs:2350, webseed.rs:937/1063 (use `tr_session::unique_lock(ptr)`). Mine, raw receivers (no `&self`): session.rs WebMediator::clamp, tr_sessionLock, init, setSettings__2, blocklist/pex/peer-port wrappers; torrent.rs `unique_lock(this)`, start_in_session_thread, stop_now, 4095/4434/4504/5936 raw `tor`; peer_mgr.rs `tr_swarm::unique_lock(s)` raw sites (2486, 3043, 5447), `tr_torrent::unique_lock(tor)` (4606, 4754, 5177), `(*manager).unique_lock()`/`(*this).unique_lock()` pulses (tr_peerMgr::unique_lock(&self) still derefs a raw `session`). These move with UNS-07/RW-14 (references instead of raw receivers).

## Proposed commit message
UNS-02, BUG-15a rest: session mutex behind an Arc, safe session_lock; allowsUTP/useIncompleteDir/shouldPauseAddedTorrents under the session lock

RecursiveRawGuard owns an Arc<RecursiveMutex> (no raw pointer); tr_session/tr_torrent/tr_swarm::session_lock(&self) are safe; 16 receiver sites converted (-11 unsafe). The three settings getters and the incomplete-dir setter now take the session lock; regression test bug15aRestGettersTakeSessionLock.
