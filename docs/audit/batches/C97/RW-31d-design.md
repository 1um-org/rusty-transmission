# RW-31d design note (phase 2), r4: evhttp → own HTTP/1.1 responder

Unit: RW-31d (PLAN-units-rewrites, C87g). Base: **bef0bea9** (B95g tip: C90 phase 1, B94 RW-31c W3, B95 BUG-89), or its successor on `port`. r1: worker 93-3. r2: worker 93-10. r3: worker 93-15 (C90, 1c022e10). r4: worker 97-5 for COORD 97, applying the 12 required changes of the independent re-check (`docs/audit/batches/C97/RW-31d-design-recheck.md`, worker 97-1, ACCEPT WITH CHANGES) and the OWNER rulings D-10301, D-10302, D-10303. No code in this note.

Line numbers are at bef0bea9 unless marked otherwise. Every edit is anchored by content on its own base; a stage that starts on a later base re-takes the lines. rpc_server.rs lines up to ~1037 are unchanged from r3; after ~1181 the shift from r3 is +20.

Phase-2 base: **bef0bea9** (the C90 phase-1 landing, D-10300, plus B94 and B95, on `port`). It contains the 157 rw31d_* tests, BUG-90, `src/tests/bug90_regress.rs`, `crates/libtransmission/build.rs` with the W22 `cfg_attr`, `IoWatch` (RW-31c W3, D-10030) and BUG-89 form D (D-19051 (c)). `scripts/count-unsafe.sh` at bef0bea9: rpc_server.rs 50, rpcimpl.rs 23, sys_net.rs 25, timer_ev.rs 9, TOTAL 1813.

## r4 changes

| # | Change (re-check number or OWNER ruling) | What r4 does | Where |
|---|---|---|---|
| 1 | Re-check 1 (Q7, N1), D-19048 | The five white-box test bodies stay unmodified. S3 rewrites only the seven `http_test_seam` helpers (rpc_server.rs:2766-2818) and puts the stronger checks inside them as asserts. The 1.1 row "adapted", the S3 bullet and Q7 (a)/(b) are gone. Test unsafe lines are 2775, 2781, 2816. | 1.1, 5.1, 6, 7 S3 |
| 2 | Re-check 2 (N2), D-10301 (A) | RW-31b2 is closed as delivered by RW-31c W3 (`IoWatch`, D-10030). Connections use `IoWatch` (one-shot READ and WRITE, re-armed by the state machine), the listener an `FdWatch`. No timer_ev.rs edit. S0 is gone as a code stage; the evidence is the existing `IoWatch` tests (`rw31c_bridge_io.rs`, 5 tests), and a missing interest case is a test-only add inside S2. Reopens only by an OWNER range. | 0, 2, 2.1, 7, 8.3 |
| 3 | Re-check 3 (N3), D-10301 (C) | RW-31d-U site list gains rpcimpl.rs:1267 (`torrentRenamePath` `AssertSend`, UNS-07b). Delta is **-1**: the `AssertSend` goes once `Pending` is `Send`; the `ManuallyDrop` leak stays and is recorded. This differs from D-19048's "delta 0" and the OWNER has ruled it. RW-31d-U starts only after track A wave 2 lands (D-10303). | 4.2, 6, 7 |
| 4 | Re-check 4 (N4) | Q11 (b), the session.rs ordering bullets of 3.1 and the "if S4 runs before BUG-89" clause are deleted. BUG-89 is recorded as on the base (session.rs:3724, 8316-8365, 2965-2970). | 3, 3.1 |
| 5 | Re-check 5 (N5), D-10303 | Reuse search recorded. `sys_getaddrinfo` goes under the existing `//| evutil_getaddrinfo` lines (sys_net.rs 1595-1800) and the `[no-equivalent: evutil.c 462-2765]` marker at 2976 is split around the ported ranges. `hints` is a struct literal or `CPlain::zeroed()`: no new unsafe for it. +3 unsafe. Written by another worker on branch C97-GA. announcer_udp.rs:1808 and tr_dht.rs:1425 stay on inline libc `getaddrinfo` (home RW-31f). | 1.2 item 21, 1.3, 6, 7 S1g, 8.3 |
| 6 | Re-check 6 (N6) | `simple_response_body` is private (`fn`, rpc_server.rs:1184); `bug90_regress.rs` is black-box. | 1.1, 1.3 |
| 7 | Re-check 7 (N7), D-10302 | Hang loops use the reduced form: no ptrace or SYS_PTRACE. On a hang the script saves per thread comm, status, wchan, syscall and stack where readable, plus test name, elapsed time and the last 200 output lines. The gate note records the reduced form, its reason and the unreadable /proc files. A hang stops the landing. | 7 S6 |
| 8 | Re-check 8 (N8), D-10301 (B) | Q9 is no longer a COORD ruling. OWNER ruling: HTTP codec 1:1 port of http.c (D-695); the connection and server state machine is own design, test-first (D-697). Conditions: each reproduced evhttp behaviour names its http.c function and is tied to a migrated test, else a NEW test is written first and shown passing on the old code before the swap; the 157 bodies stay unmodified; every difference gets a deviation row. | Binding, 7.1, 8.2, 8.3 |
| 9 | Re-check 9, D-10301 (Q11 (a)) | `flush_for_close` runs in `Drop for tr_rpc_server` only when `session` is non-null, a server is running and the caller is on the session thread; otherwise it is skipped. Fixed 1 s cap. No session.rs edit. | 3 |
| 10 | Re-check 10 | New rule R6: watch closures own no bridge object (their drop runs under the bridge `state` lock, timer_ev.rs:809-811). | 5 |
| 11 | Re-check 11 | S6 hang-loop set gains `rw31c_bridge_io` and `rw31c_peer_io` beside the rw13a group. | 7 S6 |
| 12 | Re-check 12 | Every line number and the unsafe baseline re-anchored to bef0bea9 (1813 -> 1774; RW-31d-U then 1773). Phase-2 base named. | all, 6 |
| 13 | D-10301 (B) detail | New list of the evhttp connection behaviours the state machine reproduces, each with http.c function, migrated test or NEW TEST NEEDED, plus the deviation rows. S1 (codec) is recorded as in progress on branch C97-S1. | 7, 7.1, 7.2 |

## Binding constraints (restated)

- D-695 (RULEBOOK-OPS "Migrations and third-party C"), as ruled in D-10301 (B): the HTTP codec (request parser, response header rules, error page, `evhttp_request_get_host`, URI check, date format, `make_addrinfo` and the native branch of `evutil_getaddrinfo`) is a 1:1 port of http.c with the C lines above. The server object, the connection state machine and the loop integration are own design, under the D-10301 (B) conditions: each reproduced evhttp behaviour names its http.c function and is tied to a migrated test; a behaviour without one gets a NEW test, written first and shown passing on the old (evhttp) code before the swap; the 157 test bodies stay unmodified; every difference between the new machine and evhttp gets a deviation row (7.2).
- D-697: test-first. The phase-1 tests are migrated first, pass on the evhttp build, then pass unmodified on the new code; none removed; every changed line listed with its reason. Where this note and the evhttp build disagree, the phase-1 tests on the evhttp build are the oracle.
- D-19029 (4), with D-10302: lock-enabled base; a separate cross-thread drop review; no blocking libevent call under a lock; 90 hang loops in the Linux container with the reduced stack form (S6).
- D-19029 (5): one occurrence of the unexplained rw13a no-result hang in any RW-31d gate stops the unit until it has stacks and a cause.
- D-19041 add: replies are flushed before the server is freed at session close. Its test (W22, and the 300-round close-http loop) is migrated first. Fix A in crates/daemon stays as reference timing.
- D-19045 add (UNS-07b): `tr_rpc_response_func: Send`, the AssertSend at the rpcimpl caller removed. Own unit RW-31d-U, after track A wave 2 (D-10303), one atomic commit, ten test files, the OWNER's test-edit exception under D-697.
- D-19047 / D-19051 (c): BUG-89 form D is on the base (session.rs:3724 `rpc_func_: Mutex<(tr_rpc_func, *mut c_void)>`, set in `new_with_rpc_func` 8316-8365 and 8428 before `tr_rpc_server::new`, copied out and unlocked before the callback, 2965-2970).
- RULEBOOK-OPS "Structure": no two agents in one file at once except by a named OWNER ruling (D-647 pattern). RW-31d's files outside its own: sys_net.rs only (D-10303 ranges). timer_ev.rs and session.rs: no edit.
- BUG-90 (OWNER ruling): in the 409 and 421 bodies only the inserted text is escaped, the fixed markup follows the reference; the web-UI-missing 404 page is not escaped. RW-31d reproduces this by construction (1.3).
- W22 cfg (OWNER ruling): W22 is `#[cfg_attr(rw31d_evhttp, ignore = ...)]`; `crates/libtransmission/build.rs` emits `cargo:rustc-check-cfg=cfg(rw31d_evhttp)` (line 4) and `cargo:rustc-cfg=rw31d_evhttp` (line 5). Phase 2 removes only line 5.

## 0. Summary of the choices

- Wire format, ported (D-695): `rpc_http.rs` holds a 1:1 port of the evhttp request side (`evbuffer_readln` CRLF mode from buffer.c, `evhttp_parse_firstline_`/`evhttp_parse_request_line`/`evhttp_parse_http_version`, `evhttp_parse_headers_` with continuation lines, `evhttp_get_body_length`, `evhttp_method_may_have_body`, `evhttp_handle_chunked_read`, `evhttp_read_trailer`, `evhttp_find_header`, `evhttp_add_header` checks) and of the response side (`evhttp_make_header` and its `maybe_add_*` helpers, `evhttp_response_needs_body`, `evhttp_send_page_` template, reason table, `evutil_date_rfc1123` from evutil_time.c, `evhttp_request_get_host`, `evhttp_uri_parse_with_flags(NONCONFORMANT)`). Each Rust block has its C lines above as `//|` comments and names its source file. No third-party parser. 0 unsafe in the module. Stage S1 is in progress on branch C97-S1.
- Server, own design (D-10301 (B)): `rpc_conn.rs` holds the listener, the connection table and the per-connection state machine, driven by the ported codec. The behaviours it reproduces are listed in 7.1.
- Event loop: no new thread and **no timer_ev.rs change** (D-10301 (A)). The listener is an `FdWatch` (persistent READ), as B94's W2 did for the session `BoundSocket`. Each connection is an `IoWatch` (timer_ev.rs:1068-1105; `IoWatch::new`, `set_armed`, `IO_READ`, `IO_WRITE` are `pub(crate)`): two non-persistent events on one fd, re-armed by the state machine, which is libevent's own model. Handlers run on the session thread at the same point as under evhttp. RW-31f later turns the bridge into the session thread's own `mio::Poll`; the server moves with it unchanged.
- No server timeouts: evhttp's server side has none here (phase 1, C15/P10), so the new server has no timeout timer. The pump timer (item 13) is for buffered input only.
- D-19041: the reply is written eagerly; at session close a bounded flush runs before the server is freed, with no lock held (sec. 3), in `Drop for tr_rpc_server` on the session thread with a fixed 1 s cap (Q11 (a), D-10301).
- D-19045: on our side (S5) the reply closure captures a `Send` `ReplyToken` (names, signature and tests kept). The rpcimpl alias change and the test edits are the separate unit RW-31d-U (sec. 4.2).
- Unsafe: rpc_server.rs 50 -> 8 (-42); sys_net.rs +3 for `sys_getaddrinfo` (recounted at S1g, sec. 6); RW-31d-U -1. TOTAL 1813 -> 1774 -> 1773.

## 1. evhttp call sites and what replaces them

### 1.1 Call sites in rpc_server.rs (code lines at bef0bea9; the `//|` upstream lines stay as they are)

| Line(s) | Today | Replacement |
|---|---|---|
| 551-556, 644 | `EvState { httpd: evhttp_unique_ptr, gencb_arg: *const GencbArg, start_retry_timer }` | `EvState { http: Option<HttpServer>, start_retry_timer }`. `HttpServer` (rpc_conn.rs) owns the listener socket, its `FdWatch`, the connection table and the pump timer (sec. 5). |
| 622-626 | `struct GencbArg` (leaked Box handed to libevent) | removed; the listener watch closure owns its `Arc<SessionWeak>` |
| 728, 767 | `use evhelpers::evhttp_unique_ptr`, `use tr_libevent_sys::*` | removed (no libevent import left; `event_base()` is still read for the watches) |
| 1038-1147 | `EvRequest(NonNull<evhttp_request>)`: `has_connection` 1045, `peer` 1051, `add_header` 1067, `input_header` 1081, `command` 1096, `uri` 1101, `host` 1111, `body` 1122, `reply` 1142 | `#[derive(Clone, Copy)] struct EvRequest<'a> { server: &'a Inner, conn: ConnId, seq: u64 }`. Same method names and signatures (`command()` returns the codec's `Method`). Each method borrows `server.ev` for the call only and finds the connection by id; a closed connection or an old `seq` makes the method a no-op (`has_connection` false, `peer` None, `reply` drops), as the null checks today. `input_header` is the ported `evhttp_find_header` (1.2 item 9). Request data is owned by the connection's in-flight slot; output headers are an ordered `Vec<(Vec<u8>, Vec<u8>)>` there. |
| 1149-1170 | `EvBuf` (evbuffer_new/add/free) | `struct EvBuf(Vec<u8>)`: `new()` returns `Some` (the BUG-20 null branches at 1237 and 1308 stay as unreachable `else`), `add` appends, plus a safe `len()`. Callers unchanged. |
| 1383, 1556, 1867 | `evhttp_cmd_type_EVHTTP_REQ_GET/POST/OPTIONS` | `Method::Get/Post/Options` |
| 1779, 1806 | `extern "C" fn handle_request(req_raw, arg)` + `&*(arg as *const GencbArg)` (1806) | `fn handle_request(req: EvRequest<'_>)`, called by the state machine with the server already upgraded. Body unchanged. |
| 1827 | `Server: Transmission` | unchanged (Transmission's header) |
| 2023 | `bindUnixSocket` (`mem::zeroed` 2035, `CStr::from_ptr` 2040, `unlink` 2055, `evconnlistener_new_bind` 2066, `chmod` 2079, `evhttp_bind_listener` 2091) | `bind_unix_socket(path: &[u8], mode) -> Option<Listener>`: socket2 `Domain::UNIX`, `SockAddr::unix`, `std::fs::remove_file`, `listen(128)`, `std::fs::set_permissions`. Over-long-path check (BUG-21) and chmod warning kept. |
| 2146, 2197 | `tr_evhttp_bind_socket` → `evhttp_bind_socket` (unsafe 2197) | `bind_tcp(address, port) -> Option<Listener>`: 1:1 port of http.c `bind_socket`/`make_addrinfo` (4430-4443, 4459): `sys_getaddrinfo(address, port, AF_UNSPEC, SOCK_STREAM, AI_PASSIVE | AI_ADDRCONFIG)` (1.2 item 21), first result only, then `SO_KEEPALIVE`, `SO_REUSEADDR`, non-blocking, cloexec, bind, `listen(128)`. IPV6_V6ONLY not set. |
| 2204-2305 | `start_server`: `event_base()` 2217 (kept), `evhttp_new` 2220, allowed methods 2228, binds 2245/2248, free on failure 2259, `set_gencb` and reset 2299/2305 | `event_base()` kept; the allowed set is a codec constant; the failed `Listener` is dropped; `HttpServer::start(listener, weak)` registers the listener `FdWatch` and stores the server in `ev` |
| 2325-2366 | `stop_server`: `unique_lock` 2328 (kept), take httpd + gencb_arg, `drop(httpd)`, `Box::from_raw` 2356, `unlink` 2366 | take `HttpServer` out of the RefCell and drop it: per connection, watch first, then drain and close the socket (R2); `std::fs::remove_file` for the unix path, error ignored |
| 2386, 2437 | `restart_server`, `set_enabled` | unchanged (go through `stop_server`/`start_server`) |
| 2755-2764 | `Drop for tr_rpc_server` → `stop_server` | the close flush first on the session thread (sec. 3 step 2a), then `stop_server` as today |
| 2766-2818 | `http_test_seam` (7 helpers; unsafe 2775, 2781, 2816) | the seven helper bodies are rewritten onto the new server with the stronger checks of 5.1 as asserts inside them; the five test bodies that call them are **unmodified** (Q7, D-19048). The 3 unsafe lines go with the helper bodies. |

Kept unchanged (R3 seams, used by tests and other modules): `rpc_server_`, every `*_for_test` hook (incl. `weak_count_for_test` 317), `HttpStatus`, `simple_response_body` (private `fn`, rpc_server.rs:1184; `bug90_regress.rs` is black-box and does not call it), `response_text`, `rpc_socket_mode_text`, `tr_rpc_address`, `rpc_gzip`, `set_password`, `settings`, `Inner`, `SessionWeak` (572-577), `ReplyToken` (588-593), `reply_token()` (662, zero arguments), `ReplyToken::server()`, `invalidate_replies` (666), `bare_inner` (2897, test helper), `tr_rpc_server::new` (2607), `tr_rpc_server::start()` (2748, the only start entry).

### 1.2 evhttp behaviour to reproduce (libevent `upstream/third-party/libevent/http.c`, vendored 2.2)

A. Parsing is a 1:1 port, line by line, as evhttp does it: the input buffer is read with the ported `evbuffer_readln(EVBUFFER_EOL_CRLF)` (buffer.c; line ends at `\n`, an optional `\r` before it is cut). Each complete line is handled at once; an error surfaces on the line that causes it. Cost is O(n) for a slow writer (P19 byte-by-byte, P01 split). The error-to-reply mapping (400 page versus silent close) is ported from `evhttp_connection_fail_`/the incoming-connection branch.

D-695 test reuse: the libevent `regress_http.c` cases are reused as the phase-1 black-box tests (phase-1 inventory, section "regress_http.c test cases": P01-P10, C01-C15, W08), which pass on the evhttp build and must pass unmodified on the new code. The tests that pin this parser: P02 (space after the version accepted), P04 (target with a space, version after the last space), P08 (`illegal request\r\n`, no blank line, no half-close: 400 at once), P11 (folded header joined with one space), P18 (header line without a colon: 400), P12/P13 (negative or non-numeric Content-Length: 400), P06 (empty then half-close: no bytes), P09 (incomplete head then EOF: no reply). The S1 codec-level unit tests are additions on top of that reuse.

1. Status line `HTTP/<req major>.<req minor> <code> <reason>` (http.c:539-541); a request without a version gets 1.1 on error pages (2895-2899).
2. Header order: Transmission's own headers in insertion order (Server first, then X-Frame-Options, Content-Security-Policy, ...), then evhttp's additions (529-582), in this order:
   - `Date` (HTTP/1.1 only, unless present), `evutil_date_rfc1123` (evutil_time.c): `%a, %d %b %Y %H:%M:%S GMT`;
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
13. Pipelining: one request in flight per connection; reading is off while it is handled (3471). Bytes already buffered are parsed on a later loop turn after the reply is written (a 0 ms per-server pump timer, the model of `evhttp_start_read_`'s deferred read, http.c:2735), never inside `reply()`. The pump timer is needed because bytes already in the user-space input buffer do not make the socket readable again.
14. Timeouts: none on the server side (1.3 row "no idle timeout"). No read, write or idle timer exists.
15. Host (`evhttp_request_get_host`, 4139-4170): the host of an absolute-form URI if any, else the `Host` header with a trailing `:digits` cut.
16. URI: `uri()` is the raw request-target; a target that `evhttp_uri_parse_with_flags(EVHTTP_URI_NONCONFORMANT)` rejects gets 400.
17. Listener: unix path from the `unix:` prefix; unlink before bind; chmod to socket_mode; backlog 128 for both kinds. Accepted sockets are non-blocking and cloexec; no TCP_NODELAY. All pending accepts are taken per readiness, until WouldBlock.
18. Peer string (`name_from_addr`, 4356-4388, getnameinfo NI_NUMERICHOST): IPv4 dotted, IPv6 compressed, v4-mapped `::ffff:a.b.c.d` (Rust `Ipv6Addr` Display matches). Link-local scope: number in Rust, interface name in getnameinfo. Unix socket: evhttp zeroes `sun_path[0]` (4235-4240); glibc returns `localhost`/0, macOS getnameinfo probably fails (peer absent). COORD ruling (8.2): pin the Linux value with a test on the evhttp build, record any difference as a DEVIATIONS row; W14 and the log path must not depend on the unix peer value.
19. SIGPIPE: `send_with_flags(MSG_NOSIGNAL)` on Linux (socket2, safe); on macOS socket2 `set_nosigpipe` on each accepted socket. If that needs socket2's `all` feature, it is a Cargo.toml line (no unsafe), checked at S2.
20. Eager write: `reply()` serializes into the connection's output buffer and tries one non-blocking write at once; the rest goes out on WRITABLE readiness. evhttp writes on the next loop turn. Toward earlier delivery only; a DEVIATIONS row. It is the first half of the D-19041 fix (sec. 3).
21. Bind resolution: `make_addrinfo` (http.c:4430-4443) calls `evutil_getaddrinfo`, not libc. Reuse search at bef0bea9 (`grep -rn "getaddrinfo\|ToSocketAddrs\|to_socket_addrs\|lookup_host" crates/`): announcer_udp.rs:1781-1846 (open-coded `libc::getaddrinfo` 1808, one result, rejects v4-mapped) and tr_dht.rs:1406-1469 (open-coded, 1425, node list) are not callable wrappers; sys_net.rs carries evutil.c as `//|` lines (`evutil_getaddrinfo` at 1595 = evutil.c:1385, `evutil_freeaddrinfo` at 1786 = evutil.c:1576) but has no Rust for them (marker at 2976, `[no-equivalent: evutil.c 462-2765 ...]`); net.rs ports only `evutil_inet_ntop/pton/parse_sockaddr_port`; no `std::net::ToSocketAddrs` use; no `dns-lookup` or `nix` in Cargo.lock. So no wrapper can be reused. D-10303: the native branch (evutil.c 1385 ff., `USE_NATIVE_GETADDRINFO`) is ported 1:1 as `sys_getaddrinfo` in sys_net.rs WRITE lines 1595-1800, with the C lines above; the marker at 2976 is split around the ported ranges (Q12). Kept: hints copy, the flag clearing (`ALL_NONNATIVE_AI_FLAGS`), the `getaddrinfo` call. Dropped, each named in a `//|` comment with its reason: the `#ifndef AI_ADDRCONFIG` and `#ifndef AI_NUMERICSERV` fake-it blocks (1399-1413; both flags exist on Linux and macOS), the `#ifdef _WIN32` block, the numeric-port hack (inactive: `ai_socktype` is set), and the socktype/protocol hack (only fills `ai_protocol`, which `bind_socket_ai` does not read; it passes 0). `hints` is a struct literal with null pointers or `CPlain::zeroed()` (sys_net.rs:181), no new unsafe for it. +3 unsafe (the `getaddrinfo` call, the read of the first result's `ai_addr`, `freeaddrinfo`). Written by another worker on branch C97-GA (S1g). First result only (1.3 row W18). announcer_udp.rs:1808 and tr_dht.rs:1425 stay on inline libc `getaddrinfo`; follow-up candidate with home RW-31f.
22. Close: before closing a socket the server reads and discards what is already readable (non-blocking, until WouldBlock or EOF, never waiting), so that unread client bytes (for example a HEAD body, C04) do not make the kernel send RST over a reply the client has not read. This applies to the normal close-after-reply path and to the close flush. evhttp closes directly; the difference is only fewer RSTs, recorded in the DEVIATIONS row of item 20.

### 1.3 Behaviours observed on the evhttp build in phase 1, and how the new code reproduces each

| Observed (phase-1 notes, C90) | Tests | Mechanism in the new code |
|---|---|---|
| 409 and 421 bodies: BUG-90 (OWNER ruling, d192be41 and follow-up) keeps the reference markup and escapes only the inserted text; the web-UI-missing 404 page is not escaped. The A/H tests are re-pinned to the reference bytes. | A33, A36-A39, A41, A43, H01, H02, H04, H37, H46, H49, `bug90_regress.rs` (black-box) | By construction: the bodies come from `simple_response_body` (kept, private `fn`, rpc_server.rs:1184, R3 seam) and the unchanged 404 handler lines through the unchanged handler body; the codec writes body bytes verbatim. RW-31d changes no escaping. |
| No idle or read timeout on server connections (`http->timeout` is used only after `evhttp_set_timeout`, http.c 4334-4336, never called); after 55 s idle the connection is open and the next request is served | C15, P10 | 1.2 item 14 and 7.1 B07: no timeout timer. A half-received head waits forever, as on evhttp. |
| HEAD with a body: 501, `Connection: close`, no Content-Length, and the 113-byte 501 page after the head | C04 | 1.2 items 3, 5, 7, 8, 22; 7.1 B08, B13. |
| 3 MiB non-JSON POST body: JSON-RPC 2.0 error, `"code":-32700`, `id` null, no `result` | P17 | By construction: the body reaches the unchanged `handle_rpc` path intact (no size limit, item 11); rpcimpl produces the error. |
| Host whitelist on by default (empty list, no password): `Host: evil.example` gets 421 | H34 | By construction: the whitelist check is in the unchanged handler, fed by the ported `host()` (item 15). |
| `[::1]` bind fails in the container: libevent resolves with `AI_ADDRCONFIG`, glibc refuses `::1` without a non-loopback IPv6 address; the test skips there and must pass on a host with IPv6 | W18 | Item 21: `sys_getaddrinfo`, a 1:1 port of the native branch of `evutil_getaddrinfo` (libc `getaddrinfo`/`freeaddrinfo`, +3 unsafe expected, recounted at S1g). Platform resolution, so Linux and macOS each behave as the evhttp build does. Rejected: std `ToSocketAddrs` (passes no `AI_ADDRCONFIG`); an emulation through `sys_getifaddrs` (copies glibc's rule only, not macOS's); no `dns-lookup` or `nix` in Cargo.lock. |
| Session-close reply lost or empty in 38-44 of 50 rounds (flush-before-free defect, D-19041) | W22 | Sec. 3: eager write, then the bounded close flush before the server is freed. On the phase-1 base W22 is ignored under `rw31d_evhttp`; from S4 on it runs and must pass with 0 lost. |

Phase-1 test edits (A50 `Connection != close` on the 301, the C15/P10 doc comments, the W listener import, the BUG-90 re-pins, the W22 `cfg_attr`) are D-697 lines of phase 1 and BUG-90, listed in their records. Phase 2 changes no rw31d_* line and no `bug90_regress.rs` line; its only phase-1 artefact edit is the build.rs emit line (line 5) at S4. NEW tests (7.1) are additions in a new file, never edits of these.

## 2. Event-loop integration while the session thread still runs libevent

- Sources: the listener fd is an `FdWatch` and each connection fd an `IoWatch` on `Bridge::for_base(session.event_base())` (timer_ev.rs `for_base` 635-668; `FdWatch` 1045-1064; `IoWatch` 1068-1105). Callbacks run on the session thread inside the bridge poll callback (`dispatch_ready` 894-965, `run_io` 969-1003): same thread, same loop, same order relative to timers as the evhttp callbacks today.
- Connection closures: two per connection, `on_read` and `on_write`, each `Box<dyn FnMut(i32) + Send>` capturing `Arc<SessionWeak>` + `ConnId` (replacing r3's single `(i32, Ready)` closure). The state machine re-arms READ at the end of each read callback while the connection is in a reading state and re-arms WRITE after each partial write; a re-arm is an ADD/MOD, which re-evaluates readiness, so data or space that remains is reported again on the next poll (level behaviour without a spin: an idle writable socket is never armed). Cost: one DEL+ADD pair of `epoll_ctl` per readiness, irrelevant for RPC traffic.
- D-19029 (4), point by point:
  - Lock-enabled base: no new base; the session base is lock-enabled (evthread, session_thread.rs:358-395).
  - No blocking libevent call under a lock: RW-31d makes no direct libevent call. Through the bridge, `add_source*` calls `event_add` on the bridge poll event under the bridge state lock (non-blocking, existing design); `remove_source` (797-818) waits on the Condvar only while another thread runs that callback. All server callbacks run on the session thread and every server watch is dropped there (R2), so the wait never happens; a `debug_assert` on the dropping thread makes it checkable. `stop_server` holds the session `unique_lock` (2328) while it drops watches, which do not block. The close flush (sec. 3) runs before that lock is taken.
  - Cross-thread drop review: a separate, named review step after S3 and after S5 (sec. 7), input sec. 5.
  - Hang loops: sec. 7 S6, reduced stack form (D-10302).
- Re-entrancy: a handler may stop the server under our feet (`tr_sessionSetRPCEnabled(false)` from an RPC handler runs `stop_server` at once, `run_in_session` 676-691). Rules: no `RefCell` borrow of `ev` and no `&mut Conn` across `handle_request` or `tr_rpc_request_exec`; after every call-out the connection is looked up again by id and the generation checked; dropping the watch whose callback is running is safe (`dispatch_ready` holds its own `Arc` of the callback, `wait_not_running` 677-683 skips its own thread).
- Not a separate RPC thread (option B: own `mio::Poll` thread, replies over mpsc + `mio::Waker`, joined in `tr_sessionClose`): it adds a hop and a second ordering domain and RW-31f would fold it back. Not needed: `IoWatch` exists.

### 2.1 RW-31b2 is closed: `IoWatch` already delivers it (D-10301 (A); no code stage)

What the RW-31b2 entry asked for, and where it is on bef0bea9 (re-check sec. 2):

| RW-31b2 item | On the base | Evidence |
|---|---|---|
| Register (not reregister) after `None`; ENOENT case | `IoSource::registered: Option<Interest>`; `sync_io` ADD when not registered, MOD when the set changes or is re-armed, DEL when nothing is armed; a failed MOD/DEL clears the flag | timer_ev.rs:541-542, 861-871 |
| WRITABLE only while output is pending | WRITE armed per `set_armed(IO_WRITE, true)`, disarmed when it fires (one-shot) | timer_ev.rs:550-557, 839-857, 933-940 |
| Read interest off while a request is in flight | `set_armed(IO_READ, false)` (DEL when nothing else is armed) | timer_ev.rs:852-856 |
| Watch dropped before the socket closes | `IoWatch::drop` → `remove_io` → `remove_source` deregisters only if registered; the socket stays the caller's to close, after the drop | timer_ev.rs:797-818, 1065-1067, 1101-1105 |
| `dispatch_ready` honours a stored interest for every source | io sources are disarmed per fired direction and epoll is synced before any callback; Fd sources keep the READABLE re-register, now Fd-only. Gated by B94 (timer_ev.007, timer_ev.008, D-10030, D-10031) | timer_ev.rs:922-964 |
| HUP/ERR | EPOLLERR/HUP map to both directions, delivered to whichever is armed | timer_ev.rs:895-906 |
| No wait when dropped from inside its own callback; cross-thread drop waits | `wait_not_running` skips the own thread; dispatch holds an `Arc` of the closure | timer_ev.rs:677-683, 1000-1002 |

Consequences: RW-31d needs **no timer_ev.rs change**, so S0 is not a code stage, there is no shared dispatch-path change to gate, and the 90 hang loops of r3's 2.1 are not run for it (B94 gated that change). The evidence for RW-31b2's closure is the existing `IoWatch` tests: `crates/libtransmission/src/tests/rw31c_bridge_io.rs` (5 tests: `rw31c_bridge_io_set_armed_register_modify_deregister`, `..._cross_thread_remove_waits_for_running_callback`, `..._remove_in_own_callback_does_not_wait`, `..._last_fdwatch_dropped_io_still_fires`, `..._cross_thread_remove_waits_for_lock_free_closure`, fdd97c87) and `rw31c_peer_io.rs`. If S2's loopback tests show an interest case those do not cover (writable delivered, no spin when not armed, re-arm after none delivers again), it is added to `rw31c_bridge_io.rs` as a test-only change inside S2. RW-31b2 reopens only by an OWNER range if phase 2 turns out to need a timer_ev.rs edit.

Caller rules for the state machine: WRITE is armed only while output is pending (an idle writable socket is never armed); READ interest is off while a request is in flight (except the close-detection rule, 7.1 B16); a connection's watch is dropped before its fd is closed, on the session thread (R2).

## 3. D-19041: replies flushed before the server is freed (exact order)

Today: the daemon (RW-31e) calls `tr_sessionClose` (session.rs:6850, posts at 6866-6870), which posts `closeImplPart1(this, promise, deadline)` (6705). It runs `(*this).rpc_server_ = None;` (6714), which frees evhttp with the 200 reply to `session-close` still in the bufferevent (W22: 38-44 of 50 lost without fix A; 5/300 with the daemon's immediate wake). That line is the only drop of the server in non-test code (session.rs:8316-8428 is the creation in `initImpl`). Fix A in crates/daemon narrows the window; this is the real fix.

1. Handler time (session thread): the `session-close` handler (`SyncFn::Notify(sessionClose)`, rpcimpl.rs:2207) notifies the RPC callback (reached through the BUG-89 Mutex copy, session.rs:2965-2970, lock released before the call), then the reply callback runs synchronously in the same session-thread callback. `reply()` writes eagerly (1.2 item 20), so a normal-size reply is in the kernel before the callback returns. `tr_sessionClose` runs off the session thread and can only queue `closeImplPart1` behind the running callback.
2. At session close (session thread), new order:
   a. The flush entry (Q11 (a), OWNER ruling D-10301): in `Drop for tr_rpc_server` (rpc_server.rs:2755-2764), before `stop_server`, and **only when `session` is non-null, a server is running and the caller is on the session thread** (`am_in_session_thread`, session_thread.rs:557): `self.inner.flush_for_close(Instant::now() + CLOSE_FLUSH_CAP)`, `CLOSE_FLUSH_CAP = 1 s`. Otherwise the flush is skipped (`stop_server`'s own comment, rpc_server.rs:2355, allows a drop after the join; a flush there would block a non-session thread and drop `IoWatch`es after `release_base`, breaking R2), and the `debug_assert` on the dropping thread fires in debug builds. No session.rs edit. Cost: the flush may run past the caller's remaining close deadline, by at most 1 s and only while a client does not read its reply. Other paths (`set_enabled(false)`, `restart_server`) go through `stop_server`, not `Drop`, and keep evhttp's behaviour of dropping pending output (D-19041 scope is session close).
   b. `flush_for_close` closes the listener (watch first, then the socket): no new connections.
   c. It bumps the generation (`invalidate_replies`). Async requests still in flight (torrent-add by URL, port-test, blocklist-update) get no reply, as today and as evhttp.
   d. It drops read interest on every connection. Connections with no pending output are drained (1.2 item 22) and closed now, watch first.
   e. Bounded flush, with no session lock, no `ev` borrow and no libevent call held: the connections with pending output are taken out of the RefCell, their watches dropped, and they are registered WRITABLE on a private, short-lived `mio::Poll` (safe API; the bridge watch is already gone). It writes until every buffer is empty or the budget runs out, and never waits once all buffers are empty. If `Poll::new` fails, each connection gets one non-blocking write attempt instead. Then, per connection: `shutdown(Write)`, drain readable input (item 22, inside the budget), close.
   f. `stop_server` as today under the session `unique_lock`: retry timer cancelled, server state dropped (only the listener-less, connection-less shell is left), unix path removed.
3. `closeImplPart1` goes on (`dht_ = None`, ...); `closeImplPart2` later sets the promise. The session thread is joined and the base freed in `tr_session_thread_impl::drop` (session_thread.rs:500-533, join 532), long after step 2. No RPC socket, watch or timer exists by then.
4. There is no RPC thread, so nothing is joined in `tr_sessionClose`.

Interaction check (re-check sec. 5 items 1 and 2): the flush writes bytes only and never calls `rpcNotify`; `rpcNotify` copies the pair and releases `rpc_func_` before the callback, so no path holds it across `closeImplPart1`. `closeImplPart1` runs from the session thread's work queue, drained out of its mutex before the closures run (session_thread.rs:701), and libevent runs callbacks without the base lock, so the up-to-1-s flush blocks no lock.

Tests (migrated first, D-697): W22 (50 rounds, `RW31D_CLOSE_ROUNDS` for more), library-level and without fix A, 0 lost, running from S4 on; the D-19041 close-http daemon loop, 300 rounds, 0 lost, with fix A in place. No daemon test hook. A slow-reader close test checks that the budget holds and the close does not hang.

### 3.1 BUG-89 and D-19047: on the base

BUG-89 form D landed in B95 (D-19051 (c)): `rpc_func_` is `Mutex<(tr_rpc_func, *mut c_void)>` (session.rs:3724), set in `new_with_rpc_func` before `tr_rpc_server::new` (session.rs:8316, 8365, 8428), copied out and unlocked before the callback runs (2965-2970). RW-31d keeps `tr_rpc_server::start()` → `run_in_session(start_server)` as the only start entry and does not change its signature or call site; rpc_server.rs never reads or writes `rpc_func_`. There is no ordering question left: S4's close loops run on a base with the race fixed, and the close loops (W22, the 300-round daemon loop, the rw31e daemon tests) run on a base that contains the D-19047 (1) test change in `crates/daemon/tests/rw31e_daemon.rs`.

## 4. D-19045: `tr_rpc_response_func: Send`

### 4.1 rpc_server.rs side (RW-31d stage S5)

- `ReplyToken` keeps its name, `server()` and the zero-argument `reply_token()`. Today it is `{ server: Weak<Inner>, session: *mut tr_session, generation: u64 }` (588-593); it becomes `struct ReplyToken { server: SessionWeak, generation: u64, home: u64 }`. `SessionWeak(Weak<Inner>, *mut tr_session)` already exists (572-577) and is `Send + Sync` through the existing `unsafe impl` (no new unsafe; its SAFETY text is rewritten, 5.2). `home` is the creating thread's mark (R1).
- `reply_token()` (662): `ReplyToken { server: SessionWeak(self.weak(), self.session), generation: self.generation.get(), home: thread_mark() }`. Still no arguments, one fresh `Weak` per token, so `Rc::weak_count(&inner) == 2` still holds in `reply_token_does_not_keep_the_server_alive`.
- `conn` and `seq` are not token fields. `handle_rpc_from_json` (1514) takes `let (token, conn, seq) = (inner.reply_token(), req.conn, req.seq);` (token at 1520) and the closure (1521-1545) captures the three (`ConnId` and `u64` are `Copy + Send`). On the session thread the closure calls `token.server()`, rebuilds `EvRequest { server: &rc, conn, seq }` and runs the unchanged reply lines.
- `server()` upgrades through `SessionWeak::upgrade` (same BUG-80b check), then compares the generation. `invalidate_replies` (666) unchanged. The three rw23 reply-token tests (2913, 2922, 2931) use only `reply_token()`, `server()` and `invalidate_replies()`; they compile and pass unmodified.
- A `Send` closure coerces into today's non-`Send` `Box<dyn FnMut>`, so S5 compiles before and after RW-31d-U.
- Leak rule R1 (sec. 5) is on `ReplyToken`, not on every `SessionWeak`. Once RW-31d-U removes the rpcimpl.rs:1267 `AssertSend`, the rename path's `ManuallyDrop` leak stays: a reply dropped unrun with the torrent gone still leaks, as today (recorded).

### 4.2 rpcimpl.rs and the tests: separate unit RW-31d-U (UNS-07b), one atomic commit

The alias change, the `Pending` field type and the test captures must land together or the build breaks. RW-31d-U is its own unit after RW-31d S5 lands **and after track A's wave 2 lands** (D-10303): until then rpcimpl.rs and its ten test files are READ only, and the ranges are re-taken from `port` when it starts. It has one commit, its own review and the batch gates. Before it starts it publishes its file list in `handover/wide-files.md`. Its test edits need the OWNER's listed exception (Q8, D-697). Sites at bef0bea9 (re-anchored by content on the unit's base):

1. Recorded fact: `add_torrent_idle_data` (rpcimpl.rs:1423) holds a `tr_ctor`, and `tr_ctor` is not `Send` (`session_: *mut tr_session`, torrent_ctor.rs:534, and `verify_done_callback_`). Step 4 therefore keeps one narrowed `AssertSend` on the torrent-add-by-URL caller only (`owned_done(d, onMetadataFetched)`, rpcimpl.rs:1587), with a SAFETY line and the recorded reason (the closure runs and drops on the session thread).
2. rpcimpl.rs:34 `pub type tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant)>;` gains `+ Send`.
3. rpcimpl.rs:206-212 `Pending::session: *mut tr_session` (field at 208) becomes `SessionPtr` (session.rs:1922); its uses change to `.get()`.
4. rpcimpl.rs:2223-2225 `owned_done`: the general `LeakUnrun::new(unsafe { shim::AssertSend::new(state) })` becomes `LeakUnrun::new(state)` with `T: Send + 'static`; other `owned_done` callers (1325, 1388) follow; the torrent-add-by-URL caller (1587) wraps in the narrowed `AssertSend`.
5. **rpcimpl.rs:1267 (new since r3, UNS-07b/A92 e88102ea): the `AssertSend` in `torrentRenamePath` wrapping `ManuallyDrop<Box<Pending>>`.** Once the callback is `+ Send` and `Pending::session` is `SessionPtr`, `Pending` is `Send` (its other fields are `tr_variant`/`tr_variant__Map`, already sent over `mpsc` in rpc_test.rs) and this `AssertSend` is removed. The `ManuallyDrop` leak is kept and recorded. This is the site PLAN-units-rewrites.md:290 names as the one D-19045 was meant to remove.
6. rpcimpl.rs batch closure (2328): captures only `Send` values. (`sessionClose` 2171, `SyncFn::Notify(sessionClose)` 2207.)
7. Test captures `Rc<RefCell<T>>` → `Arc<Mutex<T>>`, and each matching `.borrow()`/`.borrow_mut()` → `.lock().unwrap()`. Every assertion is kept. Ten test files (`git grep -l tr_rpc_request_exec`):
   - rpc_test.rs :44, :123, :1741-1748 (also the literal `tr_rpc_idle_data { session: this.session_, ... }`, 1745, which becomes `SessionPtr`), :1767, :2087; the `mpsc::Sender<tr_variant>` captures are `Send` and need no edit;
   - bug85_regress.rs :18; bug86_regress.rs :444, :493, :565; phase6_regress.rs :55;
   - rs06_rpcimpl_golden.rs :16; rs07b_sitename_golden.rs :15; rs07b_trackerstats_golden.rs :19;
   - rw18_regress.rs :732 (its `Rc` at :1121 and :1144-1170 belong to blocklist and alt-speed observers, not RPC callbacks, and stay unless the compiler says otherwise);
   - rw22_regress.rs :18; uns18_regress.rs :16.
8. Untouched: the `Rw23*` HTTP tests in rpc_test.rs, which capture nothing non-`Send`, every rw31d_* test and `bug90_regress.rs`.

**Unsafe delta -1 (D-10301 (C))**, not D-19048's "delta 0": the 1267 `AssertSend` goes; the 1587 narrowed `AssertSend` is the existing one, narrowed (neither added nor removed). Q8 (b) (making `tr_ctor` `Send`, then a further -1) is not taken.

The unit record lists every changed line with its reason, as D-697 requires.

## 5. Ownership, lifetimes, threads (input to the cross-thread drop review)

| Object | Owner | Created on | Used on | Dropped on |
|---|---|---|---|---|
| `tr_rpc_server` (Box) | `tr_session::rpc_server_` | session construction | setters/getters: any thread (cfg Mutex, atomics) | session thread (`closeImplPart1`) |
| `Inner` (Rc) | `tr_rpc_server.inner` | same | Rc/Weak counts: session thread only (BUG-80b assert) | session thread |
| `Arc<SessionWeak>` (`weak_self`) | Inner; listener and conn watch closures; the pump timer closure; `run_in_session` closures | session thread (clones) or any (Arc clone) | upgrade: session thread only | Arc: any thread; the inner `Weak` only as in 5.2 |
| `ReplyToken` (own `SessionWeak` by value) | reply closure | session thread (`reply_token()`) | `server()`: session thread | session thread when run; R1 otherwise |
| `HttpServer` (listener, conn table, pump timer) | `Inner.ev` (RefCell) | session thread (`start_server`) | session thread | session thread (stop paths, close flush) |
| `Conn` (socket, in/out buffers, parser state, in-flight request, output headers) | `HttpServer.conns` | session thread (accept) | session thread | session thread (close, stop, flush) |
| listener `FdWatch`, per-connection `IoWatch` (Arc<Bridge> + token) | listener / each Conn | session thread | callbacks on the session thread | session thread, before its socket (R2) |
| watch closures: listener `Box<dyn FnMut(i32) + Send>`, per connection `on_read` and `on_write` of the same type (capture `Arc<SessionWeak>` + `ConnId` only) | Bridge source map | session thread | session thread | session thread, in `remove_source` |
| reply closure (`tr_rpc_response_func`, captures `ReplyToken`, `ConnId`, `seq`) | rpcimpl (sync: the stack; async: `Pending` in a web fetch closure, `LeakUnrun`) | session thread or the RPC caller's thread | runs on the session thread | session thread when run; leaked when dropped unrun (web) |
| private flush `mio::Poll` | `flush_for_close` stack | session thread | session thread | session thread, before the server state is dropped |
| retry timer | `EvState` | session thread | bridge timer callback (session thread), capture as today | session thread (`stop_server`) |
| pump timer (0 ms, item 13) | `HttpServer` | session thread | bridge timer callback (session thread); its closure captures an `Arc<SessionWeak>` clone of `weak_self`, nothing else | session thread, with `HttpServer` (stop paths, close flush) |

Rules for the review:
- R1. A `ReplyToken` dropped off the thread that created it (always the session thread) must not touch the non-atomic weak count. Mechanism, active in every build (no `cfg(debug_assertions)`, unlike `debug_assert_session_thread`), 0 unsafe:
  - `static NEXT_MARK: AtomicU64 = AtomicU64::new(1)` and `thread_local! { static THREAD_MARK: u64 = NEXT_MARK.fetch_add(1, Relaxed); }`; `thread_mark()` reads it with `with`. Marks are never reused, unlike a TLS address.
  - `reply_token()` stores `home = thread_mark()` (on the session thread, never in a TLS destructor).
  - `Drop for ReplyToken`: `let here = THREAD_MARK.try_with(|m| *m).ok();` and when `here != Some(self.home)`, `mem::forget(mem::replace(&mut self.server.0, Weak::new()))` (a dangling `Weak::new()` drops without a count change).
  - No `std::thread::current()` in `Drop`: `try_with` does not panic during TLS teardown; it returns `Err`, which takes the leak path. So a token held by another thread's thread-local and dropped in its TLS destructor leaks and does not race.
  - No current path drops a token off-thread (sync replies run on the stack, web closures leak unrun), so this is a guard; if it fires, ASan/LSan reports the leaked allocation.
- R2. Every server watch (`FdWatch`, `IoWatch`) is dropped on the session thread, before its socket is closed. `wait_not_running` then never blocks, the bridge cannot free a running callback (`dispatch_ready` holds an `Arc` clone), and no fd number is reused while still registered.
- R3. No `ev` borrow is held across a call-out (`handle_request`, `tr_rpc_request_exec`, the timer maker, `run_in_session`, bridge calls that may run a callback). Connections are re-found by id after every call-out.
- R4. The bridge outlives no base: `Bridge::release_base` (1025-1036) runs before `event_base_free`, and the server's watches, the pump timer and the retry timer are gone by then (sec. 3 steps 2f and 3).
- R5. Unit tests without a session (`bare_inner`, `session` null) start nothing, so no watch, timer or socket exists (`Drop` skips the flush and `stop_server`, rpc_server.rs:2755-2764).
- R6. Watch closures own no bridge object (no `FdWatch`, `IoWatch` or timer): `remove_source` drops a source's closures **under the bridge `state` lock** (timer_ev.rs:809-811), so a closure whose `Drop` called into the bridge would deadlock. The closures capture only `Arc<SessionWeak>` and `ConnId`, which is fine; this rule is written down so a later edit does not break it.


### 5.1 The five white-box tests in rpc_server.rs: bodies unmodified, helpers rewritten (Q7, D-19048)

Phase 1 moved the five white-box tests onto `http_test_seam` (rpc_server.rs:2766-2818, seven helpers, unsafe 2775, 2781, 2816). Their bodies call only `seam::*` (bug21 `bind_unix_socket_rejects_an_over_long_path` 2872; rw23 `construction_starts_nothing` 2902, `ev_request_rejects_a_null_request` 2959, `the_trampoline_ignores_a_null_request` 2964, `ev_buf_owns_and_frees_its_buffer` 2969). **Phase 2 does not edit those bodies.** S3 rewrites only the seven helper bodies onto the new server, and the stronger checks go inside the helpers as asserts, so the tests cannot pass vacuously:

| Helper (seam) | Today | Rewritten body (asserts inside the helper) |
|---|---|---|
| bind over-long unix path | evhttp base + `bindUnixSocket` (2 unsafe) | `bind_unix_socket(path, 0o750).is_none()` and no file exists at the truncated path. Black-box twin: W17. |
| `has_no_listener` / `has_no_request_handler` | `httpd` and `gencb_arg` null checks | both read `inner.ev.borrow().http.is_none()` |
| `request_without_connection()` | `EvRequest::new(null)` is `None` | builds an `EvRequest` on a bare `Inner` for an unknown `ConnId`, asserts `has_connection() == false`, `peer() == None` and that `reply()` writes nothing and does not panic, then returns `None` (the test asserts `.is_none()`, rpc_server.rs:2960) |
| `dispatch_request_without_connection()` | the C trampoline returns on a null request | runs `handle_request` for a closed connection and for a stale `seq`; asserts no reply bytes and no panic |
| `new_buf` / `buf_len` | `EvBuf::new()` non-null, add, free (1 unsafe) | `Some(EvBuf(Vec::new()))`, `len()` |

The seam's 3 unsafe lines go with the helper bodies. The unit record lists every changed helper line.

### 5.2 Rewritten `SessionWeak` doc and SAFETY text (rpc_server.rs 572-577; lines kept, text changed)

This is the text drop review 2 checks. Doc comment:

> A `Weak<Inner>` plus the session pointer, for the BUG-80b check before every count change. Holders and where each drops:
> (1) `Inner::weak_self` (`Arc<SessionWeak>`) and its `Arc` clones in the listener and connection watch closures and in the pump timer closure: created, run and dropped on the session thread (R2, R4).
> (2) `Arc` clones in `run_in_session` closures: any thread clones and drops only the `Arc`, whose count is atomic. The `Weak` inside drops with the last `Arc`: on the session thread when a queued closure or a watch or timer closure holds it, otherwise when the server is destroyed. A closure still queued when the session thread shuts down is dropped by `tr_session_thread_impl::drop` (session_thread.rs 500-533) on the closing thread after `thread_.join()`, so nothing runs concurrently.
> (3) Each `ReplyToken` owns a `SessionWeak` by value, made on the session thread by `reply_token()`. The token is `Send` and may move to another thread inside a reply closure. Its `server()` runs only on the session thread. Its `Drop` changes the weak count only on the thread whose mark it stored (the session thread); on any other thread, or when the thread-local mark is gone, it leaks the `Weak` instead (R1, active in release builds).
> The test hook `weak_count_for_test` (:317) reads the count off-thread only while the session thread is parked behind an mpsc handshake.

SAFETY for `unsafe impl Send` (575):

> SAFETY: no thread but the session thread clones, upgrades or drops the `Weak` inside. Holders (1) stay on the session thread; holders (2) cross threads only inside an `Arc`, whose last drop happens on the session thread or after the session thread is joined; holder (3), `ReplyToken`, may be moved to and dropped on another thread, and its `Drop` then forgets the `Weak` instead of dropping it (R1), so no count changes there. The raw session pointer is only compared (R1 does not read it) or passed to `debug_assert_session_thread` on the session thread.

SAFETY for `unsafe impl Sync` (577):

> SAFETY: see Send. `&SessionWeak` is only dereferenced (`upgrade`, `weak()`) on the session thread; other threads hold it only through an `Arc` they clone or drop.


## 6. Unsafe count delta (scripts/count-unsafe.sh at bef0bea9: rpc_server.rs 50, rpcimpl.rs 23, sys_net.rs 25, timer_ev.rs 9, TOTAL 1813)

- Removed in rpc_server.rs (42, re-counted by line at bef0bea9): `EvRequest`/`EvBuf` 22 (1047, 1053, 1060, 1062, 1069, 1078, 1083, 1088, 1093, 1098, 1103, 1108, 1113, 1118, 1124, 1129, 1134, 1139, 1144, 1154, 1159, 1166); trampoline 1806: 1; `bindUnixSocket` (2035, 2040, 2055, 2066, 2079, 2091): 6; `tr_evhttp_bind_socket` 2197: 1; `start_server` (2220, 2228, 2245, 2248, 2259, 2299, 2305): 7; `stop_server` (2356, 2366): 2; seam helpers (2775, 2781, 2816): 3.
- Kept in rpc_server.rs (8): SessionWeak Send/Sync 575/577 (SAFETY text rewritten, 5.2), debug thread check 613, `sessionId` 672, `run_in_session_thread` 680, `timerMaker` 2111, `event_base()` 2217, `unique_lock` 2328.
- New: sys_net.rs `sys_getaddrinfo`, +3 (the `getaddrinfo` call, the read of the first result's `ai_addr`, `freeaddrinfo`), each with a SAFETY line (D-10303 ranges: sys_net.rs 1595-1800 and marker 2976). `hints` is a struct literal or `CPlain::zeroed()` (sys_net.rs:181): no unsafe. S1g recounts with scripts/count-unsafe.sh and reports any figure above +3 to COORD before merging. rpc_http.rs and rpc_conn.rs: 0. R1: 0. timer_ev.rs: 0 (no edit). No `if_indextoname`: 0.
- RW-31d-U: **-1** (the rpcimpl.rs:1267 `AssertSend`; the narrowed one at 1587 is the existing `owned_done` one moved).
- Net: 1813 - 42 + 3 = **1774** after RW-31d; RW-31d-U then **1773**. A fourth unsafe line in `sys_getaddrinfo` would make it 1775/1774.

## 7. Staged code plan

Precondition: phase 1 type-checked and run on the evhttp build at bef0bea9 (G0 2132/0/13 at the C90 gate; the 157 rw31d_* tests plus `bug90_regress.rs`; W22 ignored under `rw31d_evhttp`, so G0's ignored count is +1 until S4; `rpc_test` all pass). Counts re-taken on the base the stage starts on and recorded in the unit record before S3. Every stage runs the phase-1 set unmodified (from S3 on, where it reaches the new code), plus its own tests. Slow tests: P10 and C15 sleep about 55 s each by construction, W22 (from S4) runs 50 sessions; the suite takes about 350 s. **There is no S0**: RW-31b2 is closed (2.1).

- **S1, `rpc_http.rs`, codec, 1:1 port. In progress on branch C97-S1** (worker; at the time of this note the branch carries the bef0bea9 base commit only). D-695 form, C lines above, source file named per block: line reader (buffer.c), request line, headers with continuation and LWS trim, body length and body-by-method, chunk and trailer readers, `find_header`, `add_header` checks, response head rules, error page and reason table, rfc1123 date (evutil_time.c), `get_host`, URI check, `make_addrinfo` (http.c).
  - Tests: codec-level unit tests in addition to the phase-1 reuse (1.2 A); golden response bytes captured from the evhttp build.
- **S1g, `sys_getaddrinfo` (sys_net.rs 1595-1800, marker 2976). In progress on branch C97-GA** (another worker). 1:1 port of the `evutil_getaddrinfo` native branch and `evutil_freeaddrinfo`; unsafe recount, a figure above +3 is reported before merging. `make_addrinfo` in S1 calls it.
- **S1t, NEW tests for the connection behaviours that have none (7.1), written first on the evhttp build.** A new file `crates/libtransmission/src/tests/rw31d_conn_extra.rs` (N1-N7), black-box under the phase-1 rules (raw TCP or unix socket, public session API). Each test is run on the old evhttp code and the pass is recorded in the unit record (command and result) **before** S3 swaps the code; they are additions, no existing rw31d_* line changes. Where the old code's observed value differs from an expectation in this note (N7 in particular), the observed value is what the test asserts. S1t lands before S2 starts, so the state machine is built against them.
- **S2, `rpc_conn.rs`, server core beside the old one (not wired).** `Listener` (tcp/unix, `FdWatch`), `Conn` state machine (ReadingFirstLine → ReadingHeaders → ReadingBody (→ ReadingTrailer) → InFlight → Writing → ReadingFirstLine or Closed; the states of evhttp's `EVCON_*`, 7.1), per-connection `IoWatch` with `on_read` and `on_write`, pump timer, eager write, drain-before-close. No timer_ev.rs change. Each behaviour of 7.1 carries a comment naming its http.c function.
  - Tests: loopback tests with a stub handler: pipelining, keep-alive and close per version, 100-continue, 501 after the body, HEAD+body page, 400/417 pages, idle connection stays open, slow reader, slow writer (byte by byte); a missing `IoWatch` interest case (2.1) as a test-only add to `rw31c_bridge_io.rs`.
- **S3, the switch:** `EvRequest<'a>`, `handle_request` without the trampoline, start/stop/bind replaced, evhttp imports gone, the seven `http_test_seam` helper bodies rewritten (5.1); the five white-box test bodies are unmodified.
  - Tests: the phase-1 set unmodified (W22 still ignored), `bug90_regress`, N1-N7, rpc_test, bug80/bug80b/bug21 tests, uns23_gzip_parity, session_test.
  - Gates: G0 (ignored count +1 for W22), GRPC (incl. the HTTP-level corpus), GW.
  - Then: cross-thread drop review 1, by a separate reviewer: watches, connections, the pump timer, `SessionWeak`, rules R2-R6.
- **S4, D-19041 (sec. 3):** `flush_for_close` in `Drop for tr_rpc_server` on the session thread only, 1 s cap, no session.rs edit. In `crates/libtransmission/build.rs` delete only line 5, `println!("cargo:rustc-cfg=rw31d_evhttp");`; the `cargo:rustc-check-cfg=cfg(rw31d_evhttp)` line stays, so `unexpected_cfgs` stays quiet under clippy `-D warnings` and W22's `cfg_attr` line stays unmodified. From here W22 runs and must pass; G0's ignored count is back to the pre-phase-1 figure (12).
  - Tests: W22 0 lost; `bug90_regress`; the 300-round close-http daemon loop 0 lost (base with D-19047 (1)); slow-reader close test.
  - Gates: G0, GDC smoke (`Closing transmission session... done.`), GA shutdown test.
- **S5, D-19045 on our side (sec. 4.1):** `Send` `ReplyToken`, R1, the 5.2 text.
  - Tests: the rw23 reply-token tests unmodified; a token dropped on a foreign thread, and one dropped from a thread-local destructor, leaks and does not race (asan/tsan gate in the container).
  - Then: cross-thread drop review 2, separate reviewer: the `Send` token, R1 and the 5.2 SAFETY text.
- **RW-31d-U** (sec. 4.2): starts only after track A's wave 2 lands (D-10303), after S5; READ only until then; ranges re-taken from `port`; one atomic commit; delta -1.
- **S6, records and gates:**
  - records: DEVIATIONS rows (7.2), unit record with every changed test line (the seam helpers, the build.rs line) and the S1t pass evidence on the old code, unsafe count log;
  - gates: full gate set before integration ("Correctness first");
  - 90 hang loops in the Linux container, **reduced stack form (D-10302)**: no ptrace and no SYS_PTRACE (denied; the dev image has no gdb). On a hang the loop script saves, per thread, comm, status, wchan, syscall and stack where readable (/proc/<pid>/task/<tid>/...), plus the test name, the elapsed time and the last 200 lines of output. The gate note records the reduced form, its reason and the /proc files that were unreadable. A hang stops the landing. Loop set: W22; the `Rw23*` close and restart tests in rpc_test.rs; the rw31e daemon tests (`crates/daemon/tests/rw31e_daemon.rs`, with the D-19047 (1) change); the rw13a group (for D-19029 (5)); **`rw31c_bridge_io` and `rw31c_peer_io`** (one more `IoWatch` user, so a bridge regression shows up where D-19029 (5) watches).

### 7.1 evhttp connection behaviours the new state machine must reproduce (D-10301 (B))

Each row names the http.c function (line at `upstream/third-party/libevent/http.c`, vendored 2.2) and the migrated test id (inventory `docs/audit/batches/C90/RW-31d-test-inventory.md`, groups P, C, W, A, H) that pins it on the evhttp build. "NEW TEST NEEDED" rows get a test (N1-N7, S1t) written first and shown passing on the old code before S3. The 157 bodies stay unmodified.

| Id | Behaviour to reproduce | http.c function (line) | Migrated test | Status |
|---|---|---|---|---|
| B01 | Accept: a new connection starts in READING_FIRSTLINE, read enabled, write disabled; socket non-blocking and cloexec; one request object per connection | `evhttp_get_request_connection` (4224), `evhttp_get_request` (4321), `accept_socket_cb` (3541) | P05, C05, W12 | covered |
| B02 | All pending accepts are taken per listener readiness (a burst of connects is all served) | `accept_socket_cb` (3541) over libevent's `evconnlistener` read callback (listener.c, not http.c) | none (C05 is two requests on one connection) | **NEW TEST NEEDED: N6** (burst of 50 simultaneous connects, all served) |
| B03 | Peer string for the whitelist and the log: IPv4 dotted, IPv6, v4-mapped | `name_from_addr` (4356), `evhttp_get_request_connection` (4224) | A22-A24, A47, A48 (IP whitelist through the peer), W14 | covered |
| B03u | Unix-socket peer value (`sun_path[0]` zeroed, glibc `localhost`/0) | `evhttp_get_request_connection` (4235-4240), `name_from_addr` (4356) | W14 (does not depend on the value) | **NEW TEST NEEDED: N1** (pin the unix peer string on the old build; a difference becomes DV-6) |
| B04 | Read dispatch by state: each read callback hands the buffered bytes to the handler of the current state; a request split across writes or written byte by byte gives one normal reply | `evhttp_read_cb` (1132), `evhttp_read_firstline` (2274), `evhttp_read_header` (2296) | P01, P19, P02, P04, P11 | covered |
| B05 | A bad request line, a bad header or a bad Content-Length: the 400 error page, then close | `evhttp_connection_fail_` (734), `evhttp_connection_incoming_fail` (657), `evhttp_send_error` (2801), `evhttp_get_body` (2215) | P08, P12, P13, P18, C03 | covered |
| B06 | EOF (or error) before the request is complete: silent close, no reply; a half-close right after an empty connect or an incomplete head | `evhttp_error_cb` (1479), `evhttp_connection_fail_` (734), `evhttp_connection_incoming_fail` (657, EVREQ_HTTP_EOF branch) | P06, P09 | covered |
| B07 | No server-side read, write or idle timeout: a half-received head waits forever and an idle keep-alive connection stays open | `evhttp_error_cb` (1479, timeout branch never reached: `http->timeout` is set only by `evhttp_set_timeout`, 4334) | C15, P10 | covered |
| B08 | Whether a body is read depends on the method and the headers: HEAD, TRACE and unknown methods never read one; a request with no Content-Length and no chunked encoding has no body | `evhttp_get_body` (2215), `evhttp_method_may_have_body` (2194), `evhttp_get_body_length` (2159) | C04 (HEAD with a body), P12, P13, P15, P16, P17 | covered |
| B09 | The body is read to its Content-Length (no size limit, 3 MiB accepted) before the request is dispatched | `evhttp_read_body` (1047) | P17, P14 | covered |
| B10 | Chunked request body, chunk sizes split across reads, trailers appended to the input headers | `evhttp_handle_chunked_read` (906), `evhttp_read_trailer` (997) | P14 (one chunked POST) | **NEW TEST NEEDED: N3** (chunks and trailer split across writes, a trailer header visible to the handler) |
| B11 | `Expect: 100-continue`: `HTTP/1.1 100 Continue` is written before the body is read, only when a body is pending and the input buffer is empty | `evhttp_get_body` (2215, `evhttp_have_expect`), `evhttp_send_continue` (398) | C11 | partly: **NEW TEST NEEDED: N4** (no 100 Continue when the body bytes are already buffered with the head) |
| B12 | Any other `Expect` value: 417 error page | `evhttp_get_body` (2215, case OTHER), `evhttp_send_error` (2801) | C12 | covered |
| B13 | Dispatch: reading is disabled while the request is handled; an unknown or disallowed method gets 501 only after the request is complete (after the whole body for a method that reads one; right after the head otherwise) | `evhttp_handle_request` (3465), `evhttp_send_error` (2801) | C01, C02, C03, H06, H08, H09 (bodyless) | partly: **NEW TEST NEEDED: N2** (PUT or PATCH with a Content-Length body: 501 only after the body, connection then closed) |
| B14 | Pipelining: one request in flight per connection; bytes already buffered are parsed on a later loop turn after the reply, never inside the reply | `evhttp_start_read_` (2735, deferred read callback), `evhttp_handle_request` (3471) | C07 | covered |
| B15 | Reply write: WRITE is enabled while output is pending, partial writes resume on writability, the whole body follows the head; a slow reader gets every byte | `evhttp_write_buffer` (370), `evhttp_write_cb` (807), `evhttp_connection_done` (824, incoming branch) | C09, C14 (garbage written while not reading) | partly: **NEW TEST NEEDED: N5** (3 MiB reply read slowly to the end, byte-exact) |
| B16 | While a reply is being written, READ stays enabled for close detection with no read callback: a client reset or close during the write frees the connection and drops the unwritten output; bytes the client sends meanwhile stay unparsed in the input buffer | `evhttp_write_buffer` (370-388, `EV_READ|EV_WRITE`), `evhttp_error_cb` (1479), `evhttp_connection_fail_` (734) | C13 (reset during a large reply) | partly: **NEW TEST NEEDED: N7** (request then immediate half-close: whether the reply arrives is recorded on the old build; the test asserts that value) |
| B17 | After the last byte is written: close if HTTP/1.0 without keep-alive or the request or response has `Connection: close`; otherwise a fresh request is read on the same connection | `evhttp_send_done` (2767), `evhttp_associate_new_request_with_connection` (4286) | C05, C06, C08, P07 | covered |
| B18 | An idle keep-alive connection that the client closes is released (watch dropped, socket closed); repeated connect and close leaks nothing | `evhttp_error_cb` (1479), `evhttp_connection_free` (1221) | none | **NEW TEST NEEDED: N6** (200 open-and-close idle keep-alive connections, server still serves, process fd count returns to baseline) |
| B19 | A reply for a request whose connection is gone (client left, server stopped, or stale seq) is dropped without a write or a panic | `evhttp_request_free` (4033, `req->evcon` NULL), `evhttp_connection_free` (1221) | seam tests `ev_request_rejects_a_null_request`, `the_trampoline_ignores_a_null_request` (bodies unmodified, helpers rewritten, 5.1); `Rw23SessionCloseWithRequestInFlight` | covered |
| B20 | Server stop with open connections (RPC disabled, restart, session close): the listener closes, connections are freed and pending output is dropped (except the D-19041 flush, DV-3) | `evhttp_free` (3731), `evhttp_connection_free` (1221) | W20, W15, `Rw23DisableStopsTheListenerAndEnableRestarts`, `Rw23PortChangeRestartsTheListener` | covered |
| B21 | Listener: resolution through `make_addrinfo`, SO_REUSEADDR and SO_KEEPALIVE, backlog 128, unix path unlink, chmod, stale file replaced, retry when the port is busy | `bind_socket` (4459), `evhttp_bind_socket_with_handle` (3559), `evhttp_accept_socket_with_handle` (3609) | W12-W19 | covered |

Count: 22 rows (B01-B21 with B03u split from B03): 21 behaviours covered or partly covered by migrated tests, **8 rows that need a NEW test** (B02, B03u, B10, B11, B13, B15, B16, B18) using 7 test ids: **N1** (unix peer string), **N2** (501 after a body), **N3** (chunked split and trailers), **N4** (no 100 Continue when the input is already buffered), **N5** (slow reader, large reply, byte-exact), **N6** (burst accept and idle-close fd release, B02 and B18), **N7** (half-close right after the request).

### 7.2 Deviation rows (D-10301 (B): one per difference between the new machine and evhttp)

| Id | Difference | evhttp behaviour (function) | Test that bounds it |
|---|---|---|---|
| DV-1 | Eager write: `reply()` writes once at once instead of on the next loop turn (earlier delivery only; 1.2 item 20) | `evhttp_write_buffer` (370), write on the next turn | W22, C09, N5, N7 |
| DV-2 | Drain-before-close: unread client bytes are read and discarded before the socket closes, so fewer RSTs (1.2 item 22) | `evhttp_connection_free` (1221) closes directly | C04, W22 |
| DV-3 | Session-close flush: pending output is written under a 1 s cap before the server is freed (sec. 3) | `evhttp_free` (3731) drops pending output | W22, slow-reader close test |
| DV-4 | The 0 ms pump timer parses buffered bytes on a later loop turn instead of libevent's deferred callback; no byte-level difference expected | `evhttp_start_read_` (2735) | C07 |
| DV-5 | Per-connection one-shot `IoWatch` READ and WRITE re-armed by the state machine instead of bufferevent enable and disable; mechanism only, no observable difference expected | `evhttp_write_buffer` (370), `evhttp_start_read_` (2735) | the S2 loopback tests, `rw31c_bridge_io.rs` |
| DV-6 | Unix-socket peer string where the platform differs (macOS `getnameinfo` may fail, so the peer is absent); recorded only if N1 shows a difference | `name_from_addr` (4356) | N1, W14 |
| DV-7 | Half-close right after the request, if eager write makes the reply arrive where the old build lost it; recorded only if N7 shows a difference | `evhttp_error_cb` (1479) | N7 |

## 8. Risks and questions

### 8.1 Risks

- Parser fidelity: the 1:1 port must match evhttp's line handling exactly (P02, P04, P08, P11, P18). Mitigation: C lines above every block, golden bytes from the evhttp build.
- State machine fidelity (own design): mitigated by 7.1 (each behaviour tied to an http.c function and a test) and S1t (tests written and passed on the old code first).
- RST on close over an unread reply: handled by drain-before-close (1.2 item 22, DV-2).
- Spin on WRITABLE: handled by the caller rule (WRITE armed only while output is pending, 2.1) and the `IoWatch` one-shot model.
- Bridge closure drop under the `state` lock: R6.
- No server timeout: an idle or half-sent connection is held forever, as on evhttp (C15, P10). Parity, not hardening; a limit would be its own unit later.
- No size limits (P15-P17): a large body is buffered whole, as on evhttp.
- macOS unix-socket peer may be absent (1.2 item 18, DV-6).
- Close flush past the caller's deadline: at most 1 s, only with a non-reading client, session thread only.
- Suite time: P10 and C15 add about 55 s each.
- Reduced stack form for the hang loops (D-10302): a hang is diagnosed from /proc data and output only, no backtrace; the gate note records what was unreadable.
- Later, not this unit: announcer_udp.rs:1808 and tr_dht.rs:1425 stay on inline libc `getaddrinfo` (home RW-31f).

### 8.2 COORD rulings (no OWNER needed; r1 question numbers)

- Q2: close flush budget is the fixed 1 s cap of Q11 (a), close path only (D-19041 scope).
- Q3: no header or body limits (parity, P15-P17).
- Q4: moot: the 1:1 parser makes the evhttp build the oracle; timeouts do not exist (C15/P10).
- Q5: peer strings pinned on the evhttp build (N1 for the unix peer); a difference becomes a DEVIATIONS row; no `if_indextoname`.
- Q6: dropped: fix A stays (D-19041), no daemon test hook, W22 covers the path without fix A.
- Q10: eager write (and drain-before-close) is a recorded DEVIATIONS row (DV-1, DV-2); delivery only gets earlier.

### 8.3 Questions for the OWNER: all answered; none open in r4

| Question | Ruling | Applied in |
|---|---|---|
| Q1 timer_ev.rs (RW-31b2) | D-10301 (A): RW-31b2 closes as delivered by RW-31c W3 (`IoWatch`, D-10030); no timer_ev.rs edit; evidence the `IoWatch` tests (rw31c_bridge_io); reopens only by an OWNER range | 2, 2.1, 7 |
| Q9 / re-check 8 (D-695 scope) | D-10301 (B): codec 1:1 port of http.c; connection and server state machine own design, test-first, with the conditions of the Binding constraints | Binding, 7.1, 7.2 |
| Q7 white-box seam tests | D-19048: bodies unmodified; seam helpers carry the checks | 5.1, 7 S3 |
| Q8 D-19045 / RW-31d-U | D-10301 (C): unsafe delta -1, `AssertSend` at `torrentRenamePath` removed, `ManuallyDrop` leak kept and recorded; D-10303: starts only after track A's wave 2, READ only until then | 4.2, 6, 7 |
| Q11 session.rs close flush | D-10301: (a) flush in `Drop for tr_rpc_server`, fixed 1 s cap, **session thread only**; no session.rs edit (re-check 9) | 3, 7 S4 |
| Q12 sys_net.rs | D-10303: WRITE lines 1595-1800 and marker line 2976 for `sys_getaddrinfo` (+3 unsafe; no wrapper exists); announcer_udp.rs:1808 and tr_dht.rs:1425 stay inline (home RW-31f) | 1.2 item 21, 6, 7 S1g |
| Hang-loop stacks (D-19029 (4)) | D-10302: reduced form, no ptrace | 7 S6 |
