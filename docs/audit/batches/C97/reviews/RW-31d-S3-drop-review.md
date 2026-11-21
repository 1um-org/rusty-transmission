# RW-31d S3 cross-thread DROP review (D-19029 (4), RW-31-gonogo.md sec. 4)

Reviewer: worker 97-12 (COORD 97, track C). Read only. Commit under review: **d63b1897** (C97-S3 a280426c + C97-F1).
Scope: every object in `crates/libtransmission/src/rpc_conn.rs` and `rpc_server.rs` (the new responder: listener on
`FdWatch`, connections on `IoWatch`, pump `EvTimer`, all on the `timer_ev.rs` bridge of the session base). Design input:
`docs/audit/batches/C97/RW-31d-design.md` r4 sec. 2, 3, 5 (R1-R6), 5.2. Checklist: `docs/audit/batches/C61/RW-31-gonogo.md`
sec. 4 (lock-enabled base; cross-thread drop; no blocking libevent call under a lock).

All line numbers are at d63b1897. `session.rs` is unchanged between bef0bea9 and d63b1897 (`git diff --stat`), so the
design's session.rs lines hold.

## 1. Object table

"S" = the session thread. "bridge lock" = `Bridge::state` (timer_ev.rs:592). "ev borrow" = `Inner.ev` RefCell
(rpc_server.rs:563). "session lock" = `tr_session::unique_lock` (recursive).

| # | Object | Created on | Dropped on | Lock held at drop | Verdict |
|---|---|---|---|---|---|
| 1 | `tr_rpc_server` (Box, rpc_server.rs:2578-2587) | constructor thread (tr_session ctor, session.rs:8428) | S: only non-test drop is `closeImplPart1` session.rs:6714, reached via `run_in_session_thread` (6866-6870; session_thread.rs:586-599 inlines on S or queues to S). Unit tests: null session, `Drop` skips (rpc_server.rs:2729-2733) | none (closeImplPart1 takes no session lock; work queue drained outside its mutex) | OK |
| 2 | `Rc<Inner>` (rpc_server.rs:623-645) | constructor thread (`Rc::new_cyclic`, hand-off to S through the work-queue mutex) | S (last strong is `tr_rpc_server.inner`; transient upgrades in watch/timer/reply closures are also on S) | none | OK |
| 3 | `Arc<SessionWeak>` `weak_self` + clones (rpc_server.rs:560, 626) | S (watch/timer closures, `weak_handle` 1124-1126) or any thread (`run_in_session` 669-685, Arc clone only) | Arc: any thread; the inner `Weak` drops with the last Arc: S, or the closing thread after `thread_.join()` (queued closure, session_thread.rs:532-540) | under bridge lock when a watch closure holds the clone (timer_ev.rs:811); none otherwise | OK (R6 holds: drop touches no bridge object) |
| 4 | listener closure `Box<dyn FnMut(i32)+Send>` (rpc_conn.rs:286-290; captures `Arc<SessionWeak>` only) | S (`start_server` 2228 -> `HttpServer::start`) | S, in `remove_source` via `FdWatch::drop` (timer_ev.rs:1060-1063, 797-818) | **bridge lock** (timer_ev.rs:811); session lock too when reached from `stop_server` | OK (R6) |
| 5 | conn closures `on_read` / `on_write` (rpc_conn.rs:396-405; `Arc<SessionWeak>` + `ConnId`) | S (`add_conn`, under ev borrow) | S, in `remove_source` via `IoWatch::drop`; a running one drops after `run_io` releases its `Arc` clone (timer_ev.rs:969-1002) | bridge lock (not held for the running one); ev borrow and/or session lock when freed from `with_http` / `stop_server` / a sync reply | OK (R6) |
| 6 | pump `EvTimer` + its `Box<dyn FnMut()>` closure (rpc_conn.rs:292-298; `Arc<SessionWeak>` only) | S | S, with `HttpServer` (stop_server 2328, begin_close 658). Self-drop from its own callback (on_pump -> handler -> stop_server) handled by BUG-83 (timer_ev.rs:338-370, 404-416): closure freed by `handleTimer` after it returns | `disarm` takes and releases bridge lock (692-700); closure drops after, outside it; session lock when via stop_server | OK |
| 7 | `FdWatch` (listener) (rpc_conn.rs:253, tuple first) | S | S, before the listener socket (tuple field order: `FdWatch` then `Listener`) | session lock (stop_server); ev borrow (begin_close 657) | OK (R2) |
| 8 | listener `socket2::Socket` | S (bind in start_server 2219-2224) | S, after its watch; on start failure (`HttpServer::start` `?` at 291/292) the local `watch` drops before the moved-in parameter | as row 7 | OK |
| 9 | `IoWatch` per conn (rpc_conn.rs:119) | S | S, `Conn::drop` sets `watch = None` first (199); begin_close drops it early (664) | ev borrow (free/begin_close), session lock (stop_server; sync reply under rpcimpl.rs:2345) | OK (R2) |
| 10 | conn `socket2::Socket` (rpc_conn.rs:120) | S (accept 355) | S, after the watch: shutdown(SHUT_WR) + non-blocking drain <= 4 MiB (200-201, 215-227), then close | as row 9 | OK (see N3) |
| 11 | `Conn` (rpc_conn.rs:117-136) | S | S (`free` 430-432, `begin_close` 660-667, `HttpServer` drop, `CloseFlush::run` 742). `debug_assert` on thread (194-198) | ev borrow / session lock / none (CloseFlush) | OK |
| 12 | `HttpServer` (rpc_conn.rs:251-261) | S | S: `stop_server` (2317 take out of RefCell, 2328 drop). `!Send` (raw `base`, `Box<dyn Timer>`) so it cannot be moved off S; `debug_assert` (263-271) | **session lock** (2304), no ev borrow | OK |
| 13 | `CloseFlush` + private `mio::Poll` (rpc_conn.rs:674-744) | S (not wired at S3; S4) | S; poll dropped (738) before the sockets (742); bridge watches already gone (664) | none (borrow released in `flush_for_close` 813-816) | OK (for S4) |
| 14 | `EvRequest<'a>` (rpc_server.rs:1036-1044) | S (stack) | S (stack); borrows `&Inner`, holds no count | none | OK |
| 15 | `EvBuf` (RefCell<Vec<u8>>) | S (stack) | S | none | OK |
| 16 | `ReplyToken` (rpc_server.rs:587-601; `Weak<Inner>` + session + generation; `!Send` at S3) | S (`reply_token` 655-657, at 1501) | S: sync path inside `tr_rpc_idle_done`; async: the run path on S. Unrun: never dropped, leaked (LeakUnrun web.rs:62-82 via `owned_done` rpcimpl.rs:2223-2230; `ManuallyDrop` rpcimpl.rs:1267) | session lock (sync reply under `tr_rpc_request_exec`, rpcimpl.rs:2345) | OK (R1 not needed yet, see N5) |
| 17 | reply closure `tr_rpc_response_func` (rpc_server.rs:1504-1530) | S | as row 16 | as row 16 | OK |
| 18 | retry timer `EvTimer` + closure (`Weak<Inner>`, rpc_server.rs:2088-2091) | S | S, with `Inner` (stopped, not dropped, by `start_retry_cancel` 2112-2116) | none | OK (unchanged by S3) |
| 19 | `run_in_session` closures (rpc_server.rs:669-685) | any thread | S after run; closing thread after join if unrun (session_thread.rs:536-540) | none | OK (pre-existing) |

## 2. Checklist answers

**(a) Thread of creation and drop.** Every server-owned object (rows 4-15) is created and dropped on S. The only
objects that cross threads are `Arc<SessionWeak>` clones (row 3, atomic count; the inner `Weak` dies on S or after the
join) and `run_in_session` closures (row 19). No path found that drops a row 4-17 object on the daemon main thread,
the RPC-callback thread (the daemon's `rpc_func` runs synchronously on S, rpcimpl `SyncFn::Notify`), the curl thread
(done functions are queued to S by `WebMediator::run`, session.rs:4433-4441; unrun ones leak) or a test thread (null-session
`Inner`s never build an `HttpServer`; `rw31d_conn_core` drops its core on S through `on_session`, rw31d_conn_core.rs:213-222).
The `tr_sessionClose` path drops the server inside `closeImplPart1` on S, long before `release_base`
(utils_ev.rs:182) and `event_base_free` (R4 holds).

**(b) Locks.** Lock order observed: session lock -> ev borrow (RefCell, not a lock) -> bridge `state` -> libevent base
lock. Bridge calls under the session lock: `stop_server` (2304) dropping watches/timer; sync replies under
`tr_rpc_request_exec` (rpcimpl.rs:2345) doing `set_armed` and possibly `free`. Under the bridge lock the bridge calls
only `epoll_ctl` (non-blocking), `event_add` on its own poll event (takes the base lock briefly; libevent runs callbacks
with the base lock released, so no reverse edge) and `event_del_noblock` (timer_ev.rs:503-516). No reverse edge
(bridge lock -> session lock) exists: closures dropped under the bridge lock hold only `Arc<SessionWeak>` + `u64`,
and `SessionWeak` has no `Drop`. `wait_not_running` never waits for these sources (all callbacks and drops on S;
it skips the own thread, timer_ev.rs:677-683). RW-31d makes no direct libevent call (rpc_conn.rs, rpc_server.rs: no
`event_*`/`evhttp_*` FFI left). R6 holds at rpc_conn.rs:286-290, 294-298, 396-405. The base is lock-enabled
(`init_evthreads_once`, session_thread.rs:358-395; S3 adds no base).

**(c) Reply closure.** At S3 `tr_rpc_response_func` is not `Send` and `ReplyToken` holds a `!Send` `Weak`, so off-S
moves happen only through the three existing `AssertSend` sites (rpcimpl.rs:1267, 2225; session.rs:4439), each of
which runs the closure on S and leaks it when dropped unrun. Async handlers: port-test, blocklist-update,
torrent-add-by-URL (web done -> queued to S), rename-path (`run_for_torrent` on S, torrent.rs:7862-7869). A late reply
upgrades the token on S, checks the generation (596-600) before it rebuilds `EvRequest` (1509), and the core re-finds
the connection by id and `seq` (rpc_conn.rs:630-639). No path lets a reply touch a `Conn` off S.

**(d) Server drop order vs in-flight work.** `Drop for tr_rpc_server` (2727-2735) -> `stop_server`: generation
bump (2307) before the core is taken out of the RefCell (2317) and dropped (2328): listener watch, listener, each
connection (watch, shutdown, drain, close), pump timer. Pending output and in-flight requests are dropped as evhttp
did (D-19041 still open until S4). Is the S4 flush guaranteed to run on S? **Yes for every production path**:
the only non-test drop is session.rs:6714 in `closeImplPart1`, which `tr_sessionClose` (6850) posts through
`run_in_session_thread` (6866-6870); `tr_session_thread_impl::run` (session_thread.rs:586-599) runs it inline only when
already on S and otherwise queues it to S, and `tr_sessionClose` waits on the promise before the join, so the closure
can neither run off S nor be dropped unrun after the join. `rpc_server_` is `None` before the `Box::from_raw` of the
session (6876). The S4 guard (`am_in_session_thread`) is therefore a belt; it will skip only in unit tests.

**(e) SessionWeak / HostWeak.** The `unsafe impl Send/Sync for SessionWeak` (rpc_server.rs:573-576) is sound for the
S3 code: every `upgrade` of it happens inside a bridge or timer callback (S) or a `run_in_session` closure (S), each
guarded by `debug_assert_session_thread` (581). `HostWeak: Send + Sync` (rpc_conn.rs:57-60) is a safe trait whose
soundness for `SessionWeak` rests on that `unsafe impl`; the test host's `TestWeak(u64)` is trivially `Send + Sync`.
The doc and SAFETY texts are the pre-RW-31d ones, see S1.

## 3. Findings

MUST-FIX: none.

- **S1 (SHOULD-FIX, S5 at the latest).** rpc_server.rs:571-576: the `SessionWeak` doc and SAFETY texts predate RW-31d.
  They name only `run_in_session` holders ("only the session thread's `upgrade`"), not the new holders that the
  bridge owns and drops under its `state` lock (listener and conn watch closures, the pump timer closure), nor that
  `rpc_conn::HostWeak: Send + Sync` now relies on this `unsafe impl`. Stale references: "`weak_count_for_test` (~:443)"
  is at :317. The r4 sec. 5.2 replacement text covers all of this and is correct for S3 as well (minus the R1 clause,
  which only applies once `ReplyToken` owns a `SessionWeak` in S5); land it with S5 as planned, or now.
- **S2 (SHOULD-FIX, S4).** rpc_server.rs:2727-2735 / 2301-2335: nothing in `Drop for tr_rpc_server` or `stop_server`
  checks the thread; R2 for a release build rests on the single drop site (d). The design's S4 `debug_assert` on the
  dropping thread should be placed in `Drop` itself (covering the `stop_server` branch, not only the flush branch), so
  a future second drop site is caught even when no `HttpServer` exists (the existing asserts at rpc_conn.rs:194-198 and
  263-271 fire only when a core exists).
- **N1 (NOTE).** `ConnId` and `seq` restart at 1 in every new `HttpServer` (rpc_conn.rs:305-306). A stale `RequestRef`
  can only collide with a later server's request if it outlives a stop/start; async replies are protected by the
  `ReplyToken` generation (rpc_server.rs:596-600), and a synchronous handler that restarts the server (rpc_func ->
  `tr_sessionSetRPCPort` -> `restart_server` inline on S) cannot see a new in-flight request because the new core has
  no connection until a later loop turn. S5 must keep the generation check before rebuilding `EvRequest` (it does in
  r4 4.1). Optional hardening: seed `next_conn` from `Inner.generation` or a per-`Inner` counter.
- **N2 (NOTE).** Self-drops are covered: a conn freed inside its own `on_read` (sync reply with `Connection: close`,
  or `stop_server` from a handler) drops its `BridgeSource` while `run_io` still owns a clone of the running closure
  (timer_ev.rs:969-1002) and `wait_not_running` skips the own thread; the pump timer dropped from its own callback is
  covered by BUG-83 (timer_ev.rs:338-370, 404-416); `run_step`/`on_pump` re-find by id after each call-out
  (rpc_conn.rs:748-783), and `with_http` returns `None` once the core is gone.
- **N3 (NOTE).** `stop_server` holds the session lock (2304) while each `Conn::drop` drains up to `DRAIN_BUDGET` = 4 MiB
  (rpc_conn.rs:71, 215-227). It never blocks (non-blocking reads), but it is CPU work under the session lock that
  scales with the number of connections. The same drain runs under the session lock when a sync reply frees a
  connection (rpcimpl.rs:2345). Acceptable; the S4 flush correctly runs outside any lock (sec. 3 2e).
- **N4 (NOTE).** `HttpServer` is `!Send`, but `Conn` and `CloseFlush` are `Send` (socket2, `IoWatch` = `Arc<Bridge>` +
  `usize`); only the runtime `debug_assert`s keep them on S. `CloseFlush::run` asserts the thread of the first
  connection only (rpc_conn.rs:688-694); each `Conn::drop` asserts again. Nothing moves either today.
- **N5 (NOTE).** R1 (`ReplyToken` thread mark) is not needed at S3 (`!Send` token; unrun closures leak) and is
  correctly deferred to S5 with the `+ Send` change.
- **N6 (NOTE, test only).** If `on_session` in `Fx::drop` times out (60 s), the `TestHost` stays in the session
  thread's `HOSTS` TLS and drops during TLS teardown after `release_base`; `remove_source` then calls `ev_ctl` on a
  nulled event pointer, which returns -1 safely (timer_ev.rs:504-507). No unsoundness, only a test-failure path.
- **N7 (NOTE).** `begin_close`/`CloseFlush` order checked for S4: listener watch before listener; pump timer; per conn
  READ/WRITE disarmed, watch dropped before the fd is registered on the private poll, poll dropped before the
  sockets, `Conn::drop` shutdown+drain+close. Correct.

## 4. Verdict

**ACCEPT** (no MUST-FIX). Every object in rpc_conn.rs and rpc_server.rs is created and dropped on the session thread,
except the `Arc<SessionWeak>` clones and `run_in_session` closures, whose off-thread drops touch only atomic counts or
happen after the join. R2, R3, R4 and R6 hold at d63b1897; no blocking libevent or bridge call is made under a lock
in a way that can wait; no bridge object is dropped under the bridge lock. S1 and S2 to be carried into S4/S5; the
post-S5 drop review re-checks R1 and the rewritten SAFETY text.
