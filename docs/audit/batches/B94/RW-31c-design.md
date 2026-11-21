# RW-31c design note: watchdir, session listeners and peer_io on the mio bridge (B94, track B)

Revision r2 (2026-11-21): revised after the opus design review (verdict REVISE; W1 and W2 judged sound). r2 changes: §3.1 readiness mapping and the two source kinds of the bridge; §3.2 close order; §3.3 the holder list and the drop assert; §4, §5 and §7 per the OWNER rulings (D-697 binds, one set of 90 hang loops, timer_ev.rs on the list).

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
- Drop (`remove_io`): remove the source and deregister under `state`, then `wait_not_running(Source(token))`. This is the same rule as `remove_source`.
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
  - Its closures capture `io = this as usize` and call `tr_peerIo::event_read_cb(fd, io)` / `event_write_cb(fd, io)`.
  - Those two fns keep their names and bodies but lose `extern "C"` and the unused `short` argument.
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
- A callback that frees the io (UB-peer_io-001, BUG-74):
  - `event_read_cb` holds no reference. `try_read` → `can_read_wrapper` may free the io, and after it only the local `utp_io` flag is read (peer_io.rs:1600-1615).
  - The io's Drop runs `event_disable` and `close`, so `io_watch_` drops and calls `remove_io(token)` on the loop thread: no wait.
  - After the closure returns, the bridge touches only its own `state` (token, fd copy, `active` bits). The closure object survives through dispatch's `Arc` clone and holds only a usize.
  - So a ready write direction of the same round is skipped (source gone), and nothing reads the freed io.
- `reconnect` inside a read or error callback (handshake.rs:771 and :780): `close` drops token T and `set_socket` adds T'. The skip rule drops the rest of T's round, and T' is armed by `event_enable(pending_events)`. This matches libevent, where `event_free` takes the old events off the active queue.
- Throughput: one epoll_ctl per enable or disable, as libevent's default epoll backend without changelist (epoll.c:177-181). It replaces the RW-31b post-callback MOD for these sources, so the syscall count is equal.

### 3.3 Threads and locks (D-19029 cond. 4)
- Base: the session base (lock-enabled).
- Who creates and drops a tr_peerIo (r2, review point 4): it is a `SharedPtr`. Every strong holder at 2c048030 (grep `SharedPtr<tr_peerIo>` and `weak_this.lock()` / `peer_.lock()` outside tests):
  1. `tr_peerIo::create` / `new_incoming` / `new_outgoing` return value (peer_io.rs:940, :1003, :1021). Production callers: peer_mgr.rs:4361 (incoming accept, inside the listener callback on the session thread) and peer_mgr.rs:6912 (outgoing, from the reconnect pulse timer on the session thread).
  2. `tr_handshake::peer_io_` (handshake.rs:156). Handshakes are owned by peer_mgr (incoming handshakes of the session, outgoing ones of the swarm); created at (1), destroyed in the done callback, the handshake timeout timer, swarm teardown or closeImplPart1, all on the session thread.
  3. `tr_handshake__Result::io` (handshake.rs:33, built at :425): a temporary handed to the done callback (peer_mgr.rs:4298) on the session thread and dropped there.
  4. `tr_peerMsgsImpl::io_` (peer_msgs.rs:1963; set through create/create_for_swarm :5062-5075 from peer_mgr.rs:4104). peer_msgs objects are owned by the swarm's peer list and freed by the swarm's peer removal, the torrent stop/remove path, and closeImplPart1, all on the session thread.
  5. `tr_bandwidth::allocate` (bandwidth.rs:965 `refs`, :872 `shared` from the node's `WeakPtr` peer_): temporaries of the bandwidth pulse timer on the session thread.
  6. `can_read_wrapper`'s `keep_alive` (peer_io.rs:1447, upstream shared_from_this): runs inside the io's own read callback, on the loop thread; this is where the last reference most often drops (UB-peer_io-001).
  - Weak only (not owners): `tr_peerIo::weak_this` (:747), the bandwidth node `peer_` (bandwidth.rs:498).
  - Production therefore drops the last reference only on the session thread, or after the loop has stopped (closeImplPart1 and session teardown).
- Tests: rs03_peer_wire_golden.rs:395-425 and peer_msgs_test.rs:280-300 create and drop inside `run_in_session_thread`. handshake_test.rs (createIncomingIo :321, createOutgoingIo :355) creates ios on the test thread and drops them there while the session loop runs, exactly as upstream handshake-test.cc does. Those drops happen after the handshake result is in, with no callback of that io running; they are legal under the rule below.
- Why it matters: `tr_peerIo::drop` holds the session lock (peer_io.rs:1112) across `event_disable` and `close`, i.e. across `remove_io`. If another thread runs this io's read callback, `remove_io` waits for it, and that callback blocks on the same session lock in `can_read_wrapper` (:1445): deadlock. Today the same shape exists with the blocking libevent `event_del` (:1778) under that lock.
- Assert (new, W3): `remove_io` is told by its caller whether waiting is allowed. `tr_peerIo`'s path (`io_watch_ = None` from `close` and from drop) passes "not allowed", and the wait branch of `remove_io` has `TR_ASSERT(false)` for it ("tr_peerIo dropped on another thread while its callback runs: would deadlock on the session lock"), before it waits. The check is made under `state` at the same moment the wait would start, so it is exact (no race between check and wait). This is the reviewer's "session thread, or loop not running" assert in its precise form: a plain `tr_amInEventThread(session_) || loop stopped` check in drop would fire on the legal handshake_test drops above (D-697: those tests must pass unmodified). On the session thread or with a stopped loop the wait branch is never reached, so the assert cannot fire in production; the handshake_test drops reach `remove_io` with no callback running and do not fire it either.
- `set_armed` never waits. The invariant and the holder list above go into the SAFETY note of `set_socket`. The cross-thread review re-checks the holder list on the final head (grep as above).
- The closures run only on the loop thread. `Send` is satisfied by the usize capture.

### 3.4 1:1 form, deviations, tests
- New DEVIATIONS rows (next free numbers: peer_io.123, timer_ev.007):
  - `peer_io.123`: two libevent events become one bridge IoWatch, armed per direction.
  - `peer_io.124`: `event_add` / `event_del` in poll_event become `set_armed`, which never blocks on the loop thread.
  - `peer_io.125`: event_read_cb / event_write_cb lose the libevent callback signature.
  - `timer_ev.007`: bridge io sources. They are one-shot per direction. Both ready means the later-armed direction runs first. A direction disarmed, or a source removed, by an earlier callback of the round does not fire.
  - `peer_io.126` (r2): close() drops the bridge watch before closing the socket (sec. 3.2).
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
- New tests in `tests/rw31c_bridge_io.rs` (new code only):
  - set_armed register, modify and deregister transitions
  - a cross-thread `remove_io` waits for the running callback (the watchdog shape of RW31_dropLastFdWatchWhileLoopRunsCallback)
  - no self-wait
  - `rw31c_bridge_io_last_fdwatch_dropped_io_still_fires` (r2, sec. 3.1)
  - the `remove_io` "wait not allowed" assert fires in the cross-thread-while-running shape (debug build, inside the Linux container; r2, sec. 3.3)

### 3.5 Unsafe budget
- peer_io.rs: 42 before, 41 after (−1).
- In the ranges before (6):
  - :1147 (base deref)
  - :1149 and :1152 (event_new)
  - :1401 and :1643 (`unsafe extern "C" fn`)
  - :1774 (event_add/del)
- After (5): :1147 kept, the 2 `unsafe fn` kept, and +2 closure call blocks.
- timer_ev.rs: 9 before, 9 after.
- The go/no-go estimate of "~10 in peer_io" was too high: the io pointer stays raw, because the io can be freed inside its own callback.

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
  - :905-915 (init :912-913)
  - :1135-1190 (set_socket :1132-1173, close :1179-1190)
  - :1395-1410 (event_write_cb)
  - :1635-1650 (event_read_cb)
  - :1680-1790 (event_enable/disable/poll_event)
- Drop (:1107-1122) and reconnect (:1218-1260) are unchanged.
- timer_ev.rs: :476-865 (bridge section: source kind, IoWatch, add_io (poll event on), set_armed, remove_io with its wait assert, the (token, r, w) ready list, the io branch of dispatch_ready and the Fd-only re-register). On the list by OWNER ruling (r2).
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
| W3 | peer_io.rs 42 → 41; timer_ev.rs 9 → 9 | −1 | 2 event_new, event_add/event_del (blocking event_del under the session lock gone) | rs03 golden, peer_msgs_test, handshake_test, p6_ub_peer_io_001 ×3 | tests/rw31c_peer_io.rs (10), rw31c_bridge_io.rs (5) |

Total: count-unsafe TOTAL 1771 → 1756 (−15).

## 7. Open questions for the OWNER
- Q1, Q2, Q3 of r1 are answered by the OWNER rulings (r2): timer_ev.rs 476-865 is on the list for W3; D-697 applies; one set of 90 hang loops (60 serial + 30 parallel, rw10/rw13a, stacks in the Linux container) on the final gated head.
- No open question in r2.
