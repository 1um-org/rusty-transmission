# RW-31d S4+S5 code review and cross-thread DROP review (D-19029 (4))

Reviewer: worker 97-15 (COORD 97, track C). Diff under review: `git diff 49c184c1 4949cef6` (eb4fd825 S4, 4949cef6 S5):
build.rs -1 (the `rustc-cfg=rw31d_evhttp` emit), rpc_conn.rs +42, rpc_server.rs +157/-14. Spec: RW-31d-design.md r4
sec. 3, 4.1, 5, 5.2, 7 S4/S5. Earlier reviews: RW-31d-S3-code-review.md, RW-31d-S3-drop-review.md. Line numbers are at
4949cef6 (identical at 6349b84c, which adds only `hang-loop.sh`).

## 0. Evidence

- `scripts/dev.sh cargo test -p libtransmission --lib -- rw31d_session_close rw31d_s5 http_test_seam rpc_server:: rw31d_conn_core_close_flush reply_token rw23`
  at 6349b84c: **20 passed, 0 failed, 0 ignored** (W22 `rw31d_session_close_reply_is_flushed_before_the_server_is_freed`
  runs, no longer ignored; both new S5 tests; the five white-box tests; `rw31d_conn_core_close_flush_bounded`).
- Mutation run (local, reverted, not committed): `Drop for tr_rpc_server` flush guard changed to `if false && ...`
  (flush never runs), W22 re-run: **1 passed**. W22 does not detect a missing close flush (see SF-1).
- `git diff --stat 49c184c1 4949cef6 -- crates/libtransmission/src/tests/`: empty. No new `unsafe` token in the diff
  (only the two SAFETY texts were rewritten).

## 1. Rulings on the questions

**(1) Thread check through the core's stored thread id instead of `am_in_session_thread`: equivalent. Accepted.**
`runs_core_on_this_thread` (rpc_server.rs:693-695) is true iff a core exists in `ev.http` and the current
`ThreadId` equals `HttpServer::home` (rpc_conn.rs:317-319), which `HttpServer::start` records (rpc_conn.rs:307). The
only constructor call is `start_server` (rpc_server.rs:2271), and every `start_server` call runs on S: through
`run_in_session` (2499, 2764, the set_enabled closure 2468-2475; queued to S or inlined when already on S), from
`restart_server` which itself runs only inside `run_in_session` (2499), or from the retry timer callback (2133, a
bridge timer on S). A queued closure that never runs (dropped after the join) never builds a core. `ThreadId`s are
never reused, so a core cannot be mistaken for another thread's. Per call path:
- session close (`tr_sessionClose` -> `run_in_session_thread` -> `closeImplPart1` session.rs:6714, the only non-test
  drop): on S; core present -> flush; no core (RPC disabled, or a failed bind waiting for the retry timer) -> skip,
  exactly the design's "a server is running" condition.
- daemon: same path (daemon.rs:100, 837 call `tr_sessionClose` from main; the drop runs on S).
- unit tests: null session -> the whole block is skipped (R5), as before; sessions in tests close through
  `tr_sessionClose` (W22, rw31d_web_listener, rpc_test). The seam's new core (`with_in_flight_conn_for_test`) sits in a
  bare `Inner`, never in a `tr_rpc_server`, and is taken out and dropped by the helper itself (rpc_server.rs:2941).
- Only difference: when `ev` is mutably borrowed at drop time (an R3 bug), the new check skips the flush silently,
  where `am_in_session_thread` would have reached `with_http`'s `debug_assert!(false)`. `stop_server` then panics on its
  `borrow_mut` anyway (2360), so the outcome is the same. It removes one unsafe deref of the session pointer; the
  debug_assert on the dropping thread is kept in `Drop` for both branches (2776), which also closes S3 drop-review S2.

**(2) Flush before free, bounded, no lock, no re-entry: yes.** Order in `Drop` (2770-2790): debug thread assert ->
`invalidate_replies` -> `flush_for_close` -> `stop_server` (session lock, generation bump again, core taken out and
dropped, unix path unlinked). `begin_close` (rpc_conn.rs:698-711) runs inside `with_http` (ev borrow only): listener
and pump dropped, every connection's READ/WRITE disarmed, idle connections dropped (drain + close), pending ones keep
their socket but lose their watch. The core stays in `ev.http` as an empty shell, so `stop_server` still finds it and
unlinks the unix path. `CloseFlush::run` (729-785) runs with no ev borrow and no session lock (`closeImplPart1` is run
from the work queue after its mutex is released, session_thread.rs:701; libevent runs callbacks without the base
lock). Sockets are non-blocking (rpc_conn.rs:216, 419); `flush_out` stops on `WouldBlock`; the private `mio::Poll`
waits at most `deadline - now` per call and the loop re-checks the deadline after `EINTR`; so a stalled client costs at
most `CLOSE_FLUSH_CAP` (1 s) plus the non-blocking `DRAIN_BUDGET` reads in `Conn::drop`. `rw31d_conn_core_close_flush_bounded`
part (2) measures 0.95-1.8 s with a 64 MiB reply to a non-reading client. No bridge call happens in `run` (watches are
gone before it), no callback, no `rpcNotify`; no reply closure can run during the flush (it does not run the loop),
and the generation bump before it makes any later one a no-op.

**(3) `Send` ReplyToken: sound for every current path; one hardening item (SF-2).**
- Where the reply runs: sync handlers inside `tr_rpc_request_exec` on S; port-test, blocklist-update and
  torrent-add-by-URL through `owned_done` (rpcimpl.rs:2223-2230) -> curl thread -> `WebMediator::run`
  (session.rs:4433-4441) -> `run_in_session_thread` -> run on S; rename-path through `run_for_torrent` on S. No path
  calls the closure off S. Unrun closures are leaked by `LeakUnrun` (web.rs:62-85) or `ManuallyDrop`
  (rpcimpl.rs:1267), and a queued closure dropped after the join drops `LeakUnrun` -> leak. So today no token is
  dropped off S at all; R1 (rpc_server.rs:610-618) is a guard, as r4 sec. 5 says.
- After the server or the session is gone: the server dropped -> `Inner` strong count 0 -> `upgrade` gives `None`
  (the allocation lives while tokens hold weaks). Stopped or restarted -> generation differs -> `None` before
  `EvRequest` is rebuilt (602-605; S3 drop-review N1 satisfied). Session gone -> nothing runs on S after the join;
  `debug_assert_session_thread` derefs the session pointer only while a closure runs on S, i.e. before
  `Box::from_raw` (session.rs:6877).
- R1 is implemented as r4 specifies: per-thread `u64` marks from an `AtomicU64` (never reused), `try_with` in `Drop`
  (no panic in TLS teardown, Err -> leak), `mem::replace` with `Weak::new()` (dangling, no count change) then
  `mem::forget`. Active in release. Both new tests (another thread; a TLS destructor) pass and keep the leaked
  allocation reachable through `KEEP`, so LSan stays quiet.
- `unsafe impl Send/Sync for SessionWeak` (575-579): no new unsafe; text is the r4 5.2 text verbatim and closes S3
  drop-review S1 (holders (1)-(3), stale ":443" fixed; `weak_count_for_test` is at rpc_server.rs:317). The claim
  "Its `server()` runs only on the session thread" is enforced only by `debug_assert_session_thread` (debug builds),
  see SF-2.
- The closure is `Send` at compile time (`assert_send`, 1568-1571) and coerces into today's non-`Send`
  `tr_rpc_response_func`; it captures only `ReplyToken` and `RequestRef` (r4 4.1 named `conn`/`seq` separately;
  `RequestRef { conn, seq }` is the same pair, accepted).

**(4) Fix A in crates/daemon stays: agree.** It is still the RPC stop path: `on_rpc_callback` (daemon.rs:644-650)
only calls `request_deferred`; `periodic_update_cb` (636-641) turns it into `stop.request()` at the next status tick.
Removing it would remove the daemon's reaction to `session-close`; making it immediate again is a behaviour change
outside D-19041's scope, and r4 sec. 1/Q6 and D-19041 rule that fix A stays as reference timing. For the reply it is
now redundant: W22 drives the immediate-wake order without fix A and passes 50/50 (and passes even with the flush
disabled, because the eager write already puts the small reply in the kernel). Its comment (646) states the reply as
the reason; see N3.

**(5) Drop table delta** (rows of RW-31d-S3-drop-review.md sec. 1; unchanged rows omitted)

| # | Object | Change with S4/S5 | Dropped on | Lock at drop | Verdict |
|---|---|---|---|---|---|
| 1 | `tr_rpc_server` | `Drop` now asserts S (debug) before both branches (2776); runs the close flush before `stop_server` when a core runs on this thread | S (closeImplPart1) | flush: none; `stop_server`: session lock | OK (S2 closed) |
| 4, 6, 7, 8 | listener closure, pump timer + closure, listener `FdWatch`, listener socket | new drop site: `begin_close` (rpc_conn.rs:699-700) inside `with_http`, before `stop_server` | S | ev borrow (RefCell); bridge lock for the closures in `remove_source` (R6 unchanged) | OK |
| 5, 9, 10, 11 | conn closures, `IoWatch`, conn socket, `Conn` | new drop sites: idle conns in `begin_close` (702-709, ev borrow); conns with output: watch dropped in `begin_close` (706), the `Conn` in `CloseFlush::run` (784) after the poll (780) | S | ev borrow / none | OK |
| 12 | `HttpServer` | at close it reaches `stop_server` as an empty shell (no listener, conns, pump) | S | session lock | OK |
| 13 | `CloseFlush` + `mio::Poll` | now wired (was "for S4"); created under ev borrow, run and dropped after it is released | S | none | OK |
| 16 | `ReplyToken` | `Send`; owns a `SessionWeak` by value + `home` mark; new `Drop` (R1) | S when run (count change on S); off S / TLS teardown: `Weak` leaked, no count change | sync reply: session lock (rpcimpl.rs:2345), as before | OK |
| 17 | reply closure | `Send` (compile-time check); still boxed as non-`Send` `tr_rpc_response_func` until RW-31d-U | as row 16 | as row 16 | OK |
| 20 (new) | `NEXT_MARK` static, `THREAD_MARK` TLS `u64` | new; plain integers, no `Drop` | n/a | none | OK |
| 21 (new, test only) | core from `with_in_flight_conn_for_test` (null base, no listener, pump or watch; one unix socketpair end) | created and dropped on the test thread (its `home`) by the seam helper | test thread | none | OK |

No new object crosses threads except `ReplyToken` (by move, inside the reply closure), and its off-thread drop changes
no count. R2, R3, R4 and R6 hold after S4/S5.

**(6) D-697: holds.** `git diff 49c184c1 4949cef6 -- crates/libtransmission/src/tests/` is empty (not even
additions; the S4 flush test `rw31d_conn_core_close_flush_bounded` predates 49c184c1). In rpc_server.rs the five
white-box test bodies (bug21 `bind_unix_socket_rejects_an_over_long_path`; rw23 `construction_starts_nothing`,
`ev_request_rejects_a_null_request`, `the_trampoline_ignores_a_null_request`, `ev_buf_owns_and_frees_its_buffer`) and the
three rw23 reply-token tests are unchanged; the diff touches only the seam helper `dispatch_request_without_connection`
(2908-2942, a helper: allowed by r4 5.1) and adds `mod rw31d_s5_reply_token_tests` (2794-2836). W22's `cfg_attr` line is
unmodified; build.rs keeps the `rustc-check-cfg` line.

## 2. S3 review items claimed as fixed

- Code review 1 (seam helper vacuous): fixed with the second option, a running core without session or unsafe; the
  helper now checks a closed and a stale `RequestRef` against a live in-flight connection and that the live one is
  still reachable. Correct.
- Code review 2 (R3 silent in release): `tr_logAddWarn` added (1167). Correct.
- Code review 3 (DV-8 comment): rewritten with `tr_spawn_async` and DV-8. Correct.
- Drop review S1 (SAFETY text) and S2 (thread assert in `Drop`): fixed, see (3) and (1).

## 3. Findings

MUST-FIX: none.

- **SF-1 (SHOULD-FIX, before RW-31d closes).** No test fails when the S4 flush is not wired: with the guard at
  rpc_server.rs:2782 forced false, W22 passes (sec. 0). W22 tests the eager write; `rw31d_conn_core_close_flush_bounded`
  tests the primitive on a `TestHost`. Nothing checks that `Drop for tr_rpc_server` reaches `flush_for_close` in a
  real session (i.e. that `runs_core_on_this_thread` is true there). Add one library-level test (addition, D-697):
  a session, a client whose request gets a reply larger than the socket buffers (e.g. a large static file from the
  fixture web dir, or `SO_RCVBUF` small) and that does not read until after `tr_sessionClose` returns; it must then
  read the complete response. This is the r4 sec. 3 "slow-reader close test" at the session level.
- **SF-2 (SHOULD-FIX, before RW-31d-U makes `tr_rpc_response_func: Send`).** `ReplyToken::server()` (602-605)
  upgrades the non-atomic `Rc` count with only a debug-build thread check. Once the response type is `Send`, safe
  crate code (rpcimpl) could run the closure off S and race the count in release. Make the rule local and
  release-active, zero unsafe: in `server()`, `if THREAD_MARK.try_with(|m| *m).ok() != Some(self.home) {
  debug_assert!(false, "reply off the session thread"); return None; }` before the upgrade, and say so in the 5.2
  holder (3) sentence ("its `server()` returns None off the thread whose mark it stored").
- **N1 (NOTE).** rpc_server.rs:2778: missing space in "7.2):replies".
- **N2 (NOTE).** `rw31d_reply_token_dropped_in_a_thread_local_destructor_leaks_its_weak` passes whether `HELD` is
  destroyed before or after `THREAD_MARK` (the mark differs from `home` either way), so it does not pin the `try_with`
  Err branch specifically. Acceptable: both orders must leak, and both do.
- **N3 (NOTE, daemon, later unit).** daemon.rs:646 and the test comment at 1105 give the reply flush as fix A's reason
  and say `on_rpc_callback` runs on "another thread"; it runs on S (`rpcNotify`), and since S4 the reply no longer
  depends on fix A. Update the comments when the daemon is next touched; no code change.
- **N4 (NOTE).** R1 leaks the `RcBox<Inner>` allocation (contents already dropped with the last strong ref) for every
  off-thread drop. No current path triggers it (sec. 1 (3)); if one appears, LSan reports it, as r4 sec. 5 intends.

## 4. Verdict

**ACCEPT WITH CHANGES** (0 MUST-FIX, 2 SHOULD-FIX). S4 places the bounded flush before the free, on S, with no lock and
no bridge re-entry; S5's `Send` token, R1 and the 5.2 text are as specified and sound for every current path. SF-1 (a
session-level flush test) and SF-2 (release-active thread check in `server()`) are owed before RW-31d closes and
before RW-31d-U respectively.
