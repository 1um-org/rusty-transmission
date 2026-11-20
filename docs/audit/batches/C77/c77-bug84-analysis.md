# BUG-84 analysis (read-only, COORD 77)

## 1. Upstream comparison (upstream/libtransmission/session-thread.cc)
Destructor (lines 176-193):
- 184: `event_base_loopexit(event_base(), nullptr);`   (first loop stop, no lock yet)
- 189: `auto lock = std::unique_lock(is_looping_mutex_);`
- 190: `is_looping_cv_.wait_for(lock, Deadline, [this]() { return !is_looping_; });`
- 191: `event_base_loopexit(event_base(), nullptr);`
- 192: `thread_.join();`
The unique_lock lives to the end of the destructor, so after wait_for returns (including by timeout, which reacquires the lock) the lock is held across the second loopexit (191) and the join (192). Same order as ours (session_thread.rs C61 :519-529 region; port :522/:529).
Loop thread (lines 232-243): ToggleLooping does `self->is_looping_mutex_.lock();` (241) ... `unlock();` (243); session_thread_func calls `ToggleLooping({}, {}, this)` after the shutdown `event_base_loop(evbase, 0)` (the final toggle). It locks the same mutex.
Conclusion: SAME BUG UPSTREAM (yes). It only bites when the 5 s Deadline (line 301) passes with the loop still busy (a callback or pending event outlasting the wait): then the destructor holds the mutex and joins, the thread's final toggle blocks on the mutex, join never returns. When the loop drains within 5 s, toggle runs while the destructor is inside cv.wait_for (mutex released), wait returns, no deadlock. Upstream rarely hits it because production shutdown has few/short pending events; our tests (rw10 etc.) run slow under load/ASan with parked work, hence C69 gdb logs (e.g. ci-logs/C69-head-st-run17-gdb.log: session thread in toggle_looping -> Mutex::lock, session_thread.rs:635 from :670, parked on condvar; main thread joined).

## 2. Minimal Rust fix
In Drop, after the wait_for, release the guard before loopexit/join:
```
shared.is_looping_cv_.wait_for(&mut lock, Deadline, || !shared.is_looping_.load(SeqCst));
drop(lock);   // new: toggle_looping needs the mutex to finish
unsafe { event_base_loopexit(evb, null()) };
self.thread_.take().unwrap().join().unwrap();
```
and remove the later `drop(lock)` (line ~534; it is currently the only release). Keep a [deviation: session_thread.0NN] note (upstream-same bug, deliberate fix).
Risk: the mutex protects only is_looping_ (an atomic) and the cv handshake; nothing after the wait reads state under it. The lock is not needed for loopexit or join (event_base_loopexit is thread-safe via evthread init; already called unlocked at first). No lost wakeup: toggle sets flag under the mutex then notifies, but no one waits afterwards. Safe.
Alternative: scope the lock in a block `{ let mut lock=...; wait_for }`.

## 3. Regression test (add to mod p6_session_thread_tests, no upstream counterpart)
Deadline is `pub const Deadline: seconds = seconds(5)` (:742), not configurable, no test hook; existing tests (p6_session_thread_tests; cache_session_thread_test.rs; no bug82 test file in tests/ - BUG-82 on port was webseed.rs request_spans order + rw10_webseed_golden.rs, unrelated to this) have no helper for this. Test therefore takes ~6 s (acceptable; do not alter the const, 1:1 port). Optionally cfg(test) shorten is NOT recommended.
Plan:
1. `st = create()`; channels `started_tx/rx`, `release_tx/rx` (std mpsc), `done_tx/rx`.
2. `st.queue(Box::new(move || { started_tx.send(()).unwrap(); let _ = release_rx.recv_timeout(Duration::from_secs(30)); }))` : a callback occupying the session thread, so the shutdown loop is busy past the deadline deterministically (no timing guess other than the 5 s deadline itself).
3. `started_rx.recv_timeout(10 s)` ensures the callback is running.
4. Spawn helper thread: `thread::spawn(move || { drop(st); done_tx.send(()).ok(); })`. Keep the JoinHandle un-joined.
5. Main: `thread::sleep(Duration::from_secs(5) + 1 s)` (deadline passed, drop is now holding the lock in the buggy version), then `release_tx.send(())`.
6. `assert!(done_rx.recv_timeout(Duration::from_secs(10)).is_ok(), "BUG-84: drop of the session thread deadlocked ...")`.
Before the fix: after release the loop finishes the callback, leaves loop 1, runs loop 2 (empty), final toggle_looping blocks on the mutex held by drop; done never arrives; recv_timeout fails after 10 s -> clean assert failure. The stuck helper thread and the session thread are left detached (JoinHandle dropped; never joined); the test harness exits the process when the run ends, so they do not hang the run. They hold only the leaked session object; no crash signal. Ensure `release_tx.send` happens before the assert so the callback never outlives by 30 s. After the fix: drop returns shortly after release; test passes in ~6 s.
Caveats: queue() needs `&mut st` before moving it into the helper thread (fine); `st` must be Send (existing tests move it through AssertSend/Arc: use shim::AssertSend::new(st) for the move if the Box<dyn tr_session_thread> is not Send). Run only this test for verification (needs the loop-not-first-toggle; no load dependence).

## BUG-82 / BUG-84 in PLAN
PLAN-units-bugs.md:507 BUG-82 (A73, commit fd329184): webseed request_spans published Rej before SentRequest; the failed assert hung teardown ("the 10-minute G0 hang") - fixed in webseed.rs (SentRequest first) with rw10 order test. It fixed the trigger of one hang, not this Drop deadlock. No BUG-84 entry exists in docs/audit/PLAN-units-bugs.md on port yet (grep found none); it is recorded in D-19007 / handover/coord-69.md.
