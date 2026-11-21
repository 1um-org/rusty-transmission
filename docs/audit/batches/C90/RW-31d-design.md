# RW-31d design note (phase 2), r2: evhttp → own HTTP/1.1 responder

Unit: RW-31d (PLAN-units-rewrites, C87g). Base: 1c022e10 (B89 gate record). r1: worker 93-3 (3dbfb86b). r2: worker 93-10 for COORD 93, answering review 1 (`reviews/RW-31d-design-review-1.md`, b645c94c, ACCEPT WITH CHANGES) and the phase-1 results (C90-T 582a0c62: `RW-31d-phase1-notes.md` and the 157 tests in `crates/libtransmission/src/tests/rw31d_*.rs`). No code in this note.

Line numbers are at 1c022e10 unless marked "port" (7984a6a0) or "C90-T" (582a0c62).

## r2 changes

| Review item | What r2 does | Where |
|---|---|---|
| 1. httparse → 1:1 parser port | httparse and its vendoring are dropped. The request parser (request line, headers with obs-fold, body length, chunks, trailers, line reader) is a 1:1 port of http.c with the C lines above (D-695). The `\r\n\r\n` re-parse rule is gone; parsing is per line. P02, P04, P08, P11, P18 are named as acceptance tests. | sec. 0, 1.2 A, 1.2 items 4-6, 7 S1 |
| 2. missing behaviours | Added: first-match case-insensitive input header lookup, LWS trim, body-by-method rule, key CR/LF check, 501 only after the body is read. | 1.2 items 6, 9, 10, 18 |
| 3. ReplyToken kept, R3 seams | `ReplyToken`, `reply_token()`, `server()`, `invalidate_replies` keep their names; each token owns a fresh `SessionWeak`, so the weak count stays 2 and every rw23 reply-token test passes unmodified. The kept seams are listed. | 1.1 (seams list), 4.1, 5 R1 |
| 4. five white-box tests | All five listed, `construction_starts_nothing` included, each with its replacement assertion. | 5.1, Q7 |
| 5. D-19045 own unit | Its own unit RW-31d-U (UNS-07b) with one atomic commit: rpcimpl.rs, ten test files, the `tr_rpc_idle_data { session: … }` literal; full site list; the `Rw23*` HTTP tests stay untouched. Asked as Q8 with the test-edit exception. | 4.2, Q8 |
| 6. close flush | Budget `min(1 s, deadline − now)` with the deadline of `closeImplPart1`; unread input drained before close (close path and normal close-after-reply); single-write fallback when `Poll::new` fails. | 3 steps 2d, 2e; 1.2 item 22 |
| 7. bridge hunk | Register after `None` (never reregister), WRITABLE only while output is pending, watch dropped before the socket is closed, no-spin test for WRITABLE and `None`. Proposed as the micro-unit RW-31b2 before RW-31c and RW-31d (Q1). | 2.1, Q1 |
| 8. D-19047 / BUG-89 | Own paragraph: `start()` stays the only start entry, rpc_server.rs never touches `rpc_func_`, the close loops run on a base with the D-19047 (1) change, startup-race failures are classed BUG-89. | 3.1 |
| 9. no daemon test hook | Dropped. Fix A stays (D-19041). W22 is the library-level test without fix A. | 3 (end), sec. 8 |
| 10. plan | Precondition: phase 1 type-checked and green on evhttp (done at 582a0c62, W22 failing as expected) before S3. Cross-thread drop review scheduled after S3 and after S5. The 90-loop set is named. | 7 |
| phase-1 results | The seven observed evhttp behaviours (escaped 421/409 bodies, no idle timeout, 501 page after HEAD+body, P17 -32700, host whitelist default, W18 AI_ADDRCONFIG, W22 flush) are each mapped to the mechanism that reproduces it. r1's "50 s read/write timeouts" was wrong and is removed. | 1.3 |
| open questions | Reduced to Q1, Q7, Q8 (OWNER). The others are COORD rulings, recorded in 8.2. | 8 |

## Binding constraints (restated)

- D-695 (RULEBOOK-OPS "Migrations and third-party C"): evhttp paths we port ourselves are ported 1:1 with the C line above. That applies to the request parser, the response header rules, the error page, `evhttp_request_get_host`, the URI check, the date format and `make_addrinfo`. The server object, the connection state machine and the loop integration are own design.
- D-697: test-first. The phase-1 tests are migrated first, pass on the evhttp build, then pass unmodified on the new code; none removed; every changed line listed with its reason. Where this note and the evhttp build disagree, the phase-1 tests on the evhttp build are the oracle.
- D-19029 (4): lock-enabled base; a separate cross-thread drop review; no blocking libevent call under a lock; 90 hang loops with stacks captured inside the Linux container (D-19004).
- D-19029 (5): one occurrence of the unexplained rw13a no-result hang in any RW-31d gate stops the unit until it has stacks and a cause.
- D-19041 add: replies are flushed before the server is freed at session close. Its test (W22, and the 300-round close-http loop) is migrated first. Fix A in crates/daemon stays as reference timing.
- D-19045 add (UNS-07b): `tr_rpc_response_func: Send`, the AssertSend at the rpcimpl caller removed. Per review item 5 it is its own unit with its own atomic commit, after the responder is green. It edits ten test files, so it needs the OWNER's test-edit exception under D-697 (Q8).
- D-19047: BUG-89 (callback set before the server can answer; `rpc_func_` no longer a plain cross-thread field) is a separate unit on track C, after C87. RW-31d does not do it and must not collide with it (sec. 3.1).

## 0. Summary of the choices

- Wire format, ported (D-695): `rpc_http.rs` holds a 1:1 port of the evhttp request side (`evbuffer_readln` CRLF mode, `evhttp_parse_firstline_`/`evhttp_parse_request_line`/`evhttp_parse_http_version`, `evhttp_parse_headers_` with continuation lines, `evhttp_get_body_length`, `evhttp_method_may_have_body`, `evhttp_handle_chunked_read`, `evhttp_read_trailer`, `evhttp_find_header`, `evhttp_add_header` checks) and of the response side (`evhttp_make_header` and its `maybe_add_*` helpers, `evhttp_response_needs_body`, `evhttp_send_page_` template, reason table, `evutil_date_rfc1123`, `evhttp_request_get_host`, `evhttp_uri_parse_with_flags(NONCONFORMANT)`). Each Rust block has its C lines above as `//|` comments. No third-party parser; httparse is not vendored. 0 unsafe in the module.
- Server, own design: `rpc_conn.rs` holds the listener, the connection table and the per-connection state machine, driven by the ported codec.
- Event loop: no new thread. The listener and every connection are `FdWatch` sources on the session base's mio bridge (`timer_ev.rs` `Bridge`, RW-31b). Handlers run on the session thread at the same point as under evhttp. RW-31f later turns the bridge into the session thread's own `mio::Poll`; the server moves with it unchanged.
- Prerequisite: the bridge watches READABLE only (`timer_ev.rs:723-747`, re-register at :801). The interest API (WRITABLE, `None`, register-after-None) is proposed as its own micro-unit before RW-31c and RW-31d (sec. 2.1, Q1).
- No server timeouts: evhttp's server side has none here (phase 1, C15/P10), so the new server has no timeout timer.
- D-19041: the reply is written eagerly; `closeImplPart1` calls a bounded flush (`min(1 s, deadline − now)`, no lock held) just before `rpc_server_ = None` (sec. 3).
- D-19045: on our side (S5) the reply closure captures a `Send` `ReplyToken` (names and tests kept). The rpcimpl alias change and the test edits are the separate unit RW-31d-U (sec. 4.2).
- Unsafe: rpc_server.rs 50 → 8 (−42); sys_net.rs +3 for a safe `getaddrinfo` wrapper (W18, sec. 1.3); rpcimpl.rs −1 in RW-31d-U if `tr_ctor` is `Send` (sec. 6).

## 1. evhttp call sites and what replaces them

### 1.1 Call sites in rpc_server.rs (code lines; the `//|` upstream lines stay as they are)

| Line(s) | Today | Replacement |
|---|---|---|
| 552-556, 644 | `EvState { httpd: evhttp_unique_ptr, gencb_arg: *const GencbArg, start_retry_timer }` | `EvState { http: Option<HttpServer>, start_retry_timer }`. `HttpServer` (rpc_conn.rs) owns the listener socket, its `FdWatch`, the connection table and the pump timer (sec. 5). |
| 622-626 | `struct GencbArg` (leaked Box handed to libevent) | removed; the listener watch closure owns its `Arc<SessionWeak>` |
| 728, 767 | `use evhelpers::evhttp_unique_ptr`, `use tr_libevent_sys::*` | removed (no libevent import left; `event_base()` is still read for `FdWatch::new`) |
| 1037-1146 | `EvRequest(NonNull<evhttp_request>)`: `has_connection` 1047, `peer` 1053/1060, `add_header` 1069/1078, `input_header` 1083/1088, `command` 1098, `uri` 1103, `host` 1113, `body` 1124/1129/1134, `reply` 1144 | `#[derive(Clone, Copy)] struct EvRequest<'a> { server: &'a Inner, conn: ConnId, seq: u64 }`. Same method names and signatures (`command()` returns the codec's `Method`). Each method borrows `server.ev` for the call only and finds the connection by id; a closed connection or an old `seq` makes the method a no-op (`has_connection` false, `peer` None, `reply` drops), as the null checks today. `input_header` is the ported `evhttp_find_header` (1.2 item 9). Request data is owned by the connection's in-flight slot; output headers are an ordered `Vec<(Vec<u8>, Vec<u8>)>` there. |
| 1149-1168 | `EvBuf` (evbuffer_new/add/free) | `struct EvBuf(Vec<u8>)`: `new()` returns `Some` (the BUG-20 null branches at 1217 and 1291 stay as unreachable `else`), `add` appends, plus a safe `len()`. Callers 1217, 1234, 1286 unchanged. |
| 1363, 1536, 1847 | `evhttp_cmd_type_EVHTTP_REQ_GET/POST/OPTIONS` | `Method::Get/Post/Options` |
| 1759-1791 | `extern "C" fn handle_request(req_raw, arg)` + `&*(arg as *const GencbArg)` (1786) | `fn handle_request(req: EvRequest<'_>)`, called by the state machine with the server already upgraded. Body from 1792 on unchanged. |
| 1806 | `Server: Transmission` | unchanged (Transmission's header) |
| 2000-2075 | `bindUnixSocket` (`mem::zeroed` 2015, `CStr::from_ptr` 2020, `unlink` 2035, `evconnlistener_new_bind` 2046, `chmod` 2059, `evhttp_bind_listener` 2071) | `bind_unix_socket(path: &[u8], mode) -> Option<Listener>`: socket2 `Domain::UNIX`, `SockAddr::unix`, `std::fs::remove_file`, `listen(128)`, `std::fs::set_permissions`. Over-long-path check (BUG-21, dev rpc_server.264) and chmod warning kept. |
| 2126-2178 | `tr_evhttp_bind_socket` → `evhttp_bind_socket` | `bind_tcp(address, port) -> Option<Listener>`: 1:1 port of http.c `bind_socket`/`make_addrinfo`: `sys_getaddrinfo(address, port, AF_UNSPEC, SOCK_STREAM, AI_PASSIVE | AI_ADDRCONFIG)` (new safe wrapper in sys_net.rs, 1.3 row W18), first result only, then `SO_KEEPALIVE`, `SO_REUSEADDR`, non-blocking, cloexec, bind, `listen(128)` (http.c:4407-4411, 3568). IPV6_V6ONLY not set. |
| 2197-2208 | `event_base()`, `evhttp_new`, `evhttp_set_allowed_methods(GET|POST|OPTIONS)` | `event_base()` kept; the allowed set is a codec constant |
| 2223-2239 | bind calls, `evhttp_free` on failure | the failed `Listener` is dropped |
| 2277-2286 | `evhttp_set_gencb`, `httpd.reset` | `HttpServer::start(listener, weak)` registers the listener `FdWatch` and stores the server in `ev` |
| 2320-2337 | take httpd + gencb_arg, `drop(httpd)`, `Box::from_raw(gencb_arg)` | take `HttpServer` out of the RefCell and drop it: per connection, watch first, then drain and close the socket (R2) |
| 2342-2346 | `libc::unlink` of the unix path | `std::fs::remove_file`, error ignored |
| 2797-2908 | five white-box tests on the evhttp seam | adapted, each with its replacement assertion (sec. 5.1, Q7) |

Kept unchanged (R3 seams, used by tests and other modules): `rpc_server_`, every `*_for_test` hook (incl. `weak_count_for_test`), `HttpStatus`, `simple_response_body`, `response_text`, `rpc_socket_mode_text`, `tr_rpc_address`, `rpc_gzip`, `set_password`, `settings`, `Inner`, `SessionWeak`, `ReplyToken`, `reply_token()`, `ReplyToken::server()`, `invalidate_replies`, `bare_inner` (test helper), `tr_rpc_server::start()` (the only start entry, sec. 3.1).

### 1.2 evhttp behaviour to reproduce (libevent `upstream/third-party/libevent/http.c`, vendored 2.2)

A. Parsing is a 1:1 port, line by line, as evhttp does it: the input buffer is read with the ported `evbuffer_readln(EVBUFFER_EOL_CRLF)` (line ends at `\n`, an optional `\r` before it is cut). Each complete line is handled at once; an error surfaces on the line that causes it. Cost is O(n) for a slow writer (P19 byte-by-byte, P01 split). The tests that pin this parser: P02 (space after the version accepted), P04 (target with a space, version after the last space), P08 (`illegal request\r\n`, no blank line, no half-close: 400 at once), P11 (folded header joined with one space), P18 (header line without a colon: 400), P12/P13 (negative or non-numeric Content-Length: 400), P06 (empty then half-close: no bytes), P09 (incomplete head then EOF: no reply). The error-to-reply mapping (400 page versus silent close) is ported from `evhttp_connection_fail_`/the incoming-connection branch.

1. Status line `HTTP/<req major>.<req minor> <code> <reason>` (http.c:539-541); a request without a version gets 1.1 on error pages (2895-2899).
2. Header order: Transmission's own headers in insertion order (Server first, then X-Frame-Options, Content-Security-Policy, ...), then evhttp's additions (529-582), in this order:
   - `Date` (HTTP/1.1 only, unless present), `evutil_date_rfc1123`: `%a, %d %b %Y %H:%M:%S GMT`;
   - `Connection: keep-alive` for an HTTP/1.0 request with `Connection: keep-alive`;
   - `Content-Length` when (1.1 or keep-alive) and the response needs a body, unless Content-Length or Transfer-Encoding is present;
   - `Content-Type: text/html; charset=ISO-8859-1` when the response needs a body and has no Content-Type, even for an empty body (405 and OPTIONS);
   - request `Connection: close`: remove any `Connection`, add `Connection: close` at the end.
   "Needs a body" (356-363): code not 204, 304 or 1xx, method not HEAD or CONNECT.
3. The body buffer is always written after the head, whatever "needs a body" says: the rule only controls Content-Length and the default Content-Type (`evhttp_send_` writes head then the whole body buffer). This is what produces C04 (1.3). Responses are never chunked.
4. Request body length (`evhttp_get_body_length`): `Transfer-Encoding: chunked` (trailers appended to the input headers, `evhttp_read_trailer`), else Content-Length (a negative or non-numeric value is 400), else no body (2236-2240).
5. Body by method (`evhttp_method_may_have_body`, 2194-2212): HEAD, TRACE and unknown methods never read a body; Content-Length, Transfer-Encoding and Expect are then ignored, and a bad length on them is not an error. GET, POST, PUT, DELETE, OPTIONS, CONNECT, PATCH read one. Items 4 and 6 apply only on the reading path.
6. `Expect: 100-continue` on HTTP/1.1, on the reading path, with a body pending and nothing buffered yet: write `HTTP/1.1 100 Continue\r\n\r\n` before reading the body (2243-2262, 392-410). Any other Expect value gets 417. transmission-remote (curl) sends Expect on POST bodies over 1 KiB, so this path is hot.
7. Allowed methods: GET, POST, OPTIONS. Any other method gets 501 from the framing layer (3481-3485, in `evhttp_handle_request`). That check runs after the request is complete: for a method that reads a body, the state machine answers 501 only after the whole body is read; for HEAD/TRACE/unknown, right after the head. 405 comes only from Transmission's handlers.
8. Framing error page (`evhttp_send_error`, 2801-2827; `evhttp_send_page_`, 2895-2908): output headers cleared; `Content-Type: text/html` and `Connection: close` (plus Date and Content-Length per item 2); body `<HTML><HEAD>\n<TITLE>%d %s</TITLE>\n</HEAD><BODY>\n<H1>%s</H1>\n</BODY></HTML>\n` with libevent's reason phrases; no `Server` header; then close.
9. Input header lookup (`evhttp_find_header`): case-insensitive key compare, first match wins on duplicates (Authorization, X-Transmission-Session-Id, Accept-Encoding, Host). Stored values have leading and trailing LWS (SP, HT) trimmed (`evhttp_parse_headers_`/`evhttp_append_to_last_header`). H37, P11 and the A group depend on it.
10. Output headers (`evhttp_add_header`): a key containing CR or LF is refused; a value with CR or LF not followed by SP/HT is refused (W08). A refused header is silently missing. Applied in `add_header` after the existing cut at NUL (1073).
11. Limits: none. `max_headers_size` and `max_body_size` are `EV_SIZE_MAX` (3678-3679) and Transmission does not set them; the ported size checks stay with that constant. P15-P17 pin it (3 MiB header, target, body accepted).
12. Keep-alive and close (2777-2793): close after the reply when HTTP/1.0 without `Connection: keep-alive`, or the request or response has `Connection: close`; otherwise read the next request on the same connection.
13. Pipelining: one request in flight per connection; reading is off while it is handled (3471). Bytes already buffered are parsed on a later loop turn after the reply is written (a 0 ms per-server pump timer, the model of `evhttp_start_read_`'s deferred read), never inside `reply()`.
14. Timeouts: none on the server side (1.3 row "no idle timeout"). No read, write or idle timer exists.
15. Host (`evhttp_request_get_host`, 4139-4170): the host of an absolute-form URI if any, else the `Host` header with a trailing `:digits` cut.
16. URI: `uri()` is the raw request-target; a target that `evhttp_uri_parse_with_flags(EVHTTP_URI_NONCONFORMANT)` rejects gets 400.
17. Listener: unix path from the `unix:` prefix; unlink before bind; chmod to socket_mode; backlog 128 for both kinds. Accepted sockets are non-blocking and cloexec; no TCP_NODELAY. All pending accepts are taken per readiness, until WouldBlock.
18. Peer string (`name_from_addr`, 4356-4388, getnameinfo NI_NUMERICHOST): IPv4 dotted, IPv6 compressed, v4-mapped `::ffff:a.b.c.d` (Rust `Ipv6Addr` Display matches). Link-local scope: number in Rust, interface name in getnameinfo. Unix socket: evhttp zeroes `sun_path[0]` (4235-4240); glibc returns `localhost`/0, macOS getnameinfo probably fails (peer absent). COORD ruling (8.2): pin the Linux value with a test on the evhttp build, record any difference as a DEVIATIONS row; W14 and the log path must not depend on the unix peer value.
19. SIGPIPE: `send_with_flags(MSG_NOSIGNAL)` on Linux (socket2, safe); on macOS socket2 `set_nosigpipe` on each accepted socket. If that needs socket2's `all` feature, it is a Cargo.toml line (no unsafe), checked at S2.
20. Eager write: `reply()` serializes into the connection's output buffer and tries one non-blocking write at once; the rest goes out on WRITABLE readiness. evhttp writes on the next loop turn. Toward earlier delivery only; a DEVIATIONS row. It is the first half of the D-19041 fix (sec. 3).
21. Bind resolution: `make_addrinfo` hints `AF_UNSPEC`, `SOCK_STREAM`, `AI_PASSIVE | AI_ADDRCONFIG`, first result (1.3 row W18).
22. Close: before closing a socket the server reads and discards what is already readable (non-blocking, until WouldBlock or EOF, never waiting), so that unread client bytes (for example a HEAD body, C04) do not make the kernel send RST over a reply the client has not read. This applies to the normal close-after-reply path and to the close flush. evhttp closes directly; the difference is only fewer RSTs, recorded in the DEVIATIONS row of item 20.

### 1.3 Behaviours observed on the evhttp build in phase 1 (C90-T 582a0c62), and how the new code reproduces each

| Observed (phase-1 notes) | Tests | Mechanism in the new code |
|---|---|---|
| 421 and 409 bodies: everything after the `<h1>` heading HTML-escaped (`&lt; &gt; &quot; &#39; &amp;`), BUG-21 deviation; the advisory markup shows as text | A33, A36-A39, A41, A43, H01, H02, H04, H37, H46, H49 | By construction: the bodies come from `simple_response_body` (kept, R3 seam) through the unchanged handler body; the codec writes body bytes verbatim. Whether to un-escape the fixed markup is a separate BUG-21 question, not RW-31d. |
| No idle or read timeout on server connections (`http->timeout` is used only after `evhttp_set_timeout`, http.c 4334-4336, never called); after 55 s idle the connection is open and the next request is served | C15, P10 | 1.2 item 14: no timeout timer. r1's 50 s timeouts are withdrawn. A half-received head waits forever, as on evhttp. |
| HEAD with a body: 501, `Connection: close`, no Content-Length, and the 113-byte 501 page after the head | C04 | 1.2 items 3 (body always written, Content-Length only if "needs a body"), 5 (HEAD reads no body), 7 (501 after the head for HEAD), 8 (page), 22 (unread body drained before close). |
| 3 MiB non-JSON POST body: JSON-RPC 2.0 error, `"code":-32700`, `id` null, no `result` | P17 | By construction: the body reaches the unchanged `handle_rpc` path intact (no size limit, item 11); rpcimpl produces the error. |
| Host whitelist on by default (empty list, no password): `Host: evil.example` gets 421 | H34 | By construction: the whitelist check is in the unchanged handler, fed by the ported `host()` (item 15). |
| `[::1]` bind fails in the container: libevent resolves with `AI_ADDRCONFIG`, glibc refuses `::1` without a non-loopback IPv6 address; the test skips there and must pass on a host with IPv6 | W18 | Item 21: a 1:1 port of `make_addrinfo` through a new safe wrapper `sys_getaddrinfo` in sys_net.rs (libc `getaddrinfo`/`freeaddrinfo`, 3 unsafe lines with SAFETY comments). Platform resolution, so Linux and macOS each behave as the evhttp build does. Rejected: std `ToSocketAddrs` (passes no `AI_ADDRCONFIG`, so it would bind `[::1]` where evhttp does not); an emulation through `sys_getifaddrs` (0 unsafe, but it copies glibc's rule only, not macOS's). |
| Session-close reply lost or empty in 38-44 of 50 rounds (flush-before-free defect, D-19041) | W22 | Sec. 3: eager write, then the bounded close flush before the server is freed. W22 must pass with 0 lost. |

Phase-1 test edits (A50 `Connection != close` on the 301, the C15/P10 doc comments, the W listener import) are D-697 lines of phase 1, listed in its notes; phase 2 changes no rw31d_* line.

## 2. Event-loop integration while the session thread still runs libevent

- Sources: the listener fd and each connection fd are `FdWatch`es on `Bridge::for_base(session.event_base())` (timer_ev.rs:846-865). Callbacks run on the session thread inside `Bridge::on_poll` → `dispatch_ready` (761-804): same thread, same loop, same order relative to timers as the evhttp callbacks today.
- D-19029 (4), point by point:
  - Lock-enabled base: no new base; the session base is lock-enabled (evthread, session_thread.rs:358-395).
  - No blocking libevent call under a lock: RW-31d makes no direct libevent call. Through the bridge, `add_source*` calls `event_add` on the bridge poll event under the bridge state lock (non-blocking, existing design); `remove_source` uses `event_del_noblock` (497-516) and waits on the Condvar only while another thread runs that callback. All server callbacks run on the session thread and every server `FdWatch` is dropped there (R2), so the wait never happens; a `debug_assert` on the dropping thread makes it checkable. `stop_server` holds the session `unique_lock` (2308) while it drops watches, which do not block. The close flush (sec. 3) runs before that lock is taken.
  - Cross-thread drop review: a separate, named review step after S3 and after S5 (sec. 7), input sec. 5.
  - Hang loops: sec. 7 S6.
- Re-entrancy: a handler may stop the server under our feet (`tr_sessionSetRPCEnabled(false)` from an RPC handler runs `stop_server` at once, `run_in_session` 676-691). Rules: no `RefCell` borrow of `ev` and no `&mut Conn` across `handle_request` or `tr_rpc_request_exec`; after every call-out the connection is looked up again by id and the generation checked; dropping the watch whose callback is running is safe (`dispatch_ready` holds its own `Arc` of the callback, `wait_not_running` skips its own thread).
- Not a separate RPC thread (option B: own `mio::Poll` thread, requests posted with `run_in_session_thread`, replies over mpsc + `mio::Waker`, joined in `tr_sessionClose`): it adds a hop and a second ordering domain, a join in the close path, and RW-31f would fold it back. B is the fallback only if the OWNER refuses the bridge change (Q1). Under B, the D-19041 flush runs on the RPC thread and `Drop` joins it with the same budget.

### 2.1 Bridge interest hunk (proposed micro-unit RW-31b2, timer_ev.rs, about 50 lines, no unsafe)

- `add_source_with(fd, Interest, cb: Box<dyn FnMut(i32, Ready) + Send>)`; `add_source` stays the READABLE wrapper, so tr_udp, tr_lpd and watchdir are unchanged.
- `set_interest(token, Option<Interest>)`. `None` deregisters but keeps the token and clears a per-source `registered` flag. `Some` on a source whose flag is clear calls `register`, never `reregister` (on epoll, `EPOLL_CTL_MOD` on a deregistered fd fails with ENOENT, and `dispatch_ready` ignores reregister errors today, so the connection would go silent).
- `dispatch_ready` re-registers with the source's stored interest (READABLE is hard-coded at 801 today) and skips sources whose interest is `None`.
- Caller rule (RW-31d): WRITABLE is set only while the output buffer is non-empty and cleared as soon as it empties; otherwise the level-trigger emulation spins on an idle writable socket. Read interest is `None` while a request is in flight.
- Order rule: a source's watch is dropped (deregistered) before its fd is closed, on the session thread.
- Tests in timer_test: writable readiness delivered; no spin with interest `None`; no spin with WRITABLE removed after the buffer empties; `Some` after `None` delivers again (the ENOENT case); full timer_test and the bridge regress tests unchanged.
- RW-31c needs the same API for peer_io writes; one micro-unit before both keeps the file in one track at a time (RULEBOOK "Wide units"). Q1.

## 3. D-19041: replies flushed before the server is freed (exact order)

Today: the daemon (RW-31e) calls `tr_sessionClose`, which posts `closeImplPart1(this, promise, deadline)` (session.rs:6661). It runs `rpc_server_ = None` (6670), which frees evhttp with the 200 reply to `session-close` still in the bufferevent (W22: 38-44 of 50 lost without fix A; 5/300 with the daemon's immediate wake). Fix A in crates/daemon narrows the window; this is the real fix.

1. Handler time (session thread): the `session-close` handler (`SyncFn::Notify(sessionClose)`, rpcimpl.rs:2205) notifies the RPC callback, then the reply callback runs synchronously in the same session-thread callback. `reply()` writes eagerly (1.2 item 20), so a normal-size reply is in the kernel before the callback returns. `tr_sessionClose` runs off the session thread (it asserts this) and can only queue `closeImplPart1` behind the running callback.
2. `closeImplPart1` (session thread), new order:
   a. New line just before `rpc_server_ = None`: `if let Some(s) = &(*this).rpc_server_ { s.flush_for_close(deadline); }`. One added line in session.rs, listed (D-647 style). The flush needs the deadline, which `Drop` does not have; other drop paths do not flush (evhttp drops output there).
   b. `flush_for_close` closes the listener (watch first, then the socket): no new connections.
   c. It bumps the generation (`invalidate_replies`). Async requests still in flight (torrent-add by URL, port-test, blocklist-update) get no reply, as today and as evhttp.
   d. It drops read interest on every connection. Connections with no pending output are drained (1.2 item 22) and closed now, watch first.
   e. Bounded flush, with no session lock, no `ev` borrow and no libevent call held: the connections with pending output are taken out of the RefCell, their watches dropped, and they are registered WRITABLE on a private, short-lived `mio::Poll` (safe API; an fd may be in two epoll sets, but the bridge watch is already gone). It writes until every buffer is empty or the budget runs out. Budget: `min(CLOSE_FLUSH_CAP = 1 s, deadline.saturating_duration_since(now))`, so the flush never eats the caller's close timeout. The loop never waits once all buffers are empty. If `Poll::new` fails, each connection gets one non-blocking write attempt instead. Then, per connection: `shutdown(Write)`, drain readable input (item 22, inside the budget), close.
   f. `rpc_server_ = None` → `Drop` → `stop_server` as today under the session `unique_lock`: retry timer cancelled, server state dropped (only the listener-less, connection-less shell is left), unix path removed.
3. `closeImplPart1` goes on (`dht_ = None`, ...); `closeImplPart2` later sets the promise. The session thread is joined and the base freed in `tr_session_thread_impl::drop` (session_thread.rs:501-525), long after step 2. No RPC socket or watch exists by then.
4. There is no RPC thread, so nothing is joined in `tr_sessionClose`; the coord-87 hand-over's "join any RPC thread" is satisfied vacuously (under option B it is step 2e).

`set_enabled(false)` and `restart_server` keep evhttp's behaviour of dropping pending output (D-19041 scope is session close). Tests (migrated first, D-697): W22 (50 rounds, `RW31D_CLOSE_ROUNDS` for more), library-level and without fix A, 0 lost; the D-19041 close-http daemon loop, 300 rounds, 0 lost, with fix A in place. No daemon test hook (r1's Q6 is dropped): fix A stays as reference timing (D-19041), and W22 already covers the path without it. A slow-reader close test checks that the budget holds and the close does not hang.

### 3.1 D-19047 and BUG-89

- BUG-89 (track C, after C87) will set the RPC callback before the server can answer and make `rpc_func_` a synchronised field, in session.rs and possibly around `tr_rpc_server::start`.
- RW-31d keeps `tr_rpc_server::start()` → `run_in_session(start_server)` as the only start entry and does not change its signature or its call site. rpc_server.rs never reads or writes `rpc_func_`; the callback is reached only through `tr_rpc_request_exec`. BUG-89 can then move the call site without touching the responder; the only shared file is session.rs, where RW-31d adds one line in `closeImplPart1` (step 2a), far from the start path.
- The close loops (W22, the 300-round daemon loop, the rw31e daemon tests) run on a base that contains the D-19047 (1) test change in `crates/daemon/tests/rw31e_daemon.rs`. A failure whose log shows the startup race (session-close answered before the callback is set; "Listening for RPC" before "Loading settings") is classed as BUG-89, not RW-31d. W22 sets its callback from the test thread while the server runs, so a W22 failure traced to the plain `rpc_func_` field is also BUG-89.

## 4. D-19045: `tr_rpc_response_func: Send`

### 4.1 rpc_server.rs side (RW-31d stage S5)

- `ReplyToken` keeps its name and its `server()`; it becomes `struct ReplyToken { server: SessionWeak, generation: u64, conn: ConnId, seq: u64 }`. `SessionWeak(Weak<Inner>, *mut tr_session)` already exists (572-577) and is `Send + Sync` through the existing `unsafe impl` (no new unsafe). `reply_token()` builds a fresh `SessionWeak(self.weak(), self.session)` per token, so `Rc::weak_count(&inner) == 2` still holds in `reply_token_does_not_keep_the_server_alive` (2856-2862). `server()` upgrades through `SessionWeak::upgrade` (same BUG-80b check), then compares the generation. `invalidate_replies` unchanged. The three rw23 reply-token tests (2847-2891) pass unmodified.
- `handle_rpc_from_json` (1494-1529) captures the token instead of `req: EvRequest` + `Weak`. On the session thread the closure calls `token.server()`, rebuilds `EvRequest { server: &rc, conn, seq }` and runs the unchanged reply lines (1509-1525).
- A `Send` closure coerces into today's non-`Send` `Box<dyn FnMut>`, so S5 compiles before and after RW-31d-U.
- Leak rule R1 (sec. 5) is on `ReplyToken`, not on every `SessionWeak`.

### 4.2 rpcimpl.rs and the tests: separate unit RW-31d-U (UNS-07b), one atomic commit

The alias change, the `Pending` field type and the test captures must land together or the build breaks, so one named hunk handed to track A is not workable. RW-31d-U is its own unit after RW-31d S5 lands, owned by whichever track holds rpcimpl.rs at that time (track A today), with one commit, its own review and the batch gates. Its test edits need the OWNER's listed exception (Q8). Sites at 1c022e10 (re-anchored by content on the unit's base):

1. First, a check with no code change: is `add_torrent_idle_data` (rpcimpl.rs:1421, holds a `tr_ctor`) `Send`? If not, step 4 keeps one narrowed `AssertSend` on that caller only, with a SAFETY line and a recorded reason.
2. rpcimpl.rs :34 `pub type tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant)>;` gains `+ Send`.
3. rpcimpl.rs :206-208 `Pending::session: *mut tr_session` becomes `SessionPtr` (session.rs:~1923); its uses change to `.get()`.
4. rpcimpl.rs :2221-2223 `owned_done`: `LeakUnrun::new(unsafe { shim::AssertSend::new(state) })` becomes `LeakUnrun::new(state)` with `T: Send + 'static`; its SAFETY line goes.
5. rpcimpl.rs batch closure (port :2354): captures only `Send` values.
6. Test captures `Rc<RefCell<T>>` → `Arc<Mutex<T>>`, and each matching `.borrow()`/`.borrow_mut()` → `.lock().unwrap()`. Every assertion is kept. Ten test files (the review said eleven; a grep for `tr_rpc_request_exec` at 1c022e10 finds ten):
   - rpc_test.rs :44-46, :123-125, :1741-1748 (also the literal `tr_rpc_idle_data { session: this.session_, … }`, which becomes `SessionPtr`), :1767, :2087; :558 is checked (no `Rc` capture found);
   - bug85_regress.rs :18; bug86_regress.rs :442, :491, :563; phase6_regress.rs :53;
   - rs06_rpcimpl_golden.rs :16; rs07b_sitename_golden.rs :15; rs07b_trackerstats_golden.rs :19;
   - rw18_regress.rs :730 (its `Rc` at :1121 and :1144-1170 belong to blocklist and alt-speed observers, not RPC callbacks, and stay unless the compiler says otherwise);
   - rw22_regress.rs :18; uns18_regress.rs :16.
7. Untouched: the `Rw23*` HTTP tests in rpc_test.rs (1965-2067), which capture nothing non-`Send`, and every rw31d_* test.

The unit record lists every changed line with its reason, as D-697 requires.

## 5. Ownership, lifetimes, threads (input to the cross-thread drop review)

| Object | Owner | Created on | Used on | Dropped on |
|---|---|---|---|---|
| `tr_rpc_server` (Box) | `tr_session::rpc_server_` | session construction | setters/getters: any thread (cfg Mutex, atomics) | session thread (`closeImplPart1`) |
| `Inner` (Rc) | `tr_rpc_server.inner` | same | Rc/Weak counts: session thread only (BUG-80b assert) | session thread |
| `Arc<SessionWeak>` (`weak_self`) | Inner + listener/conn watch closures + `run_in_session` closures | session thread (clones) or any (Arc clone) | upgrade: session thread only | any thread for the Arc; the `Weak` only as today (doc at 572) |
| `ReplyToken` (own `SessionWeak`) | reply closure | session thread (`reply_token()`) | `server()`: session thread | session thread when run; R1 otherwise |
| `HttpServer` (listener, conn table, pump timer) | `Inner.ev` (RefCell) | session thread (`start_server`) | session thread | session thread (stop paths, close flush) |
| `Conn` (socket, in/out buffers, parser state, in-flight request, output headers) | `HttpServer.conns` | session thread (accept) | session thread | session thread (close, stop, flush) |
| `FdWatch` (Arc<Bridge> + token) | listener / each Conn | session thread | callbacks on the session thread | session thread, before its socket (R2) |
| watch closure `Box<dyn FnMut(i32, Ready) + Send>` (captures `Arc<SessionWeak>` + `ConnId`) | Bridge source map | session thread | session thread | session thread, in `remove_source` |
| reply closure (`tr_rpc_response_func`, captures `ReplyToken`) | rpcimpl (sync: the stack; async: `Pending` in a web fetch closure, `LeakUnrun`) | session thread or the RPC caller's thread | runs on the session thread | session thread when run; leaked when dropped unrun (web) |
| private flush `mio::Poll` | `flush_for_close` stack | session thread | session thread | session thread, before `rpc_server_ = None` |
| timers (retry, pump) | `EvState` / `HttpServer` | session thread | bridge timer callbacks (session thread) | session thread |

Rules for the review:
- R1. A `ReplyToken` dropped off the thread that created it (always the session thread) must not touch the non-atomic weak count. `ReplyToken` stores `std::thread::current().id()` at creation; its `Drop` compares, and off that thread does `mem::forget(mem::replace(&mut self.server.0, Weak::new()))` (a dangling `Weak::new()` drops without a count change). No unsafe. No current path drops a token off-thread (sync replies run on the stack, web closures leak unrun), so this is a guard; if it ever fires, ASan/LSan reports the leaked allocation, which makes the bug visible. The `weak_self` `SessionWeak` keeps today's rule (doc at 572).
- R2. Every server `FdWatch` is dropped on the session thread, before its socket is closed. `wait_not_running` then never blocks, the bridge cannot free a running callback (`dispatch_ready` holds an `Arc` clone), and no fd number is reused while still registered.
- R3. No `ev` borrow is held across a call-out (`handle_request`, `tr_rpc_request_exec`, the timer maker, `run_in_session`, bridge calls that may run a callback). Connections are re-found by id after every call-out.
- R4. The bridge outlives no base: `Bridge::release_base` (826-837) runs before `event_base_free`, and the server's watches are gone by then (sec. 3 step 3).
- R5. Unit tests without a session (`bare_inner`, `session` null) start nothing, so no watch or socket exists (`Drop` skips `stop_server`, 2739).

### 5.1 The five white-box tests in rpc_server.rs (inventory R2; Q7)

None can pass unmodified once evhttp and its seam are gone; keeping them behind a cfg of the evhttp build would never run them again, which is removal in effect. Each is adapted; the unit record lists every changed line.

| Test (line) | Today asserts | Replacement assertion |
|---|---|---|
| `bind_unix_socket_rejects_an_over_long_path` (2797) | `bindUnixSocket(base, httpd, path, mode)` returns failure (base/httpd setup, 2 unsafe) | `bind_unix_socket(path, 0o750).is_none()`, and no file exists at the truncated path. Base/httpd lines and their 2 unsafe go. Black-box twin: W17. |
| `construction_starts_nothing` (2836) | `httpd.get().is_null()`, `gencb_arg.is_null()`, plus four other asserts | `inner.ev.borrow().http.is_none()` replaces the two lines; the other four (`start_retry_timer`, `start_retry_counter`, `login_attempts_`, `is_enabled`) unchanged. |
| `ev_request_rejects_a_null_request` (2893) | `EvRequest::new(null)` is `None` | an `EvRequest` on `bare_inner` for an unknown `ConnId` reports `has_connection() == false` and `peer() == None`, and `reply()` on it writes nothing and does not panic. |
| `the_trampoline_ignores_a_null_request` (2898) | the C trampoline returns on a null request | `handle_request` on a request whose connection is closed or whose `seq` is stale does nothing: no reply bytes, no panic. |
| `ev_buf_owns_and_frees_its_buffer` (2903) | `EvBuf::new()` non-null, add, free (1 unsafe) | `EvBuf::new().is_some()`, `add(b"abc")`, `len() == 3`. |

## 6. Unsafe count delta (scripts/count-unsafe.sh at 1c022e10: rpc_server.rs 50, rpcimpl.rs 22, timer_ev.rs 9, sys_net.rs as counted, TOTAL 1771)

- Removed in rpc_server.rs (42, verified line by line by review 1): `EvRequest`/`EvBuf` 22; trampoline 1786: 1; `bindUnixSocket` (2015, 2020, 2035, 2046, 2059, 2071): 6; `evhttp_bind_socket` 2177: 1; `start_server` (2200, 2208, 2225, 2228, 2239, 2279, 2285): 7; `stop_server` (2336, 2346): 2; tests (2807, 2814, 2907): 3.
- Kept in rpc_server.rs (8): SessionWeak Send/Sync 575/577, debug thread check 613, `sessionId` 672, `run_in_session_thread` 680, `timerMaker` 2091, `event_base()` 2197, `unique_lock` 2308.
- New: sys_net.rs `sys_getaddrinfo` +3 (call, walking the result list, `freeaddrinfo`), each with a SAFETY line (W18). rpc_http.rs and rpc_conn.rs: 0 (pure buffers; socket2, std and mio through safe APIs). R1 uses `mem::replace` + `forget`: 0. The bridge micro-unit: 0. The link-local `if_indextoname` path is not taken (8.2, Q5 ruling): 0.
- RW-31d-U: rpcimpl.rs −1 (AssertSend in `owned_done`) if `tr_ctor` is `Send`, else 0.
- Net: RW-31d −39 (1771 → 1732); with RW-31d-U −40 (→ 1731).

## 7. Staged code plan

Precondition (review item 10): phase 1 is type-checked and run on the evhttp build: 157 tests at C90-T 582a0c62, 156 pass, W22 fails as the defect it pins (38-44 of 50 lost), `rpc_test` 36 passed. S1 and S2 may start now; S3 starts only on a base that contains these tests. Every stage below runs all rw31d_* tests unmodified (from S3 on, where they reach the new code), plus its own tests. Slow tests: P10 and C15 sleep about 55 s each by construction, W22 runs 50 sessions; the suite takes about 350 s.

- S0 (micro-unit RW-31b2, if Q1 says so; otherwise inside RW-31d): the bridge interest hunk (sec. 2.1). No httparse vendoring.
- S1, `rpc_http.rs`, 1:1 port (D-695 form, C lines above): line reader, request line, headers with continuation and LWS trim, body length and body-by-method, chunk and trailer readers, `find_header`, `add_header` checks, response head rules, error page and reason table, rfc1123 date, `get_host`, URI check, `make_addrinfo` (+ `sys_getaddrinfo` in sys_net.rs).
  - Tests: the migrated libevent regress_http cases for the paths we use, as codec-level unit tests; golden response bytes captured from the evhttp build.
- S2, `rpc_conn.rs`, server core beside the old one (not wired): `Listener` (tcp/unix), `Conn` state machine (ReadingFirstLine → ReadingHeaders → ReadingBody → InFlight → Writing → ReadingFirstLine or Closed), pump timer, eager write, drain-before-close.
  - Tests: loopback tests with a stub handler: pipelining, keep-alive and close per version, 100-continue, 501 after the body, HEAD+body page, 400/417 pages, idle connection stays open, slow reader, slow writer (byte by byte).
- S3, the switch: `EvRequest<'a>`, `handle_request` without the trampoline, start/stop/bind replaced, evhttp imports gone, the five white-box tests adapted (5.1).
  - Tests: rw31d_* unmodified (W22 may still fail until S4), rpc_test, bug80/bug80b/bug21 tests, uns23_gzip_parity, session_test.
  - Gates: G0, GRPC (incl. the HTTP-level corpus), GW.
  - Then: cross-thread drop review 1, by a separate reviewer: watches, connections, `SessionWeak`, rules R2-R5.
- S4, D-19041 (sec. 3): `flush_for_close`, the one session.rs line.
  - Tests: W22 0 lost; the 300-round close-http daemon loop 0 lost (base with D-19047 (1)); slow-reader close test.
  - Gates: GDC smoke (`Closing transmission session... done.`), GA shutdown test.
- S5, D-19045 on our side (sec. 4.1): `Send` `ReplyToken`, R1.
  - Tests: the rw23 reply-token tests unmodified; a token dropped on a foreign thread leaks and does not race (asan/tsan gate in the container).
  - Then: cross-thread drop review 2, separate reviewer: the `Send` token and R1.
  - Then RW-31d-U is handed to the track that holds rpcimpl.rs (sec. 4.2).
- S6, records and gates:
  - records: DEVIATIONS rows (eager write and drain-before-close; close flush; peer-string specifics if any), unit record with every changed test line, unsafe count log;
  - gates: full gate set before integration ("Correctness first");
  - 90 hang loops, stacks captured inside the Linux container (D-19029 (4), D-19004), loop set: W22; the `Rw23*` close and restart tests in rpc_test.rs; the rw31e daemon tests (`crates/daemon/tests/rw31e_daemon.rs`, with the D-19047 (1) change); the rw13a group (for D-19029 (5): one no-result hang stops the unit until it has stacks and a cause).

## 8. Risks and questions

### 8.1 Risks

- Parser fidelity: the 1:1 port must match evhttp's line handling exactly (P02, P04, P08, P11, P18). Mitigation: C lines above every block, golden bytes from the evhttp build.
- RST on close over an unread reply: handled by drain-before-close (1.2 item 22).
- ENOENT on reregister after `None`: handled by the `registered` flag (2.1).
- Spin on WRITABLE: handled by the caller rule and the no-spin test (2.1).
- No server timeout: an idle or half-sent connection is held forever, as on evhttp (C15, P10). Parity, not hardening; a limit would be its own unit later.
- No size limits (P15-P17): a large body is buffered whole, as on evhttp.
- macOS unix-socket peer may be absent (1.2 item 18).
- Merge friction with BUG-89 in session.rs: one RW-31d line in `closeImplPart1`, none on the start path (3.1).
- Suite time: P10 and C15 add about 55 s each.

### 8.2 COORD rulings (no OWNER needed; r1 question numbers)

- Q2: close flush budget `min(1 s, deadline − now)`, close path only (D-19041 scope).
- Q3: no header or body limits (parity, P15-P17).
- Q4: moot: the 1:1 parser makes the evhttp build the oracle; timeouts do not exist (C15/P10).
- Q5: peer strings pinned on the evhttp build; a difference becomes a DEVIATIONS row; no `if_indextoname`.
- Q6: dropped: fix A stays (D-19041), no daemon test hook, W22 covers the path without fix A.
- Q9: moot: own-design server plus a 1:1 ported codec fits D-695 and D-697.
- Q10: eager write (and drain-before-close) is a recorded DEVIATIONS row; delivery only gets earlier.
- New, W18: `sys_getaddrinfo` (+3 unsafe) over std or a `getifaddrs` emulation, because only the platform call reproduces AI_ADDRCONFIG on both Linux and macOS.

### 8.3 Questions for the OWNER

- Q1. Bridge interest API in timer_ev.rs, needed by RW-31c and RW-31d: (a) micro-unit RW-31b2 before both (COORD recommends); (b) whichever of c/d lands first owns it; (c) refuse the timer_ev.rs change, and RW-31d uses option B (own RPC thread joined in `tr_sessionClose`).
- Q7. The five white-box seam tests in rpc_server.rs cannot pass unmodified: (a) adapt them with the replacement assertions of 5.1 and every changed line listed (COORD recommends); (b) cfg them to the evhttp build (never run again, removal in effect).
- Q8. D-19045 (UNS-07b): (a) its own unit RW-31d-U after S5, one atomic commit, with a listed D-697 exception for the ten test files (`Rc<RefCell>` → `Arc<Mutex>`, assertions kept) and a narrowed AssertSend for the torrent-add-by-URL caller if `tr_ctor` is not `Send` (COORD recommends); (b) the same without the narrowed AssertSend, making `tr_ctor` `Send` first in a further unit; (c) defer D-19045 until after RW-31f.
