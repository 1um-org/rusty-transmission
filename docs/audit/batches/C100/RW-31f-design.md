# RW-31f design r1: flip the driver; drop evthread and `tr-libevent-sys` (C100, worker 100-D1 opus; no code)

Base: `port` 94df0eef (code = C97 d7419826). Stacked target: A98-RW gated head c8a872f2 (contains B99's RW-01 5645e52d
and A98 RW-19b wave 3). Line numbers are port 94df0eef unless marked "A98:" (c8a872f2). Only `session.rs` moves
between the two in the ranges below (A98 offsets: +1 for lines 90..7333, -3/-1/0/+13 around 8116-8150, +74 after
8152); every other file listed is line-identical on both, or B99 changed single lines in place (named where it matters).

Sources read: PLAN-units-rewrites.md RW-31f (312-318); handover/coord-97.md 10-30; coord-87.md 31; coord-88.md 36-46;
C61/RW-31-gonogo.md sec. 4-5; A88/RW-19-design.md sec. 1-2, 8; A98 BUG-94-S10-design.md sec. 8 (R1) and its code
review A4; B94/RS-12-notes.md 15-36; PLAN-units-unsafe.md UNS-02 (21), UNS-19 (170-180), table row 241; DECISIONS
D-19029, D-19038, D-19041, D-19045, D-19052, D-19054, D-19055, D-9303, D-10017, D-10302, D-10303, D-6931, D-685,
D-695, D-697; DEVIATIONS rows quoted in sec. 6; libevent 2.1.12 `upstream/third-party/libevent/event.c`.

## 0. Summary

- The bridge of RW-31b/c (`timer_ev.rs:476-1105`) is already the driver: it owns the mio `Poll`, the timer
  `BinaryHeap`, the socket sources and the "wait for a running callback" rule. libevent only does three things for it
  today: block on an epoll that contains the mio epoll fd (`poll_ev`, `timer_ev`: `timer_ev.rs:659-660`), activate the
  session work queue (`event_active`, `session_thread.rs:577`), and end loops (`event_base_loopexit`,
  `session_thread.rs:514, 530`; `daemon_posix.rs:119`). RW-31f moves exactly those three into the bridge: the loop
  thread blocks in `mio::Poll::poll` with the earliest heap deadline as timeout; cross-thread work is an
  `std::sync::mpsc` channel plus one `mio::Waker` (token reserved in the bridge's `Poll`); loop exit is libevent's own
  mechanism (a zero-delay internal one-shot timer that sets `got_term`), now in the bridge heap.
- `event_base` stays as a name: it becomes an opaque Rust type owned by a registry keyed by its address (the pattern
  `Bridge::for_base` already uses, `timer_ev.rs:615, 635-672`). The libevent subset that the 1:1 tests, the daemon and
  difftest call (`event_base_new/free/loop/dispatch/loopexit/once`, `event_new/add/del/free/active`, `EV_*`,
  `EVLOOP_*`, `timeval`) is re-implemented in Rust on the bridge (module `utils_ev::evcompat`, sec. 2.6), with the
  bindgen signatures, so the migrated tests keep their bodies byte-identical (D-697). Only `use tr_libevent_sys::..`
  lines and two path-qualified test lines change (sec. 3.4).
- 6 stages: S0 goldens on the old code, S1 driver beside libevent (both run the same golden cases), S2 the flip,
  S3 crate and wiring removal, S4 unsafe cuts and homed items in four independent sub-stages (S4a-S4d), S5 records.
- Net unsafe (scripts/count-unsafe.sh keywords): production about -57 (range -50..-60), tests about +16 (S0 goldens).
- Not resolvable inside a driver flip: RW-19 items 1 and 12 and the data part of item 3 (sec. 2.8, Q1).

## 1. Inventory: remaining libevent use on 94df0eef, with the replacement of each site

Grep used (comment lines `//|`, `//>` and the vendored C excluded): `tr_libevent_sys|event_base|event_new|event_add|
event_del|event_free|event_active|evthread|evutil_|Bridge::for_base|lock_raw|unlock_raw|RecursiveRawGuard|FdWatch|
IoWatch|EvTimerMaker|evhelpers|getaddrinfo`. Names such as `evhttp_read_header`, `evbuffer_readln_crlf`,
`evutil_parse_sockaddr_port` in rpc_http.rs, net.rs, sys_net.rs are the 1:1 Rust ports of D-695 (no FFI) and are not
listed. "Stage" = where the site changes. "C93" = file on the C93 list of schedule-4.md:136.

### 1.1 Driver core
| file:line | what | replacement | stage |
|---|---|---|---|
| timer_ev.rs:41-66 | `EvTimerMaker { event_base_: *mut event_base }` (1:1 timer-ev.h) | unchanged code; `event_base` is the evcompat type | S2 (import only) |
| timer_ev.rs:97 | `use tr_libevent_sys::*` | `use crate::utils_ev::evcompat::*` | S2 |
| timer_ev.rs:123-141 | `EvTimer::new_raw(base)`: `Bridge::for_base(base)` | unchanged | - |
| timer_ev.rs:499-518 | `ev_ctl`: `event_add`/`event_del_noblock` on the bridge's two libevent events (1 unsafe) | deleted; replaced by `Bridge::note_deadline` (wake the loop when a non-loop thread arms an earlier deadline) | S2 |
| timer_ev.rs:596-611 | `Bridge { key, registry, poll: Mutex<(Poll, Events)>, poll_ev, timer_ev, state, idle, next_id }` | `poll: Mutex<Option<(Poll, Events)>>` (taken out by the running loop, sec. 2.1), `waker: mio::Waker`, `work_tx/work_rx` (mpsc), `got_term`, loop-thread id, `sleep_until`; `poll_ev`/`timer_ev` deleted | S1 (added beside), S2 (libevent fields deleted) |
| timer_ev.rs:615, 635-668 | `BRIDGES` registry; `for_base` creates the bridge lazily and `event_new`s `poll_ev`/`timer_ev` (1 unsafe) | registry kept (key = base address); the bridge is created by `event_base_new` and found by `for_base`; no libevent event | S2 |
| timer_ev.rs:686-715 | `arm`/`disarm`/`rearm_timer_event` | heap code kept byte-identical; `rearm_timer_event` becomes "record earliest deadline; wake if off-loop and earlier than `sleep_until`" | S2 |
| timer_ev.rs:718-768 | `fire` (deadline order, 1 ms due_by, persistent `deadline + every`, round boundary `seq > batch_end`), `on_timeout` extern C | `fire` kept byte-identical; `on_timeout` deleted (the loop calls `fire`) | S2 |
| timer_ev.rs:771-818 | `add_source`/`remove_source`: `ev_ctl(poll_ev)` on first/last source | `poll_ev_added` kept only as "any source registered" for exit-on-empty (sec. 2.1); no libevent call | S2 |
| timer_ev.rs:823-836 | `add_io`: same `ev_ctl(poll_ev)` | same as above | S2 |
| timer_ev.rs:889-893 | `on_poll` extern C -> `dispatch_ready` | deleted; the loop calls `dispatch_ready` with the events of its own blocking poll | S2 |
| timer_ev.rs:894-921 | `dispatch_ready`: zero-timeout `poll`, NEVENT growth (epoll.c 508-518) | split: the blocking poll moves to the loop; the readiness mapping and NEVENT growth are kept byte-identical | S2 |
| timer_ev.rs:1010-1043 | `free_events` (1 unsafe), `release_base`, `Drop for Bridge` | `free_events` deleted; `release_base` = registry removal (called by `event_base_free`); Drop keeps only the registry retain | S2 |
| timer_ev.rs:1045-1105 | `FdWatch::new(base,..)`, `IoWatch::new(base,..)` | unchanged | - |
| utils_ev.rs:31-151 | `evhelpers`: `evbase_unique_ptr`/`event_unique_ptr`/`evhttp_unique_ptr = EvOwned<..>`, `EvFree`, `EvOwned::{new,reset}` (`unsafe fn`, pinned by the doctests at 96-102) | kept; `T` is the evcompat type; `free_old` passes the `NonNull` to the deleter (no `as_mut`, -1); `evhttp_unique_ptr`/`EvhttpDeleter` become `[no-equivalent]` (no evhttp since RW-31d; unused, grep shows no user) | S2 |
| utils_ev.rs:160 | `use tr_libevent_sys::*` | evcompat | S2 |
| utils_ev.rs:176-205 | deleters: `Bridge::release_base` + `event_base_free`; `event_del` + `event_free`; `evhttp_free` (4 unsafe) | evcompat `event_base_free`/`event_free` (registry-owned, safe, sec. 2.6) | S2 |
| session_thread.rs:3, 182 | `use tr_libevent_sys::*` | removed | S2 |
| session_thread.rs:204-399 | evthread lock/cond/id callbacks, `init_evthreads_once` (9 unsafe: 6 `unsafe extern "C" fn`, 3 blocks) | deleted; the `//|` lines stay under `[no-equivalent: libevent threading; the Rust loop needs no lock callbacks (RW-31f)]` | S2 |
| session_thread.rs:403-411 | `make_event_base`: `tr_evthread_init` + `event_base_new` (1 unsafe) | `EvLoop::new()` (evcompat base owned by the session thread) | S2 |
| session_thread.rs:418-431 | `tr_evthread_init` (`Once`) | kept as a no-op entry (called by daemon.rs:803, timer_test.rs:48, port02c_timer_regress.rs:38, rw31c_*, dht_test): tests unmodified | S2 |
| session_thread.rs:459-467 | `work_queue_event_ = event_new(base, -1, 0, on_work_available_static, Arc ptr)` (1 unsafe) | none: the bridge's work channel | S2 |
| session_thread.rs:510-532 | Drop: `event_base_loopexit` x2 (2 unsafe), BUG-84 order (session_thread.013) | `LoopHandle::loopexit()` x2 (internal 0-delay timer + wake), same order, BUG-84 unlock kept | S2 |
| session_thread.rs:547-551, 774-776 | `event_base()` returns `*mut event_base` | returns the evcompat pointer (same identity as today) | S2 |
| session_thread.rs:568-579 | `queue`: push + `event_active(work_queue_event_)` (1 unsafe) | `handle.post(func)` = mpsc send + activate Work + wake if off-loop | S2 |
| session_thread.rs:615-674 | `session_thread_func`: `event_base_once(ToggleLooping)`, `event_base_loop(NO_EXIT_ON_EMPTY)`, `event_base_loop(0)` (4 unsafe incl. the extern C ToggleLooping) | `handle.post(toggle_looping)` (event_base_once with NULL tv activates at once, event.c:2051ff), `loop.run(EVLOOP_NO_EXIT_ON_EMPTY)`, `loop.run(0)`; `libc::signal(SIGPIPE)` (621) stays | S2 |
| session_thread.rs:679-713 | `on_work_available_static` extern C (1 unsafe) + `on_work_available` (steal, then run) | the loop's Work activation: `rx.try_iter().collect()` then run in order (same steal semantics) | S2 |
| session_thread.rs:750-772 | `Shared { work_queue_: Mutex<VecDeque> }`, `work_queue_event_`, `evbase_` fields | `work_queue_` replaced by the bridge channel; `evbase_: EvLoop`; Drop order kept (session_thread.012) | S2 |
| shim/conc.rs:68-69, 104-126 | `Mutex::lock_raw/unlock_raw/try_lock_raw` (3 `unsafe fn`; only user: test 721-735) | Q3: keep (shim is outside the count; its test stays), or delete with an OWNER waiver for the test | S2 |
| shim/conc.rs:285-294 | `RecursiveMutex::lock_raw/unlock_raw/try_lock_raw` (only users: session_thread.rs:233, 239, 250) | deleted | S2 |
| shim/conc.rs:248, 328-334 | `RecursiveRawGuard = Guard<Arc<RecursiveMutex>>` | stays: it is the safe session guard since UNS-02; it has no raw part left (the plan's "RecursiveRawGuard raw parts" is stale text) | - |
| shim/mod.rs:29 | re-export `RecursiveRawGuard` | unchanged | - |

### 1.2 Users of the base (session thread side)
| file:line | what | replacement | stage |
|---|---|---|---|
| session.rs:1966-1972 (A98:1967-1973) | `tr_session::event_base(&mut self) -> *mut tr_libevent_sys::event_base` | type path to evcompat (S2); receiver to the registry lookup (S4c) | S2, S4c |
| session.rs:1940-1962 (A98:1941-1963) | `queue_session_thread`/`run_in_session_thread`: `(*this).session_thread_.as_deref_mut()` (2 unsafe; R1, item 3, DEV session.052/.053) | `SessionLoops::get(this as usize)` (registry, no deref of the session), then `handle.post`/`handle.run` | S4c |
| session.rs:2018-2026 (A98:2019-2027) | `unique_lock(this: *const)`: `addr_of!((*this).session_mutex_)` (1 unsafe; item 3, DEV session.051) | the registry entry also holds the `Arc<RecursiveMutex>` clone | S4c |
| session.rs:3799 (A98:3800) | `use tr_libevent_sys::*` | evcompat | S2 |
| session.rs:4524-4590 (A98:4525-4591) | BoundSocket ctor/dtor = the C93 "driver range" (was 4476-4516 when RW-31c was planned; review/session.md:18 SESSION-B1 names BoundSocket there). Only 4539 (A98:4540) `evbase: *mut tr_libevent_sys::event_base` refers to libevent; 4564 `FdWatch::new` | type path only | S2 |
| session.rs:200-225, 916-917 | `onCanRead` closure form, `ev_: Option<FdWatch>`, `udp4_event_`/`udp6_event_` | unchanged | - |
| session.rs:5413, 5678 | `self.event_base()` (emplace_listener), `(*this).event_base()` (lpd create) | unchanged (5678 keeps its block; S4c may switch it to the registry) | - |
| session.rs:8339 (A98:8413) | `EvTimerMaker::new(session_thread...event_base())` | unchanged | - |
| session.rs:8354-8420 (A98:8428-8494) | `this_ptr = Box::into_raw(..)` | one statement after 8420 (A98:8494): `SessionLoops::register(this_ptr as usize, handle, session_mutex_.clone())`; removal in `tr_session_thread_impl::drop` after the join (sec. 2.5) | S4c |
| session.rs:6866-6870 (A98:6867-6871) | `tr_sessionClose`: `(*session).am_in_session_thread()` (1 unsafe) | optional: registry form | S4c (optional) |
| rpc_conn.rs:10-11, 21, 29, 257-300, 441-447 | `HttpServer { base: *mut event_base }`, `FdWatch::new(base,..)`, `EvTimerMaker::new(base)`, `IoWatch::new(base,..)` (coord-97 "rpc_conn.rs bridge base") | unchanged except the import at 29: the bridge base IS the loop now | S2 |
| rpc_server.rs:2244-2248 | `(*self.session).event_base()` (1 unsafe) | registry lookup | S4c |
| rpc_server.rs:636-650 | `debug_assert_session_thread`: `(*session).session_thread_.as_deref()` (1 unsafe) | registry `am_in_loop_thread` | S4c |
| rpc_server.rs:2138 | `(*self.session).timerMaker().create__2(..)` (1 unsafe) | `EvTimerMaker::new(handle.base())` from the registry (same maker semantics) | S4c |
| rpc_server.rs:578, 580, 703, 711, 2353 | `SessionWeak` Send/Sync, sessionId/settings read, `unique_lock` | 578/580/703/711 stay (session data, RW-17); 2353 via registry with the session mutex (optional, item 3) | S4c (2353) |
| peer_io.rs:36 | `use tr_libevent_sys::*` (EV_READ/EV_WRITE names) | evcompat | S2 |
| peer_io.rs:1151-1166 | `(*self.session_).event_base()` (1 unsafe) + `IoWatch::new` | registry lookup (-1) | S4c |
| tr_udp.rs:30-31 | `use tr_libevent_sys::*` (EV_READ) | evcompat | S2 |
| tr_udp.rs:63-68 | `watch_udp_socket`: `FdWatch::new((*session).event_base(), sock, closure -> event_callback(fd, EV_READ, session))` (1 unsafe) | registry lookup; closure calls `on_readable(session, fd)` | S4b, S4c |
| tr_udp.rs:69-79 | `event_add_or_close` (BUG-43b, DEV tr_udp.116) | unchanged semantics, folded into the RS-12 twin helper | S4b |
| tr_udp.rs:205-330 | `unsafe extern "C" fn event_callback(s, type, vsession)` (RS-12: `match` on the first bytes, `if let` for dht_/announcer_udp_) | plain fn `on_readable(session: *mut tr_session, s)` with the RS-12 `match`; the `TR_ASSERT(type == EV_READ)` line becomes `[no-equivalent]` | S4b |
| tr_udp.rs:410-520 | `tr_udp_core::new`: the v4 and v6 blocks (watch_udp_socket + event_add_or_close at 428-431, 507-510) | RS-12 `open_udp_socket(family)` twin helper shared by both families | S4b |
| tr_udp.rs:703-704, 730-736 | tests: `sys_event_add(&event_unique_ptr::default())`, `bug43b_event_add_failure_closes_and_resets_the_socket` | unmodified (evcompat `event_unique_ptr`) | - |
| tr_lpd.rs:20-21, 190 | `use tr_libevent_sys::*`, `evutil_socket_t` | evcompat (`evutil_socket_t` stays from shim::sys) | S2 |
| tr_lpd.rs:546, 574, 653-681, 718, 1379-1381 | `event_base: *mut event_base` parameters | unchanged | - |
| tr_lpd.rs:896-902 | `FdWatch::new(event_base, sock, closure { unsafe { event_callback::<p>(fd, EV_READ, this) } })` | closure calls `(*this).onCanRead(p)` directly (RS-12 Add) | S4b |
| tr_lpd.rs:957-972 | `pub unsafe extern "C" fn event_callback<const ip_protocol>` (decl + deref) | deleted; `//|` lines under `[deviation]` (the FdWatch closure is the event callback) | S4b |
| tr_lpd.rs:1482-1483 | test `sys_event_add_ignores_a_null_event` | unmodified | - |
| watchdir_inotify.rs:41-43, 96, 169, 215-230, 475, 483, 520 | `FdWatch`, `use tr_libevent_sys::event_base`, `evbase: *mut event_base` | import at 43 only (B99 changed line 193 in place) | S2 |
| watchdir_generic.rs | comment only | - | - |
| sys_net.rs:8, 40-49 | `use tr_libevent_sys::*`; `#[cfg(test)] sys_event_add(&event_unique_ptr)` calls `event_add` (1 unsafe) | evcompat; `event_add` is the safe registry form (block needless, kept or removed in S4) | S2 |
| net.rs:1401 | `use tr_libevent_sys::*` (no name used in code; grep of non-comment lines finds none) | removed | S2 |
| announcer_http.rs:36 | `use tr_libevent_sys::*` (no name used; B99 edits 12 other lines) | removed | S2 |
| shim/sys.rs:17-18 | `evutil_socket_t` (Rust alias) | unchanged | - |
| announcer_udp.rs:1808 (B99 rewrote the line in place) | inline `libc::getaddrinfo` + `gai_strerror` + `freeaddrinfo` guard (1832) + `from_sockaddr((*info).ai_addr)` (1841) | `sys_net::sys_getaddrinfo` (D-10303 follow-up) | S4d |
| tr_dht.rs:1400-1470 | inline `getaddrinfo`, `from_sockaddr`, `ai_next`, `freeaddrinfo` (1425, 1453, 1462, 1468) | `sys_getaddrinfo` | S4d |

### 1.3 Daemon (UNS-19 rest homes, PLAN RW-31f Status line 316; numbers there are of C87, re-located here)
| file:line | what | replacement | stage |
|---|---|---|---|
| daemon.rs:16 | `use tr_libevent_sys::*` | `use libtransmission::utils_ev::evcompat::*` | S2 |
| daemon.rs:105-131 | `EventBase { base }`: `event_base_new` 114, `event_base_dispatch` 122, `event_base_free` 129 (3 unsafe; plan: 118, 126, 133) | S2: evcompat names; S4a: the needless blocks go (evcompat is safe) and `run()` uses the loop owner directly | S2, S4a |
| daemon.rs:133-144 | `TimerEvent` Drop: `event_del` + `event_free` (1 unsafe; plan 144-145) | S4a: production status tick becomes an `EvTimerMaker` repeating timer; `TimerEvent` kept for the in-crate tests | S4a |
| daemon.rs:167-193 | `StopHandle { requested, waker }`, `request`, `request_deferred` (DEV daemon.257, .259) | unchanged (Fix A stays, coord-97:20); comments at 646 and 1105 reworded (coord-97:20, S5 review N3) | S4a (comments) |
| daemon.rs:633-643 | `unsafe extern "C" fn periodic_update_cb(.., arg)` deref (plan 632-633) | S4a: body moves to a safe `status_tick(rt)`; production closure and the test-support extern C both call it | S4a |
| daemon.rs:645-651 | `on_rpc_callback` StopHandle deref | stays (RW-17, D-9303) | - |
| daemon.rs:800-806 | `tr_evthread_init(); EventBase::new()` (DEV daemon.258) | `tr_evthread_init` is a no-op from S2; DEV daemon.258 withdrawn | S2 |
| daemon.rs:884-929 | `run()`: `EvTimerMaker::new(base)` for the watch dir (896), `event_new(base, -1, EV_PERSIST, periodic_update_cb, self)` (910), `event_add(1 s)` (919), `dispatch` (925) (plan 885, 894) | S2: evcompat names, unchanged code; S4a: repeating timer + `loop.run(0)` | S2, S4a |
| daemon.rs:1027-1189 | in-crate tests (`stop_after_base_is_freed_is_a_noop`, `stop_from_another_thread_ends_the_loop`, `rpc_stop_takes_effect_at_the_next_status_tick`, `stop_racing_teardown_is_harmless`) using `EventBase`, `event_base_once`, `event_new(.., periodic_update_cb, ..)`, `event_add`, `SigGuard::new(base.base, ..)` | unmodified (evcompat names; `EventBase`, `TimerEvent`, `periodic_update_cb`, `SigGuard::new(base, ..)` keep their signatures) | - |
| daemon_posix.rs:5-8 | header text ("epoll fd is one libevent EV_READ|EV_PERSIST event") | reworded | S4a |
| daemon_posix.rs:18 | `use tr_libevent_sys::*` | evcompat | S2 |
| daemon_posix.rs:81-87 | `SigState { .., base: *mut event_base, rt: *const DaemonRt }` | `base` field gone (S4a) | S4a |
| daemon_posix.rs:91-121 | `poll_fd_cb` extern C (decl, `&mut *arg`, `&*state.rt`) + `event_base_loopexit(state.base)` 119 (plan 92, 94, 96, 119) | FdWatch-style closure on the daemon loop owning the `SigState` (no extern C, no `*mut c_void`); stop = same-thread `loop.loopexit()` | S4a |
| daemon_posix.rs:125-148 | `SigGuard { ev: *mut event, state: NonNull<SigState> }` Drop: `event_del`/`event_free` 134-137, `Box::from_raw` 146 (plan 135-136) | the watch handle owns the state (Box inside the closure), dropped before the loop | S4a |
| daemon_posix.rs:179-193 | `SigGuard::new(base, ..)`: `as_ref` 182, `event_new` 184, `event_add` 189 (plan 184, 189) | keeps the signature for the tests; body registers the watch | S4a |

### 1.4 Tools, build wiring, vendor, scripts
| file:line | what | replacement | stage |
|---|---|---|---|
| tools/difftest/src/lib_dht.rs:18, 121, 165, 183, 188 | `use tr_libevent_sys::*`; `*mut tr_libevent_sys::event_base`; `event_base_new`, `event_base_loop(ONCE|NONBLOCK)`, `event_base_free` | evcompat (`libtransmission::utils_ev::evcompat`) | S2 (import/type), S3 (Cargo) |
| tools/difftest/Cargo.toml:12 | `tr-libevent-sys` dep | removed | S3 |
| crates/libtransmission/Cargo.toml:25 | dep | removed (mio stays, 18-20) | S3 |
| crates/daemon/Cargo.toml:15 | dep | removed | S3 |
| Cargo.lock:143, 153, 251, 550-556 | lock entries; `cmake` crate used only by tr-libevent-sys (awk over Cargo.lock) | regenerated; `cmake` drops out | S3 |
| vendor/cmake | only user tr-libevent-sys (`bindgen` stays: other sys crates use it) | removed by the `cargo vendor` regeneration | S3 |
| crates/tr-libevent-sys/ (Cargo.toml, build.rs, src/lib.rs, tests/link.rs) | the crate; builds upstream/third-party/libevent with CMake (build.rs:104) | deleted (one path per command); link.rs: sec. 3.4, Q3 | S3 |
| scripts/miri.sh:26, 42 | `ls $b/tr-libevent-sys/*/out/lib/libevent_*.a` | entry removed (else `ls` fails) | S3 |
| scripts/asan-leaks.py:27 | `tr_libevent_sys` in the sys-crate list | entry removed (411 regex harmless, kept) | S3 |
| docker/daemon/Dockerfile.dockerignore:34-49 | `upstream/third-party` included | optional: exclude `upstream/third-party/libevent` | S3 (optional) |
| tools/difftest/cpp/build*.sh, driver_lib.cc | the C++ reference links upstream's libevent | unchanged (reference oracle) | - |
| tools/depgraph/depgraph.py | mentions libevent | unchanged (doc tool) | - |

### 1.5 Tests that use libevent names (all keep their bodies; sec. 3.4 lists the changed lines)
`use tr_libevent_sys..` at: timer_test.rs:16, port02c_timer_regress.rs:25, port02c_ev_adapter.rs:5, test_fixtures.rs:33,
watchdir_test.rs:37, dht_test.rs:57, announcer_udp_test.rs:52, handshake_test.rs:45, rw31c_bridge_io.rs:12,
rw31c_listener.rs:17, rw31c_peer_io.rs:23, rs03_peer_wire_golden.rs:19, rw31d_conn_core.rs:20, bug83_regress.rs:14.
Path-qualified in a body: watchdir_test.rs:220 (`*const tr_libevent_sys::timeval`), lpd_test.rs:217 (return type).
libevent calls in bodies: port02c_timer_regress.rs 21 (incl. raw `EV_WRITE` events 574-591, 631-656, 698-736,
787, 853-878, 977-996, 1174), test_fixtures.rs:240 (`waitFor__3`), timer_test.rs:50, 1050, watchdir_test.rs:119-244,
dht_test.rs:923, 934, announcer_udp_test.rs:312, rw31c_bridge_io.rs:35, rw31c_listener.rs:99,
crates/tr-libevent-sys/tests/link.rs (3 tests).

## 2. Target design

### 2.1 The loop (timer_ev.rs Rust-only bridge section; `Bridge` keeps its name)
- Ownership: `EvLoop` (owner; holds the `Box<event_base>` registry slot) and `LoopHandle = Arc<Bridge>` (Send + Sync).
  The `Poll` sits in `Bridge.poll: Mutex<Option<(Poll, Events)>>`; `run()` takes it out for the whole run and puts it
  back at the end, so no lock is held across `epoll_wait`, and a second concurrent or re-entrant run finds `None` and
  returns -1 (libevent: "reentrant invocation", event.c event_base_loop prologue).
- `run(flags) -> i32` is a Rust transcription of event.c:1923-2025 (C lines as plain comments, as the bridge already
  does for epoll.c at timer_ev.rs:617-621; not a `//@ upstream` 1:1 section, because this is our design, D-697):
  ```
  got_term = false; loop_thread = current
  loop {
    if got_term { break }                                         // event.c:1960-1963
    timeout = if work_pending || flags & NONBLOCK { 0 }           // event.c:1970-1979
              else { earliest live heap deadline - now }          // (None = infinite); sleep_until = that deadline
    if !(flags & NO_EXIT_ON_EMPTY) && !have_events && !work_pending { ret = 1; break }   // event.c:1981-1986
    poll.poll(events, timeout)   (EINTR = empty; other error: ret = -1, break)           // event.c:1992-1998
    n = 0
    pass: (a) Work, if signalled before the poll returned        // activated first (event_active at queue time)
          (b) dispatch_ready(events)  (sources in epoll report order, DEV timer_ev.008)  // evsel->dispatch activations
          (c) fire()  (due timers in (deadline, seq) order; internal once/loopexit timers among them)  // timeout_process
          (d) Work again while signalled during (a)-(c)          // event_active during processing appends at the tail
    if flags & ONCE && !work_pending && n != 0 { break }          // event.c:2005-2009
    if n == 0 && flags & NONBLOCK { break }                       // event.c:2011-2012
  }
  ```
  `have_events` = a live armed timer (incl. internal ones) or any source registered (as today `poll_ev_added`, which
  stays added while any source exists, timer_ev.rs:822).
- Timers: the `BinaryHeap<(Instant, seq, id, gen)>`, `arm_at`, `compact`, `fire` (1 ms due_by, round boundary
  `seq > batch_end`, persistent `next = deadline + every`, `now + every` when behind) move unchanged. The libevent
  timer event (one per bridge, re-armed to the earliest deadline) is replaced by the poll timeout computed from the same
  heap. mio 1.2.5 rounds the timeout up to whole ms (vendor/mio/src/sys/unix/selector/epoll.rs:49-56), as libevent's
  epoll backend does (evutil_tv_to_msec_), so wake granularity is equal. Lateness can only drop: today the bridge timer
  is added relative to libevent's cached loop time, then woken through two epolls.
- Cross-thread: arm/disarm/add/remove/set_armed keep the `state` mutex and the "wait while another thread runs that
  callback" Condvar (timer_ev.rs:676-683). New: after an `arm` from a thread that is not the loop thread, wake the loop
  iff the new deadline is earlier than `sleep_until` (libevent notifies only when the new timer becomes the heap top,
  event.c event_add_nolock_ `notify` rule + EVBASE_NEED_NOTIFY). Source registration needs no wake (epoll sees a new
  registration inside a running `epoll_wait`).
- Work: `post(f)`: `work_tx.send(f)`; if `work_signalled.swap(true)` was false and the caller is off the loop thread,
  `waker.wake()`. The loop's Work step: `work_signalled.store(false)`, then `rx.try_iter().collect::<Vec<_>>()` and
  run in order (= on_work_available's steal, session_thread.rs:701-710). Coalescing = libevent's event_active on an
  already-active event being a no-op.
- Exit: `loopexit(tv)` arms an internal one-shot timer (delay tv, 0 for NULL) whose callback sets `got_term`; from
  another thread it wakes the loop. This is libevent's own mechanism (event_loopexit_cb, event.c:1830-1833, scheduled by
  event_base_once), so "the pass in progress completes; callbacks activated in that pass still run; a same-thread
  loopexit gets one more pass in which the exit timer fires" stays as today.
- One `mio::Waker` per Poll (token `usize::MAX` reserved; source tokens are `st.seq`, never that value). The Waker is a
  field of the Arc'd bridge, so a wake after the loop ended writes to an eventfd nobody polls (harmless).

### 2.2 Session thread (session_thread.rs)
Same shape and order as upstream: constructor makes the loop, spawns the thread, the thread posts `toggle_looping`
first (upstream `event_base_once(.., NULL tv)` activates at once), runs `run(EVLOOP_NO_EXIT_ON_EMPTY)`, then `run(0)`,
then `toggle_looping`. Drop: `is_shutting_down_ = true`; `loopexit(None)`; wait up to `Deadline` (5 s) for
`!is_looping_`; release the lock (BUG-84, session_thread.013); second `loopexit`; join; drain and drop what is left in
the channel on the dropping thread (session_thread.012). `queue` = `post`; `run` = inline when on the loop thread else
`post`. The trait gains `fn handle(&self) -> LoopHandle` (used by the registry, sec. 2.5). All `//|` lines stay; the
libevent lines get `[deviation: session_thread.0NN]` or `[no-equivalent: ..]` markers. Unsafe 21 -> 2 (the
`libc::signal` at 621 and the test's AssertSend at 836).

### 2.3 fd watches
`FdWatch` (persistent READ, re-registered after each callback for level behaviour, timer_ev.rs:959-963) and `IoWatch`
(one-shot READ/WRITE, libevent order rules timer_ev.rs:930-950) are unchanged; only the caller of `dispatch_ready`
changes (the loop instead of `on_poll`). The `Events` capacity growth (INITIAL_NEVENT 32 .. MAX_NEVENT 4096,
epoll.c:129-130, 508-518) is kept on the loop's own poll.

### 2.4 Daemon main loop without a libevent base (S2 evcompat, S4a native)
S2: daemon.rs and daemon_posix.rs change only their import lines; `EventBase` wraps an evcompat base, which is a bridge
loop, so the watch-dir timer and inotify watch (daemon.rs:896-897) and the signal Poll fd event run on the Rust loop.
S4a: `run()` arms a repeating 1 s `EvTimerMaker` timer whose closure calls `status_tick(rt)` (= periodic_update +
"if requested then request()", daemon.rs:636-642) and calls `loop.run(0)`; the signal Poll fd is a watch whose closure
owns the `SigState` and calls `loop.loopexit(None)` on a requested stop (same thread). In-crate tests keep `EventBase`,
`TimerEvent`, `periodic_update_cb` (now `status_tick` behind an extern C shim), `SigGuard::new(base, ..)`.

DEV daemon.257 loopexit race gone by construction (D-19029 (6)):
1. No thread but main can end the daemon loop: `StopHandle` (daemon.rs:173-176) holds an `AtomicBool` and the signal
   Poll's `Waker`; it has no field that names the loop or a base, so there is no cross-thread exit call to race with.
2. The exit is `loopexit` on the main thread inside the main loop's own watch callback (daemon_posix.rs:117-120 today,
   the same in S4a); the loop object is a local of `start()`, dropped by main after `run` returned (Live drop order,
   daemon.rs:155-165, 872-876). A freed loop cannot be reached from another thread because no pointer to it is published.
3. A late `StopHandle::request` (session thread via the deferred path, or a signal during teardown) writes the
   Waker's own eventfd, which stays open while the `DaemonRt` Box lives (it outlives the session thread's join inside
   `tr_sessionClose`): no use after free, no lost exit (the flag is read on the next status tick or watch callback).
4. The base no longer has a lock mode: the cross-thread rules of sec. 2.1 apply to every loop, so "lock-enabled
   daemon base" (DEV daemon.258) is not a condition any more.
Fix A (D-19041: RPC stop applied at the next status tick) stays unchanged.

### 2.5 Homed items and how each is resolved
| item | resolution | stage | unsafe |
|---|---|---|---|
| R1 (D-19054 (d), A98 S10 design sec. 8, code review A4): `&mut (*session).session_thread_` retag on the curl thread via queue_session_thread/run_in_session_thread (session.rs:1946, 1960) | `SessionLoops`: a registry `Mutex<Vec<(usize, LoopHandle, Arc<RecursiveMutex>)>>` keyed by the session address (the `for_base` pattern); register after `Box::into_raw` (session.rs:8420, A98:8494), remove at the end of `tr_session_thread_impl::drop`. `queue/run_in_session_thread(this, f)` look the handle up and `post` (Sync). The session's memory is not touched from the curl thread at all, so neither a Unique nor a SharedReadOnly retag happens there. Signatures stay `unsafe fn` (callers in A98/B99 files unchanged; `unused_unsafe` is allowed crate-wide, lib.rs:14) | S4c | -2 |
| RW-19 item 3 (D-19038 R3): run/queue/lock raw forms (DEV session.051/.052/.053) | run/queue as R1; `unique_lock(this)` from the registry's mutex clone (-1); `fetch` (.100, session.rs:3119) and `set_global_address` (.101, :3010) reach session data (web_, ip_cache_) and stay: Q1 | S4c | -1 |
| RW-19 item 1: mediators keep `*mut tr_session` (web, ip_cache, port_forwarding, lpd, dht, alt_speeds, queue; session.rs:258-838, 32 `(*self.session_)` sites in session.rs) | not by the driver: a per-call context means changing the callback signatures of 8 mediator traits and their users in web.rs, ip_cache.rs, port_forwarding.rs, tr_lpd.rs, tr_dht.rs, session_alt_speeds.rs, torrent_queue.rs (tracks A/B files). RW-31f delivers the prerequisites (all driver callbacks are Rust closures run with no lock held; the registry gives any thread the loop without the session). Q1 | - | - |
| RW-19 item 12: announcer's stored `*mut tr_session` (UNS-06 rest, D-19027; announcer.rs, 67 unsafe) | same as item 1: Q1 | - | - |
| UNS-19 rest homes (D-9303, PLAN-units-unsafe.md:179) | libevent calls in daemon.rs/daemon_posix.rs: S2 (names), S4a (removed). `tr_session*` unsafe fns, `SessionRef::as_ref`, `run_in_session_thread`, `on_rpc_callback` deref stay with RW-17 | S2, S4a | -14 |
| UNS-02 "keep lock_raw family unsafe until RW-31f" (PLAN-units-unsafe.md:21) | RecursiveMutex raw API deleted; Mutex raw API Q3 | S2 | shim (not counted) |
| D-6931 SESSION-B13 lock callbacks / BUG-15a rest | the evthread lock callbacks are deleted with libevent threading | S2 | in session_thread -19 |
| RS-12 driver spots (D-10017, B94 notes 23-24) | tr_udp `event_callback` -> `on_readable` with the `match`; `watch_udp_socket`/`event_add_or_close`/`FdWatch` in `tr_udp_core::new` -> `open_udp_socket(family)` twin; tr_lpd `onCanRead` closure + registration in `initImpl` | S4b | -3 |
| coord-97: the 8 rpc_server.rs unsafe "where the base goes" | 644, 2138, 2246 via the registry (-3); 2353 optional via the registry mutex (-1); 578, 580, 703, 711 stay (RW-17) | S4c | -3..-4 |
| coord-97 / D-10303: getaddrinfo at announcer_udp.rs:1808 and tr_dht.rs:1425 | `sys_getaddrinfo` with two additions in sys_net.rs:1796 (bytes name instead of `&str`, so a non-UTF-8 host is passed as today; a `protocol` hint, so announcer keeps `IPPROTO_UDP`); the existing unsafe of sys_getaddrinfo is reused (no new keyword). `gai_strerror` stays at the callers | S4d | -7 |
| coord-97: rpc_conn.rs bridge base (29, 260, 283) | it is the plain loop after S2; no edit beyond the import | S2 | 0 |
| coord-97:20 stale comments daemon.rs:646, 1105 | reworded in S4a | S4a | 0 |

### 2.6 `evcompat` (utils_ev.rs, Rust-only section at the end; test-support API, production-visible because the daemon and difftest use it)
- Types: `event_base`, `event` (opaque, registry-owned: the pointer is a key, never dereferenced), `timeval = libc::timeval`,
  `event_callback_fn = Option<unsafe extern "C" fn(evutil_socket_t, c_short, *mut c_void)>`, constants
  `EV_TIMEOUT/EV_READ/EV_WRITE/EV_PERSIST/EV_ET` and `EVLOOP_ONCE/NONBLOCK/NO_EXIT_ON_EMPTY` as `u32` (the bindgen types,
  so `as i16`/`as c_short`/`as i32` casts in tests compile unchanged). The S1 worker copies the exact signatures from the
  generated `target/linux/.../tr-libevent-sys-*/out/bindings.rs`.
- Functions (safe unless noted): `event_base_new`, `event_base_free` (registry removal = `Bridge::release_base`),
  `event_base_loop(base, flags)` / `event_base_dispatch` (= `run`), `event_base_loopexit(base, tv)`,
  `event_base_once(base, fd, what, cb, arg, tv)`, `event_new` (fd events = an io source; persistent ones re-arm after
  the callback; timer events = a bridge timer), `event_add(ev, tv)`, `event_del` (waits for a running callback on
  another thread, as libevent's blocking event_del), `event_free`, `event_active`. The only unsafe is calling the C-ABI
  callback pointer (+1). Safe functions keep the tests' `unsafe {}` blocks compiling (`unused_unsafe` allowed:
  libtransmission lib.rs:14, daemon lib.rs allow list).
- `EvOwned::new/reset` stay `unsafe fn` (the compile_fail doctest at utils_ev.rs:96 pins it).
- Not provided: evbuffer, evhttp, evutil C functions (no remaining caller; handshake_test only names them in `//|` lines).

### 2.7 Order of effects
Equal to today in every pass: Work activated before the poll returned, then sockets in epoll order, then due timers in
(deadline, arming) order, then work activated during the pass; timers armed in a callback wait for the next round;
`loopexit` completes the pass. Deviation rows are named in sec. 6 (internal once timers share the heap; no cached loop
time). Cross-thread wake: libevent notifies on every cross-thread add that changes the heap top or the epoll set; the
loop wakes on an earlier deadline or new work, and epoll itself sees new registrations: same observable timing.

### 2.8 What RW-31f does not do
Items 1, 12 and the data part of item 3 (sec. 2.5); renaming `RecursiveRawGuard`; making the `unsafe fn` callers of
queue/run/unique_lock safe (their blocks remain, counted, until a rustify unit removes them across tracks).

## 3. Test-first plan (D-697)

### 3.1 Existing tests that pin the old driver (all must pass unmodified at every stage; counts are test items)
- timer_test.rs: 29 (14 upstream TEST_F, 16 RW-31b goldens RW31_*: deadline order, start-order ties, interleave,
  stop/restart, set-from-callback, current-time arming, fd-watch level trigger and drop, cross-thread start, drop waits
  for running callback, stale-entry compaction via `Bridge::for_base`/`queued_for_test`, drop of last timer/watch while
  the loop runs a callback).
- port02c_timer_regress.rs: 19 (libevent's own regress.c/regress_et.c/regress_minheap.c cases: timeouts, persistent
  timeouts and jumps, read re-add in callback, remove timeout, event_base_once, heap fire order, del-wait, simple read,
  simple write, persistent and combined read/write) and port02c_ev_adapter.rs.
- rw31c_bridge_io.rs 5, rw31c_listener.rs 5, rw31c_peer_io.rs 12, rw31c_watchdir.rs 5, rs03_peer_wire_golden.rs.
- rw31d_conn_core.rs 16, rw31d_conn_extra, rw31d_evhttp_conn, rw31d_close_flush, rw31d_web_listener, rw31d_rpc_http (the
  HTTP server on the bridge), bug83_regress.rs 4, watchdir_test.rs, lpd_test.rs 4, dht_test.rs 17,
  announcer_udp_test.rs 17, handshake_test.rs 17 (all through `waitFor__3`/`event_base_loop`).
- session_thread.rs:802-868 `p6_session_thread_tests` 3 + the 2 doctests at 85-101; cache_session_thread_test.rs (A98,
  13); bug15a, bug72, bug80, bug80b, rw18, c30, torrent_magnet tests that queue/run on the session thread.
- utils_ev.rs doctests 96-102 (compile_fail and ok); shim/conc.rs `raw_lock_unlock_across_calls` (721-735);
  b67_sh_golden.rs:1086-1114 (CondvarAny wait_any).
- Daemon: daemon.rs:1027-1189 (4 in-crate stop/base tests), crates/daemon/tests rw31e_daemon.rs 6, uns19_daemon.rs 2,
  rw25_daemon.rs 7, bug89_daemon.rs 1, bug50b_writers.
- crates/tr-libevent-sys/tests/link.rs 3 (evbuffer_round_trip, zero_timeout_timer_fires_once, evhttp_new_succeeds).
- Measurements (not tests): timer lateness (C69 method, ci-logs/C69-timer-compare.txt: base p50 -0.22 / p90 1.85 /
  p99 8.98 / max 77.3 ms) and bandwidth pulse interval (C77 rw13a experiment: p50 500.3 ms, max 1012 ms).

### 3.2 S0 goldens (new; written and passing on the old code first)
Two cases files, each included by small adapter modules (the port02c pattern): in S0 one instance with
`use tr_libevent_sys::*` (real libevent); S1 adds a second instance on evcompat; the cases files never change.
Timing bounds use `test_deadline_scale()` (k). Each golden names a mutation of the base that it kills (libevent C is
the vendored `upstream/third-party/libevent`, built from source by crates/tr-libevent-sys/build.rs:104; mutations are
applied in a scratch worktree only, never committed).

`tests/rw31f_loop_cases.rs` (libevent-subset API, base made after `tr_evthread_init` as in timer_test.rs:47-50):
| id | golden | mutation that kills it |
|---|---|---|
| L1 | `event_base_loop(base, EVLOOP_NONBLOCK)` on an empty base returns 1; with one far timer pending returns 0 | event.c:1984 `retval = 1` -> `0` |
| L2 | `EVLOOP_ONCE|EVLOOP_NONBLOCK` (waitFor's pass) runs every active callback and the ones they activate, then returns 0 | event.c:2007-2009 ONCE `done = 1` removed and :2011 NONBLOCK exit removed (loop never returns: watchdog) |
| L3 | `event_active` e1, e2, e3 run in that order; e2 activates e4, which runs in the same pass after e3 | event.c:3393 `TAILQ_INSERT_TAIL` -> `TAILQ_INSERT_HEAD` |
| L4 | a readable persistent fd event and an expired timer, both ready at one dispatch: fd callback first | event.c:2003 `timeout_process(base)` moved above :1992 dispatch |
| L5 | `loopexit(NULL)` inside a callback: the other callbacks active in that pass still run; the loop returns 0; an fd made readable in that callback is served in the extra pass | event.c:1833 `event_gotterm = 1` -> `event_break = 1` |
| L6 | `loopexit(NULL)` from another thread ends a `NO_EXIT_ON_EMPTY` loop blocked with no events within 1 s x k | session_thread.rs:374 `evthread_set_lock_callbacks` skipped (base not notifiable: watchdog) |
| L7 | `event_base_once(EV_TIMEOUT, tv NULL)` runs exactly once, in the first pass | event.c event_base_once: the `activate = 1` branch for a NULL/zero tv removed |
| L8 | `event_base_loop(base, 0)` returns 1 at once when empty, and returns only after the last one-shot timer fired | event.c:1981 `0==(flags&EVLOOP_NO_EXIT_ON_EMPTY)` negated |
| L9 | zero-timeout timer fires once (body of link.rs `zero_timeout_timer_fires_once`, byte-identical) | event.c:3181 `timeout_process` returns at entry |
| L10 | `event_del` from another thread while the event's callback runs returns only after the callback returned | session_thread.rs:374 skipped (no lock: event_del does not wait) |

`tests/rw31f_thread_cases.rs` (session thread and bridge, through `tr_session_thread`, `EvTimerMaker`, `FdWatch`):
| id | golden | mutation that kills it |
|---|---|---|
| T1 | closures queued from 4 threads keep per-thread FIFO order and run on the loop thread | session_thread.rs:706 `for func in work_queue` -> `.into_iter().rev()` |
| T2 | a closure running on the loop queues B and arms a 0 ms timer: order A, B, timer (B in the same pass, timer next round) | session_thread.rs:577 `event_active` skipped when `am_in_session_thread()` (B never runs: watchdog) |
| T3 | Drop with 20 closures queued just before it: all run, in order, before Drop returns | session_thread.rs:701 steal only `pop_front()` |
| T4 | the last queued closure arms a 30 ms one-shot timer; Drop returns only after it fired (second loop, exit on empty) | session_thread.rs:669 second `event_base_loop` removed |
| T5 | Drop with an `FdWatch` still registered returns after the 5 s Deadline (second loopexit), not later than 8 s x k | session_thread.rs:530 second `event_base_loopexit` removed (watchdog) |
| T6 | a timer started from another thread while the loop sleeps on a 30 s timer fires within delay + 200 ms x k | session_thread.rs:374 skipped (no notify: fires after 30 s) |
| T7 | an `FdWatch` added from another thread to a loop blocked with no other event serves a readable fd within 200 ms x k | timer_ev.rs:786 `ev_ctl(&self.poll_ev, Some(None))` skipped |
| T8 | repeating 50 ms timer whose callback sleeps 10 ms: the 20th fire is at T0 + 1000 ms + one lateness, no cumulative drift | timer_ev.rs:742 `deadline + every` -> `now + every` |
| T9 | 200 rounds: closure queued from another thread to an idle loop runs within 50 ms x k each | session_thread.rs:374 skipped |

Registration: two lines in tests/mod.rs after 448 (A98: after 449; A98 adds `bug91_regress` at 402).
S0 also records the base measurements: C69 lateness histogram (200 runs, same load recipe) and the C77 pulse log, on
the S0 commit, as the reference for S2.

### 3.3 Tests added later
S1: the evcompat instances of both cases files; unit tests of the loop (take-out of the Poll, -1 on re-entrant run,
Waker coalescing, registry removal on `event_base_free`). S4c: R1 test: a curl-like thread queues 10 000 closures
while the loop thread holds `&mut tr_session` in a callback (Miri where session-less, ASan otherwise), and a registry
test (lookup after close returns None). S4d: DNS tests for the two call sites (numeric host, name with non-UTF-8 byte,
failure text with `gai_strerror`). S4a: none new (the 4 in-crate tests and rw31e_daemon cover the stop paths).

### 3.4 Test lines that change (each with its reason; no test removed)
| line | change | reason |
|---|---|---|
| the 14 `use tr_libevent_sys..` lines of sec. 1.5 | `use crate::utils_ev::evcompat::..` (same names) | the crate no longer exists (S2 changes the type, S3 deletes the crate) |
| watchdir_test.rs:220 | `*const tr_libevent_sys::timeval` -> `*const evcompat::timeval` | path-qualified type of the removed crate |
| lpd_test.rs:217 | return type `*mut tr_libevent_sys::event_base` -> `*mut evcompat::event_base` | same |
| rw31f_loop_cases.rs / rw31f_thread_cases.rs adapters (new in this unit) | the S0 instance's import line flips to evcompat in S2 | same; both instances keep running |
| crates/tr-libevent-sys/tests/link.rs | `zero_timeout_timer_fires_once` continues as L9 (byte-identical body); `evbuffer_round_trip` and `evhttp_new_succeeds` test the removed C library only | Q3 (OWNER ruling needed before S3) |
| shim/conc.rs:721-735 `raw_lock_unlock_across_calls` | unchanged if Q3 keeps `Mutex::lock_raw`; else needs a waiver | Q3 |
Daemon in-crate tests, difftest `lib_regress`, all test bodies: unmodified.

## 4. Stages

Common: every stage builds and passes its own tests alone; the COORD gates the batch (D-626). "Before A98" = codable
on port now and rebased onto A98's head second (D-647 pattern); "on A98" = coded on c8a872f2.

### S0 goldens on the old code
- Files: new `tests/rw31f_loop_cases.rs`, `tests/rw31f_thread_cases.rs`, `tests/rw31f_golden.rs` (adapters);
  tests/mod.rs after 448 (A98:449). Records: none but the base measurements.
- Outside C93: tests/mod.rs lines (D-647: port 449-450 / A98 450-451, insert only).
- A98/B99 files: tests/mod.rs (A98, different line). Before A98: yes.
- Unsafe: production 0; tests about +16 (libevent calls in unsafe blocks; one AssertSend for T1). Soundness: the
  cases take only owned values across threads.
- Risk: low; timing goldens flake under load: every bound scaled by k and measured at load < 20 (D-19005).

### S1 the loop beside libevent
- Files: timer_ev.rs:476-1105 (bridge section: add `EvLoop`, `run`, work channel, Waker, internal once timers,
  `got_term`; the libevent-driven paths stay byte-identical); utils_ev.rs new section after 224 (`evcompat` on native
  bases, distinct type from libevent's `event_base` while both exist); tests: evcompat instances of the S0 cases, loop
  unit tests; tests/mod.rs lines.
- Outside C93: timer_ev.rs 476-1105, utils_ev.rs 225-end (new), tests/mod.rs. Same lines on A98.
- A98/B99 files: none (mod.rs lines only). Before A98: yes.
- Unsafe: production +1 (C callback call in evcompat); tests 0.
- Risk: medium-low: the bridge file is shared with the live path; review checks the libevent path is unchanged
  (diff of 476-1105 shows only additions).

### S2 the flip
- Files and ranges (port / A98 where different):
  - C93: session_thread.rs whole (1-868); shim/conc.rs 68-69, 104-126 (Q3), 285-294; peer_io.rs:36; tr_lpd.rs:20;
    watchdir_inotify.rs:43; session.rs driver range 4524-4590 (A98 4525-4591), only 4539 (A98 4540);
    tools/difftest/src/lib_dht.rs 18, 121.
  - Outside C93 (D-647 needed): timer_ev.rs 97, 476-1105; utils_ev.rs 31-224 and the S1 section; session.rs 1968
    (A98 1969) and 3799 (A98 3800); sys_net.rs 8, 40-49; net.rs 1401; announcer_http.rs 36; rpc_conn.rs 29;
    tr_udp.rs 30; daemon.rs 16; daemon_posix.rs 18; test import lines of sec. 3.4 (timer_test.rs:16,
    port02c_timer_regress.rs:25, port02c_ev_adapter.rs:5, test_fixtures.rs:33, watchdir_test.rs:37 and 220,
    dht_test.rs:57, announcer_udp_test.rs:52, handshake_test.rs:45, rw31c_bridge_io.rs:12, rw31c_listener.rs:17,
    rw31c_peer_io.rs:23, rs03_peer_wire_golden.rs:19, rw31d_conn_core.rs:20, bug83_regress.rs:14, lpd_test.rs:217).
- A98/B99 files touched: session.rs (A98, B99), daemon.rs, announcer_http.rs, watchdir_inotify.rs, test_fixtures.rs,
  watchdir_test.rs, dht_test.rs (B99, single lines elsewhere). On A98.
- Unsafe: production -27 (session_thread.rs 21 -> 2, -19: evthread 9, make_event_base 1, event_new 1, event_active 1,
  loopexit 2, ToggleLooping 1, event_base_once 1, loops 2, on_work_available_static 1; `libc::signal` and the test's
  AssertSend stay; timer_ev.rs -3: ev_ctl, event_new block, free_events, 9 -> 6;
  utils_ev.rs -5: free_old deref, 4 deleter blocks, 7 -> 2); tests 0 (bodies unmodified; their blocks become needless
  but stay). No unsafe moved into helpers (D-685): the removed keywords had raw libevent calls or raw-pointer derefs;
  the replacements have none (registry keys are never dereferenced).
- Risk: high (every timer, socket, RPC and daemon path). Gate: full G-set (G0, GS all + u7, GRPC, GW, GPe, GL, GK, GA,
  GDC NO_CACHE), full ASan, hang loops 90 (sec. 5), lateness and pulse equal to the S0 measurements.

### S3 crate and wiring removal
- Files: crates/tr-libevent-sys (delete; link.rs per Q3), crates/libtransmission/Cargo.toml:25,
  crates/daemon/Cargo.toml:15, tools/difftest/Cargo.toml:12, Cargo.lock, vendor/cmake, scripts/miri.sh:26, 42,
  scripts/asan-leaks.py:27, optional docker/daemon/Dockerfile.dockerignore.
- Outside C93: scripts/miri.sh, scripts/asan-leaks.py, Dockerfile.dockerignore (CG = Cargo files and vendor are C93).
- A98/B99 files: none (neither touches Cargo or vendor; checked with `git diff --numstat`). Needs S2.
- Unsafe: 0 counted (tools/difftest and crates/tr-*-sys are outside the count).
- Risk: low-medium: build wiring; GDC NO_CACHE proves the image builds; after S3 no crate needs CMake for libevent
  (side effect: a macOS host build becomes possible; not attempted here).

### S4a daemon native (UNS-19 rest, DEV daemon.257 final form)
- Files: daemon.rs 105-165, 633-651, 800-806, 870-880, 884-929 (tests 1027-1189 unmodified); daemon_posix.rs 1-18,
  77-199. Both outside C93 (D-647: whole ranges above; B99 changed only daemon.rs 319-360, in place).
- A98/B99 files: daemon.rs (B99). On A98 (or on B99; no A98 change in crates/daemon).
- Unsafe: production -14 (daemon_posix 14 -> 7: poll_fd_cb decl and 2 derefs, loopexit, del/free, Box::from_raw,
  as_ref, event_new, event_add go; the closure needs 1 AssertSend + 1 rt deref; daemon.rs about -7 production:
  EventBase 3, TimerEvent 1, event_new/add 2, periodic_update_cb decl 1, offset by the extern C test shim kept for the
  tests); tests about +2 (if the shim is `#[cfg(test)]`).
- Risk: medium (signal and stop timing; W22, close-http 300, race 500, signal parity).

### S4b RS-12 driver spots
- Files: tr_udp.rs 55-79, 205-330, 410-520 (outside C93: D-647); tr_lpd.rs 890-905, 955-972 (C93).
- A98/B99 files: none. Can run after S2 in parallel with S4a/S4c/S4d.
- Unsafe: production -3 (tr_udp `event_callback` decl; tr_lpd closure block + extern decl, the onCanRead deref keeps one).
- Risk: low-medium (GS u7-dht/lpd/utp, GL dht, dht/lpd/udp tests).

### S4c loop registry: R1, item 3, base without the session
- Files: session.rs 1940-1972 (A98 1941-1973), 2018-2026 (A98 2019-2027), 8420 (A98 8494), optional 6866-6870
  (A98 6867-6871); session_thread.rs (registry removal in Drop); rpc_server.rs 636-650, 2136-2140, 2244-2248, optional
  2351-2355; peer_io.rs 1151-1166; tr_udp.rs 63-68.
- Outside C93: session.rs ranges above (not the driver range), rpc_server.rs, tr_udp.rs (D-647).
- A98/B99 files: session.rs (A98 changes none of these lines; offsets only), rpc_server.rs (B99 at 1526, 1743 only).
- Unsafe: production -7 (session -2, unique_lock -1, rpc_server -3, peer_io -1; tr_udp -1 counted here instead of S4b
  if S4b lands first: total unchanged) up to -9 with the two optional sites.
- Risk: medium (cross-thread hand-off on every curl chunk since BUG-94 S10; Miri on the session-less registry test).

### S4d getaddrinfo
- Files: sys_net.rs 1784-1860 (bytes + protocol form of sys_getaddrinfo), announcer_udp.rs 1778-1860, tr_dht.rs
  1400-1475. All outside C93 (D-647; D-10303 gave sys_net 1595-1800 to C97, now free). B99 changed announcer_udp.rs
  1798, 1808 and tr_dht.rs 548, 566 in place: ranges taken on A98's head.
- Unsafe: production -7 (announcer: getaddrinfo, freeaddrinfo, from_sockaddr; dht: getaddrinfo, from_sockaddr, ai_next,
  freeaddrinfo); gai_strerror and the dht name `cstr_to_sv` stay.
- Risk: low-medium (announce DNS; GS addroute DNS race is a known harness finding, B track).

### S5 records
DEVIATIONS/UPSTREAM_BUGS/LEDGER rows (sec. 6), PLAN RW-31f status, UNS-19/RS-12/RW-19 status lines, D- entries.

Total: production about -57 (S1 +1, S2 -27, S4a -14, S4b -3, S4c -7, S4d -7), tests about +16..+18.

## 5. PD-7 conditions (D-19029 (4), RW-31-gonogo.md sec. 4)

- Lock-enabled base where a libevent base still exists (S0, S1): the session base is lock-enabled
  (session_thread.rs:404-409: `tr_evthread_init` before `event_base_new`); the daemon base since RW-31e (daemon.rs:803);
  test bases are lock-enabled only if `tr_evthread_init` ran earlier in that test process, so every S0 golden with a
  cross-thread step calls it first (timer_test.rs:47-48 form); announcer_udp_test.rs:312, watchdir_test.rs:119 and
  lib_dht.rs:165 make bases without it and do no cross-thread work. From S2 there is no lock mode: every cross-thread
  entry takes the bridge `state` mutex and wakes explicitly (sec. 2.1), independent of process-wide init order.
- Cross-thread drop review points (a separate review per stage): (1) `Bridge` Arc drop on any thread: closes the Poll
  and Waker, drops undelivered posted closures there (they are Send); (2) `FdWatch`/`IoWatch`/`EvTimer` drop off the
  loop thread waits for a running callback (timer_ev.rs:676-700, 797-818) with the lock released; (3)
  `tr_session_thread_impl::drop`: loopexit, Deadline wait, unlock, second loopexit, join, drain, then registry removal
  last (a `queue_session_thread` racing the close finds the handle until the session memory is freed, as today it finds
  `session_thread_`); (4) evcompat `event_del`/`event_free` from another thread wait as libevent's blocking event_del;
  (5) a wake after the loop is gone hits the Waker's own fd; (6) daemon: `SigState` is owned by the watch closure and
  dropped by main before the loop.
- No blocking call under a lock: the `Poll` is taken out of its mutex before `epoll_wait`; callbacks run with no bridge
  lock (as today); `Waker::wake` and `epoll_ctl` are non-blocking; posting is an unbounded `mpsc` send; the session
  close path joins with no session lock held (session.rs:6866-6892: run_in_session_thread, `closed_future.wait()`,
  `Box::from_raw`); `is_looping_mutex_` is released before the second loopexit and the join (BUG-84, session_thread.rs:525-532).
- Hang loops: 90 runs with stacks in the reduced no-ptrace form (D-19052 (c), D-10302; docs/audit/batches/C97/hang-loop.sh:
  per thread comm, status, wchan, syscall, stack where readable, test name, elapsed time, last 200 lines; SIGKILL only).
  Proposed split for C100 (a copy `docs/audit/batches/C100/hang-loop.sh` with the rw31f ids): rw31f goldens 15,
  timer_test RW31_* 10, port02c_timer_regress 8, rw31c_bridge_io 8, rw31c_peer_io 8, rw31d_conn_core 8, rw13a 15,
  rw31e_daemon 8, close_http 5, w22 5 = 90. Plus the daemon loops of ci-logs/C97g2-loops.sh (390, race 500, close 300).
- rw13a open finding (D-19029 (5); C77 analysis: the reject is flushed only by the 500 ms bandwidth pulse): the pulse
  timer runs on the new loop from S2, so the gate runs rw13a 15 times in the hang loops and 50 serial runs on base and
  head (C77 method) and the pulse-interval experiment; one no-result hang stops the unit until it has stacks and a cause.
- Timer lateness and pulse interval: S2's gate repeats the S0 measurements; accepted when p50/p90/p99/max and the
  count over 100 ms lie within the base's own spread (two base runs), and the pulse p50 stays 500 +/- 1 ms with max no
  higher than the base's.

## 6. Expected deviation rows, UPSTREAM_BUGS candidates, suspected port bugs

DEVIATIONS (new rows take the next free number of their file):
- session_thread: new row "the session thread runs the Rust loop (timer_ev bridge): queue = mpsc post + Waker,
  event_base_once(NULL tv) = post, event_base_loop = EvLoop::run, loopexit = internal 0-delay timer; order kept";
  new row "tr_evthread_init and its helpers have no equivalent (no libevent threading); tr_evthread_init stays as a
  no-op entry for its callers"; .002 and .003 withdrawn (evthread structs); .012 reworded (work queue is the bridge
  channel); .005 reworded.
- timer_ev: .004, .005, .007, .008 reworded (no libevent outer driver; no cached loop time); new row "loopexit and
  event_base_once timers share the deadline heap: a tie with a bridge timer fires in arming order (libevent: min-heap
  order of two events)".
- utils_ev: .001, .002 reworded (evcompat types, registry-owned); .003 withdrawn (evhttp_unique_ptr no-equivalent);
  .004 kept; new row "evcompat: the libevent API subset (event.c:1923-2025 loop control flow) on the Rust loop, for the
  migrated tests, the daemon and difftest".
- daemon: .257 reworded (sec. 2.4 proof; no loopexit from any thread but main, no base); .258 withdrawn;
  daemon_posix.006 reworded (the signal Poll fd is a watch on the daemon loop).
- tr_udp / tr_lpd: rows for the closure callbacks (RS-12 Add); tr_udp.116 kept.
- announcer_udp / tr_dht: rows for sys_getaddrinfo (list instead of the first `addrinfo`; non-AF_INET/6 entries
  skipped, which `from_sockaddr` also returned None for).
- session: row for the loop registry (R1: the curl thread never touches the session object to queue).
UPSTREAM_BUGS: no new row expected. UB-daemon-001 (cross-thread loopexit on a base freed first) is upstream's and stays;
its text may cite the Rust mechanism and gets reworded if so.

Suspected port issues (COORD asks the OWNER for numbers if wanted):
- P1 (latent, no failure seen; ASan clean in C97): `Bridge::release_base` runs only from `EventBaseDeleter`
  (utils_ev.rs:182). Bases freed with a plain `event_base_free` (daemon.rs:129, dht_test.rs:934, watchdir_test.rs:244,
  lib_dht.rs:188) leave the bridge's libevent events alive; if any timer or watch still held the bridge Arc, its Drop
  would `event_del`/`event_free` on a freed base. Today every such owner is dropped first (daemon Live order,
  daemon.rs:872-876). Gone by construction in S2 (the bridge owns no libevent event; `event_base_free` removes the
  registry slot).
- P2 (known, R1): cross-thread Unique retag of `session_thread_` (session.rs:1946, 1960) on every curl data chunk
  since BUG-94 S10; fixed in S4c.
- P3 (to trace, same class as RW-19 C1): `tr_session::event_base(&mut self)` is reached through raw pointers at
  peer_io.rs:1153, tr_udp.rs:67, rpc_server.rs:2246 and forms a whole-session `&mut` on the session thread. Unsound
  only if a protected `&mut tr_session` frame is live up the stack (tr_udp_core::new is reached from setSettings__2,
  whose raw receiver note at session.rs:5469 says none is). S4c removes the deref either way; no number asked unless a
  trace finds a live frame.

## 7. Open questions for the OWNER (ranked)
1. RW-19 items 1 and 12, and the data part of item 3 (`fetch`, `set_global_address`): they need per-call session context
   for 8 mediator traits and the announcer (session.rs:258-838, announcer.rs, web.rs, ip_cache.rs, port_forwarding.rs,
   tr_lpd.rs, tr_dht.rs, session_alt_speeds.rs, torrent_queue.rs; tracks A/B files), not a driver change. RW-31f closes
   R1 and the run/queue/lock part of item 3 and provides the registry they would use. Re-home 1, 12 and the rest of 3
   to RW-17 or a new unit after RW-31f?
2. Test lines from the crate removal: accept the 14 import lines and the 2 path-qualified lines of sec. 3.4 as listed
   changes with bodies unmodified (recommended), or keep a pure-Rust crate under the name `tr-libevent-sys` so the
   files stay byte-identical (not recommended: the name would describe C that is gone)?
3. Tests of the removed library: `link.rs` `evbuffer_round_trip` and `evhttp_new_succeeds` have no subject after S3
   (`zero_timeout_timer_fires_once` continues as L9). Retire them with the crate as an exception to "no test removed",
   or keep the crate's tests on a C-only test build? Also `shim::Mutex::lock_raw/unlock_raw/try_lock_raw`: keep them
   with their test `raw_lock_unlock_across_calls` (recommended; shim is outside the count, no soundness gain from
   removal), or delete per the plan text with a waiver?
4. Cell scope: S0-S3 (the flip, required by the plan) in this wave and S4a-S4d as a second wave on the gated flip, or
   all in one gate? S4a-S4d are independent of each other and of A98 lines apart from offsets.
5. D-647 ranges for the outside-C93 files of sec. 4 (timer_ev.rs, utils_ev.rs, sys_net.rs, net.rs, announcer_http.rs,
   rpc_conn.rs, rpc_server.rs, tr_udp.rs, announcer_udp.rs, tr_dht.rs, daemon.rs, daemon_posix.rs, session.rs outside
   the driver range, the 16 test lines, tests/mod.rs, scripts/miri.sh, scripts/asan-leaks.py).
6. Placement: driver in timer_ev.rs (where the bridge lives) and evcompat in utils_ev.rs (no new module, so lib.rs and
   LEDGER need no generated-file change, coord-97:25 notes gen_mods.py does not reproduce lib.rs), or a new module
   `ev_loop.rs` with a LEDGER row and a lib.rs line?
