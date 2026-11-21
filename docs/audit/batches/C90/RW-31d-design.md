# RW-31d design note (phase 2): evhttp → own HTTP/1.1 responder

Unit: RW-31d (PLAN-units-rewrites, C87g). Base: 1c022e10 (B89 gate record). Author: worker 93-3 for COORD 93. No code in this note.
Binding inputs: D-697 (test-first; tests migrated first, pass on the evhttp build, then pass unmodified on the new code; none removed; every changed line listed), D-19029 (PD-7 GO with conditions, (4): lock-enabled base, separate cross-thread drop review, no blocking libevent call under a lock, 90 hang loops with stacks in the Linux container; (5) rw13a stop rule), D-19041 (add: replies flushed before the server is freed at session close; test first), D-19045 (add: `tr_rpc_response_func: Send`, AssertSend at the rpcimpl caller removed), coord-87 hand-over ("join any RPC thread inside tr_sessionClose and flush replies before the server is freed"), RW-31-gonogo.md sec. 4.

Line numbers are at 1c022e10 unless marked "port" (7984a6a0).

## 0. Summary of the choices

- Wire format: a new pure codec module `rpc_http.rs` (own design) on `httparse`, plus three small 1:1 ports from libevent `http.c` where the exact bytes matter (URI check, `evhttp_request_get_host`, `evutil_date_rfc1123`). Everything evhttp does on the wire that Transmission can observe is reproduced (sec. 1.2); where this note and the evhttp build disagree, the phase-1 tests on the evhttp build are the oracle.
- Event loop: no new thread. The listener and every connection are `FdWatch` sources on the session base's existing mio bridge (`timer_ev.rs` `Bridge`, RW-31b). Handlers keep running on the session thread at the same point as under evhttp. RW-31f later turns the bridge into the session thread's own `mio::Poll`; this server moves with it unchanged.
- Prerequisite: the bridge only watches READABLE (`timer_ev.rs:723-747`, re-register at :801). RW-31d needs WRITABLE and "no interest" (a request in flight must not spin the level-triggered bridge). That is a small named hunk in `timer_ev.rs` (stage S0). RW-31c needs the same for peer_io writes, so whichever unit lands first owns it (Q1).
- D-19041: the reply is written eagerly (non-blocking `write` when it is produced, not on the next loop turn as evhttp does). Then `Drop for tr_rpc_server` (run by `closeImplPart1`, `rpc_server_ = None`, session.rs:6670) does a bounded flush, with no lock held, before the listener and connections are freed. There is no RPC thread, so "join any RPC thread" has nothing to join; the exact order is in sec. 3.
- D-19045: the async reply closure captures only a `Send` token (`Arc<SessionWeak>` + connection id + request sequence + generation), never a request pointer. With that, the rpcimpl hunk (type alias `+ Send`, `Pending::session` as `SessionPtr`, AssertSend removed in `owned_done`) can be applied by track A as one named hunk after RW-31d stage S5 (sec. 4).
- Unsafe: rpc_server.rs goes from 50 to 8 (−42: −39 production, −3 tests); rpcimpl.rs −1 if `add_torrent_idle_data` is `Send` (sec. 6).

## 1. evhttp call sites and what replaces them

### 1.1 Call sites in rpc_server.rs (code lines; the `//|` upstream lines stay as they are)

| Line(s) | Today | Replacement |
|---|---|---|
| 552-556, 644 | `EvState { httpd: evhttp_unique_ptr, gencb_arg: *const GencbArg, start_retry_timer }` | `EvState { http: Option<HttpServer>, start_retry_timer }`. `HttpServer` owns the listener socket, its `FdWatch`, the connection table, the timeout timer and the pump timer (sec. 5). |
| 622-626 | `struct GencbArg` (leaked Box handed to libevent) | removed; the listener watch closure owns its `Arc<SessionWeak>` |
| 728, 767 | `use evhelpers::evhttp_unique_ptr`, `use tr_libevent_sys::*` | removed (the file then has no libevent import; `event_base()` is still read for `FdWatch::new`) |
| 1037-1146 | `EvRequest(NonNull<evhttp_request>)`: `has_connection` 1047, `peer` 1053/1060, `add_header` 1069/1078, `input_header` 1083/1088, `command` 1098, `uri` 1103, `host` 1113, `body` 1124/1129/1134, `reply` 1144 | `#[derive(Clone, Copy)] struct EvRequest<'a> { server: &'a Inner, conn: ConnId, seq: u64 }`. Same method names and signatures (`command()` returns our `Method` enum). Each method borrows `server.ev` for the call only and finds the connection by id; a closed connection or an old `seq` makes the method a no-op (`has_connection` false, `peer` None, `reply` drops), the same as the null checks today. Request data (method, uri, version, headers, body, peer) is owned by the connection's in-flight slot; output headers are a `Vec<(Vec<u8>, Vec<u8>)>` in the same slot. |
| 1149-1168 | `EvBuf` (evbuffer_new/add/free) | `struct EvBuf(Vec<u8>)`: `new()` returns `Some` (keeps the BUG-20 null branches at 1217 and 1291 compiling as unreachable `else`), `add` appends. Callers 1217, 1234, 1286 (`make_response`) unchanged. |
| 1363, 1536, 1847 | compare with `evhttp_cmd_type_EVHTTP_REQ_GET/POST/OPTIONS` | `Method::Get/Post/Options` |
| 1759-1791 | `extern "C" fn handle_request(req_raw, arg)` + `&*(arg as *const GencbArg)` (1786) | `fn handle_request(req: EvRequest<'_>)`, called by the connection state machine with the server already upgraded; the trampoline and the raw deref go. Body from 1792 on is unchanged. |
| 1806 | `Server: Transmission` header | unchanged (added by Transmission, not by evhttp) |
| 2000-2075 | `bindUnixSocket(base, httpd, path, mode)`: `mem::zeroed` 2015, `CStr::from_ptr` 2020, `unlink` 2035, `evconnlistener_new_bind` 2046, `chmod` 2059, `evhttp_bind_listener` 2071 | `bind_unix_socket(path: &[u8], mode) -> Option<Listener>` with socket2 (`Domain::UNIX`, `SockAddr::unix`), `std::fs::remove_file`, `listen(128)`, `std::fs::set_permissions`. The over-long-path check (BUG-21, dev rpc_server.264) and the chmod warning stay. |
| 2126-2178 | `tr_evhttp_bind_socket` → `evhttp_bind_socket` | `bind_tcp(address, port) -> Option<Listener>`: resolve with `ToSocketAddrs` (getaddrinfo, first result as evhttp's `bind_socket`), socket2: `SO_KEEPALIVE`, `SO_REUSEADDR`, non-blocking, cloexec, bind, `listen(128)` (http.c:4407-4411, 3568). IPV6_V6ONLY not set (system default, as evhttp). |
| 2197-2208 | `event_base()`, `evhttp_new`, `evhttp_set_allowed_methods(GET|POST|OPTIONS)` | `event_base()` kept (for `FdWatch::new`); the allowed set is a constant of the codec |
| 2223-2239 | bind calls, `evhttp_free` on failure | the failed `Listener` is dropped |
| 2277-2286 | `evhttp_set_gencb`, `httpd.reset` | `HttpServer::start(listener, weak)` registers the listener `FdWatch` and stores the server in `ev` |
| 2320-2337 | take httpd + gencb_arg, `drop(httpd)` (= `evhttp_free`), `Box::from_raw(gencb_arg)` | take `HttpServer` out of the RefCell, flush (only on the close path, sec. 3), drop it (watches, sockets, timers) |
| 2342-2346 | `libc::unlink` of the unix path | `std::fs::remove_file`, error ignored |
| 2797-2825, 2893-2908 | white-box tests on `evhttp_new`, `EvRequest::new(null)`, the trampoline, `EvBuf` | kept and adapted, every changed line listed in the unit record (sec. 7, Q7) |

### 1.2 evhttp behaviour to reproduce (libevent `upstream/third-party/libevent/http.c`, the vendored 2.2 tree)

1. Status line `HTTP/<req major>.<req minor> <code> <reason>` (http.c:539-541); a request without a version gets 1.1 on error pages (2895-2899).
2. Header order: Transmission's own headers in insertion order (Server first, then X-Frame-Options, Content-Security-Policy, ...), then evhttp's additions in this order (529-582):
   - `Date` (HTTP/1.1 only, unless already there), format `evutil_date_rfc1123`: `%a, %d %b %Y %H:%M:%S GMT`;
   - `Connection: keep-alive` for an HTTP/1.0 request with `Connection: keep-alive`;
   - `Content-Length` when (1.1 or keep-alive) and the response needs a body, unless there is already a Content-Length or Transfer-Encoding;
   - `Content-Type: text/html; charset=ISO-8859-1` when the response needs a body and there is no Content-Type. This applies even to an empty body (the 405 and OPTIONS replies get it);
   - if the request said `Connection: close`: remove any `Connection` and add `Connection: close` at the end.
   "Needs a body" (356-363) means the code is not 204 or 304, not 1xx, and the method is not HEAD or CONNECT. So 204 gets no Content-Length and no Content-Type.
3. Responses are never chunked: Transmission only uses `evhttp_send_reply`, so there is always a Content-Length or a close.
4. Request bodies: Content-Length, or `Transfer-Encoding: chunked` (trailers are appended to the input headers, as `evhttp_read_trailer` does). A request with neither has no body (2236-2240).
5. `Expect: 100-continue` on HTTP/1.1 with a body pending and nothing buffered yet: write `HTTP/1.1 100 Continue\r\n\r\n` before reading the body (2243-2262, 392-410). Any other Expect value gets 417. curl, and so transmission-remote, sends Expect on POST bodies over 1 KiB (torrent-add with metainfo), so this path is hot.
6. Methods: the allowed set is GET, POST and OPTIONS. Any other method, including HEAD, PUT, DELETE, CONNECT and unknown tokens, gets 501 from the framing layer (3481-3485). 405 comes only from Transmission's handlers (`serve_file` non-GET with `Allow: GET`; `handle_rpc` non-POST).
7. Framing error page (`evhttp_send_error`, 2801-2827; `evhttp_send_page_`, 2895-2908): the output headers are cleared, the headers are `Content-Type: text/html` and `Connection: close` (plus Date and Content-Length per item 2), and the body is `<HTML><HEAD>\n<TITLE>%d %s</TITLE>\n</HEAD><BODY>\n<H1>%s</H1>\n</BODY></HTML>\n` with libevent's reason phrases. There is no `Server` header on these. The connection is then closed.
8. Limits: none. `max_headers_size` and `max_body_size` are `EV_SIZE_MAX` (3678-3679) and Transmission does not set them. Reproduced as "no limit" (Q3). httparse needs a header array: start with 64 and double on `TooManyHeaders`, with no cap. A head is re-parsed only when a new `\r\n\r\n` can have arrived (scan from the last offset minus 3), so a slow drip costs O(n), not O(n²).
9. Keep-alive and close (2777-2793): close after the reply when (HTTP/1.0 without `Connection: keep-alive`) or the request or response has `Connection: close`; otherwise keep the connection and read the next request.
10. Pipelining: one request in flight per connection. Reading is off while a request is handled (`bufferevent_disable(EV_READ)`, 3471). Bytes already buffered stay buffered and are parsed on a later loop turn after the reply is written, not inside the reply call. We use a 0 ms per-server "pump" timer for this, to avoid re-entering `handle_request` from `reply`.
11. Timeouts: read 50 s and write 50 s (`HTTP_READ_TIMEOUT`/`HTTP_WRITE_TIMEOUT`, http-internal.h:18-19, applied 1634-1637). The read timeout runs while reading is on (idle keep-alive and partial request); the write timeout runs while output is pending. On expiry the connection is closed with no reply (to be confirmed by the phase-1 test, Q4). One server timer is armed at the earliest connection deadline.
12. Host (`evhttp_request_get_host`, 4139-4170): the host of an absolute-form URI if there is one, else the `Host` header with a trailing `:digits` cut. Ported 1:1 with the C lines as plain comments (precedent: the epoll.c lines in timer_ev.rs:573-577).
13. URI: `uri()` is the raw request-target. A target that `evhttp_uri_parse_with_flags(EVHTTP_URI_NONCONFORMANT)` rejects gets 400. Ported 1:1, as in item 12.
14. Output header values: `evhttp_add_header` refuses a value with CR or LF not followed by SP/HT, and the header is then silently missing. Reproduced in `add_header`, after the existing cut at NUL (1073).
15. Listener: unix path from the `unix:` prefix; unlink before bind; chmod to socket_mode; backlog 128 for both kinds (listener.c, `backlog < 0`). Accepted sockets are non-blocking and cloexec; no TCP_NODELAY, as in evhttp. All pending accepts are taken per readiness, until WouldBlock.
16. Peer string (`name_from_addr`, 4356-4388, getnameinfo NI_NUMERICHOST): IPv4 dotted, IPv6 compressed, v4-mapped as `::ffff:a.b.c.d` (Rust's `Ipv6Addr` Display gives the same). Link-local scope is printed as an interface name by getnameinfo and as a number by Rust (Q5). Unix socket: evhttp zeroes `sun_path[0]` (4235-4240) and asks getnameinfo; glibc returns host `localhost` and port 0. We hard-code that and pin it with a test (Q5).
17. SIGPIPE: writes use `send(MSG_NOSIGNAL)` (socket2 `send_with_flags`, safe) on Linux and `SO_NOSIGPIPE` on macOS, so the outcome does not depend on the process signal mask.
18. The reply is written eagerly: `reply()` serializes into the connection's output buffer and tries one non-blocking write at once; whatever remains goes out on WRITABLE readiness. evhttp only queues and writes on the next loop turn. This is a timing difference toward earlier delivery and is what closes the D-19041 window (sec. 3). It is recorded as a DEVIATIONS row.

## 2. Event-loop integration while the session thread still runs libevent

- Sources: the listener fd and each connection fd are `FdWatch`es on `Bridge::for_base(session.event_base())` (timer_ev.rs:846-865). The callbacks run on the session thread inside `Bridge::on_poll` → `dispatch_ready` (761-804). That is the same thread and the same loop as the evhttp callbacks today, so the order of RPC handling relative to timers and other events stays libevent's.
- Bridge hunk (S0, timer_ev.rs, about 40 lines, no unsafe):
  - `add_source_with(fd, Interest, cb: Box<dyn FnMut(i32, Ready) + Send>)`;
  - `set_interest(token, Option<Interest>)`, where `None` deregisters but keeps the token;
  - `dispatch_ready` re-registers with the source's stored interest (today READABLE is hard-coded at 801);
  - `add_source` stays as the READABLE wrapper, so tr_udp, tr_lpd and watchdir are unchanged.
  - Tests: a writable-readiness test, and an interest-None no-spin test, in timer_test.
- D-19029 (4), checked one by one:
  - Lock-enabled base: no new base; the session base is already lock-enabled (evthread, session_thread.rs:358-395).
  - No blocking libevent call under a lock: RW-31d makes no direct libevent call. Through the bridge: `add_source*` calls `event_add` on the bridge poll event under the bridge state lock (non-blocking, existing design); `remove_source` uses `event_del_noblock` (497-516) and waits on the Condvar only while another thread runs that callback. Callbacks only run on the session thread, and every `FdWatch` of the server is dropped on the session thread (stop paths) or after the join (never, see sec. 5), so that wait never happens. A `debug_assert` that the drop is on the session thread makes this checkable. `stop_server` holds the session `unique_lock` (2308) while it drops the watches; that is allowed because the drop does not block. The bounded close flush (sec. 3) runs before that lock is taken.
  - Cross-thread drop: sec. 5.
  - Hang loops: 90 runs with stacks captured in the Linux container (sec. 7, S6).
- Re-entrancy: a handler may stop the server under our feet. For example, `tr_sessionSetRPCEnabled(false)` from an RPC handler runs `stop_server` at once on the session thread (`run_in_session`, 676-691). Rules:
  - no `RefCell` borrow of `ev` and no `&mut Conn` is held across `handle_request` or `tr_rpc_request_exec`;
  - after every call-out, the connection is looked up again by id and the generation is checked;
  - dropping the watch whose callback is running is safe, because `dispatch_ready` holds its own `Arc` of the callback and `wait_not_running` skips its own thread.
- Why not a separate RPC thread (option B: own `mio::Poll` thread, requests posted with `run_in_session_thread`, replies back over mpsc + `mio::Waker`, joined in `tr_sessionClose`):
  - it adds a thread hop per request and a second ordering domain;
  - it needs a join in the close path;
  - RW-31f would have to fold it back in.
  B is the fallback if the OWNER does not want the `timer_ev.rs` hunk (Q1).

## 3. D-19041: replies flushed before the server is freed (exact order)

Today: the daemon (RW-31e) calls `tr_sessionClose`, which posts `closeImplPart1`. `closeImplPart1` does `rpc_server_ = None` (session.rs:6670), which calls `evhttp_free`. The 200 reply to `session-close` is still in the bufferevent output buffer and is lost (5/300). Fix A in crates/daemon (stop on the status tick) narrows the window; this is the real fix.

1. Handler time (session thread): the `session-close` handler (`SyncFn::Notify(sessionClose)`, rpcimpl.rs:2205) notifies the daemon, and the reply callback runs synchronously. `reply()` writes eagerly (1.2 item 18), so a normal-size reply is in the kernel before the readiness callback returns. `tr_sessionClose` runs on another thread and can only post `closeImplPart1` behind the running callback (`run_in_session_thread` from a non-session thread queues it).
2. `closeImplPart1` (session thread), `rpc_server_ = None` → `Drop for tr_rpc_server` (2735-2744), new order:
   a. Close the listener: drop its `FdWatch` and the socket. No new connections from here on.
   b. Bump the generation (`invalidate_replies`). Async requests still in flight (torrent-add by URL, port-test, blocklist-update) get no reply, as today and as evhttp.
   c. Drop read interest on every connection; connections with no pending output are closed now.
   d. Bounded flush, with no session lock, no `ev` borrow and no libevent call held: take the connections with pending output out of the RefCell, register them WRITABLE on a private, short-lived `mio::Poll` (safe API), and write until every buffer is empty or the budget runs out. The budget is `CLOSE_FLUSH_BUDGET` = 1 s total (Q2), and the loop never waits once it is empty. Then `shutdown(Write)` and close each one.
   e. The rest of `stop_server` as today, under the session `unique_lock`: retry timer cancelled, server state dropped (watches deregistered with `event_del_noblock`, timers stopped), unix path removed.
3. `closeImplPart1` goes on (`dht_ = None`, ...); `closeImplPart2` later sets the promise. The session thread is joined and the base freed in `tr_session_thread_impl::drop` (session_thread.rs:501-525), long after step 2. No RPC socket or watch exists by then.
4. No RPC thread exists, so there is nothing to join inside `tr_sessionClose`. Under option B, the join goes at step 2d: the thread does its own bounded flush and exits, and `Drop` joins it with the same budget.

The flush is on the close path only (`Drop`). `set_enabled(false)` and `restart_server` keep the evhttp behaviour of dropping pending output (Q2). Regression test (migrated first, D-697): the close-http loop from D-19041, 300 runs and 0 lost. It runs with fix A in place and, as an added test, with fix A bypassed through a test hook in the test harness (Q6).

## 4. D-19045: `tr_rpc_response_func: Send`

- rpc_server.rs side (S5, our file):
  - `handle_rpc_from_json` (1494-1529) captures a `ReplyToken { server: Arc<SessionWeak>, conn: ConnId, seq: u64, generation: u64 }` instead of `req: EvRequest` + `Weak`. It is `Send` without new unsafe, because `SessionWeak` is already `unsafe impl Send + Sync` (575-577).
  - On the session thread the closure upgrades, checks the generation, rebuilds `EvRequest { server: &rc, conn, seq }` and runs the unchanged reply lines (1509-1525).
  - A `Send` closure coerces into today's non-`Send` `Box<dyn FnMut>`, so S5 compiles before and after the rpcimpl hunk.
- The rpcimpl.rs hunk (track A's file; anchors by content, because track A moves lines):
  1. `pub type tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant)>;` gets `+ Send` (1c022e10 :34; port :34).
  2. `Pending::session: *mut tr_session` becomes `SessionPtr` (1c022e10 :~208, port :208; SessionPtr is session.rs:~1923). Uses change to `.get()`.
  3. In `fn owned_done`: `let mut state = crate::web::LeakUnrun::new(unsafe { shim::AssertSend::new(state) });` (1c022e10 :2223, port :2251) becomes `LeakUnrun::new(state)` with `T: Send + 'static`; its SAFETY line goes.
  4. The batch closure (port :2354) must capture only `Send` values.
  5. Precondition: `add_torrent_idle_data` (holds a `tr_ctor`, port :1615) must be `Send`. If `tr_ctor` is not, step 3 keeps a narrowed AssertSend for that one caller (Q8).
- Hand-over proposal: RW-31d lands S5 first. Then COORD 93 gives the hunk to track A as a named hunk "RW-31d/D-19045 rpcimpl", applied in track A's next cell on top of its own work. The alternative is that track A hands rpcimpl.rs over for one commit (RULEBOOK "Wide units": a small named hunk makes the lists disjoint).
- Cost outside rpcimpl.rs: callers that pass non-`Send` closures must change. At 1c022e10, rpc_test.rs alone uses `Rc<RefCell<..>>` captures (:44, :123, :1741, :1767, :2087); ten other test files call `tr_rpc_request_exec` (bug85, bug86, rs06, rs07b x2, rw18, rw22, uns18, phase6). Each changed test line is listed with its reason. This is why the add should be its own stage after the responder is green (Q8).

## 5. Ownership, lifetimes, threads (input to the cross-thread drop review)

| Object | Owner | Created on | Used on | Dropped on |
|---|---|---|---|---|
| `tr_rpc_server` (Box) | `tr_session::rpc_server_` | session construction | setters/getters: any thread (cfg Mutex, atomics) | session thread (`closeImplPart1`) |
| `Inner` (Rc) | `tr_rpc_server.inner` | same | Rc/Weak counts: session thread only (BUG-80b assert) | session thread |
| `Arc<SessionWeak>` | Inner + listener/conn watch closures + reply tokens + `run_in_session` closures | session thread (clones) or any (Arc clone) | upgrade: session thread only | any thread; see rule R1 |
| `HttpServer` (listener socket, conn table, timeout and pump timers) | `Inner.ev` (RefCell) | session thread (`start_server`) | session thread | session thread (stop paths) |
| `Conn` (socket, in/out buffers, in-flight request, output headers, deadlines) | `HttpServer.conns` | session thread (accept) | session thread | session thread (close, timeout, stop) |
| `FdWatch` (Arc<Bridge> + token) | listener / each Conn | session thread | callbacks on the session thread | session thread; R2 |
| watch closure `Box<dyn FnMut(i32, Ready) + Send>` (captures `Arc<SessionWeak>` + `ConnId`) | Bridge source map | session thread | session thread | session thread, in `remove_source` |
| reply closure (`tr_rpc_response_func`, captures `ReplyToken`) | rpcimpl (sync: the stack; async: `Pending` inside a web fetch closure, `LeakUnrun`) | session thread or the RPC caller's thread | runs on the session thread | session thread when run; leaked when dropped unrun (web), so never dropped elsewhere |
| timers (retry, timeout, pump) | `EvState` / `HttpServer` | session thread | bridge timer callbacks (session thread) | session thread |

Rules for the review:
- R1. The last `Arc<SessionWeak>` drops the `Weak<Inner>`, which is a non-atomic count change. Today the only off-thread holders are `run_in_session` closures, and they are run or dropped on the session thread or after the join (doc at 572). With a `Send` reply token this rests on `LeakUnrun` alone. S5 makes it hold by construction: `SessionWeak` gets a `Drop` that leaks its `Weak` (`mem::forget`) when it is not on the session thread. The thread id is recorded at the first session-thread upgrade, in an `AtomicU64`/`OnceLock` (no unsafe). This costs a few bytes in a path that does not happen today.
- R2. Every `FdWatch` of the server is dropped on the session thread. `wait_not_running` then never blocks, and the bridge cannot free a callback that is running (`dispatch_ready` holds an `Arc` clone).
- R3. No `ev` borrow is held across a call-out (`handle_request`, `tr_rpc_request_exec`, the timer maker, `run_in_session`, bridge calls that may run a callback). Connections are re-found by id after every call-out.
- R4. The bridge outlives no base: `Bridge::release_base` (826-837) runs before `event_base_free`, and by then the server's watches are gone (sec. 3 step 3).
- R5. Unit tests without a session (`bare_inner`, `session` null) start nothing, so no watch or socket is created (as today: `Drop` skips `stop_server`, 2739).

## 6. Unsafe count delta (scripts/count-unsafe.sh at 1c022e10: rpc_server.rs 50, rpcimpl.rs 22, timer_ev.rs 9, TOTAL 1771)

- Removed in rpc_server.rs (39 production + 3 test = 42):
  - `EvRequest`/`EvBuf`: 22;
  - trampoline deref 1786: 1;
  - `bindUnixSocket` (2015, 2020, 2035, 2046, 2059, 2071): 6;
  - `evhttp_bind_socket` 2177: 1;
  - `start_server` (2200, 2208, 2225, 2228, 2239, 2279, 2285): 7;
  - `stop_server` (2336, 2346): 2;
  - tests (2807, 2814, 2907): 3.
- Kept in rpc_server.rs (8): SessionWeak Send/Sync 575/577, debug thread check 613, `sessionId` 672, `run_in_session_thread` 680, `timerMaker` 2091, `event_base()` 2197, `unique_lock` 2308.
- New: 0 planned. socket2, std, mio and httparse are used through safe APIs; MSG_NOSIGNAL goes through socket2. One `if_indextoname` (libc) would be needed only if Q5 says to reproduce link-local scope names.
- rpcimpl.rs: −1 (AssertSend in `owned_done`) when Q8 resolves to `Send`; otherwise 0.
- Net: about −42 to −43; TOTAL 1771 → about 1728.

## 7. Staged code plan

Phase 1 (C90-T, in parallel): black-box tests `crates/libtransmission/src/tests/rw31d_*.rs`, green on the evhttp build. They must use only public/session API and real sockets (TCP and unix), never `EvRequest`, `EvBuf` or libevent symbols. Otherwise they cannot run unmodified on the new code (request to C90-T). Every stage below runs them unmodified, plus the stage's own tests.

- S0, prerequisites (no behaviour change):
  - vendor `httparse` (not in vendor/: vendor has mio, socket2, libc and flate2; httparse 1.x has no dependencies), with `cargo vendor` checksum and licence row;
  - bridge interest hunk in timer_ev.rs (sec. 2).
  - Tests: timer_test additions; full timer_test and the bridge regress tests unchanged.
- S1, `rpc_http.rs` pure codec (own design; three 1:1 ports from http.c with C lines as plain comments):
  - request head and body framing (Content-Length, chunked, trailers, Expect);
  - response serializer (1.2 items 1-3, 7, 14), date formatter, Host/URI ports.
  - Tests: table unit tests, plus the migrated libevent regress_http cases for the paths we use (from phase 1). Byte-exact golden responses are compared with captures from the evhttp build.
- S2, the server core beside the old one (not yet wired): `Listener` (tcp/unix), `Conn` state machine (ReadingHead → ReadingBody → InFlight → Writing → ReadingHead or Closed), timeout timer, pump timer, eager write.
  - Tests: loopback unit tests with a stub handler for pipelining, keep-alive and close per version, 100-continue, 501/400/417 pages, 50 s timeouts (the clock is injected; a test constant shortens them), slow-reader writes.
- S3, the switch: `EvRequest<'a>`, `handle_request` without the trampoline, start/stop/bind replaced, evhttp imports gone. The four white-box tests are adapted with changed lines listed.
  - Tests: rw31d_* unmodified, rpc_test, bug80/bug80b/bug21 tests, uns23_gzip_parity, session_test.
  - Gates: G0, GRPC (incl. the HTTP-level corpus), GW.
- S4, D-19041: close-path bounded flush (sec. 3).
  - Tests: the migrated close-http loop, 300 runs and 0 lost; a slow-reader close test (budget respected, the close does not hang).
  - Gates: GDC smoke (`Closing transmission session... done.`), GA shutdown test.
- S5, D-19045 on our side: `Send` reply token and `SessionWeak` drop rule (R1).
  - Tests: a token dropped on a foreign thread leaks and does not race (run under the asan/tsan gate in the container); then hand the rpcimpl hunk to track A (sec. 4).
- S6, records and gates:
  - records: DEVIATIONS rows (eager write, close flush, Date/peer specifics if any), unit record with every changed test line, unsafe count log;
  - gates: full gate set before integration per "Correctness first"; 90 hang loops with stacks in the Linux container (D-19029 (4)); any rw13a no-result hang stops the unit (D-19029 (5)).

## 8. Risks and open questions for the OWNER

1. The bridge interest hunk is in timer_ev.rs, which RW-31c (peer_io writes) also needs. Should whichever lands first own it, or should it be a separate micro-unit before both? If the OWNER refuses a `timer_ev.rs` change in RW-31d, the fallback is option B (an RPC thread with its own mio::Poll, joined in `tr_sessionClose`).
2. Close flush: is a 1 s total budget acceptable, and is the flush on the close path only (not on `set_enabled(false)`/restart, where evhttp drops output)?
3. Limits: should we keep evhttp's "no header or body limit", or add limits as a recorded deviation, for example 8 MiB per head and 64 MiB per body? Transmission's largest legit body is a base64 torrent-add.
4. Timeout and malformed-request edge cases (read timeout mid-request, header parse errors, HTTP versions other than 1.0/1.1, obs-fold headers, which httparse rejects): reproduce exactly what the phase-1 tests pin on the evhttp build. Where they pin nothing, should we take httparse's stricter result (400/close) as a recorded deviation?
5. Peer strings: is a link-local IPv6 scope printed as a number (Rust) instead of an interface name (getnameinfo) acceptable? For a unix-socket peer, is `localhost`/0 right on Linux? It must be pinned on the evhttp build, and macOS getnameinfo may behave differently.
6. Fix A (daemon stop on the status tick, D-19041) stays as reference timing after RW-31d, or may it be reverted to the immediate stop once replies are flushed?
7. White-box unit tests inside rpc_server.rs that test the evhttp seam itself (2797-2825, 2893-2908) cannot run unmodified. Is adapting them, with every changed line listed, accepted under D-697 (they are not the migrated black-box tests)?
8. D-19045 changes more than one hunk: it changes closures in rpc_test.rs and ten other test files, and needs `add_torrent_idle_data`/`tr_ctor` to be `Send`. Should it run as a separate stage or unit after the responder is green, and should the AssertSend stay narrowed to the torrent-add-by-URL caller if `tr_ctor` cannot be `Send`?
9. Three small 1:1 ports from libevent http.c (URI check, get_host, rfc1123 date) inside an own-design unit, with C lines as plain comments as in timer_ev.rs: is this hybrid accepted under D-695/D-697?
10. Eager write (1.2 item 18) delivers replies one loop turn earlier than evhttp. Is it accepted as a recorded deviation? It is the main D-19041 mechanism.
