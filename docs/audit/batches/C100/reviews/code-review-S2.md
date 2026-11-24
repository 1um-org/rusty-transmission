# RW-31f S2 "the flip": code review (C100, worker 100-RV7 opus; review only, no build)

Scope: `git diff 65c004b6 daf0d8d5` (713eb94c, c776ca25, daf0d8d5). Spec: D-10600..D-10610 (D-10610 OWNER ruling (c);
(a), (b), (e) to this review), code-review-S1-r2 P1-P7, design addendum S1/S2 (+ review), design r4 sec. 2, 3.4, 4 S2,
5, 6. Records: S2-record.md, S2-handoff.md, ci-logs/C100-S2-*.log. libevent read at upstream/third-party/libevent.

## Verdict: FIX (text only)

0 blocker, 1 major, 3 minor, 1 nit. The code is behaviour-equal to the old driver on every path checked and sound;
no code logic needs to change. Required: one false code comment (Q2), the record and the BUG-95 caller list (Q1, Q2,
Q4, Q5), and the daemon SAFETY texts either fixed now or listed as S4a-owned (Q3). D-10610 (d) (the T/R mutations and
the K10 mutations on T6/T9/T11) is still owed before S2 acceptance and is not judged here.

OWNER (c) result: confirmed for rpc_server.rs:2138, rpc_conn SessionWeak, peer_io.rs:985/1160 and peer_msgs.rs:2651
(production). NOT confirmed for ip_cache.rs:530: created on the tr_sessionInit caller thread, run on the session
thread, dropped on the tr_sessionClose caller thread (Q1). The SAFETY text itself is acceptable as written.

## Findings

### Q1 (major, records) ip_cache.rs:530 capture is not created on the session thread; the BUG-95 caller list must say so
Trace: `tr_sessionInit` (session.rs:4916) calls `tr_session::new_with_rpc_func` on the CALLER thread (main in the
daemon); it builds the cache at session.rs:8506 (`tr_ip_cache::create`), whose constructor clones `weak_this`
(`rc::Weak<tr_ip_cache>`) into each upkeep timer closure and arms the timer there (ip_cache.rs:527-532, `start_timer`,
UpkeepInterval 30 min). Only after that does tr_sessionInit queue initImpl to the session thread. The closures run on
the session thread (`weak.upgrade()` = non-atomic strong-count change there). The Rc and the timers are dropped on the
tr_sessionClose caller thread (`drop(Box::from_raw(session))`, session.rs:6894), after `closeImplPart1/2` stopped the
timers on the session thread (`try_shutdown`, session.rs:6764, 6817; ip_cache.rs:577-583) and the close promise was
fulfilled. On the paths traced the hand-offs are ordered (arming under the loop's `state` lock; the close promise), so
I found no concurrent count access today, and the threads are the same as under libevent (RW-31f does not widen it).
But the premise of D-10610 (c) ("created and run on the session thread today") is false for this capture.
Also: the peer_io.rs:985/1160 captures are created on a test thread in tests (handshake_test.rs:346, 382;
rw31c_peer_io.rs:234, 863: `new_incoming`/`create` called outside `run_in_session_thread` while the session thread runs
the base). Production creation is on the session thread (peer_mgr.rs:4362 incoming accept, 6916 outgoing connect).
Other captures, traced: rpc_server.rs:2138 created in `start_retry` <- `start_server`, reached only through
`run_in_session` / the retry timer / `restart_server` (session thread; `self.weak()` at 2136 and the closure both call
`debug_assert_session_thread`). rpc_conn.rs:287/299/441 created in `HttpServer::start` / `on_accept` (session thread,
documented R2/R4 at rpc_server.rs:574-575; `SessionWeak::upgrade` asserts it). peer_msgs.rs:2651 created in
`reply_to_ltep_handshake` <- `Step::LtepReply` (peer_msgs.rs:2393), on the read path of the io callback (session
thread). My grep of the 46 `set_callback`/`create__2`/`FdWatch::new`/`IoWatch::new` sites found no further
thread-bound capture on the session base (the rest capture raw pointers, usize, `Arc`, or are on the daemon base).
Required: S2-record.md sec. 5 and the BUG-95 plan entry (S5) state for ip_cache.rs:530 "created and dropped on the
tr_sessionInit/tr_sessionClose caller thread, run on the session thread; hand-offs ordered by the loop lock and the
close promise", and add the test-thread creations of the peer_io captures. No code change: the loop SAFETY text
(session_thread.rs:576) does not claim a creation thread and does not claim "no thread-bound state"; it names the
captures as BUG-95 cases the block cannot vouch for, which is what D-10610 (c) asks.

### Q2 (minor) (e): the K9 comment and the deviation row misstate what upstream and the old port do on a NULL base
session_thread.rs:282-285 and S2-record.md sec. 4 / sec. 7 say libevent's NULL base "was passed on, so the session ran
without a loop (every later event_new and event_active on it failed)". Upstream (and the port before S2, which called
the same C functions): `evbase_` = NULL; the `work_queue_event_` initialiser `event_new(NULL, ...)` succeeds with
`ev_base = current_base` = NULL (event.c:2115-2116, 2124); `event_base_once(NULL, ...)` returns -1 (event.c:2059-2060),
so ToggleLooping never runs; then `event_base_loop(NULL, ...)` dereferences the null base at its first statement
(`base->evsel`, event.c:1925): a null-pointer dereference on the session thread (crash, undefined behaviour) while the
constructor waits on `is_looping_cv_` (session-thread.cc constructor). The session never "ran without a loop".
`event_active` on such an event only warns (event.c:2903-2905) but is never reached in a useful way.
Judgement: the panic with a message, on the constructing thread before any thread is spawned (`EvLoop::new` fails only
on epoll/eventfd creation), is strictly better than upstream and acceptable; the callers are Rust fns (tr_sessionInit,
not `extern "C"`), so the panic unwinds normally.
Required: reword the comment, and the deviation row text to: "session_thread NEW: make_event_base panics with a
message (on the constructing thread, before the session thread is spawned) when the event loop cannot be created
(epoll or eventfd). Upstream: event_base_new returns NULL and the null base is passed on; event_base_once returns -1
(event.c:2059-2060) and event_base_loop(NULL) dereferences the null base (event.c:1925) on the session thread, a crash
(undefined behaviour) while the constructor waits for is_looping_."

### Q3 (minor) daemon SAFETY texts still state the libevent contract, not evcompat's loop-thread contract
daemon.rs:121 (`event_base_dispatch`: "self.0 is the live base owned by this guard") does not discharge the S2
contract of `event_base_dispatch` (ev_loop.rs:1446-1451: every callback on the base may run on the calling thread, no
other thread runs it). Same for the thread half of `event_new`'s contract at daemon.rs:909 and daemon_posix.rs:183
(cb may be called on the base's loop thread). The facts are true (main registers and runs everything on the daemon
base: status event, SigGuard, watchdir), only the texts are stale. daemon.rs:111 doc ("so the base is lock-enabled")
is stale too (tr_evthread_init is a no-op).
Required: either reword these texts now (daemon.rs 105-165 and 870-929, daemon_posix.rs 77-199 are granted), or list
them in S2-record.md as S4a-owned with their lines so S4a rewrites them before the gate. The daemon test SAFETY texts
(daemon.rs:1084-1135) are test bodies: leave to the S4a test-line rule.

### Q4 (minor) (a)/(b) the open points of S2-record.md / S2-handoff.md, judged
- Daemon `unsafe {}` blocks around now-safe calls (daemon.rs:113-114 `event_base_new`, 128-129 `event_base_free`,
  138-142 `event_del`/`event_free`; daemon_posix.rs:133-137 `event_del`/`event_free`): ACCEPTABLE at S2 as a
  transitional state. No new `allow` was added: `unused_unsafe` is a pre-existing crate-level allow (daemon lib.rs:13,
  RULEBOOK 1.3), the blocks contain no unsafe operation, so there is no soundness risk, and the design schedules their
  removal in S4a (record sec. 1, handoff). They MUST go in S4a (4 blocks, count-unsafe -4 in the daemon). Required:
  the record names them by line (today it says only "blocks around the now-safe calls").
- Handoff 1 (design 2.6 grep hit): see Q1.
- Handoff 2 (N mutations of the T goldens, R1-R15, K10 on T6/T9/T11 not run): owed per D-10610 (d); not judged.
- Handoff 3 (P4/P7): P4 is moot (the whole libevent path it listed is deleted in S2, record sec. 1 list matches
  addendum 1.6); P7 is covered by the S2 logs on the rebased base. Accept.
- Handoff 4 / record sec. 2 (rustfmt reordered the flipped import line in 7 test files): ACCEPTABLE. The moved line
  text is the listed one, it moves only inside the file's `use` block, rustfmt sorts it there (a `crate::` path sorts
  before `std::`), and no other line moved (checked with `git diff -U0`: every test hunk is the import pair or the two
  path lines). See Q5 for the record text.
- tr-libevent-sys still a Cargo dependency of libtransmission, daemon and difftest at S2 with no source user (checked:
  no `.rs` outside crates/tr-libevent-sys names `tr_libevent_sys`): as design sec. 4 (S3). Accept.
- tr_udp.rs:30 named import `{event_base, EV_READ}` instead of the glob: accept (glob clash with shim::sys).

### Q5 (nit) record sec. 2 and the D-647 line positions
Record sec. 2 says "in 6 files" and lists 7 (port02c_timer_regress 25->11, rs03 19->6, rw31c_bridge_io 12->4,
rw31c_listener 17->4, rw31c_peer_io 23->7, rw31d_conn_core 20->7, bug83_regress 14->7). The production import in
rpc_conn.rs also moved (granted line 29 -> new line 18) and is not noted; tools/difftest/src/lib_dht.rs 18 -> 6 is inside
a whole-file grant. Required: correct "6" to "7", list the new line numbers, and add the rpc_conn.rs 29 -> 18 move, so
the COORD can acknowledge the rustfmt-forced positions against inflight-C.txt.

## Checks asked for

### 1. Behaviour equal to the old driver
- Session thread start: the work event (upstream `event_new(evbase_, -1, 0, ..)`, non-persistent) is an `ActiveEvent`
  (ev_loop.rs:1298); `queue()` -> `activate()` = `event_active(ev, 0, 0)`: coalesced while active (activate,
  ev_loop.rs:903-925, as event.c:2939-2942), queued again when activated during its own run (the active bit is taken
  before the call, run_active 723-733), and a cross-thread activation wakes the loop (as libevent's notify). The
  thread function pushes the ToggleLooping once as an immediate activation (`once_now`, as event.c:2076-2081, 2096) and
  runs `event_base_loop(NO_EXIT_ON_EMPTY)` then `event_base_loop(0)`, then ToggleLooping: same order. The constructor
  waits on `is_looping_` as before.
- Stop: `is_shutting_down_`, loopexit (Exit activation; the first loop drains the queue it is in, then breaks at the
  top, as libevent: `event_gotterm` is tested only at the loop top, event.c:1960-1963, and the active queue is not cut
  by gotterm), the 5 s wait, lock released (BUG-84 kept), second loopexit (an Exit pushed after the second loop ended
  stays queued and is dropped by the free, as libevent's once event), join. Then the work event is freed, then the
  queue is drained (dropped, never run), then the base is freed (field order). Upstream frees the queue before the
  event; both happen after the join with no callback able to run: unobservable, and recorded (record sec. 7 row 3).
- Timers, I/O, loopexit, once: unchanged code paths since S1 (the bridge forwards to `LoopCore`, as the S1 native
  branch did; S2 deletes only the libevent branch, matching addendum 1.6). New: `Bridge::find` (None on a null,
  unknown or freed key) for `new_raw`, `FdWatch::new`, `IoWatch::new` instead of the S1 panic: recorded as a NEW row
  (record sec. 7). Libevent's equivalent (event_new on a freed base) is a use after free, so a deviation, not a
  regression.
- Daemon on evcompat: `EventBase` (native), status event (persistent timeout), SigGuard (EV_READ|EV_PERSIST on the
  mio epoll fd: edge registration plus the r4 H2 level re-arm keeps the "leftover fires again" behaviour of
  daemon_posix.rs:97-98), `event_base_once` with a zero tv (immediate activation, as libevent's
  `!evutil_timerisset(tv)`), loopexit from the poll-fd callback. Same order.
- rpc_conn, tr_udp, tr_lpd, watchdir, peer_io, sys_net, session BoundSocket: import/type lines only; they already ran
  on FdWatch/IoWatch/EvTimer, which S1 routed to `LoopCore`. net.rs, announcer_http.rs: unused import removed (marker
  under the `//|` line). lib_dht (difftest): native base, new/free safe, loop block kept.
- Every behaviour difference found has a row in record sec. 7, except the text of the K9 row (Q2).

### 2. Soundness
- New safe fns: `ev_loop::once_now(key, Box<dyn FnOnce() + Send>)` (registry lookup, key never dereferenced; `f` is
  `Send` and is dropped after the lock on a freed base, because `push_activation`'s parameter outlives its guard);
  `Bridge::find`; `make_event_base`; the work-event closure (`Weak<Shared>`, `Send + Sync` data). No obligation is
  hidden in a safe fn; nothing moved into helpers or macros (D-19045, D-685).
- Removed unsafe: the 9 evthread items, the trampolines, the event_new/active/once/loopexit blocks, the utils_ev
  deleter blocks, the bridge's libevent blocks. Remaining in session_thread.rs: `signal` (539), the two loop blocks
  (577, 587), the test AssertSend (751). Loop block SAFETY texts (576, 586): the thread half is true
  (`session_thread_func` is private, called once from the constructor's spawn; a concurrent run would get -1 anyway);
  the callback half is honest about BUG-95 (Q1).
- utils_ev.rs:130-133 `p.as_mut()` on an evcompat key: `EvFree` is implemented only for `event_base` and `event` (the
  evhttp impl is deleted), both zero-sized with alignment 1, so the reference covers no memory; the SAFETY text is true.
- timer_ev.rs:535-536 (the EvTimer closure): unchanged from S1; `disarm_timer` = `free_event` (waits for a turn on
  another thread), as the text says.
- Daemon `allow(unused_unsafe)` blocks: Q4. Daemon SAFETY texts: Q3.

### 3. OWNER (c)
See Q1 (per capture: confirmed except ip_cache.rs:530; test-thread creation of the peer_io captures).

### 4. Open points (a), (b), (e)
(e): Q2. The others: Q4 (every point of S2-record.md and S2-handoff.md judged).

### 5. Test-first
`git diff -U0 65c004b6 daf0d8d5` over the old-path test files: only the 14 import pairs and the 2 path lines
(watchdir_test.rs:220, lpd_test.rs:217). Bodies byte-identical. rustfmt moves: acceptable (Q4, Q5).
rw31f_golden.rs: adapter import flipped, `extern "C"` block removed, S1 `native` duplicate removed (85 = 107 - 23 + 1).
rw31f_ev_loop_unit.rs: `lt` is identity; K3 and M6 now assert the G9 panic on `Bridge::for_base` (with the expected
message) after asserting the F12 behaviour (no watch on a dead key; heap 0, `watch_fd` Err, `add_io_watch` None on a
freed core: P5). That is a spec change granted by D-10601 Q-C, and the tests assert more than before, not less. New
P1 test, killed by N-L7 (log). No test removed or weakened.

### 6. Raw locks
`RecursiveMutex::lock_raw/unlock_raw/try_lock_raw` deleted (conc.rs, only users the evthread callbacks; build
passes). `shim::Mutex::lock_raw/unlock_raw/try_lock_raw` still exist (conc.rs:111, 118, 125) and the test
`raw_lock_unlock_across_calls` still exists (conc.rs:712), as D-10600 Q3 rules.

### 7. Line ranges
timer_ev.rs 97, 127, 477-1199 of 65c004b6 (= 476-1105 of port plus S1's +101); utils_ev.rs 62-221 (31-end);
session.rs 1969, 3800, 4540 (inside the granted 1941-1973, 3800, 4525-4591); session.rs ~4404 and 547-662 untouched;
sys_net.rs 8; net.rs 1401; announcer_http.rs 36; tr_udp.rs 30; daemon.rs 16; daemon_posix.rs 18; whole-file grants
session_thread.rs, shim/conc.rs, peer_io.rs, tr_lpd.rs, watchdir_inotify.rs, lib_dht.rs; new ev_loop.rs code.
Outside the listed line numbers: only the rustfmt moves (Q5: rpc_conn.rs 18 and the 7 test files). peer_mgr.rs,
torrent.rs, web.rs, announcer.rs, tr_dht.rs: not touched.

### 8. Unsafe per file vs the addendum
count-unsafe before/after (C100-S2-count-unsafe-before.log vs C100-S2-count-unsafe.log, diff checked): session_thread.rs
21 -> 4, timer_ev.rs 10 -> 6 (addendum: -4: ev_ctl, for_base event_new, free_events, fire), utils_ev.rs 7 -> 3,
ev_loop.rs 11 -> 11 (once_now safe), all other files unchanged; TOTAL 2050 -> 2025 (-25). Matches the addendum sec. 8
and design r4 S2 per file. The daemon's 4 removable blocks (Q4) are S4a's.
