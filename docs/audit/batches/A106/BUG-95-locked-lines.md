applied on A106-RB 1a529baf6 (BUG-95-locked-lines.patch: six files by git apply --include, timer_test.rs by hand; proof E1-timer_test-proof.txt)

# BUG-95 locked test lines (A106-C95)

Patch: docs/audit/batches/A106/BUG-95-locked-lines.patch (apply with `git apply` at the repo root, uncommitted until the OWNER grant).
Only call lines and signature lines change; no assertion line and no `//|` line. `local_callback` is
`crate::tests::bug95_regress::local_callback` (test-only, run-time thread check, no `unsafe impl Send`).
Found by `cargo check --workspace --tests` on the fixed production code (the compiler's errors, not a guess).

| file:line | change | reason |
|---|---|---|
| timer_test.rs:185, 220, 255, 305, 358, 413, 473, 547, 597, 650, 710, 727, 753, 856, 891, 1026 (16) | `Box::new(` -> `local_callback(` | non-Send captures (Rc/Cell/RefCell); the loop runs on the setting thread, the helper checks that at run time |
| bug83_regress.rs:58, 96, 134, 143 (4) | same | Rc/Cell captures, same thread |
| port02c_timer_regress.rs:99 | helper `new_timer`: `Box::new(cb)` -> `local_callback(cb)` | `cb: impl FnMut() + 'static`, same-thread users |
| port02c_timer_regress.rs:98-102 (new, 5 lines) and :447 | new helper `new_timer_send(maker, cb: impl FnMut() + Send + 'static)`; line 442's call uses it | set on the deleter thread and run on the test thread: a real cross-thread case, its captures are atomics (Send) |
| announcer_udp_test.rs:800 | `Box::new(` -> `local_callback(` | captures an `Rc<RefCell<..>>` announcer, same thread |
| dht_test.rs:634 (inherent `DhtTest__MockTimer::set_callback`), 704, 1550 (`Bug96Timer`) | `Box<dyn FnMut()>` -> `Box<dyn FnMut() + Send>` | trait signature (E0053); 634 forwards to `dyn Timer::set_callback` (E0308) |
| handshake_test.rs:1292 | signature | trait signature |
| ip_cache_test.rs:124 | signature | trait signature |

DEV row text (for paperwork): `DEV timer.002 | crates/libtransmission/src/timer.rs | timer.rs 115, 134, 175; timer_ev.rs 212, 224, 457, 541 | p6-fix | libtransmission/timer.h:30-62, timer-ev.h:28 | BUG-95 (Rust-only): Timer::set_callback, TimerMaker::create__2, EvTimer::set_callback and EvTimerHandle::set_callback require a Send callback (Box<dyn FnMut() + Send>): the callback runs on the loop thread of the timer's base, which can differ from the thread that sets it (the tr_sessionInit caller sets timers that fire on the session thread); upstream's std::function has no such bound. Send is necessary, not sufficient (BUG-98). Bridge::arm takes the EvTimer and reads its id and root pointer itself (no caller can pass a foreign address). Production closures that capture raw pointers carry them in shim::SendPtr / SessionPtr (the deref blocks keep their SAFETY text naming the thread); weak handles in shim::AssertSend (peer_io, peer_msgs, ip_cache). Tags at timer.rs, timer_ev.rs and every changed caller.`
DEV row for the test helper (S2): `DEV tests.bug95_local_callback | crates/libtransmission/src/tests/bug95_regress.rs | 1 | test-only | libtransmission/timer-test.cc | BUG-95: 1:1 timer tests whose callbacks capture non-Send state (Rc/Cell) set them through local_callback(), a Send box around an id; the closure lives in a thread-local slab of the creating thread, a call on another thread panics at run time before any capture is touched, a drop on another thread leaves the closure to its owner thread. No unsafe impl Send. Assertion lines unchanged.`
