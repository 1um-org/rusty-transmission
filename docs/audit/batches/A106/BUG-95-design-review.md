# BUG-95 design r1 review (106-RD95, opus, read only, no build)

Reviewed: docs/audit/batches/A106/BUG-95-design.md (A106-D95 e9750b2a) against the code at 15212a09. Every claim
below was re-derived from the code. Line numbers are of 15212a09, `crates/libtransmission/src/` unless named.

**Verdict: ACCEPT WITH CHANGES.** Form S (a `Send` bound on `Timer::set_callback`, `TimerMaker::create__2`,
`EvTimer::set_callback`, `EvTimerHandle::set_callback` and `callback_`) is the right primary fix. Sec. 3.1, R95a, Q5 and
the claim that `Send` alone makes the safe timer API sound need changing first (M1-M4).

## 1. Threading facts (checked)

- The loop contract is at ev_loop.rs 566-568 (`run_loop`), 1249-1252 (`EvLoop::run`) and 1438-1440
  (`event_base_loop`). Every other safe registration already takes `Send`: `arm_timer`'s maker (1068), `watch_fd`
  (1091), `add_io_watch` (1111), `once_now` (1264, 1284) and `ActiveEvent::new` (1300). The timer closure is the only gap,
  because `Bridge::arm` (timer_ev.rs 532-540) wraps only an address.
- session.rs 8086-8104 runs on the `new_with_rpc_func` caller thread, after `session_thread::create()` (8002) has
  started the loop. The ip_cache ctor (ip_cache.rs 530-532), the announcer ctor (announcer.rs 632-638) and peer_mgr
  (3663-3677) set and start their timers there, and the timers fire on the session thread. So `Send` is the right bound,
  confirmed.
- Drop threads: closeImplPart1 drops utp/verifier/save/queue/now/rpc_server/dht/lpd/port_forwarding on the session
  thread (session.rs 6335-6344). Part2 drops announcer and peer_mgr there too (6438-6446). The only timer owners
  dropped on the `tr_sessionClose` caller thread are `web_` and `ip_cache_`: the fields drop after `closed_future.wait()`
  (6503), in field order, with `web_` before `ip_cache_` (struct at 3313). This confirms the design's "only ip_cache".
- `Sync` is not needed: `handleTimer` takes the closure out (351), and the owner's Drop waits for a running turn. No
  `&closure` is shared. `'static` is already implied by `Box<dyn FnMut()>`. **`Send` is necessary, but it is not
  sufficient for a sound API: see F-1 (sec. 7).**

## 2. Callers (21 sites, checked with `git grep` on 15212a09)

The table is complete. `set_callback`/`create__2` production sites: daemon 936; announcer 632; handshake 225; ip_cache
530; peer_io 985; peer_mgr 3663/3667/3674; peer_msgs 2669; port_forwarding 296 (+ MockTimer 648); rpc_conn 299;
rpc_server 2141; session 6383/8100/8102/8104; tr_dht 550-554 (through `tick` 546); tr_lpd 562/566; tr_utp 402;
watchdir_base 81; watchdir_generic 66; webseed 403; timer.rs 113/152/157; difftest lib_dht 85. No other
`impl Timer`/`impl TimerMaker` exists outside tests.

Per row:
- Rows 1-4, 6-10, 12, 15 and 18 (SendPtr/SessionPtr): sound. Each pointee is touched only by its loop thread, through
  the existing deref blocks.
- Rows 6, 8 and 15 need more precise SAFETY text, and this is required (S1). The pointee is built on the caller
  thread. Its writes before `start` happen-before the first fire, through the loop `state` lock that `arm_timer` takes.
- The caller thread does touch the pointee after arming. `new_with_rpc_func` reads `*this_ptr` (8131-8139) and does
  `Box::from_raw` (8143) after the three timers are started. The only thing that keeps those accesses from racing a fire
  is that the interval is at least 1 s, which is timing and not proof. This is the F-1 class. The SAFETY line must say
  "writes before arm happen-before the first fire; the construction window after arm is open race F-1", not "session
  thread only".
- Row 13 (`Arc<SessionWeak>`): sound. The retry timer lives in `Inner.ev`, and `rpc_server_ = None` runs in Part1 on
  the session thread (6340), so holder (1) is right.
- Row 16 (peer_msgs) and row 17 (peer_io), `AssertSend` of `WeakPtr`: sound. The counts are atomic (`guard` is
  `Weak<dyn Any+Send+Sync>`), every pointee access goes through `lock()` on the loop thread, and the precedent is
  peer_io.rs 1155-1159.
- Rows 11 and 14: `Send` as they are, confirmed.
- Row 19 (`set_callback__2`): OK. A safe `fn(*mut c_void)` that derefs its argument was already the fn author's
  obligation.
- `SendPtr<T>` needs `T: Sized`, and every row's pointee is sized.
- Row 1: the cast `*const DaemonRt as *mut` is fine. The deref stays `&*`.

## 3. ip_cache (row 5): "sound only by close order" is NOT proven; a path breaks (c)

- **Re-arm: none, confirmed.** `start_repeating` is called only from `start_timer` (ip_cache.rs 189), and that is
  called only from the ctor (532). `set_interval` (792, 862, 904) goes through `applyChanges` (timer_ev.rs 303-325),
  which restarts only if `is_running_` is set. `try_shutdown` runs on the session thread, the loop thread, so no fire is
  concurrent with its `stop`.
- **The deadline exit breaks (c).** closeImplPart2 (session.rs 6423-6430) sets the promise once
  `now >= deadline`, even when `web_` is not idle and `try_shutdown()` is false (an IP query is in flight,
  `is_updating_ == YES`). Then:
  - The closer drops `web_` first (field order). `tr_web::drop` calls `startShutdown(0)`, and the worker ends the
    running tasks as `TimedOut` (web.rs 616-619).
  - `complete` → `WebMediator::run` (session.rs 4062-4071) queues the ip_cache done closure to the **still-running**
    session thread.
  - The closer then drops `ip_cache_` (the Rc strong count goes to 0, and the cache is dropped together with the timer
    closures' `Weak`s).
  - Meanwhile the session thread runs `weak.take()` and `w.upgrade()` (ip_cache.rs 720) on the same non-atomic counts.
    The result is a count race and a possible use-after-free if `upgrade` wins.
  - This is pre-existing and port-induced: upstream's `shared_ptr`/`weak_ptr` counts are atomic. Call it **F-2**, a new
    finding; the COORD numbers it.
- Wrapping the closure in `AssertSend` does not add this race. But SAFETY clause (c) as written ("after
  `try_shutdown()` returned true") is false on this path, and a SAFETY line must state what actually holds (rule 11).
- **Q6 answer: yes, drop `ip_cache_` on the session thread at the end of closeImplPart2.** Use
  `let c = (*this).ip_cache_.take(); drop(c);`, just before `set_value`, under a DEV row. This closes F-2: a late done
  closure then finds its `Weak` dead, on the session thread. It also makes every count change after creation a
  session-thread change, so the AssertSend proof becomes clauses (a) + (b) + "dropped on the session thread". Keep
  `ip_cache_` as an `Option` so the closer-thread field drop is a no-op.
- The OWNER may prefer to number F-2 as its own unit. In that case BUG-95 must not land row 5's SAFETY text with clause
  (c) as written. It must cite F-2 as an open gap, or wait for it.

## 4. local_callback (Q4)

- The written proof is correct:
  - `owner` is checked before every access to `f`;
  - a drop on a foreign thread forgets `f`;
  - moving the wrapper moves only an address;
  - no `Sync` is claimed;
  - `try_with` failing during TLS teardown counts as a mismatch, so `f` is leaked.
- **A form without `unsafe impl` exists (should-fix S2).** It is a `thread_local!` slab of non-Send closures keyed by a
  global `AtomicU64` id:
  - `local_callback(f)` inserts `f` and returns a `Box<dyn FnMut() + Send>` that captures only the id and a drop guard
    (both a `u64`).
  - The call looks the id up in the current thread's slab. On another thread the id is absent, and the call panics.
  - On the owner thread, the guard's Drop removes the entry. On a foreign thread it finds nothing, and the entry is
    freed by the owner thread's TLS destructor, on that thread.
  - To keep re-entrancy correct, take `f` out of the slab for the call and put it back unless it was removed.
  - This costs 0 unsafe, so the test delta goes from +5 to +4.

## 5. Tests

- **R95a (M2).** `let _: fn(&mut dyn Timer, Box<dyn FnMut()+Send>) = <dyn Timer as Timer>::set_callback;` most likely
  fails *after* the fix as well. `<dyn Timer as Timer>` is `dyn Timer + 'static`, while the fn-pointer type is
  `for<'a> fn(&'a mut (dyn Timer + 'a), ..)`, and `&mut` is invariant. `create__2` has the same problem through `&self`.
  Either:
  - write the types as `&mut (dyn Timer + 'static)` / `&(dyn TimerMaker + 'static)`; or
  - (preferred) pin with a dummy `impl Timer for Pin95 { fn set_callback(&mut self, _: Box<dyn FnMut() + Send>) {} .. }`
    and an `impl TimerMaker for PinMaker` that overrides `create__2(&self, _: Box<dyn FnMut() + Send>)`.
  The impl-signature pin gives E0053 on the base and compiles after the fix. The `EvTimer::set_callback` fn-pointer
  pin is fine as written.
- **R95d.** Doctests do run:
  - ci-inner.sh 24-25 runs `cargo test --workspace`, and the lib has no `doctest = false`;
  - asan.sh 138 runs `cargo +nightly test --doc`, and on nightly the `E0277` code *is* checked; stable checks only
    that compilation fails.
  - `pub mod timer` (lib.rs 367) is reachable from a doctest.
  - S3: add a positive twin doctest (the same body with `Arc`, which must compile). Otherwise a path or typo error makes
    the negative test pass vacuously on stable.
- **R95b/R95c.** These pass on the base, so they are not fail-before tests, and they should be labelled as protocol
  pins. ASan does not detect data races, only use-after-free and leaks. They exercise only the sequential, ordered close,
  so they cannot catch F-2 or F-1. S4: if the Q6 fix is taken, add R95e:
  - a test mediator records the thread that drops `tr_ip_cache`;
  - the test asserts that the thread is the session (loop) thread on a deadline-exit close with a fetch held open.

## 6. Bridge::arm (Q3)

**Q3: yes, in this unit.** Change it to `arm(&self, timer: &EvTimer, delay, repeat)`, reading `timer.self_` and
`timer.id_`.
- start (timer_ev.rs 212) holds `&self.bridge_` and `&*self` at the same time, and both are shared borrows, so it
  compiles.
- `self_ == root` holds because `EvTimerHandle::with` reborrows `*root`.
- The D-685 note can then go, with 0 unsafe change.

## 7. F-1 (EvTimer field race): real; it is a soundness gap in the safe API, not only "formal"

- The race pairs (owner thread / loop thread):
  - `start` reads `is_running_` (188) and writes it after `arm` unlocked (216);
  - `stop` reads 165 before `disarm`;
  - `set_callback` writes `callback_` (225);
  - `set_interval`/`set_repeating` write `interval_`/`is_repeating_`;
  - all of these against `handleTimer` 341, 343, 351, 355 and 358-361 on the loop thread;
  - in addition, `EvTimerHandle::with` (435-438) forms `&mut EvTimer` while the loop derefs the raw root.
- In production the window is only the construction window of rows 5, 6, 8 and 15 (interval ≥ 1 s, so it needs a
  descheduling of 1 s or more between `arm` and 216). Severity: low reachability, but UB.
- After BUG-95, any thread may legally hold a timer of a base that another thread runs. A safe caller that calls
  `set_callback`/`start`/`stop` on it while it fires races these fields.
- **Q2: a separate BUG unit.** The fix is to keep EvTimer state under the loop's lock, or to write `is_running_`
  before `arm` and read it under the lock. The design's Q5 rewording must wait for it (M3).

## 8. Unsafe delta and D-695

- Production: +2 (ip_cache.rs +1, peer_io.rs +1), or +3 if peer_msgs does not fold. The Q6 fix adds 0.
- Tests: +5, or +4 with S2.
- timer.rs/timer_ev.rs: 0. I agree.
- D-695: every changed line is a Rust line under an unchanged `//|` line, or a Rust-only line with a DEV tag. The new
  `SendPtr::new` lines take the `[deviation: timer.002]` tag. The Q6 drop line needs its own session DEV row (upstream
  destroys `ip_cache_` in `~tr_session`). `//|` lines are never edited.

## Must-fix

- **M1.** Sec. 3.1: rewrite clause (c). Either adopt Q6 (drop `ip_cache_` on the session thread at the end of
  closeImplPart2, with a DEV row and R95e) or block row 5 on F-2. The current text is false on the deadline exit
  (session.rs 6423-6430 → 6503; web.rs 616-619; session.rs 4062-4071; ip_cache.rs 715-720).
- **M2.** R95a: use the `'static` object types, or the impl-signature pin (sec. 5). As written it probably does not
  compile even after the fix.
- **M3.** Q5: do not reword ev_loop.rs 566-568/1249-1252/1438-1440 down to "raw C callbacks only" while F-1 is open.
  The run contract must keep "no timer of this base is started, stopped, or given a new callback or interval from
  another thread while it may fire", or the rewording waits for the F-1 unit.
- **M4.** Sec. 1's "`Send` is the right bound" stays, but it must add "necessary, not sufficient: F-1". Report F-1 and
  F-2 to the COORD as findings.

## Should-fix

- **S1.** SAFETY text for rows 6, 8 and 15 (sec. 2).
- **S2.** Use the TLS-slab `local_callback`, with 0 unsafe.
- **S3.** A positive twin for R95d.
- **S4.** Label R95b/R95c as protocol pins, and add R95e.
- **S5.** Locked-line list: dht_test.rs also has `Bug96Timer::set_callback` at 1550 (listed as 1549). ip_cache_test.rs
  80 and dht_test.rs 634 are inherent methods that receive the coerced Box and need no change. The coder's first build
  confirms all of this.

## Answers

- **Q3:** yes (sec. 6).
- **Q4:** accept timer.002. Accept `local_callback` (the proof is correct), but prefer S2, which needs no
  `unsafe impl`.
- **Q5:** not yet (M3).
- **Q6:** yes. No re-arm path exists, but the deadline exit breaks the order argument (F-2), so drop `ip_cache_` on the
  session thread at the end of closeImplPart2.
