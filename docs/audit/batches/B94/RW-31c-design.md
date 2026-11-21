# RW-31c design note: watchdir, session listeners and peer_io on the mio bridge (B94, track B)

Revision r2 (2026-11-21): revised after the opus design review (verdict REVISE; W1 and W2 judged sound). r2 changes: §3.1 readiness mapping and the two source kinds of the bridge; §3.2 close order; §3.3 the holder list and the drop assert; §4, §5 and §7 per the OWNER rulings (D-697 binds, one set of 90 hang loops, timer_ev.rs on the list).

Revision r4 (2026-11-21): W3 only, after the third opus review (REVISE). r4 changes: §3.3.3 `remove_io` must not lock a source's cb mutex; §3.1 pause hook signals entry and §3.3.6 goldens (signal-driven drop, second deterministic case, per-branch counters); UB-peer_io-002 wording (§3.3.2, §3.3.4, §3.3.6); Q4 in §7 gets a home. W1 and W2 unchanged.

Revision r3 (2026-11-21): W3 only, after the second opus review (REVISE on D-19029 cond. 4, cross-thread drop). r3 changes: §3.3 rewritten (the io closures capture a `WeakPtr` and upgrade before any deref, so a cross-thread drop is safe by construction; the r2 "wait not allowed" assert is gone; full holder list with threads; data-race finding UB-peer_io-002), and the matching lines of §3.1, §3.2, §3.4, §3.5, §3.7, §6 and §7. W1 and W2 unchanged.

Base: B89 2c048030 (line numbers below are of that commit). Design only: no production code in this commit.
Inputs: PLAN-units-rewrites.md "### RW-31c" (its "rustix" and "Where" lines are replaced by the OWNER ruling of 2026-11-21: inotify stays on libc, no Cargo or vendor change), RW-31b fixer note (bridge), RW-31-gonogo.md sec. 4, D-19029 (GO with conditions), D-695, D-697, D-647 (track A holds the rest of session.rs and peer_io.rs).
Three stages; each can land without the next: W1 watchdir, W2 session BoundSocket, W3 peer_io readiness.

## 0. What the bridge gives today (timer_ev.rs:476-865) and what RW-31c needs from it

- `FdWatch::new(base, fd, Box<dyn FnMut(i32) + Send>)` registers fd READABLE on the per-base `mio::Poll`. mio registers with EPOLLET; after each callback `dispatch_ready` re-registers the fd (timer_ev.rs:799-802), so a socket that is still readable is reported again. That is the level-triggered EV_READ|EV_PERSIST behaviour.
- Callbacks run on the loop thread with no bridge lock held. `running = (Source(token), thread)` is set in the same critical section that takes the source (:790-795).
- `remove_source` (FdWatch::drop) removes the entry and deregisters under `state`. It deletes the poll event with `event_del_noblock` and then waits on the `idle` Condvar, with the lock released, only when another thread is running that callback (:749-760). From the callback's own thread it never waits, just as libevent's event_del does not wait for its own callback.
- `mio::Registry` is `Sync`: register, reregister and deregister are plain epoll_ctl calls, safe from any thread. `poll()` runs only on the loop thread, under `self.poll`.
- W1 and W2 need nothing new: both are persistent READ watches, exactly what FdWatch is.
- W3 needs one-shot READ and WRITE on one fd. epoll refuses a second registration of the same fd (EEXIST), and FdWatch is READABLE only. So W3 adds an io-source kind to the bridge (sec. 3.1). That code lives in timer_ev.rs:476-865, which the OWNER ruling puts on B94-W's list for W3 (r2; was Q1).

## 1. Stage W1: watchdir_inotify.rs (bufferevent becomes an FdWatch)

### 1.1 Design
Upstream (watchdir-inotify.cc) wraps the inotify fd in a bufferevent with no options:
- `bufferevent_socket_new(evbase, infd_, 0)`: no BEV_OPT_CLOSE_ON_FREE, no THREADSAFE, and the fd stays blocking.
- The low read watermark is `sizeof(inotify_event)`, and the callback is `onInotifyEvent`.
- The libevent behaviour to keep (third-party/libevent):
  - bufferevent_readcb reads once per readiness, at most `max_single_read` = 16384 bytes (bufferevent_ratelim.c:182) (bufferevent_sock.c:149-225).
  - It calls the user read callback only when the input buffer holds at least wm_read.low bytes (bufferevent-internal.h:409-411).
  - On EOF or on an error that is not EAGAIN, it calls `bufferevent_disable(EV_READ)`. The eventcb is NULL here, so reading simply stops.

Rust after W1, in the same file:
- Fields: `event_: *mut bufferevent` becomes two fields:
  - `watch_: Option<FdWatch>`
  - `input_: Vec<u8>`, the evbuffer equivalent: bytes read but not yet consumed.
- `init`:
  - `inotify_init` and `inotify_add_watch` stay on libc, unchanged (1:1).
  - `bufferevent_socket_new`, `setwatermark`, `setcb` and `enable` are replaced by one `FdWatch::new(evbase, infd_, closure)` at the `bufferevent_enable` line.
  - The upstream lines stay as `//|`.
  - A `None` (null base, or mio refused the fd) takes the existing error branch of the `event_ == nullptr` check: the same log line, DEV watchdir_inotify.003, re-anchored.
- Closure:
  - It captures `this_addr = this as usize`. The object lives in the never-moved `Leaked` allocation, the same rule as the current `bufferevent_setcb(.., this)`.
  - Its body is the bufferevent_readcb shape:
    1. Do one `libc::read(infd_, buf, 16384)` into a stack array.
    2. If the result is -1 with EAGAIN or EINTR: return (reschedule).
    3. Other -1, or 0: drop `watch_` (bufferevent_disable(EV_READ)) and return.
    4. Otherwise append the bytes to `input_`.
    5. If `input_.len() >= size_of::<inotify_event>()`, call `onInotifyEvent`, which calls `handleInotifyEvent`.
- `handleInotifyEvent`:
  - Keeps every upstream line and branch.
  - `bufferevent_read(event, &ev, sizeof ev)` becomes `self.read_input(n)`. It drains up to n bytes from the front of `input_` and returns the count; it returns 0 when empty, just as bufferevent_read never returns -1 here.
  - The header is decoded field by field with `from_ne_bytes`, so there is no transmute and no unsafe.
  - The two `nread == (size_t)-1` branches stay as dead-but-1:1 code, as they are upstream for an evbuffer read.
- `Drop`: `watch_ = None` at the `bufferevent_disable`/`bufferevent_free` lines (deregister first). Then `inotify_rm_watch` and `close` stay as now; upstream has the same order.
- The fd stays blocking, as upstream. The read runs only on readiness, the closure is its only reader, and an inotify fd stays readable until it is read, so the read cannot block. Edge vs level: the bridge re-registers after each callback. Events left in the kernel queue past 16384 bytes are therefore reported again on the next round, the same as bufferevent's persistent EV_READ.
- Dispatch order: the watchdir fd is one bridge source among the base's sources, served in epoll order. The daemon base has only this one plus timers.
- A callback that frees the object: not supported upstream either. `processFile` calls the user callback (daemon `onFileAdded`), which never drops the watchdir. No change.

### 1.2 Threads and locks (D-19029 cond. 4)
- Lock-enabled base: the daemon base is lock-enabled (C87, RW-31e). The new tests call `tr_session_thread::tr_evthread_init()` in SetUp, as timer_test.rs:48 does, so their bases are lock-enabled too.
- Who creates and drops the watchdir:
  - daemon.rs:885 creates it and daemon.rs:860 drops it, both on the daemon main thread, which is the thread that dispatches the daemon base. The drop at :860 runs after `run()` returned, so the loop is stopped. The base is dropped after it (:863), so the bridge's `free_events` runs while the base is alive.
  - In watchdir_test the test thread is the loop thread. The box is dropped at the end of the test body, before TearDown frees the base.
- So `remove_source` is always called from the loop thread: it never waits, and no thread holds any lock across it.
- No libevent call remains in the file. The bridge's own libevent calls under `state` are `event_add` and `event_del_noblock`, and neither waits.
- The closure is `Send` (it captures a usize) but only ever runs on the loop thread. The `Leaked` object outlives the watch because Drop removes the watch first.

### 1.3 1:1 form, deviations, tests
- Every upstream line stays `//|` above its replacement. The `#include <event2/bufferevent.h>` line maps to `use crate::timer_ev::FdWatch;`.
- New DEVIATIONS rows (next free number of the prefix is .011):
  - `watchdir_inotify.011`: bufferevent → FdWatch on the base's mio bridge plus an owned input buffer. The rules kept are one read of at most 16384 bytes per readiness, the callback only at ≥ sizeof(inotify_event) buffered (the low watermark), and the watch dropped on EOF or a hard read error (bufferevent_disable).
  - `watchdir_inotify.012`: bufferevent_read → drain from the owned buffer; the header is decoded with from_ne_bytes.
  - `watchdir_inotify.013`: Drop removes the FdWatch where upstream disables and frees the bufferevent.
  - A CORRECTION row for .003: the null check is now a failed registration.
- D-697 applies (OWNER ruling, sec. 4): goldens first on the old code, existing tests pass unmodified, every changed existing test line listed with its reason.
- Existing tests that must pass unmodified:
  - watchdir_test.rs `WatchDirTest` construct, initialScan and watch, each in NATIVE and GENERIC mode (DISABLED_retry stays ignored).
  - timer_test.rs `RW31_fdWatchLevelTriggeredDispatchAndDrop` and `RW31_dropLastFdWatchWhileLoopRunsCallback`.
- New tests in `tests/rw31c_watchdir.rs` (G = golden written first and green on the old bufferevent code, then unmodified after):
  - `rw31c_watchdir_burst_of_files_all_reported` (G): 300 files created back to back (more than 16384 bytes of events) are all reported, each once.
  - `rw31c_watchdir_max_length_name_reported` (G): a 255-byte name.
  - `rw31c_watchdir_dropped_with_queued_events_no_callback` (G): events queued, watchdir dropped, base dispatched: no callback and no crash (ASan).
  - `rw31c_watchdir_partial_header_waits_for_watermark` (new code only): a unit test of the buffer rule, fed 8 bytes then 8 more; the first feed gives no callback.
  - `rw31c_watchdir_on_lock_enabled_base` (G): the watch test on a base created after `tr_evthread_init`.

### 1.4 Unsafe budget (scripts/count-unsafe.sh)
- watchdir_inotify.rs: 15 before, 7 after (−8).
- Removed:
  - The 6 bufferevent calls: :133, :136, :214, :236, :239, :242.
  - The 2 `bufferevent_read` calls: :273, :331.
  - `unsafe extern "C" fn onInotifyEvent` (:250) and its deref (:253). They become one deref inside the closure.
- Kept:
  - :106 new/init/scan.
  - :148 `libc::inotify_rm_watch`.
  - :154 `libc::close`.
  - :172 `libc::inotify_init`.
  - :193 `libc::inotify_add_watch`.
- Added: `libc::read` on infd_ (+1) and the closure deref (+1).
- libc FFI calls of the file after W1: inotify_init, inotify_add_watch, inotify_rm_watch, read, close. Errno comes through the existing safe `errno()`.

### 1.5 Risks and evidence
- Risks:
  - The daemon's watch path (GS u8-watch restarts a daemon through session_close).
  - IN_Q_OVERFLOW or IN_IGNORED (wd -1 or len 0) trips the TR_ASSERTs exactly as upstream does: unchanged, not tested.
  - A busy loop if a hard error is not turned into a dropped watch: covered by the drop rule.
- Evidence:
  - watchdir_test and rw31c_watchdir (before and after logs).
  - timer_test RW31.
  - GS u8-watch ×3.
  - Full `scripts/asan.sh test` rc 0 (D-692).
  - G0 equal to base.
  - Covered by the one set of 90 hang loops on the final gated head (sec. 5).
  - count-unsafe, devcheck and line-check.

### 1.6 Files and lines (2c048030)
- watchdir_inotify.rs:
  - :9, :39-42 (imports)
  - :94-113 (new)
  - :124-158 (Drop)
  - :168-244 (init: :212-242)
  - :246-255 (onInotifyEvent)
  - :259-381 (handleInotifyEvent: :262, :268-273, :329-331)
  - :383-407 (fields)
- New: tests/rw31c_watchdir.rs, plus one line in tests/mod.rs.
- watchdir.rs and watchdir_base.rs: no change expected (`create` keeps its `*mut event_base` argument).

## 2. Stage W2: session.rs BoundSocket (listener event becomes an FdWatch)

### 2.1 Design
Upstream: `ev_{ event_new(evbase, socket_, EV_READ | EV_PERSIST, &BoundSocket::onCanRead, this) }`, `event_add` after the "Listening" log, and `ev_.reset()` before the socket is closed in the destructor.

Rust after W2:
- `ev_: event_unique_ptr` becomes `ev_: Option<FdWatch>`. `socket_`, `cb_` and `cb_data_` stay: session.rs:8513-8519 (test `rebind_same_port_drops_old_listener_first`) reads `socket_`.
- `new`:
  - The `Box::into_raw` / `from_raw` dance (:4538-4580) exists only because libevent holds `this`. The closure does not need `this`: it captures `cb_` (a `fn` pointer, Copy) and `cb_data_ as usize`. So `new` builds the Box directly.
  - The `event_new` `//|` line maps to "no event yet".
  - The `event_add` `//|` line maps to `ev_ = FdWatch::new(evbase, socket_, Box::new(move |fd| BoundSocket::onCanRead(fd, cb, cb_data)))`. It is created only for a valid socket, as upstream adds the event only then.
  - A `None` from FdWatch::new (null base, or the registration failed) logs the existing session.563 message, re-anchored.
- `onCanRead` keeps its upstream name and `//|` lines. It becomes a safe fn `(fd, cb, cb_data)` and calls `cb(fd, cb_data)`: no BoundSocket deref.
- `Drop` is unchanged in shape: `ev_ = None` (deregister) before `tr_net_close_socket`, the same order as upstream (`ev_.reset()` then close).
- Edge vs level: persistent READ, level-emulated by the bridge's re-register. One `tr_netAccept` per callback, as upstream. A pending backlog is reported again on the next round.
- EMFILE on accept: re-reported every round, the same as libevent level-triggered epoll (parity; no new busy loop).
- Callback order: listener fds are bridge sources, so they run in epoll order with the UDP, LPD and (after W3) peer fds. libevent's order among them was its active-queue order. This is already covered by the RW-31b socket-order deviation (timer_ev.rs dispatch note); extend that row's text to the listener.

### 2.2 Threads and locks (D-19029 cond. 4)
- Base: the session base, lock-enabled by `init_evthreads_once` (session_thread.rs).
- Who creates and drops the listener:
  - `emplace_listener` (:5378-5386) runs from `setSettings`, which asserts the session thread (:5315).
  - `drop_listeners` (:5389-5392) also runs from setSettings.
  - `closeImplPart1` (:6675-6676) runs on the session thread.
  - The final `tr_session` drop finds both fields already `None`.
  - Tests: rw18_regress.rs only reads `bound_ipv4_.is_some()`. The session.rs rebind test drives `setSettings` on the session thread.
- Every create and drop therefore runs on the loop thread, so `remove_source` never waits. The session lock (recursive) held by setSettings or closeImplPart1 across the drop therefore cannot deadlock against `onIncomingPeerConnection` → `addIncoming`, the same argument that keeps today's blocking `event_free`/`event_del` of `ev_.clear()` safe.
- After W2 no libevent call remains in BoundSocket, and the bridge does no blocking libevent call under `state`.
- The closure holds `cb_data`, the session pointer. It runs only while the watch exists, and the session outlives its listeners (closeImplPart1 drops them before the session is freed).

### 2.3 1:1 form, deviations, tests
- New DEVIATIONS rows (next free number of the prefix is session.612):
  - `session.612`: the listener event becomes an FdWatch on the session base's mio bridge. The event_new and event_add pair becomes one registration at the event_add point. `onCanRead` gets `(cb, cb_data)` copied into the closure instead of `this`.
  - A CORRECTION row for session.563 (null event → failed registration).
- `new` keeps its `unsafe fn` signature and `# Safety` contract (cb_data is stored raw and dereferenced later by the callback), so the caller at :5385 is unchanged. Making `new` safe would save 2 more sites; it is left out to keep track A's caller lines untouched.
- Existing tests that must pass unmodified:
  - session.rs `rebind_same_port_drops_old_listener_first`.
  - rw18_regress.rs (all 14, especially the `bound_ipv4_` asserts at :163, :254, :359, :380, :599).
  - session_test.rs (20).
  - timer_test RW31.
- New tests in `tests/rw31c_listener.rs` (all G). Each binds a BoundSocket with a test `IncomingCallback` that accepts and counts, on a lock-enabled base whose loop runs on its own thread:
  - `rw31c_listener_accepts_a_burst` (64 connects, 64 callbacks).
  - `rw31c_listener_drop_stops_callbacks_and_closes` (no callback after drop; connect refused).
  - `rw31c_listener_invalid_socket_is_inert` (bind to a port in use: no watch, no callback).
  - `rw31c_listener_rebind_same_port_while_loop_runs` (drop then new on the loop thread through a posted closure).

### 2.4 Unsafe budget
- session.rs: 266 before, 260 after (−6).
- Removed:
  - :205 (deref in onCanRead)
  - :4545 (event_new block)
  - :4562 and :4565 (raw reads and from_raw)
  - :4577 (event_add)
  - :4580 (from_raw)
- Kept: :4536 (`unsafe fn new`) and :5385 (its caller).

### 2.5 Risks and evidence
- Risks:
  - Every incoming peer connection passes here (GS: all scenarios with an incoming peer; GPe ref-to-rs).
  - The rebind order of session.564.
- Evidence:
  - The tests above (before and after logs).
  - GS all (51) and u7-transport-mixed.
  - GPe (difftest-peer, lock target/gpe2.lock).
  - Full asan.sh rc 0.
  - G0.
  - Covered by the one set of 90 hang loops on the final gated head (sec. 5).

### 2.6 Files and lines
- session.rs:
  - :176-230 (onCanRead :199-208, struct :219-225)
  - :3705-3706 (field types unchanged; listed only for the D-647 check)
  - :4519-4600 (new :4532-4582, Drop :4584-4600)
  - :5385 only if `new` changes (it does not in this design)
- New: tests/rw31c_listener.rs, plus one line in tests/mod.rs.

## 3. Stage W3: peer_io.rs read/write readiness on the bridge

### 3.1 Bridge extension (timer_ev.rs:476-865, on the list for W3 by OWNER ruling)
Two source kinds after W3 (r2):
- `Fd` (FdWatch, unchanged): persistent READ, registered at add, re-registered READABLE after each callback.
- `Io` (IoWatch, new): one-shot READ and WRITE per direction, registered only while a direction is armed.
- `BridgeSource` gets a `kind` field; every place that today assumes "every source is an Fd source" is changed for the `Io` kind (the two listed below are the only ones in timer_ev.rs:476-865).

The poll event and io sources (r2, review point 2):
- Today `remove_source` deletes the bridge's epoll-fd event when `sources` is empty (timer_ev.rs:755-758), and `add_source` adds it again (:737-745).
- `add_io` registers nothing with epoll until a direction is armed, but the io source must keep the poll event on: `add_io` adds the poll event exactly as `add_source` does (when `poll_ev_added` is false). `sources` counts both kinds, so the event is deleted only when the last source of either kind is gone. An io source with nothing armed keeps the event on; that costs nothing, because an empty epoll set never becomes readable.
- The persistent path re-registers READABLE after each callback (:799-802). That branch is taken only for `Fd` sources; an `Io` token skips it (a READABLE re-register would arm a direction the io did not ask for, and would drop its WRITE interest).
- New test (rw31c_bridge_io.rs): `rw31c_bridge_io_last_fdwatch_dropped_io_still_fires`: an FdWatch and an IoWatch with READ armed on one base; drop the FdWatch (the last Fd source); make the io's fd readable; the io's read callback runs.

New kind `IoWatch` (RAII, like FdWatch):
- `Bridge::add_io(fd, on_read: Box<dyn FnMut(i32)+Send>, on_write: Box<dyn FnMut(i32)+Send>) -> io::Result<token>` records the source with nothing armed and does not register yet (it does add the poll event, see above).
- `IoWatch::set_armed(dir, on: bool)` is libevent's event_add / event_del of a non-persistent event. Under `state` it updates `armed`, `arm_seq[dir]` and, when disarming, clears `active[dir]`. It then sets the epoll registration to the union of the armed directions: register (ADD) when it was empty, reregister (MOD) when it changes, deregister (DEL) when it becomes empty. It never waits: event_del of the caller's own or an idle event does not wait either, and only another thread's running callback could.
- Drop (`remove_io`): remove the source and deregister under `state`, then `wait_not_running(Source(token))`. This is the same rule as `remove_source`. r3: no "wait allowed" parameter and no assert in the wait branch; the tr_peerIo closures make that wait short and lock-free by construction (sec. 3.3).
- Test hook (r3, `#[cfg(test)]` only): `Bridge::set_io_pause_for_test(Option<Duration>)`. When set, dispatch, after it set `running` and released `state` and before it calls an io closure, signals the test that it ENTERED the pause (a cfg(test) channel/condvar) and then sleeps that long. r4: the test drops its handle only after that signal, so the drop lands inside the running window with no timing assumption (the sleep only keeps the window open). The cross-thread goldens of sec. 3.3.6 use it.
- Dispatch for an io token, in `dispatch_ready`, with readiness bits r and w from mio:
  1. Readiness to bits (r2, review point 1): `r = is_readable | is_read_closed | is_error`, `w = is_writable | is_write_closed | is_error`. This is libevent's epoll mapping (epoll.c:489-492): EPOLLERR, and EPOLLHUP without EPOLLRDHUP, give EV_READ|EV_WRITE, so an io with only WRITE armed sees a reset or a refused connect through its write callback. mio's `is_write_closed` is EPOLLHUP or (EPOLLOUT and EPOLLERR); `is_read_closed` is EPOLLHUP or (EPOLLIN and EPOLLRDHUP); `is_error` is EPOLLERR. The events are collected into the `ready` list as (token, r, w), not tokens only. Golden test (rw31c_peer_io.rs, G): `rw31c_peer_io_write_only_armed_sees_reset_and_refused_connect`: (a) an io with only WRITE armed whose peer resets the connection (SO_LINGER 0 close) and (b) an outgoing io to a closed local port (refused connect), each with only WRITE armed: the write callback runs (and reports the error through the usual try_write path).
  Then, under `state`, take `fired = ready ∩ armed`, set `armed -= fired` (libevent deletes a non-persistent event before its callback, event.c:1648-1650), and set `active = fired`.
  2. Re-register to the remaining armed union, or deregister if it is empty. This is done before any callback, so a re-arm inside the callback does an ADD or MOD that re-evaluates readiness: this is the level behaviour.
  3. Order the fired directions by `arm_seq`, the later-armed direction first. libevent puts each newly added event at the head of the fd's list (evmap.c:346) and activates in list order (evmap.c:434).
  4. For each direction, re-lock `state`. If the source is gone or `active[dir]` was cleared since, skip it: libevent's event_del also removes an already-active event. Otherwise clear the bit, set `running`, unlock and call the closure.
  5. After the callbacks there is no re-register (one-shot); the `Fd` re-register branch (:799-802) is skipped for io tokens.
- The persistent `FdWatch` path is unchanged apart from carrying the r/w bits it ignores. Unsafe: 0 (mio Registry calls are safe).

### 3.2 peer_io design
- Fields: `event_write_` and `event_read_` (:730-731) become `io_watch_: Option<IoWatch>`. `pending_events_` stays an i16 with the libevent EV_READ and EV_WRITE values: rs03_peer_wire_golden.rs:413-421 reads it through `pending_events()`.
- `set_socket` (:1132-1173), TCP branch:
  - One `IoWatch` replaces the two `event_new` calls. `//|` lines kept.
  - r3: its closures capture `weak = self.weak_this.clone()` (in `AssertSend`, sec. 3.3), not `this as usize`. Each closure body is `let strong = weak.lock(); if strong.is_null() { return; } tr_peerIo::event_read_cb(fd, strong.get()); drop(strong);` (write: `event_write_cb`). Nothing in the closure touches the io before the upgrade or after the `drop(strong)`, which is its last statement.
  - Those two fns keep their names and bodies but lose `extern "C"` and the unused `short` argument. They still take a raw `*mut tr_peerIo`, so the p6 tests that call `try_read` with a raw pointer are untouched.
  - Constructor order (r3): `tr_peerIo::new` (:892) calls `set_socket` before `create` stores `weak_this` (:957), so the closures would capture an empty weak. `new` gets the `&WeakPtr<tr_peerIo>` of `from_box_cyclic` as a parameter and stores it in the struct literal (`weak_this: weak_this.clone()`, was `WeakPtr::new()`); the assignment at :957 goes. `new` has one caller (:956). Inside `from_box_cyclic` the weak does not upgrade yet, which is harmless: nothing is armed before `create` returns.
  - The uTP branch is unchanged (no events).
- `close` (:1179-1197), r2 (review point 3): `io_watch_ = None` (deregister) runs BEFORE `socket_.close()`, a reorder of the upstream `socket_.close(); event_write_.reset(); event_read_.reset();` (peer_io.rs:1179-1185).
  - Why: closing an fd removes its epoll entry only when no other descriptor refers to the same open file. Peer sockets are made without SOCK_CLOEXEC (sys_net.rs:98 `libc::socket(domain, type, 0)`), and scripts are spawned with fork/exec (subprocess_posix.rs:31, `Command`), so a child spawned while the socket is open holds a duplicate. The epoll entry then outlives `close()` and keeps reporting a file the io no longer owns; the later DEL by fd number then fails (EBADF) or, if the number is reused, hits the wrong file.
  - Upstream has the same latent window (libevent's epoll_ctl DEL after close fails with EBADF and is ignored, epoll.c), but its stale reports only reach evmap entries of that fd number. Deregistering first makes the DEL run while the number still names this file, so no stale entry is left at all; the reorder changes nothing else (the socket is not read or written between the two steps).
  - W1 (Drop: watch_ = None before inotify_rm_watch and close) and W2 (ev_ = None before tr_net_close_socket) already use this order.
  - New DEVIATIONS row `peer_io.126`: close() drops the bridge watch before closing the socket (upstream closes first). The `//|` lines stay in upstream order above the reordered Rust, with the row tag.
  - A new fd that reuses the number has its own token, so a stale ready token finds no source and is skipped.
- `event_enable` / `event_disable` / `poll_event` (:1677-1790): the TR_ASSERTs become `io_watch_.is_some()`. The `event_add` / `event_del` pair becomes `io_watch_.set_armed(dir, enable)`. The `pending_events_` bookkeeping, the trace lines and the RS-03 helper are unchanged.
- One-shot semantics:
  - `event_read_cb` / `event_write_cb` clear the `pending_events_` bit first, as upstream.
  - The bridge has already disarmed that direction, so `pending_events_` and `armed` agree at every callback entry.
  - Re-enabling happens as upstream, through `set_enabled` from the bandwidth pulse or `reconnect`.
- A callback that frees the io (UB-peer_io-001, BUG-74), r3:
  - `event_read_cb` itself still holds no reference and is unchanged; the closure around it now holds `strong` for the whole call. So `can_read_wrapper`'s `keep_alive` (:1447, upstream `shared_from_this`, kept 1:1) is no longer the last reference on the TCP read path: the last one is the closure's `strong`, dropped as the closure's last statement. The same holds for `did_write_wrapper`'s `keep_alive` (:1272) on the write path. Row `peer_io.127`.
  - `try_read` still reads only the local `utp_io` flag after `can_read_wrapper` (peer_io.rs:1600-1615), unchanged; it is now also safe for TCP, but the code is not changed.
  - The io's Drop then runs on the loop thread, inside the running window of its own closure: `event_disable` and `close` drop `io_watch_`, `remove_io(token)` sees `running` on its own thread: no wait. Drop takes the session lock itself (:1112), no longer nested inside `can_read_wrapper`'s guard; the lock is recursive either way.
  - After the closure returns, the bridge touches only its own `state` (token, fd copy, `active` bits). The closure object survives through dispatch's `Arc` clone and holds only the weak handle, whose drop is an atomic decrement.
  - So a ready write direction of the same round is skipped (source gone), and nothing reads the freed io.
- `reconnect` inside a read or error callback (handshake.rs:771 and :780): `close` drops token T and `set_socket` adds T'. The skip rule drops the rest of T's round, and T' is armed by `event_enable(pending_events)`. This matches libevent, where `event_free` takes the old events off the active queue.
- Throughput: one epoll_ctl per enable or disable, as libevent's default epoll backend without changelist (epoll.c:177-181). It replaces the RW-31b post-callback MOD for these sources, so the syscall count is equal.

### 3.3 Threads and locks (D-19029 cond. 4), r3
- Base: the session base (lock-enabled). The loop thread is the session thread.

#### 3.3.1 What r2 got wrong (review of r2)
- r2 put `TR_ASSERT(false)` in `remove_io`'s wait branch. That only detects: a release build still waits there while `tr_peerIo::drop` holds the session lock (peer_io.rs:1112), and the waited-for callback can block on that lock in `can_read_wrapper` (:1445): deadlock.
- r2 claimed no callback of the io runs when handshake_test drops it. That is false. On handshake done only `clear_callbacks()` runs (handshake.rs:419); nothing disarms the io. The bandwidth pulse re-arms READ and WRITE of every io under the session's top bandwidth every 500 ms (bandwidth.rs:1044-1046, `set_enabled`), on the loop thread. The test then calls `tr_net_close_socket(sock)` (handshake_test.rs:533, :583, :638, :730, :810, :965) while the loop runs, and drops `io`, `res` and `handshake` at the end of the test body on the test thread. The peer's close makes the io readable (EOF), so `event_read_cb` can run on the loop thread while the test thread's drop holds the session lock. In debug the r2 assert would fire in handshake_test (flaky); in release it waits.

#### 3.3.2 Data race on the base (finding UB-peer_io-002)
- It exists on 2c048030 with libevent, and upstream has it (peer-io.cc and handshake-test.cc have the same shape). In the handshake_test shape (callbacks cleared, READ re-armed by the pulse, peer closed):
  - `event_read_cb` writes `pending_events_` at entry without the session lock (peer_io.rs:1659; write path :1414). `tr_peerIo::drop` → `event_disable` → `poll_event` reads and writes it under the session lock (:1764, :1785). Unsynchronised read/write of one field from two threads: a data race.
  - Wider than `pending_events_`: when the callback already cleared the READ bit, `event_disable` skips `event_del`, and `close()` runs `socket_.close()` (:1181) before `event_read_.clear()` (whose `event_free` → `event_del` is the first call that waits for the callback). So the test thread closes the fd while the loop thread's `try_read` reads `socket_` and the fd (:1579); the fd number can even be reused by then. Drop's `clear_callbacks()` (:1115) also writes `can_read_` / `got_error_`, which the callback reads (:1436, call_error_callback :605).
  - No deadlock on the base in this exact shape: with the callbacks cleared, the callback takes no session lock (`can_read_wrapper` returns at :1436 before its lock; `call_error_callback` calls nothing). With the callbacks still set (the io dropped off the loop thread before the handshake finished), the base deadlocks: the callback waits for the session lock in `can_read_wrapper`, the dropping thread holds it and waits in libevent's blocking `event_del`/`event_free` (event.c `event_del_nolock_`, `current_event_cond`). Production never does that (all drops are on the loop thread, sec. 3.3.5); only a test could.
  - ASan does not see these (no memory error while libevent's `event_free` waits); they are races, not UAFs, so the base golden stays green (sec. 3.3.6).
- Home: new UPSTREAM_BUGS row `UB-peer_io-002` (tr_peerIo destroyed off the event thread while its libevent callback runs: data race on `pending_events_`, `socket_`, `can_read_`/`got_error_`; deadlock when the callbacks are still set). Status (r4): fixed for TCP by construction (argument in sec. 3.3.3); the goldens catch only a deadlock or a use after free on the new code (ASan cannot see a data race; no TSan in the repo, D-3210). The fix covers Drop against a running callback only; test-thread `set_callbacks` / `set_enabled` on a live io stay residual. DEVIATIONS rows `peer_io.127` and `peer_io.128`. Written on the W3 unit branch with the stage's other rows (D-625).
- Not fixed by W3, recorded in the same row as residual: test-thread calls on a live io that the loop thread also touches (handshake_test's `startHandshake` on the test thread calls `set_callbacks` and arms the io while the pulse may call `set_enabled` on the loop thread). Fixing it would move test code into `run_in_session_thread`, a change of existing test lines that D-697 forbids; see Q4 in sec. 7. uTP callbacks reach the io through the libutp userdata (raw) and are not waited for at all by a drop; production drops only on the loop thread that runs them, and no test creates a uTP io (grep of `new_outgoing`/`new_incoming`/`create` in tests: handshake_test, peer_msgs_test, rs03_peer_wire_golden, all TCP or socketpair).

#### 3.3.3 Mechanism: weak capture, upgrade before any deref
- The two IoWatch closures capture `AssertSend<WeakPtr<tr_peerIo>>` (sec. 3.2), not a usize. Body: `let strong = weak.lock(); if strong.is_null() { return; }` then the call with `strong.get()`, then `drop(strong)` as the last statement.
- Why it is correct (checked against shim/ptr.rs at 2c048030):
  - A tr_peerIo lives in `SharedPtr::from_box_cyclic` (peer_io.rs:955), i.e. `Slot::Boxed(Arc<UnsafeCell<Box<tr_peerIo>>>)` with `guard: None` (ptr.rs:142-154). `WeakPtr::lock` (ptr.rs:313-330) is `std::sync::Weak::upgrade` (ptr.rs:66-70); with `guard: None` the guard branch is not taken.
  - `Weak::upgrade` is a CAS loop that never raises a strong count of 0. `tr_peerIo::drop` runs inside `Arc::drop_slow` (dropping the `Box<tr_peerIo>`), i.e. only after the strong count reached 0. So every `lock()` during and after Drop returns null, from any thread: upgrading from a `WeakPtr` during Drop behaves correctly. The allocation of the Arc block stays until the last weak goes; the closure's weak keeps only that block, never the io.
  - Hence, at every instant, a running io closure either holds a strong reference (then the count is at least 1 and Drop cannot start until the closure drops it) or holds none (then it returns without touching the io). Drop and a callback of the same io never overlap: the UB-peer_io-002 races are gone for the TCP path (Drop against a running callback only; r4: test-thread `set_callbacks` / `set_enabled` on a live io stay residual).
  - r4 requirement: `remove_io` must not lock a source's cb mutex. Dispatch runs the closure on its own `Arc` clone; a Drop inside the closure only lowers the source `Arc` count and takes `state`. `remove_io` touches only `state` and `running`, never the closure's mutex.
  - `remove_io` from Drop on another thread waits only while `running == (Source(token), other thread)` (timer_ev.rs:629-635, the same `wait_not_running` as `remove_source`). The closure it waits for is in one of two states, both short and lock-free: (a) its upgrade failed and it is returning; (b) it already dropped its strong and only returns (if that drop was the last one, Drop ran on the loop thread itself, inside the running window, and its `remove_io` did not wait). After the closure, dispatch takes only `state` (the re-arm check :800-802 and `RunGuard` :796, whose drop :582-588 clears `running` and notifies `idle`), which the waiter released in `Condvar::wait`. So the wait ends in debug and release alike; no assert is needed and r2's "wait not allowed" flag is dropped.
  - Precedent in the same file: `flush_outbuf_trigger_`'s callback already does `weak.lock()` before any deref (peer_io.rs:962-976), and its timer's disarm in Drop already waits for a running callback on the same argument.
- Lock order (r3):
  - Dropping thread: session lock (Drop, :1112) → bridge `state` (`remove_io`) → wait on `idle` with `state` released, session lock held.
  - Loop thread, io dispatch: `state` (take source, set `running`) → released → closure → `weak.lock()` (atomic, no lock) → on success only: session lock in `can_read_wrapper` (:1445) / via the owner callbacks → closure returns → `state` (RunGuard clears `running`, notifies `idle`).
  - The bridge never calls out while holding `state`, and never takes the session lock. A wait inside `remove_io` is for one token only: a closure of another io blocked on the session lock does not hold up this drop (it is not `running` for this token).
  - `set_armed` never waits (from any thread).
  - The one remaining rule: `close()` on a live io (from `clear()` :1203, `reconnect`, `set_socket`) also drops `io_watch_` and can wait, and there a running closure may hold a strong reference. Its callers are on the loop thread only (peer_mgr, handshake, the io's own callbacks; grep of handshake_test, peer_msgs_test and rs03_peer_wire_golden: no `clear()`, `reconnect()` or `set_socket` off the loop thread), so that wait is never reached. The SAFETY note of `set_socket` states it; the cross-thread review re-checks it with the holder grep.
- `AssertSend` SAFETY note (one `unsafe` block in `set_socket` for both closures): the weak handle's operations are the atomic counts of `Arc`/`Weak`; the closures run only on the loop thread; every deref of the io goes through a successful upgrade on that thread; the closure may be dropped on any thread (last `Arc` of the closure, timer_ev.rs dispatch clone or `remove_io`), and dropping a `Weak` is an atomic decrement that frees only the Arc block, whose io content was already dropped when the strong count reached 0. `WeakPtr<T>` is `Send` only for `T: Send + Sync` (ptr.rs:301), which tr_peerIo is not; hence the wrapper.

#### 3.3.4 Rows (plan)
- `peer_io.127`: the bridge io closures hold a strong reference (`weak_this.lock()`) for the duration of `event_read_cb` / `event_write_cb`; upstream passes the raw `this` and relies on `shared_from_this()` inside `can_read_wrapper` / `did_write_wrapper`. Effect: on the TCP path the last reference, when the callback frees the io, drops at the end of the closure instead of at the end of `can_read_wrapper` / `did_write_wrapper` (the keep_alive effectively moves from `can_read_wrapper` into the callback; the upstream `keep_alive` lines stay 1:1). Fixes UB-peer_io-002 for TCP by construction (sec. 3.3.3); the goldens catch only a deadlock or a use after free on the new code (no TSan, D-3210); covers Drop against a running callback only, test-thread `set_callbacks` / `set_enabled` on a live io stay residual.
- `peer_io.128`: `tr_peerIo::new` takes the weak self-handle and stores it before `set_socket` (upstream: `weak_from_this()` is usable after construction only; here the closures built by the ctor's `set_socket` need it). Extends `peer_io.101`.

#### 3.3.5 Strong holders of a tr_peerIo, and the thread each drops on (grep at 2c048030, non-test)
Grep: `SharedPtr<tr_peerIo>`, `weak_this.lock()`, `peer_.lock()`, `io_.clone()`, `SharedPtr<dyn tr_peerMsgs__virtual>` (owners of `io_`). webseed.rs holds no tr_peerIo (grep `peerIo|peer_io` in webseed.rs: no hit).
| # | holder | where | drops on |
|---|---|---|---|
| 1 | return of `create` / `new_incoming` / `new_outgoing` | peer_io.rs:940, :1003, :1021; callers peer_mgr.rs:4361 (accept, listener callback), :6912 (`reconnect_pulse` :6161) | session (loop) thread |
| 2 | `tr_handshake::peer_io_` | handshake.rs:156; handshakes owned by peer_mgr (`incoming_handshakes`, peer infos for outgoing); freed in `on_handshake_done` (:4143, erase :4166), the handshake timeout timer, swarm teardown, `closeImplPart1` (session.rs:6661) | session (loop) thread; after the loop stopped at session teardown |
| 3 | `tr_handshake__Result::io` | built handshake.rs:425 in `finish` (inside the io's read callback or the timeout timer); passed to `on_done` → peer_mgr.rs:4298 `create_bit_torrent_peer(.., result.io.clone(), ..)` | loop thread (temporary of the callback) |
| 4 | `tr_peerMsgsImpl::io_` | peer_msgs.rs:1963, set via `create` / `create_for_swarm` :5062-5077 from peer_mgr.rs:4114 | wherever the last peer_msgs owner drops (rows 4a-4f) |
| 4a | swarm peer list `tr_swarm__Peers` | peer_mgr.rs:1988, push :4118, `remove_peer` :2272 / :2305, `close_peer` :5919 | session (loop) thread |
| 4b | temporaries `peers.clone()` | peer_mgr.rs:5263; `bad_peers_t` :5987, sorted copy :6076, `close_bad_peers` :6024 | session (loop) thread |
| 4c | `can_read` keep-alive | peer_msgs.rs:4274 (upstream `shared_from_this`), inside the io's read callback | loop thread |
| 4d | `did_write` keep-alive | peer_msgs.rs:4238, inside `did_write_wrapper` (write callback, flush timer, or pulse) | loop thread |
| 4e | pex timer tick | peer_msgs.rs:2646 `weak_this.lock()` per tick | loop thread |
| 4f | `HELD_MSGS` (test) | tests/peer_msgs_test.rs:41, thread-local of the session thread | session thread (in `run_in_session_thread` or at its exit) |
| 5 | bandwidth pulse | bandwidth.rs:872 `peer_.lock()` into `shared`, :965 `refs`, passed as `peer_pool` :847 | loop thread (pulse timer) |
| 6 | `can_read_wrapper` keep_alive | peer_io.rs:1447 | loop thread (TCP read callback, uTP read, pulse read) |
| 7 | `did_write_wrapper` keep_alive | peer_io.rs:1272 | loop thread (write callback, flush timer, pulse) |
| 8 | uTP keep_alive in `try_read` | peer_io.rs:1605 (uTP io only) | loop thread (pulse) |
| 9 | `utp_on_read` keep_alive | peer_io.rs:2204 | loop thread (libutp callback from the UDP event) |
| 10 | flush timer tick | peer_io.rs:962-976 `weak.lock()` | loop thread |
| 11 (new, W3) | io closure `strong` | set_socket closures (sec. 3.3.3) | loop thread |
- Weak only (not owners): `tr_peerIo::weak_this` (peer_io.rs:747), the bandwidth node `peer_` (bandwidth.rs:498, :176), `tr_peerMsgsImpl::weak_this` (peer_msgs.rs:1975), the flush and pex timer closures, the W3 io closures.
- Production therefore drops the last reference only on the loop thread, or after the loop stopped. Off-loop drops exist only in tests: handshake_test.rs (ios made by `createIncomingIo` :321 / `createOutgoingIo` :355 on the test thread, dropped there at the end of each test body, and the `rw12_*` helpers :986-1011), exactly as upstream handshake-test.cc. rs03_peer_wire_golden.rs:395-425 and peer_msgs_test.rs:280-300 create and drop inside `run_in_session_thread`. Sec. 3.3.3 makes all of these safe; no rule on the dropping thread is needed. The SAFETY note of `set_socket` carries the argument of 3.3.3 and points here; the cross-thread review re-runs the grep on the final head.

#### 3.3.6 Goldens for this section
- `rw31c_peer_io_cross_thread_drop_read_armed_peer_closes` (G; tests/rw31c_peer_io.rs): the handshake_test shape. Per iteration: socketpair, io created on the test thread with `new_incoming`, callbacks cleared, READ armed; the test closes the peer end and at once drops the io on the test thread while the loop runs. 1000 iterations, each under a 10 s watchdog thread that aborts with a message (no hang). Run in the Linux container, `scripts/asan.sh` (ASan inside the container only, D-19004); green on the old code (libevent waits in `event_free`; the races are not memory errors) and on W3.
- `rw31c_peer_io_cross_thread_drop_with_callbacks_set_no_deadlock` (new code only, not G: the base deadlocks, sec. 3.3.2): as above, but `can_read_` stays set, so a callback that got a strong ref takes the session lock in `can_read_wrapper`; the bridge pause hook (sec. 3.1) signals the test when dispatch ENTERS the pause, and the test drops its handle only after that signal (r4: no timing assumption). 1000 iterations, watchdog, ASan, Linux container. Pins: no deadlock, no UAF, the closure's failed upgrade returns. r4: a cfg(test) counter per branch (failed upgrade; upgraded with the last ref dropped in the closure) is incremented per run, and the test asserts each count > 0.
- `rw31c_peer_io_drop_in_closure_on_loop_thread` (r4, new code only; second deterministic case): the test thread takes the session lock, waits until the callback has upgraded its WeakPtr, drops its handle, then releases the lock. Asserts: the callback ran and the io's Drop ran on the loop thread (inside the closure, where `remove_io` skips the wait for its own thread); counted with the same cfg(test) counters, count > 0.
- Wording (r4): UB-peer_io-002 is fixed for TCP by construction (sec. 3.3.3); these goldens catch only a deadlock or a use after free on the new code (ASan cannot see a data race; no TSan in the repo, D-3210). The fix covers Drop against a running callback only; test-thread `set_callbacks` / `set_enabled` on a live io stay residual.
- tests/rw31c_bridge_io.rs: the r2 test "the `remove_io` wait-not-allowed assert fires" is replaced by `rw31c_bridge_io_cross_thread_remove_waits_for_lock_free_closure` (a closure that sleeps under the pause hook; `remove_io` from another thread holding an unrelated mutex returns after it).
- Both peer_io goldens join the W3 filter of the hang loops (sec. 5, `rw31c`).

### 3.4 1:1 form, deviations, tests
- New DEVIATIONS rows (next free numbers: peer_io.123, timer_ev.007):
  - `peer_io.123`: two libevent events become one bridge IoWatch, armed per direction.
  - `peer_io.124`: `event_add` / `event_del` in poll_event become `set_armed`, which never blocks on the loop thread.
  - `peer_io.125`: event_read_cb / event_write_cb lose the libevent callback signature.
  - `timer_ev.007`: bridge io sources. They are one-shot per direction. Both ready means the later-armed direction runs first. A direction disarmed, or a source removed, by an earlier callback of the round does not fire.
  - `peer_io.126` (r2): close() drops the bridge watch before closing the socket (sec. 3.2).
  - `peer_io.127` (r3): the io closures hold a strong reference across event_read_cb / event_write_cb (sec. 3.3.4).
  - `peer_io.128` (r3): `tr_peerIo::new` stores the weak self-handle before `set_socket` (sec. 3.3.4; extends peer_io.101).
- New UPSTREAM_BUGS row (r3): `UB-peer_io-002`, cross-thread destruction while the io's callback runs (sec. 3.3.2); fixed for TCP in W3, residuals named in the row.
  - The socket-order row of RW-31b is extended to peer sockets.
- Existing tests that must pass unmodified:
  - rs03_peer_wire_golden.rs (9, including the pending_events loop).
  - peer_msgs_test.rs (35, including rw13a; the socketpair path at :272-300 enables both directions).
  - handshake_test.rs (17).
  - peer_io.rs `p6_ub_peer_io_001_*` (3).
  - timer_test.rs RW31 (15) and session_test.rs.
- New tests in `tests/rw31c_peer_io.rs`. They use socketpairs, `SessionTest`, the session thread and a lock-enabled base; G marks goldens green on the libevent code first.
  - `rw31c_peer_io_read_is_one_shot_until_reenabled` (G)
  - `rw31c_peer_io_write_is_one_shot_until_reenabled` (G)
  - `rw31c_peer_io_both_ready_later_armed_runs_first` (G; pins evmap order)
  - `rw31c_peer_io_freed_in_read_cb_skips_write_cb` (G; ASan, both directions ready)
  - `rw31c_peer_io_write_disabled_in_read_cb_does_not_fire` (G)
  - `rw31c_peer_io_reconnect_inside_read_cb` (G)
  - `rw31c_peer_io_partial_read_reported_again_after_reenable` (G; level behaviour)
  - `rw31c_peer_io_fd_number_reused_after_close` (G)
  - `rw31c_peer_io_more_ready_than_initial_nevent` (G; 100 ios ready at once, all served)
  - `rw31c_peer_io_write_only_armed_sees_reset_and_refused_connect` (G; r2, sec. 3.1 step 1)
  - `rw31c_peer_io_cross_thread_drop_read_armed_peer_closes` (G; r3, 1000 iterations, ASan in the Linux container, sec. 3.3.6)
  - `rw31c_peer_io_cross_thread_drop_with_callbacks_set_no_deadlock` (new code only; r3, the base deadlocks, sec. 3.3.6)
  - `rw31c_peer_io_drop_in_closure_on_loop_thread` (new code only; r4, sec. 3.3.6)
- New tests in `tests/rw31c_bridge_io.rs` (new code only):
  - set_armed register, modify and deregister transitions
  - a cross-thread `remove_io` waits for the running callback (the watchdog shape of RW31_dropLastFdWatchWhileLoopRunsCallback)
  - no self-wait
  - `rw31c_bridge_io_last_fdwatch_dropped_io_still_fires` (r2, sec. 3.1)
  - `rw31c_bridge_io_cross_thread_remove_waits_for_lock_free_closure` (r3; replaces r2's "wait not allowed" assert test, sec. 3.3.6)

### 3.5 Unsafe budget
- peer_io.rs: 42 before, 42 after (0; r3, was −1 in r2).
- In the ranges before (6):
  - :1147 (base deref)
  - :1149 and :1152 (event_new)
  - :1401 and :1643 (`unsafe extern "C" fn`)
  - :1774 (event_add/del)
- After (6, r3): :1147 kept, the 2 `unsafe fn` kept, +2 closure call blocks (the call through `strong.get()`), +1 block for `AssertSend::new` of both weak handles (SAFETY note of sec. 3.3.3).
- timer_ev.rs: 9 before, 9 after.
- The go/no-go estimate of "~10 in peer_io" was too high: the callee still takes a raw io pointer (event_read_cb / try_read / can_read_wrapper are raw receivers, D-075(e)); r3 only makes the closure hold a strong reference around the call.

### 3.6 Risks and evidence
- TOP RISK of RW-31c: W3 is the hot path of every TCP peer.
  - A wrong one-shot emulation means lost wakeups (stalls, which look like hangs) or spurious callbacks (busy loop, pending_events_ mismatch). A UAF in the both-ready case is the UB-peer_io-001 class.
  - W3 also runs exactly the rw13a path (peer_msgs over a socketpair with events enabled), and rw13a's unexplained hang is the open finding of D-19029 cond. 5: one occurrence stops the unit.
- Evidence:
  - All tests above (before and after logs).
  - GS all (51) plus the throughput table of RW-31-gonogo §1 (u8-speed-up/down, rs-to-ref, ref-to-rs, tracker-smoke-utp, u7-transport-mixed; 3 runs each against the base).
  - GPe.
  - Full asan.sh rc 0.
  - G0.
  - The one set of 90 hang loops (sec. 5).
  - Recommended: a 30-minute soak-like run, C69 shape, compose project swb, compared with the base.

### 3.7 Files and lines
- peer_io.rs:
  - :625-635 (declaration comments only)
  - :722-733 (fields :730-731)
  - :892-915 (r3: `new` takes the weak handle, `weak_this` in the struct literal :895; init :912-913)
  - :955-957 (r3: the `b.weak_this = ...` assignment in `create` goes; `new` gets `weak_this`)
  - :1135-1190 (set_socket :1132-1173, close :1179-1190)
  - :1395-1410 (event_write_cb)
  - :1635-1650 (event_read_cb)
  - :1680-1790 (event_enable/disable/poll_event)
- Drop (:1107-1122) and reconnect (:1218-1260) are unchanged.
- timer_ev.rs: :476-865 (bridge section: source kind, IoWatch, add_io (poll event on), set_armed, remove_io (no assert, r3), the `#[cfg(test)]` io pause hook (r3), the (token, r, w) ready list, the io branch of dispatch_ready and the Fd-only re-register). On the list by OWNER ruling (r2).
- New: tests/rw31c_peer_io.rs, tests/rw31c_bridge_io.rs, plus one line each in tests/mod.rs.

## 4. D-697 and D-695
- D-695 (1:1 with the C line above) covers C that we port ourselves. RW-31c ports none: it swaps libevent events onto the vendored mio crate through the RW-31b bridge, which D-695 accepts. The Transmission C++ lines of the three files stay `//|` 1:1.
- D-697 binds RW-31d. For "any other unit of this kind" it requires asking the OWNER first.
- OWNER ruling (r2; was Q2): D-697 applies to RW-31c, all three stages:
  - The tests that cover the old behaviour are migrated or kept first: goldens (G) are committed and green on the old code before the stage's code change.
  - The new code passes them, and every existing test, unmodified. New tests may be added; none is removed.
  - Every changed line of an existing test is listed with its reason in the stage's record (expected: none).

## 5. Hang loops, and how the C77 scripts apply
- `ci-logs/C77-rw31-serial.sh`:
  - Runs `TimerTest_RW31_timerArmedInCallbackUsesCurrentTime` 20 times serially.
  - It points at a hard-coded build path (`.../81e960a187cf8452/...`) that no longer exists. Reuse it as `ci-logs/B94-rw31c-serial.sh` with the `ls -t` BIN line of C77-rw31-par.sh.
- `ci-logs/C77-rw31-par.sh`:
  - Runs 4 workers × 25 runs of the filter `TimerTest_RW31`.
  - Reuse it as `ci-logs/B94-rw31c-par.sh`. The filter, per stage, is `TimerTest_RW31` plus the stage's own tests: W1 `WatchDir rw31c_watchdir`; W2 `rw31c_listener rebind_same_port rw18`; W3 `rw31c_peer_io rw31c_bridge_io rs03 peer_msgs handshake p6_ub_peer_io`.
- These two give fast stress, 120 runs per stage. They have no watchdog and no stacks, so they do not satisfy cond. 4 on their own.
- The 90 hang loops with stacks (D-19029 cond. 4), per OWNER ruling (r2; was Q3):
  - One set only, on the final gated head of RW-31c (after the last stage that lands in B94), not one per stage.
  - 60 serial runs plus 30 parallel runs of the filter `rw10 rw13a` (plus `rw31c` as an extra filter term), with stacks.
  - Use the `ci-logs/hang-C84r.sh` shape: stall 300 s, then gdb `thread apply all bt`, run inside the Linux container with `--cap-add SYS_PTRACE` (D-19004). Written as `ci-logs/hang-B94.sh`.
  - Cond. 5: one rw13a no-result hang stops RW-31c until it has stacks and a cause.
- Load: the 1-minute load is below 20 at the start, and the start and end load averages go into the gate record (D-19000, D-19005).

## 6. Summary per stage
| stage | unsafe in file (before → after) | net | libevent calls removed | must-pass existing tests | new tests |
|---|---|---|---|---|---|
| W1 | watchdir_inotify.rs 15 → 7 | −8 | 8 bufferevent_* | watchdir_test (6 instances), timer_test RW31 fdWatch ×2 | tests/rw31c_watchdir.rs (5) |
| W2 | session.rs 266 → 260 | −6 | event_new, event_add (+ the event_free inside the deleter) | session rebind test, rw18_regress, session_test | tests/rw31c_listener.rs (4) |
| W3 | peer_io.rs 42 → 42; timer_ev.rs 9 → 9 | 0 | 2 event_new, event_add/event_del (blocking event_del under the session lock gone) | rs03 golden, peer_msgs_test, handshake_test, p6_ub_peer_io_001 ×3 | tests/rw31c_peer_io.rs (13), rw31c_bridge_io.rs (5) |

Total: count-unsafe TOTAL 1771 → 1757 (−14; r3: W3 0 instead of −1).

## 7. Open questions for the OWNER
- Q1, Q2, Q3 of r1 are answered by the OWNER rulings (r2): timer_ev.rs 476-865 is on the list for W3; D-697 applies; one set of 90 hang loops (60 serial + 30 parallel, rw10/rw13a, stacks in the Linux container) on the final gated head.
- r3, Q4: the residual test-thread race of UB-peer_io-002 (handshake_test's `startHandshake` on the test thread arms a live io while the bandwidth pulse calls `set_enabled` on the loop thread; also upstream) is recorded, not fixed: a fix moves existing test lines into `run_in_session_thread`, which D-697 forbids in this unit. Home (r4): a new HK unit (number to be assigned by the OWNER; test-only: handshake_test arms the io on the loop thread; points to UB-peer_io-002), left unfixed in RW-31c under D-697 (upstream has the same race; the pulse re-arms every 500 ms). No other open question.
