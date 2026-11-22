# A106-M5: RS-05 rests (1), (3), (4) at 15212a09 (map only, nothing built)

Sources read: PLAN-units-rustify-dc.md RS-05 entry, B101/RS-05-map.md, D-10700..D-10702, D-695, D-697. Line numbers are those of 15212a09 (port + RW-31f). Result: one small DO (1a), everything else a recorded SKIP.

## Item (1) non-Option subsystems: session ctor `new_with_rpc_func` (session.rs 7996-8160; `Self` literal 8019-8073; second phase 8077-8105)

Facts on the base:
- The ctor is two-phase (comment 7985-7993): placeholders in the literal, then every `this`-dependent member set through `this_ptr` in upstream order. The `//|` lines of the ctor are the C++ initialiser list (7966-7982) and the member declarations (3165-3277); the second-phase statements carry no `//|` of their own (they are `[deviation: session.457]`), the three `start_repeating` lines (8110-8115) do.
- Fields are declared in reverse of C++ order so Rust's drop order equals C++ destruction order (decl comment 3313). Any non-Option field must keep its place in that order.
- `closeImplPart1` (6329-6345) assigns `None` to verifier_, save/queue/now timers, rpc_server_, dht_, lpd_, port_forwarding_, bound sockets; `closeImplPart2` (6429-6449) sets announcer_, announcer_udp_, udp_core_ to `None` and `take()`s save_timer_; `closeImplPart1` 6378 sets `cache = None`. These are the C++ `.reset()` lines (`//|` 6272-6280, 6402-6411): the effect and order of the drops is the behaviour. A non-Option field cannot be dropped early, so these cannot lose their Option.

| Field (decl line) | Cleared where | Needs `this` to build | Verdict |
|---|---|---|---|
| verifier_ (3315) | 6336 | no (`tr_verify_worker::new()`, literal 8072) | stays Option: close line 6336 is a `//| verifier_.reset()` |
| save_timer_/queue_timer_/now_timer_ (3316-3318) | 6337-6339; save_timer_ reassigned 6383 and `take()` 6434 | yes | stays Option (reset + recycle, assert 6381 `is_none`) |
| rpc_server_ (3319) | 6340 | yes | stays Option; also `if let` guards at 7296, 7310 mirror upstream `session.cc` guard |
| dht_, lpd_ (3320, 3324) | 6341-6342, 5300, 5311 | yes | stays Option (set/cleared by settings changes) |
| announcer_ (3321), announcer_udp_ (3322), udp_core_ (3338) | 6441-6449 | yes | stays Option; announcer.rs 3417 and 3561 test `announcer_.is_some()` as the "closed" state, so removing the Option changes behaviour. torrent.rs 4295, 4520, 4580, 5173, 7257 `unwrap()` users stay |
| cache (3326) | 6378; `if let`/`let else` at 7723-7801 | no (`Cache::new`) | stays Option (close reset, and the guards are behaviour after close) |
| web_ (3327) | never | yes: `tr_web::create(&mut web_mediator_)` (8088) takes the address of a session field | cannot move into the literal (no placeholder); see (1b) |
| port_forwarding_ (3334) | 6344 | yes | stays Option |
| ip_cache_ (3330) | never | yes (mediator takes `this`) | same as web_ |
| session_thread_ (3370) | `take()` and restore in session_thread.rs 1161/1165 (in-file test) | no | stays Option (a product-file test takes it) |
| timer_maker_ (3369) | never | no (literal 8023 `Some(Box::new(timer_maker))`) | **DO (1a)** |

### (1a) DO: `timer_maker_` non-Option (the only field that is built before `this`, never cleared, never taken)
Edit list (all session.rs, no other file; `grep timer_maker_` over crates finds only these, the other hits are other structs: peer_mgr.rs:1525, tests ip_cache_test/dht_test/watchdir_test):
1. :3369 `pub timer_maker_: Option<Box<dyn TimerMaker>>,` -> `pub timer_maker_: Box<dyn TimerMaker>,`
2. :8023 `timer_maker_: Some(Box::new(timer_maker)),` -> `timer_maker_: Box::new(timer_maker),`
3. :1545 (under `//|         return *timer_maker_;` at 1544, which stays) `self.timer_maker_.as_deref().unwrap()` -> `&*self.timer_maker_`
Form: no `//|` line moves; construction order and destruction order unchanged (declaration position unchanged). Unsafe delta 0 (none involved). Behaviour: removes one `unwrap` that can never fail. Tests: the whole session tests, GRPC (every timer is created through timerMaker()), `cargo check --workspace --all-targets`. No new test needed (pure type change). Value: small; do it only if the cell wants the unwrap gone; it is safe.

### (1b) SKIP: everything else (web_, ip_cache_, the rest of the table)
Precise reasons:
- The fields that never get cleared (web_, ip_cache_) need the session address, so a non-Option field needs the literal replaced by field-by-field initialisation of an uninitialised Box (`Box::new_uninit` + `ptr::write` per member in C++ order, plus a guard to drop the already-written members on a panic). That is the only route to the C++ initialiser-order form, but it adds at least 2 `unsafe` blocks (write loop, `assume_init`) and one drop guard, and rewrites the literal 8019-8073 and the whole second phase (8077-8105): every line the D-686 count and the ctor `//|` block rely on. It adds unsafe (net about +3) instead of removing it, against the unit's measured goal (D-685: moved or added unsafe does not count).
- For the six fields the B101 map listed (verifier_, rpc_server_, announcer_, cache, web_, port_forwarding_): five are reset in close by a `//| x.reset()` line; the Rust `= None` is that line. `Option::take()` is already how the deferred-drop case is written (6434). So the Option is the Rust form of a unique_ptr that can be reset; replacing it with `ManuallyDrop` or a closed-state enum moves the `//|` `.reset()` lines.
- Users in torrent.rs and announcer.rs: the `announcer_.unwrap()` calls (torrent.rs 4295, 4520, 4580, 5173, 7257) mirror `announcer_->...` in C++, which also dereferences unconditionally; they change only if announcer_ becomes non-Option, which is excluded above. announcer.rs 3417/3561 use `is_some()` as a state test; removing it changes behaviour.
- Line 8494 of 520bd0f3 (`verifier_: Some(tr_verify_worker::new())`) is now :8072; track C no longer holds it after RW-31f, but the verdict for verifier_ is the close line, not the track.

## Item (3) RPC callback pair as a closure: daemon.rs 846 / 663, session.rs 2595, 3354, 7328, 8038

State: `rpc_func_: Mutex<(tr_rpc_func, *mut c_void)>` (session.rs 3354), copied out and unlocked before the call (2595, the callback may re-enter `tr_sessionSetRPCCallback`). Setter 7328; init 8038 and `tr_sessionInitWithRPCCallback` 4503 -> `new_with_rpc_func` 7996. daemon.rs: `fn on_rpc_callback(.., arg: *mut c_void)` 663 reads `arg` as `&StopHandle`; passed at 846 with `stop_arg = &self.stop as *const StopHandle as *mut c_void`.

SKIP. Reasons:
1. Tests that cannot be edited (track B holds, D-697): `tr_sessionSetRPCCallback(session, Option<fn>, *mut c_void)` is called by tests/rw18_regress.rs 1094/1103, bug86_regress.rs 559/580/802/804, rw31d_web_listener.rs 760 (`let cb: tr_rpc_func = Some(g5_close_callback)`). A closure-only API breaks them; a kept C-style wrapper that builds the closure adds an adapter that needs `unsafe impl Send + Sync` for the `*mut c_void` (the new unsafe the item was meant to remove).
2. Thread crossing: rpcNotify runs on the session thread and on RPC/curl threads (the daemon callback comment says "another thread"). The closure must be `Send + Sync` and stored as `Mutex<Option<Arc<dyn Fn(..) + Send + Sync>>>` (clone out, unlock, call: the current re-entry rule). The daemon's capture is `&StopHandle`, a field of the boxed DaemonRt; capturing it needs either a `Send` raw-pointer wrapper (new unsafe, same as the old `arg` cast) or turning `stop` into an `Arc<StopHandle>` (daemon.rs change in several places: field decl, 846, 1164 test call, the two `request_deferred` users). BUG-95 (designed in parallel) works on this same crossing; doing (3) first would collide with it.
3. Form: daemon.rs has no `//|` lines (0 in the file), so D-695 gives no line constraint there, but session.rs rpcNotify (2593-2603) carries `//|     return (*rpc_func_)(this, type, tor, rpc_func_user_data_);` and `if (rpc_func_ != nullptr)`; with a closure the call line has no `rpc_func_user_data_` argument, which removes a word of the original line above its Rust line (breaks the 1:1 pairing, would need a `[deviation]`).
4. Unsafe delta if done anyway: -1 (the `arg as *const StopHandle` deref in on_rpc_callback) +1 (Send wrapper) = 0 at best.
Recommendation: revisit together with BUG-95 once its design says who owns the callback's thread; D-10701 already records closure storage as "needs session-thread-confined setters or a lock upstream does not take".

## Item (4) BoundSocket callback pair: session.rs 182, 200-206, 221-227, 4164-4198, 5033-5035

State: `cb_: fn(tr_socket_t, *mut c_void)` and `cb_data_: *mut c_void` fields (222-223); `new(.., cb, cb_data)` (4168) copies `(cb, cb_data as usize)` into the `FdWatch` closure `Box<dyn FnMut(i32) + Send>` (4192-4193; timer_ev.rs 590 already requires `Send`, hence the `usize`); `onCanRead(fd, cb, cb_data)` 202; sole production caller `emplace_listener` 5035 with `tr_session::onIncomingPeerConnection` and `cb_data = session` (4128, `vsession as *mut tr_session`).

SKIP. Reasons:
1. `//|` lines it would break: 182 `using IncomingCallback = void (*)(tr_socket_t, void*)` (the alias is the type of `cb_`), 183 and 4153-4162 the ctor `BoundSocket(.., IncomingCallback cb, void* cb_data)` with `, cb_{ cb }`, `, cb_data_{ cb_data }`, and 208-218 the two field lines `IncomingCallback cb_;` / `void* cb_data_;` with their `[no-equivalent: field; see struct]` notes, plus `//| self->cb_(fd, self->cb_data_);` (206) whose Rust line already calls with the data. Dropping the two fields or the alias removes the Rust half of 5 `//|` pairs; all of them are original lines with a concrete Rust partner today.
2. Existing test: tests/rw31c_listener.rs 144-150 calls `tr_session__BoundSocket::new(.., cb: fn, cb_data: *mut c_void)` (golden tests for this listener, B94, track B held); a changed signature breaks it, an overload leaves two paths.
3. Thread crossing: the FdWatch closure already crosses to the loop thread as `Send`; a `Box<dyn FnMut(tr_socket_t) + Send>` for the session thread callback needs the session pointer wrapped in `SessionPtr` (session.rs 1569, existing `Send` wrapper, so no new unsafe type) but `onIncomingPeerConnection` stays an `fn(fd, *mut c_void)` for the C line at 4125 (`void* vsession`), so the closure would just wrap `move |fd| onIncomingPeerConnection(fd, sp.get())`: the pair becomes a closure over the same pair, nothing is removed.
4. Unsafe delta: 0 (the unsafe `new` stays; `emplace_listener` SAFETY block 5033 stays).
Nothing to do under D-695 without moving 5 `//|` pairs.

## Summary

| Item | Verdict | Unsafe delta | Home |
|---|---|---|---|
| (1a) timer_maker_ non-Option | DO (3 lines, session.rs 3369, 8023, 1545) | 0 | A106 session unit, own tests as listed |
| (1b) other subsystems | SKIP (close `.reset()` lines are the Option; web_/ip_cache_ need uninit-Box construction, about +3 unsafe) | 0 (would be about +3) | none; recorded here for the plan |
| (3) RPC pair closure | SKIP (rw18/bug86/rw31d tests call the pair API, thread crossing with BUG-95, `//|` rpcNotify line) | 0 at best | with BUG-95 |
| (4) BoundSocket pair | SKIP (5 `//|` pairs, rw31c_listener test, closure would wrap the same pair) | 0 | none |
