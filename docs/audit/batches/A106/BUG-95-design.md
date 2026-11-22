# BUG-95 design r1: a `Send` bound on the safe timer API (A106, worker 106-D95 opus; no code, no build)

Base: 15212a09 (branch C100-R = RW-31f on `port`). Rust lines are of that base, `crates/libtransmission/src/` unless
named. Read: ev_loop.rs (loop-thread contract, 529-600, 1230-1300), timer.rs, timer_ev.rs, C100 RW-31f-design.md,
S4c/S4d records, B101 RW-19c-design.md (overlap only: none; RW-19c sec. 0 leaves the mediators' timer closures to
BUG-95), PLAN-units-bugs.md BUG-95, D-10604, D-19056 (c).
Unsafe base (scripts/count-unsafe.sh on 15212a09): total 2142; ip_cache.rs 1, peer_io.rs 40, peer_msgs.rs 76,
rpc_server.rs 5, timer_ev.rs 6, timer.rs 0, daemon.rs 19.
Note: the brief's "session.rs ~8446-8450" (D-10604) are session.rs 8100-8104 on this base (the file is 8336 lines).

## 1. Contract: who creates, who runs, who drops

- RW-31f loop (ev_loop.rs 566-582, 1249-1256): a base's callbacks run on whichever thread calls `run_loop`
  (`EvLoop::run`, evcompat `event_base_loop`/`event_base_dispatch`); that thread is stored in `loop_thread` only while
  it runs. The `# Safety` of those entries asks the caller to vouch that "every callback registered on this base may be
  run on the calling thread (what it captures may be used there)".
- The run caller cannot vouch for that: the safe API lets any thread register a non-Send closure.
  `Timer::set_callback(Box<dyn FnMut()>)` (timer.rs:95), `TimerMaker::create__2` (timer.rs:152), `EvTimer::set_callback`
  (timer_ev.rs:223) and `EvTimerHandle::set_callback` (timer_ev.rs:447) store the closure in `EvTimer::callback_:
  Option<Box<dyn FnMut()>>` (timer_ev.rs:397). `Bridge::arm` (timer_ev.rs:532-540) then passes only the address
  (`timer as usize`) into a `Box<dyn FnMut(i32,i16) + Send>`, so `Send` is never checked. The loop thread calls
  the closure in `handleTimer` (timer_ev.rs:351-356). The closure is dropped by `set_callback`'s replace on the
  setter's thread, by `handleTimer` (loop thread), or by the timer's Drop on the owner's thread.
- Do all timers get created and run on the loop thread? No. The session thread is spawned, and its loop runs, in
  `<dyn tr_session_thread>::create()` (session_thread.rs:399, called at session.rs:8002). `tr_session::new_with_rpc_func`
  (session.rs:7996-8105) then keeps running **on the caller's thread** and there:
  - sets the now/queue/save callbacks (8100-8104);
  - creates the ip cache, whose ctor sets and starts both upkeep timers (8086 -> ip_cache.rs:530-532);
  - creates the announcer, which sets and starts its upkeep timer (8094 -> announcer.rs:632-638);
  - creates the peer manager and its three timers (8095 -> peer_mgr.rs:3663-3680).
  All of these fire on the session thread. So the requirement is `Send`: closures are made on one thread and run on
  another. It is not only the ip_cache create/drop case. Same-thread users exist too (daemon main, the watchdir, the
  1:1 timer tests).
- So `Send` is the right bound. `Sync` is not needed: the callback is moved out of the timer for each call
  (timer_ev.rs:351) and is never shared.

## 2. Callers (all 21 production sites; tests in sec. 5)

T = thread that sets the callback, L = loop thread that runs it, D = thread that drops it.
"SendPtr" = `shim::SendPtr` (ptr.rs:427, existing impl). "SessionPtr" = session.rs:1569 (existing impl). Neither adds
an `unsafe impl`. Each deref stays in its existing unsafe block, and that block's SAFETY text gains the thread clause.

| # | site | capture | T / L / D | Send as is? | minimal change | new unsafe |
|---|---|---|---|---|---|---|
| 1 | daemon.rs:935-939 status timer | `*const DaemonRt` | main / main (daemon base dispatched on main, 944) / main | no | `shim::SendPtr::new(self as *const _ as *mut DaemonRt)`; SAFETY adds "runs only inside main's dispatch" | 0 |
| 2 | watchdir_generic.rs:61-69 rescan | `*mut BaseWatchdir` | daemon main or test / same / same | no | SendPtr; SAFETY adds "runs on the loop thread of the base the watchdir was made with, the thread that made it (daemon main, watchdir_test thread)" | 0 |
| 3 | watchdir_base.rs:78-84 retry | `*mut BaseWatchdir` | as 2 | no | as 2 | 0 |
| 4 | port_forwarding.rs:294-300 | `*mut tr_port_forwarding_impl` (root) | session (set_enabled via run_in_session_thread, session.rs:7078-7083; setSettings__2) / session / session or closer | no | SendPtr | 0 |
| 5 | ip_cache.rs:523-530 upkeep x2 | `rc::Weak<tr_ip_cache>` | **caller of tr_sessionInit** (session.rs:8086) / session / tr_sessionClose caller (session.rs:6503 `Box::from_raw`) | no | `AssertSend` with the proof in sec. 3.1 | +1 |
| 6 | session.rs:8100-8104 now/queue/save | `*mut tr_session` | **tr_sessionInit caller** / session / closer | no | `SessionPtr::new(this)`, `.get()` in the closure (precedent 6489-6495) | 0 |
| 7 | session.rs:6383-6385 closeImplPart2 | `*mut tr_session`, `*mut Promise`, `Instant` | session / session / session (6431-6435) | no | SessionPtr for both pointers (the same pair as 6489) | 0 |
| 8 | announcer.rs:632-635 upkeep | `*mut tr_announcer_impl` | **tr_sessionInit caller** (8094) / session / closer or session | no | SendPtr; SAFETY adds "runs on the session thread only, the announcer's thread" | 0 |
| 9 | handshake.rs:225-229 timeout | `*mut tr_handshake` | session (tests: test thread) / same / same | no | SendPtr | 0 |
| 10 | tr_lpd.rs:562-569 announce, dos | `*mut tr_lpd_impl` | session (setSettings__2, session.rs:5296) / session / session | no | SendPtr (two closures) | 0 |
| 11 | webseed.rs:402-403 idle | `Arc<Core>` (Core: atomics, Mutexes, usize, fn ptr) | session / session / any | yes (Core already crosses to the curl thread) | none | 0 |
| 12 | tr_dht.rs:547-554 `tick` x3 | `*mut tr_dht_impl` | session (5320) / session / session | no | `tick` returns `Box<dyn FnMut() + Send>` and captures `SendPtr::new(this_ptr)` | 0 |
| 13 | rpc_server.rs:2135-2141 start_retry | `rc::Weak<Inner>`, `*mut tr_session` | session / session / session | no | capture `Arc::clone(&self.weak_self)` (`Arc<SessionWeak>`, Send+Sync by the existing impl at rpc_server.rs:578/580); its `upgrade()` (583-587) already does the BUG-80b `debug_assert_session_thread`. Add holder "(1) retry timer closure" to the SessionWeak note (571-576) | 0 |
| 14 | rpc_conn.rs:297-304 pump | `Arc<H::Weak>`, `HostWeak: Send + Sync` (rpc_conn.rs:57) | session / session / session | yes | none | 0 |
| 15 | peer_mgr.rs:3663-3677 bandwidth/peer_info/rechoke | `*mut tr_peerMgr` | **tr_sessionInit caller** (8095) / session / session (closeImplPart2) | no | SendPtr | 0 |
| 16 | peer_msgs.rs:2665-2676 pex | `WeakPtr<dyn tr_peerMsgs__virtual>` | session / session / session | no (`WeakPtr<T>` is Send only for `T: Send+Sync`, ptr.rs:301) | `AssertSend`, same proof as peer_io.rs:1155-1159 | +0 if folded into the existing block at 2665, else +1 |
| 17 | peer_io.rs:962-985 flush trigger | `WeakPtr<tr_peerIo>` | session (tests: handshake_test, rw31c threads) / loop thread of the session base / any | no | `AssertSend`, the proof of peer_io.rs:1155-1159 verbatim (atomic Arc/Weak counts; every deref goes through a successful `lock()` on the loop thread) | +1 |
| 18 | tr_utp.rs:402-405 | `*mut tr_session` | session (tr_utp_init from initImpl, session.rs:4581) / session / session | no | SessionPtr | 0 |
| 19 | timer.rs:113-116 `set_callback__2` (C-style; `create__3`, 157-161) | `Option<fn(*mut c_void)>`, `*mut c_void` | no caller in the tree | no | `SendPtr::new(user_data)`, `.get()` at the call. The deref belongs to the safe `fn` the caller passes, as before | 0 |
| 20 | port_forwarding.rs:646-650 `MockTimer` (in-file test mod) | trait signature only | - | - | signature `Box<dyn FnMut() + Send>` | 0 |
| 21 | tools/difftest/src/lib_dht.rs:81-87 `MockTimer` | trait signature only | - | - | signature line | 0 |

Not callers, listed because the brief names them: peer_io.rs:1155-1166 is the IoWatch pair. It is already
`Box<dyn FnMut(i32) + Send>` through `AssertSend` and does not change. The mediators' `timer_maker()/timerMaker()`
(session.rs 393, 433, 492, 539, 715, 751, 826, 850; peer_mgr.rs 1522, 1575) only return `&dyn TimerMaker`; their
closures are rows 4, 5, 9, 10 and 12.

Result: 21 sites. 2 are Send as is (11, 14), 4 are signature-only (19-21, plus the trait), and 15 change. None needs
a new `unsafe impl Send`. None is a finding "cannot be made Send soundly". Row 5 is sound only by an ordering
argument (sec. 3.1), the same order the BUG-95 plan entry already records.

## 3. Chosen form

**Form S: a type-level `Send` bound on the timer.h mirror, plus a test-only, run-time-checked adapter for
same-thread non-Send tests.**

1. timer.rs:95 `fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>);` and timer.rs:152 `create__2(&self,
   callback: Box<dyn FnMut() + Send>)`. timer.rs:113-116 and 157-161: C-style forms per row 19.
2. timer_ev.rs:223 `EvTimer::set_callback(.., Box<dyn FnMut() + Send>)`, 397 `callback_: Option<Box<dyn FnMut() +
   Send>>`, 447 `EvTimerHandle::set_callback` (same). handleTimer (351) is unchanged; the type follows.
3. New DEV row `timer.002`: "`set_callback`/`create(callback)` require `Send`: the callback runs on the base's loop
   thread, which can differ from the setting thread (RW-31f loop contract, ev_loop.rs 566-568); upstream's
   `std::function` has no such bound (port-only, BUG-95)". Tags go at timer.rs:95, 113, 152, 157 and timer_ev.rs:223,
   447.
4. Narrowing of `Bridge::arm` (PLAN entry; S1 record M7): `arm(&self, timer: &EvTimer, delay, repeat)` reads
   `timer.self_` and `timer.id_` itself, so no caller can pass a foreign address. The D-685 "[pre-existing (review
   M7)]" note at timer_ev.rs:530-531 is dropped and the SAFETY at 537 is reworded. 0 unsafe change; the only caller is
   start (212).
5. Comment only (OWNER, Q5): ev_loop.rs 566-568, 1249-1252 and 1438-1440. Every safe registration API (timers,
   FdWatch, IoWatch, once_now, ActiveEvent) now takes `Send` closures. The loop-thread contract is left for evcompat's
   raw `event_new`/`event_base_once` C callbacks (and their `arg`), and that is what the text should say.

### 3.1 ip_cache (row 5): the AssertSend proof (needs opus review; it is an `AssertSend::new`, not a new impl)

Edit: ip_cache.rs:523 becomes `let weak = unsafe { crate::shim::AssertSend::new(sp.weak_this.clone()) };` and 526
becomes `if let Some(this) = weak.upgrade() ..` (through Deref). One block in the loop body, run twice.

```
// SAFETY: every count change of this cache's Rc/Weak (non-atomic) happens on one thread at a time, ordered:
// (a) creation: Rc::new_cyclic, this clone and the closure's move into the timer happen on the tr_sessionInit caller
//     thread (session.rs:8086) before start_timer (532) arms the timer; arming takes the loop's `state` lock and the
//     loop takes it before any turn, so these writes happen-before every run of the closure on the session thread;
// (b) between creation and drop, the caller thread changes no count: tr_session keeps the Rc in `ip_cache_` and only
//     forms `&` to it; every clone (session.rs:5154, 5164, ip_cache.rs:715) and every upgrade (this closure) runs on
//     the session thread;
// (c) drop: the session's fields (ip_cache_ included) drop on the tr_sessionClose caller thread (session.rs:6503)
//     after closed_future.wait(); closeImplPart2 sets that promise (6452) on the session thread only after
//     try_shutdown() returned true, which stopped both timers (ip_cache.rs:580-583, disarm under the loop lock) with
//     no update in flight; nothing re-arms them after that, so no run of this closure overlaps or follows the drop;
// (d) the closure itself is dropped with the cache's upkeep_timers_ (cache Drop, on the thread of the last strong
//     drop, i.e. (c)), never while it runs (EvTimer Drop waits for a running turn, timer_ev.rs:405-417).
```

Proof obligation for the reviewer: (c) "nothing re-arms after the final try_shutdown". Traced on the base:
- The only `start_repeating` is `start_timer` (ip_cache.rs:189). Its only call is the ctor (532).
- The other timer calls are `stop` (198, 582) and `set_interval` (792, 862, 904). `set_interval` restarts only a
  running timer (`applyChanges`, timer_ev.rs:303-325), and a timer stopped by try_shutdown has `is_running_ == false`.

So no path re-arms, and the reviewer re-checks this trace. If a path is found, row 5 becomes a finding: the fix would
then be to drop `ip_cache_` on the session thread at the end of closeImplPart2. That changes upstream's member
destruction order, so it is an OWNER call (Q6).

### 3.2 Same-thread non-Send tests: `local_callback` (one new `unsafe impl Send`, test file only)

The 1:1 upstream timer tests capture `Rc<Cell<..>>` and run the loop on the thread that sets the callback. Turning
their captures into `Arc<Atomic..>` would change their assertion lines (D-697, D-10704 Q3: no assertion line
changed). Instead the set_callback line changes from `Box::new(cb)` to
`crate::tests::bug95_regress::local_callback(cb)`. This is the `send_wrapper` crate's SendWrapper pattern, with a
leak instead of a panic on a foreign drop:

```rust
pub(crate) struct LocalCallback { owner: u64, f: Option<Box<dyn FnMut()>> }   // owner: thread mark, as rpc_server R1
// SAFETY: the only non-Send content is `f`, and `f` is used in exactly two places, both checked against `owner`, the
// mark of the thread that built the wrapper (a per-thread counter value, never reused, read with `try_with`):
// call() asserts the current mark equals `owner` before it touches `f` (a mismatch panics with `f` untouched);
// Drop drops `f` only when the marks are equal, otherwise it forgets it (moving the Box pointer reads no pointee).
// Moving the wrapper to another thread therefore moves a u64 and a pointer, and every access to what `f` captures
// happens on the thread that created it.
unsafe impl Send for LocalCallback {}
pub(crate) fn local_callback(f: impl FnMut() + 'static) -> Box<dyn FnMut() + Send> { .. Box::new(move || lc.call()) }
```

It is used only in tests (it lives in the new test file), so production never depends on a run-time thread check.

### 3.3 Rejected alternatives

- **A. A loop-thread token / `!Send` handle checked with `debug_assert`.** Unsound in release builds, where the check
  is gone and the data race remains in safe code.
- **B. Keep `Timer::set_callback` non-Send, make `EvTimerHandle` wrap every closure in an always-on affinity check
  (owner = setting thread), and add `set_callback_send`/`create_send` for cross-thread users.** Sound, but it has three
  costs:
  - The 1:1 name keeps the weak contract, and a misuse surfaces only as a run-time panic or a timer that never fires,
    not a compile error.
  - Every production fire pays a check.
  - It breaks the existing cross-thread tests that pass Send captures through the 1:1 name: rw31f_ev_loop_unit.rs
    1274/1321/1349/1375, rw31f_thread_cases.rs 235/307/378, timer_test.rs 974/1001/1091, bug83_regress.rs 202,
    port02c_timer_regress.rs 442. About as many locked lines as form S.
- **C. A creation-thread check in `EvTimer::start` (PLAN candidate).** It cannot tell a Send closure from a non-Send
  one (the Box erases it), so it either refuses legitimate cross-thread timers (rows 5, 6, 8, 15: created on the
  caller thread) or lets the non-Send ones through.
- **D. Move every creation onto the loop thread (`run_in_session_thread`).** It changes upstream's construction order
  (tr_session's ctor members, the announcer and peer_mgr ctors run on the caller thread upstream), still needs a Send
  closure to hop the thread, and does not cover the daemon or watchdir users.
- **E. Turn the ip_cache `Rc` into an `Arc`.** `std::sync::Weak<tr_ip_cache>` is Send only if `tr_ip_cache: Send +
  Sync`, and its `mediator_: Box<dyn tr_ip_cache__Mediator>` is neither, so it would still need an assertion.

## 4. Edit list (base 15212a09)

Production (non-locked):
- timer.rs 95, 113-116, 152, 157-161 (+ DEV tags), and a doc comment with the compile_fail doctest (sec. 5, R95d) on
  `Timer::set_callback`.
- timer_ev.rs 223, 397, 447; `Bridge::arm` 529-541 and its call at 212 (sec. 3 item 4).
- daemon.rs 935-939; watchdir_generic.rs 61, 66-69; watchdir_base.rs 78-84; port_forwarding.rs 294-300 and 646-650;
  ip_cache.rs 521-526; session.rs 6383-6385, 8099-8104; announcer.rs 631-635; handshake.rs 225-229; tr_lpd.rs
  562-569; tr_dht.rs 546-554; rpc_server.rs 571-576 (note), 2135-2141; peer_mgr.rs 3663-3677; peer_msgs.rs 2664-2676;
  peer_io.rs 962-985; tr_utp.rs 402-405.
- tools/difftest/src/lib_dht.rs 81-87.
- DEVIATIONS.md: new row timer.002. ev_loop.rs comment lines (Q5).

Locked test lines (track B; OWNER D-647 grant needed, Q1). These are the expected compile errors, to be confirmed by
the coder's first build. Only call or signature lines change; no assertion line changes:
- timer_test.rs `Box::new(callback)` -> `local_callback(callback)`: 185, 220, 255, 305, 358, 413, 473, 547, 597, 650,
  710, 727, 753, 856, 891, 1026 (16). Unchanged (already Send): 692, 974, 1001, 1046, 1049, 1091, 1096.
- bug83_regress.rs 58, 96, 134, 143 (4). Unchanged: 202.
- port02c_timer_regress.rs 99 (helper body -> `local_callback(cb)`). Line 442's caller is the only cross-thread one
  (set on the deleter thread, run on the test thread), so it gets a new 3-line helper `new_timer_send(maker, cb: impl
  FnMut() + Send + 'static)` after 101 and its call line 442 (1 + 3 new lines).
- announcer_udp_test.rs 800 (`AnnouncerUdpTest__SharedAnnouncer` is `Rc<RefCell<..>>`, line 771) (1).
- Mock signatures: ip_cache_test.rs 124; dht_test.rs 631 (inherent, forwards to `dyn Timer`), 704, 1549;
  handshake_test.rs 1291 (5).
- Expected unchanged (Send captures, or production closures): rw31f_thread_cases.rs, rw31f_loop_cases.rs,
  rw31f_ev_loop_unit.rs, lpd_test.rs, rw19c_regress.rs, watchdir_test.rs, rw31f_golden.rs.
- Total about 27 changed lines and 3 new lines in 7 locked files.
- tests/mod.rs: one appended line `pub mod bug95_regress;`.

## 5. Regression tests (new file `src/tests/bug95_regress.rs`; tests written first)

What CI runs: ci-inner.sh step [d] `cargo test --workspace`, which includes lib doctests (libtransmission/Cargo.toml
has no `doctest = false`). asan.sh runs `--lib -- <module>::` groups and doctests separately (asan.sh:138, 158-161).

- **R95a (compile pin, fails to build on the base).** In bug95_regress.rs:
  `let _: fn(&mut dyn Timer, Box<dyn FnMut() + Send>) = <dyn Timer as Timer>::set_callback;` plus the same for
  `<dyn TimerMaker>::create__2` and `EvTimer::set_callback`. On the base, the fn item's argument type is
  `Box<dyn FnMut()>` and the coercion fails (E0308). After the fix it compiles. The base log of the failed build is
  the evidence; no run is needed.
- **R95d (negative doctest, fails on the base).** A ```` ```compile_fail,E0277 ```` doctest on `Timer::set_callback` in
  timer.rs: `fn f(t: &mut dyn libtransmission::timer::Timer) { let rc = std::rc::Rc::new(0); t.set_callback(Box::new(move || { let _ = &rc; })); }`.
  On the base it compiles, so the compile_fail test fails. After the fix it gets E0277. Risk: rustdoc may check the
  error code only on nightly. R95a covers the exact reason in any case.
- **R95b (run time, ASan, the ip_cache shape).** A thread L runs `event_base_loop` on a native base with
  `EVLOOP_NO_EXIT_ON_EMPTY` (unsafe +1: the callbacks registered are all Send). Thread M runs 200 rounds:
  1. Build `Rc::new_cyclic(Obj { timer: Mutex<Option<Box<dyn Timer>>> })`; the timer's callback captures
     `AssertSend(rc::Weak<Obj>)` (+1) and bumps an `Arc<AtomicUsize>`.
  2. Start it repeating at 1 ms and wait for 3 or more fires.
  3. Stop it on L through `once_now` with a `SendPtr<Obj>` deref (+1), and wait for the acknowledgement.
  4. Drop the Rc on M.
  Asserts: fires counted, none after the stop acknowledgement, and the closure's DropGuard ran once, on M. ASan/LSan
  clean. It passes on the base with the same closure (the base needs no AssertSend). It pins the protocol that sec. 3.1
  relies on and goes into the ASan group `bug95_regress`.
- **R95c (run time, ASan, the real `tr_ip_cache`).** A test mediator in the new file implements only
  `timer_maker()`, returning an `EvTimerMaker` on L's base. `tr_ip_cache::create` runs on M, `try_shutdown()` runs on
  L through `once_now` (SendPtr deref, +1), and the Rc drops on M. Asserts: `try_shutdown` is true, and the drop
  returns.
- `local_callback` (sec. 3.2) lives here: +1 (`unsafe impl Send`). Tests for it: a call on the owner thread runs, and
  a drop on another thread leaks without touching the capture (an Rc whose strong count stays at 2).
- Unit tests to run after the fix: timer_test, bug83_regress, port02c_timer_regress, rw31f_* timer cases, ip_cache,
  dht, handshake, announcer_udp, rpc_server/rw31d, session_thread; ASan groups timer_test, bug95_regress, ip_cache.

## 6. Unsafe delta (booked)

- Production +2 (ip_cache.rs 1 -> 2, peer_io.rs 40 -> 41). peer_msgs.rs is +0 if the AssertSend folds into the
  existing block at 2665 (one SAFETY note covering clone and wrap), else +1, which makes production +3. Every other row
  is 0. No new `unsafe impl`. timer.rs and timer_ev.rs are unchanged (6).
- Tests: bug95_regress.rs +5 (range +4..+6). Locked test files 0.

## 7. Risks

- **R1.** Sec. 3.1 depends on the close order (traced: no re-arm path). If the reviewer finds a re-arm after the final `try_shutdown`, row 5
  becomes a finding (Q6).
- **R2.** Locked-test churn of about 30 lines in 7 files needs the grant. If it is refused, form S cannot land; the
  fallback is form B (also about 13 locked lines).
- **R3.** `compile_fail` error-code pinning may not be enforced on stable rustdoc. R95a is the primary pin.
- **R4.** SendPtr conversions make the closures Send by assertion, not by type. Their soundness rests on the deref
  sites' SAFETY text (loop thread = the object's thread). That is the existing UNS-05 model; every changed SAFETY
  line must name the thread.

**Finding F-1 (outside BUG-95; reported, not numbered or fixed).** `EvTimer`'s own fields are written by the owner's
thread and by the loop thread with no happens-before between them:
- `start()` writes `is_running_` (timer_ev.rs:216) after `bridge.arm` has unlocked.
- `handleTimer` writes `is_running_`, `callback_` and `running_alive_` (341, 351-362) on the loop thread.
- `EvTimerHandle::with` (435-438) forms `&mut EvTimer` on the owner thread while the loop thread may hold the raw
  pointer.

Rows 5, 6, 8 and 15 start their timers on the caller thread while the session loop runs. The intervals are 1 s or
more, so this is practically unreachable, but it is formally a data race. Send does not fix it. Candidate fix: write
`is_running_` before `arm` (it reorders a 1:1 line), or keep the EvTimer state under the loop lock.

## 8. Open questions for the OWNER

- **Q1.** Grant (D-647) for the locked test lines in sec. 4 (timer_test.rs 16, bug83_regress.rs 4,
  port02c_timer_regress.rs 1 + 3 new, announcer_udp_test.rs 1, ip_cache_test.rs 1, dht_test.rs 3, handshake_test.rs
  1) and the tests/mod.rs line?
- **Q2.** F-1 (EvTimer state race): in BUG-95's scope, or a new BUG unit?
- **Q3.** The `Bridge::arm` narrowing (sec. 3 item 4) in this unit, as the PLAN entry says? Recommended: yes, 0 unsafe.
- **Q4.** Accept DEV row timer.002 and the `local_callback` adapter (test-only, 1 `unsafe impl Send` with the proof in
  sec. 3.2, opus review)?
- **Q5.** Reword the loop-thread contract text in ev_loop.rs (comment only) to cover only the evcompat raw C
  callbacks?
- **Q6.** If the sec. 3.1 review finds a re-arm path: drop `ip_cache_` on the session thread at the end of
  closeImplPart2 (a deviation in member destruction order), or close the path?
