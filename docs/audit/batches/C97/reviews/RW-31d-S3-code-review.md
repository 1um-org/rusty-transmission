# RW-31d S2+S3 code review (worker 97-11, COORD 97)

Scope: `git diff 3153b058 d63b1897 -- crates/libtransmission/src/rpc_conn.rs crates/libtransmission/src/rpc_server.rs crates/libtransmission/src/rpc_http.rs`, commits ff75132f (rpc_http.rs `create_bind_socket_nonblock` / `make_addrinfo` / `bind_socket`), e7d61f22 (rpc_conn.rs, S2), a280426c (rpc_server.rs switch, S3), d63b1897 (S1 review fixes, unsafe recount only). The rest of the codec was reviewed in `RW-31d-S1-review.md`. Measured against design r4 (`RW-31d-design.md`), D-10301..D-10303, D-695/D-697, upstream `libtransmission/rpc-server.cc` and `third-party/libevent/http.c` / `listener.c`. Worktree `target/wt/C97-RV2` at d63b1897.

## Verdict

**ACCEPT WITH CHANGES.** No MUST-FIX in the code. The state machine matches r4 7.1 B01-B21 and each reproduced behaviour names its http.c function. The D-697 checks pass. The open items are records (deviation rows, stale DEV rows, the unsafe figure) and two small code/comment fixes. Rulings on the S3 worker's open issues are in section 2.

## 1. Checks

| Check | Result | Evidence |
|---|---|---|
| D-697: five white-box test bodies unchanged | pass | the rpc_server.rs text from the first `#[cfg(test)]` after `mod http_test_seam` to EOF is byte-identical (old 2820-EOF vs new 2828-EOF, `diff` empty); the `#[cfg(test)]` block at 298 is identical too. Only the seven `http_test_seam` helper bodies changed (new 2741-2827) |
| D-697: migrated tests unchanged | pass | `git diff --quiet 3153b058 d63b1897 -- tests/bug90_regress.rs tests/rw31d_{access,common,conn_extra,evhttp_conn,evhttp_parse,rpc_http,web_listener}.rs build.rs`: exit 0. `git diff --stat 3153b058 d63b1897 -- crates/libtransmission/src/tests/` shows only `mod.rs` (+3 `pub mod` lines), the new files `rw31d_codec.rs`, `rw31d_codec_golden.rs` and `rw31d_conn_core.rs` |
| Each reproduced evhttp behaviour names its http.c function | pass | rpc_conn.rs: B01 `add_conn` 367-369, B02 `accept_all` 347-348, B03/B03u `peer_of` 229-231, B04 `process` 461-462, B05/B06 `fail` 519-521 and 484-489, B11 491-492, B12 505, B13 `handle_request` 540-542, B14/B17 `send_done` 603-606, B15/B16 `start_write`/`conn_writable`/`conn_readable` 563-564, 582-583, 434-436, B18 `free` 429, B19 `reply` 785, B20 `HttpServer` 248-250, B21 `Listener` 81-90. rpc_server.rs `EvRequest` accessors name `evhttp_request_get_*` / `evhttp_*_header` (1043-1110) |
| State machine vs r4 7.1 | pass | see section 3 |
| fd / watch leaks | none found | every `Conn` leaves the table only through `free` / `begin_close` / `HttpServer` drop; `Drop for Conn` drops the watch before the socket (rpc_conn.rs:193-202); `HttpServer::start` drops the watch before the listener on the timer-failure path (locals before parameters); `add_conn` failure paths drop the accepted socket (377-408). Tests `rw31d_conn_core_burst_accept_and_release` and N6 check the fd count |
| Panics on network input | none found in S2/S3 code | slicing in `fill_input` / `flush_out` is bounded by `n` and `out_pos <= out.len()`; ids are `u64` counters; peer text from `SocketAddr`; the codec is S1's |
| Session-thread-only | holds | every watch, timer, `Conn` and `HttpServer` is created and dropped on the session thread; `debug_assert` on `home` in `Drop for Conn` (194-198), `Drop for HttpServer` (265-269) and `CloseFlush::run` (688-694). R6: closures capture only `Arc<SessionWeak>` + `ConnId` (283-298, 392-405) |
| R3 (no `ev` borrow across a call-out) | holds | `ev` is borrowed only in `with_http` (rpc_server.rs:1128-1135), `start_server` (2190, 2282), `stop_server` (2317), `with_retry_timer` (688-691) and the seam; `ConnHost::handle_request` runs from `run_step` after `with_http` returned (rpc_conn.rs:748-762, 769-783) |
| unsafe count | rpc_server.rs 50 -> 8 confirmed; **TOTAL is 1777, not 1819** | `scripts/count-unsafe.sh` on a `git archive 3153b058` tree: rpc_server.rs 50, TOTAL 1816. On d63b1897: rpc_server.rs 8, rw31d_codec.rs 2, rw31d_conn_core.rs 1, TOTAL 1777. 1816 - 42 + 2 + 1 = 1777 (finding 4) |
| Tests | see section 5 | |

## 2. Rulings on the S3 worker's open issues

**(1) The reply closure captures the request id (r4 assigns this to S5). Ruling: acceptable at S3, keep it.** S3 cannot do otherwise: `EvRequest<'a>` now borrows `&'a Inner` (rpc_server.rs `struct EvRequest<'a>`), and the closure is a `'static` `tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant)>` (rpcimpl.rs:34), so it can no longer capture `req` as the old `Copy` pointer wrapper did. rpc_server.rs:1503 `let req_ref = req.req;` and 1509 `let req = EvRequest::new(&server, req_ref);` are exactly the form r4 4.1 bullet 3 specifies ("the closure captures the three", `ConnId` and `u64` being `Copy + Send`). `RequestRef` is two `u64`, so it does not affect the D-19045 `Send` work. S5 then changes only `ReplyToken` (R1, `home`). Stale-reply safety: `ReplyToken::server()` checks the generation, which `start_server` (2195) and `stop_server` (2307) bump. Conn ids restart at 1 in a new `HttpServer`, so this check is what keeps an old reply off a new server's connection; within one server, `rw31d_conn_core_pipelining_one_in_flight` (rw31d_conn_core.rs:408-422) shows a stale `seq` and an unknown conn write nothing. Record: the unit record lists 1503/1509 as S3 lines that bring the r4 4.1 capture forward.

**(2) The 503 when the server is gone at dispatch was removed. Ruling: unreachable, removal stands (no restore).** `ConnHost::handle_request` has a single caller, `run_step` (rpc_conn.rs:748-751). `run_step` is reached only from `on_conn_read` and `on_pump`, and those run only inside `if let Some(h) = r.upgrade() { ... }` / `weak.upgrade()` (rpc_conn.rs:294-297, 396-399). The `Rc<Inner>` `h` stays alive for the whole callback, including the handler. The core exists only in `Inner.ev.http` (rpc_server.rs `EvState`), so no watch or timer can fire once `Inner` is gone: `stop_server` takes the core out and drops it (2317-2329) before `Inner` drops, and `Drop for tr_rpc_server` runs `stop_server` before the `Rc` field drops. The old branch was a Rust-only guard: upstream `handle_request` (rpc-server.cc) sends no 503. It was unreachable before as well, because `stop_server` freed the evhttp before reclaiming `GencbArg` (3153b058 rpc_server.rs `stop_server`). Tests: `rw31d_conn_core_stop_inside_the_handler` and `rw31d_conn_core_reply_after_client_left_and_after_stop` (stop with a request in flight, then reply) write nothing and do not panic. Owed records: DEV rpc_server.158 still describes the trampoline / `Weak::into_raw` argument and must be rewritten (finding 5); `HttpStatus::ServiceUnavailable` stays for the `code()` test (rpc_server.rs:1571-1572, 3022), which is fine.

**(3) The unix listener is now close-on-exec, and an unlink failure in stop_server is ignored. Ruling: keep close-on-exec and add a deviation row; the unlink needs nothing (parity).**
- Close-on-exec: upstream `bindUnixSocket` calls `evconnlistener_new_bind(..., LEV_OPT_CLOSE_ON_FREE, -1, ...)` (rpc-server.cc:676-680). Without `LEV_OPT_CLOSE_ON_EXEC`, libevent sets no `SOCK_CLOEXEC` on the listener (listener.c:224-225) and none on the accepted sockets (`accept4_flags`, listener.c:191-195). The old Rust passed the same flags (3153b058, `bindUnixSocket`). The TCP path already had `LEV_OPT_CLOSE_ON_EXEC` (http.c:3614) and `EVUTIL_SOCK_CLOEXEC` (`create_bind_socket_nonblock`). So the new code differs for unix only: listener and accepted unix connections are now close-on-exec (socket2 default). The difference is observable. Transmission spawns torrent-done scripts through `std::process::Command` (subprocess_posix.rs:31-40, no fd closing), and on upstream those children inherit the unix RPC listener and any open unix RPC connection. Restoring it would take an `fcntl(F_SETFD, 0)` (new unsafe) and would bring back an fd leak, so it is not worth restoring. S6 adds row DV-8 (section 4). The comment at rpc_server.rs:2038-2040 justifies the change with "the daemon execs nothing that could inherit it", which is false (finding 3).
- Unlink: upstream `stopServer` ignores the result of `unlink(address.c_str() + std::size(TrUnixSocketPrefix))` (rpc-server.cc:849), and so does the old Rust (`unsafe { libc::unlink(...) }`, result discarded). The new `let _ = std::fs::remove_file(...)` (rpc_server.rs:2335-2338) is the same `unlink(2)` with the same NUL cut. No row needed. The same holds for the pre-bind `unlink` (rpc-server.cc:674 vs `let _ = std::fs::remove_file(sock_path)`).

## 3. State machine against r4 7.1 (B01-B21)

| Row | Verdict | Notes |
|---|---|---|
| B01 accept, READING_FIRSTLINE, read on / write off, non-blocking, cloexec | ok | `add_conn` 370-427. TCP accepted sockets: cloexec as on evhttp (`LEV_OPT_CLOSE_ON_EXEC`, http.c:3614). Unix: see ruling (3) |
| B02 all pending accepts per readiness | ok | `accept_all` loops to WouldBlock. On EMFILE it breaks and the persistent READ fires again at once (busy loop). That is parity: listener.c logs and returns with the listener enabled. NOTE only |
| B03/B03u peer | ok on Linux; DV-6 elsewhere | `peer_of` 232-237 (finding 8) |
| B04 read dispatch, split and byte-by-byte input | ok | the codec chains firstline -> header -> get_body -> read_body as the C does (rpc_http.rs:2508-2509, 2564, 2471), so one `process` call takes every complete state |
| B05 400 page then close / B06 silent close on EOF | ok | `fail` -> `evhttp_connection_incoming_fail` -1 frees, 0 goes to `handle_request` -> `SendError(response_code)` |
| B07 no timeout | ok | no timer except the pump |
| B08/B09 body by method, no limit | ok | codec; `READ_BUDGET` only bounds one readiness (DV-9) |
| B10 chunked + trailer | ok | `ReadingTrailer` state handled (478) |
| B11 100-continue | ok | written in `process` `More` (491-499); its completion only turns WRITE off (`conn_writable` 598) |
| B12 417 | ok | `SendError` -> `start_write`; the page carries `Connection: close`, so `send_done` frees |
| B13 501 after the request is complete | ok | `handle_request` 543-561 |
| B14 one in flight, deferred parse | ok | `send_done` sets `pump` and starts the 0 ms timer and never parses inside `reply` (`rw31d_conn_core_pipelining_one_in_flight` checks it) |
| B15 partial writes | ok | `flush_out` to WouldBlock, WRITE re-armed only while output is pending |
| B16 close detection while writing | ok | READ armed only in `Writing`. On EOF or error the connection is freed and the output dropped, as `evhttp_error_cb` -> `evhttp_connection_fail_` (http.c:1479-1540) with no `EVHTTP_CON_READ_ON_WRITE_ERROR` on a server connection |
| B17 keep-alive / close | ok | `evhttp_send_done_need_close`, fresh request and new `seq` |
| B18 idle close released | ok | READ armed in `Reading`; EOF on empty input -> `fail(Eof)` -> free |
| B19 reply to a gone request | ok | `reply` checks conn, `seq` and `InFlight` (630-639); `with_request` likewise |
| B20 stop with open connections | ok | `HttpServer` drop order: listener watch, listener, conns (each watch then socket), pump |
| B21 listener | ok | `bind_socket` / `make_addrinfo` 1:1 (rpc_http.rs:3203-3378); SO_KEEPALIVE, SO_REUSEADDR (TCP), backlog 128; unix unlink, chmod |

Mirror of the armed state (`Conn.armed`) against the bridge's one-shot state: `dispatch_ready` disarms every fired direction and runs each fired callback unless it was disarmed since (timer_ev.rs:922-964, `run_io`). Two directions can fire together. When WRITE runs first and re-arms READ while the mirror still says READ is armed, the `set_armed` call is skipped, but the pending READ callback still runs (it is `active`) and resyncs the mirror. I found no order that leaves a direction disarmed in the bridge and armed in the mirror with no callback pending.

## 4. Deviation rows S6 owes (D-10301 (B): one row per difference)

From r4 7.2, settled by the code:
- **DV-1** eager write (`start_write` 565-580).
- **DV-2** drain-before-close (`Drop for Conn` 193-202), **with its 4 MiB cap** (`DRAIN_BUDGET`, 71). A peer that sends more than 4 MiB of unread bytes still gets an RST on close.
- **DV-3** session-close flush (S4; `CloseFlush` is in place but not wired yet).
- **DV-4** 0 ms pump timer for `read_more_deferred_cb`.
- **DV-5** one-shot `IoWatch` READ/WRITE instead of bufferevent enable/disable.
- **DV-6** unix peer: `peer_of` returns `localhost`/0 on every platform (235). On glibc this equals the evhttp value (N1). On macOS, evhttp's `name_from_addr` calls `event_errx(1, ...)` (exits the process) if `getnameinfo` fails on the zeroed AF_UNIX address (http.c:4366-4375). The row must say so, plus the IPv6 link-local difference: `sa.ip().to_string()` drops the `%scope` that `getnameinfo(NI_NUMERICHOST)` prints (finding 8).
- **DV-7**: N7 pins the same outcome on both builds (full 200 then close; rw31d_conn_extra.rs:351-383), so no row unless the gate shows a difference.

New rows:
- **DV-8** unix listener and accepted unix connections close-on-exec (ruling 3).
- **DV-9** read budget: up to 256 KiB per READ readiness (`READ_BUDGET`, rpc_conn.rs:68) where a bufferevent reads at most 16 KiB per callback (`MAX_SINGLE_READ_DEFAULT`, bufferevent_ratelim.c:182). No wire difference; it can be folded into DV-5 if the row says so.
- **DV-10** the 4 MiB drain cap (or as part of DV-2, as above).
- **DV-11** `make_addrinfo` prints a resolver error as `[warn] getaddrinfo: error <n>` (rpc_http.rs:3333) instead of `evutil_gai_strerror` text (stderr only; avoiding an unsafe C-string read).
- **DV-12** macOS: `SO_NOSIGPIPE` is set on each accepted socket, and a failure closes the connection (rpc_conn.rs:380-389). evhttp relies on the process-wide `SIG_IGN` (session.rs:5263, still in place). The branch has never been compiled: every build goes through `scripts/dev.sh` (Linux) (finding 7).
- **DV-13** a core that cannot be made (no `FdWatch` or pump timer) counts as a failed bind and goes to the retry path (rpc_server.rs `let http = listener.and_then(...)`). evhttp's `evhttp_new` failure returned without a retry (DEV rpc_server.252).

Stale DEV rows to rewrite in the same pass (finding 5): **rpc_server.150** (`CStr::from_ptr` views are gone), **rpc_server.156** (the manual `sun_path` copy is now `SockAddr::unix`), **rpc_server.158** (trampoline / `Weak::into_raw`, and the 503 branch, ruling 2), **rpc_server.252** (`evhttp_new` null is now a null base).

## 5. Tests run

`scripts/dev.sh cargo test -p libtransmission --lib -- rw31d bug90 rpc_server:: rw31c_bridge_io` (Linux container, d63b1897, `upstream/` copied by the rulebook rsync): `test result: ok. 237 passed; 0 failed; 1 ignored; ... finished in 331.49s`. The ignored test is W22 (`rw31d_evhttp` cfg still emitted until S4). The run covers the 157 phase-1 rw31d_* tests, N1-N7, the 16 rw31d_conn_core tests, the codec tests, `bug90_regress`, the rpc_server.rs in-file tests (incl. the five seam tests) and `rw31c_bridge_io`. Gates (G0, GRPC, GW, hang loops) are not run here; that is COORD/S6 work.

## 6. Findings

1. **SHOULD-FIX** (5.1 seam, rpc_server.rs:2805-2813). `dispatch_request_without_connection` claims to cover "a closed connection and a stale request number", but both `RequestRef`s run on an `Inner` with no core, so `with_http` returns `None` before any connection or `seq` lookup, and `{conn: 7, seq: 0}` is not stale relative to anything. The same applies to `request_without_connection` (2781-2799). The tests do not pass vacuously: the no-core path is the null-request path of the old helpers. But the r4 5.1 wording ("for a closed connection and for a stale seq") is carried by `rw31d_conn_core_pipelining_one_in_flight` (rw31d_conn_core.rs:408-422) and `rw31d_conn_core_reply_after_client_left_and_after_stop`, not by the helper. Fix: either correct the helper comment to "no server core" and name those two tests in the unit record, or give the helper a running core. The second needs a session or an event base, which the old helper got through unsafe, so the first fix is preferred.
2. **SHOULD-FIX** (rpc_server.rs:1128-1135). In release builds a failed `try_borrow_mut` in `with_http` returns `None` silently. In `on_conn_read` that consumes the one-shot READ without re-arming it, and the connection then hangs forever. It can happen only on an R3 bug, and the debug assert catches that in tests. Add a `tr_logAddWarn` (or `eprintln!`) on that branch so a release hang has a trace.
3. **SHOULD-FIX** (comment, rpc_server.rs:2038-2040). "the daemon execs nothing that could inherit it" is wrong: `tr_spawn_async` (subprocess_posix.rs:25-40) runs torrent-done scripts with `std::process::Command`. State the actual reason (close-on-exec stops the listener and the connections from leaking into scripts) and name DV-8.
4. **SHOULD-FIX** (records). The unsafe figure: at d63b1897 `scripts/count-unsafe.sh` gives **TOTAL 1777** (base 3153b058: 1816). The breakdown is rpc_server.rs 50 -> 8 (-42), rw31d_codec.rs +2 (F1, 1121 and 1212) and **rw31d_conn_core.rs +1 (S2, 126; not mentioned in the claim)**. The "1819" in the claim is the pre-S3 figure (1816 + 3). Put 1777 and the three test lines in the unit record. This matches r4 6 (1774 for the non-test delta) plus 3 test unsafes.
5. **SHOULD-FIX** (records, S6). Rewrite DEV rpc_server.150, .156, .158 and .252 (section 4); their texts describe code that no longer exists.
6. **SHOULD-FIX** (records, S6). Add deviation rows DV-8 to DV-13 and the settled DV-2/DV-6 text (section 4).
7. **NOTE** (rpc_conn.rs:380-389). The `target_vendor = "apple"` branch has not been compiled in any gate. Its pieces exist: `sys_setsockopt<T: CPlain>` (sys_net.rs:17) with `i32: CPlain` (sys_net.rs:180), and `libc::SO_NOSIGPIPE` on Apple targets. Check it with a macOS build before a mac release, or note the gap in the gate record.
8. **NOTE** (rpc_conn.rs:232-237). `peer_of` uses `sa.ip()` only, so an IPv6 link-local peer loses its `%scope` suffix, which getnameinfo prints. A deprecated IPv4-compatible address (`::a.b.c.d`) prints as hex in Rust and dotted in glibc `inet_ntop`. Either can change a whitelist match only for such peers. Both go in DV-6.
9. **NOTE** (rpc_conn.rs:154, 217). `fill_input` and `drain_readable` allocate a 64 KiB `Vec` per readiness or close. This is not a correctness problem. A reused buffer would be cheaper and can wait for RW-31f.
10. **NOTE** (rpc_conn.rs:434-454, parity). In `Writing`, a client that sends without reading grows `input` without a bound (C14). evhttp has the same behaviour: a bufferevent with no read callback and no watermark. It is a hardening candidate for later, not this unit.
11. **NOTE** (sys_net.rs:1834, S1g, outside this diff). `sys_getaddrinfo` decodes `sin6_flowinfo` with `from_be_bytes`, but std/socket2 store `SocketAddrV6::flowinfo` raw, so a non-zero flowinfo would be byte-swapped on bind. `getaddrinfo` with `AI_PASSIVE` returns 0, so nothing changes here. Worth a one-line fix when sys_net.rs is next open.
