# RW-31d test inventory (phase 1 of the test-first migration, D-697)

Worker 93-2, COORD 93, branch `C90-T` from `1c022e10`. Unit entry: `git show C87g:docs/audit/PLAN-units-rewrites.md`, section `### RW-31d`. Adds: D-19041 (replies flushed before the server is freed at session close), D-19045 (`tr_rpc_response_func: Send`).

Phase 1: every test listed under "write" below is written in Rust and passes on the evhttp build (this branch). Phase 2: the new HTTP/1.1 responder passes all of them unmodified. Tests may be added, never removed; any changed line of a test is listed with its reason in the unit record.

Rule for every new test: black-box. It reaches the server only through a real TCP or unix socket (raw request bytes out, raw response bytes in) and the public session API (`tr_sessionInit`, `tr_sessionSet*`, `tr_sessionSetRPCCallback`, `tr_sessionClose`). No evhttp, evbuffer, `EvRequest`, `EvBuf`, `Inner` or other rpc_server.rs internal name. Shared helpers: `crates/libtransmission/src/tests/rw31d_common.rs` (`free_port`, `connect`, `roundtrip`, `http11`, `parse_response(s)`, `one_response`, `RpcSession::start(configure)`, `session_id`, `close`). A web client directory is given with `super::utils_test::EnvGuard::set("CLUTCH_HOME", dir)` held only around `RpcSession::start` (the web dir is read once in `tr_rpc_server::new`).

Expected values: where this list gives none, the migrator derives it from the code path (rpc_server.rs line, `upstream/third-party/libevent/http.c`) and confirms it on the evhttp build; the value seen on the evhttp build is the one the test asserts. For the GRPC corpus cases the reference oracle is the reference daemon's response stored in the main checkout, `target/rpc-diff/results-release/{http,auth,ipwl,hostwl}.json`, field `steps[].ref` (C++ 4.1.4, run of 16 Nov, 0 differences to the Rust daemon in these four groups). Never assert the `Date` value (only its presence and form) and never a session id value.

## Groups (one sonnet migrator each, one new file each)

| Group | File | Ids | Tests |
|---|---|---|---|
| G1 | `crates/libtransmission/src/tests/rw31d_evhttp_parse.rs` | P01-P19 | 19 |
| G2 | `crates/libtransmission/src/tests/rw31d_evhttp_conn.rs` | C01-C15 | 15 |
| G3 | `crates/libtransmission/src/tests/rw31d_rpc_http.rs` | H01-H50 | 50 |
| G4 | `crates/libtransmission/src/tests/rw31d_access.rs` | A01-A51 | 51 |
| G5 | `crates/libtransmission/src/tests/rw31d_web_listener.rs` | W01-W22 | 22 |
| (shared) | `crates/libtransmission/src/tests/rw31d_common.rs` | helpers only | 0 |

Total new tests: 157. Each test carries its id and source in a comment. A migrator touches only its own file; a helper it needs and `rw31d_common.rs` lacks is written locally in its file (the COORD may move it later). Run only your own file: `cargo test -p libtransmission --lib tests::rw31d_<group>`.

## (a) libevent's own HTTP tests for the evhttp paths rpc_server.rs uses

### evhttp / libevent calls in `crates/libtransmission/src/rpc_server.rs` (at 1c022e10)

| Call | Line(s) | Use |
|---|---|---|
| `evhttp_request_get_connection` | 1047, 1053 | request has a connection; peer lookup |
| `evhttp_connection_get_peer` | 1060 | remote host for whitelist and log |
| `evhttp_request_get_output_headers` + `evhttp_add_header` | 1069, 1078 | every reply header |
| `evhttp_request_get_input_headers` + `evhttp_find_header` | 1083, 1088 | Authorization, X-Transmission-Session-Id, Accept-Encoding |
| `evhttp_request_get_command` | 1098 (used 1363, 1536, 1845) | GET / POST / OPTIONS dispatch |
| `evhttp_request_get_uri` | 1103 | raw request target (not decoded) |
| `evhttp_request_get_host` | 1113 | host whitelist (URI host first, then Host header) |
| `evhttp_request_get_input_buffer`, `evbuffer_get_length`, `evbuffer_pullup` | 1124-1134 | POST body |
| `evhttp_send_reply` | 1144 | every reply (code, reason, body or none) |
| `evbuffer_new`, `evbuffer_add`, `evbuffer_free` | 1154-1166 | reply bodies |
| `evconnlistener_new_bind` + `evhttp_bind_listener` | 2046, 2071 | unix-socket listener |
| `evhttp_bind_socket` | 2177 | TCP listener |
| `evhttp_new` | 2200 | server |
| `evhttp_set_allowed_methods(GET\|POST\|OPTIONS)` | 2208 | everything else gets 501 from evhttp |
| `evhttp_set_gencb(handle_request)` | 2279 | one generic callback, no `evhttp_set_cb` |
| `evhttp_free` | 2239, 2333 (via `evhttp_unique_ptr` drop) | bind failure; stop_server |

Not used (so evhttp keeps its defaults): `evhttp_set_timeout` (read/write timeout 50 s, `HTTP_READ_TIMEOUT`), `evhttp_set_max_headers_size` / `evhttp_set_max_body_size` (unlimited), `evhttp_set_default_content_type` (default `text/html; charset=ISO-8859-1`, http.c:3680), `evhttp_set_flags` (no lingering close), `evhttp_set_cb`, virtual hosts, chunked replies (`evhttp_send_reply_start/chunk/end`), `evhttp_set_bevcb` (no TLS), the client API, `evhttp_parse_query` and `evhttp_uri_*`.

### regress_http.c test cases (`upstream/third-party/libevent/test/regress_http.c`, table at line 4669)

| Test (function, line) | Decision | Target |
|---|---|---|
| primitives (3880) | not applicable: evhttp_new/bind/free API without a request; the black-box equivalent is start/stop/restart | W, and existing Rw23 tests |
| base (3016) | migrate | P05 |
| bad_headers (2402) | migrate as black-box: rpc_server's `add_time_header` value ends in `\n` (`"%a %b %d %T %Y%n"`, rpc_server.rs:1353), which evhttp_add_header rejects; served files carry evhttp's own RFC 1123 Date and no Expires | W08 |
| parse_query, parse_query_str (2430, 2501) | not applicable: evhttp_parse_query not used | - |
| parse_uri, parse_uri_nc, uriencode (2523, 2906) | not applicable: evhttp_uri_* not used; raw-target handling is covered by the encoded-traversal case | W04 |
| basic (507) | migrate: request split across two writes; absolute-form target. The second-listener part is not applicable (one listener) | P01, P03 |
| basic_trailing_space (593) | migrate | P02 |
| simple (3671) | migrate (server side: 200 with body, Content-Type, Content-Length) | P05 |
| simple_nonconformant (3707) | migrate: target containing a space | P04 |
| cancel and its 13 variants (1451) | not applicable: client request cancel, DNS | - |
| virtual_host (1662) | not applicable: no vhosts; the host lookup it relies on (URI host before Host header) is tested | A50 |
| post (1966) | migrate: POST body; `Expect: 100-continue` | C11 |
| put (2105), delete (807) | migrate: both are 501 here | C01 |
| allowed_methods (951) | migrate: known but disallowed and unknown methods give 501 | C01, C02, C03 |
| failure (2229) | migrate: illegal request line gives 400 | P08 |
| connection (1171), persist_connection (1176) | migrate: two requests on one connection; `Connection: close` | C05, C06 |
| autofree_connection (1281), connection_async (1187) | not applicable: client side, DNS | - |
| close_detection, close_detection_delay (2370, 2375) | migrate with evhttp's default 50 s idle timeout (rpc_server sets none) | C15 (slow, ruling R1) |
| bad_request (684) | migrate: empty request then EOF; HTTP/1.0 with `Connection: Keep-Alive` | P06, P07 |
| incomplete (3164) | migrate: partial head then half-close | P09 |
| incomplete_timeout (3166) | migrate with the default 50 s read timeout | P10 (slow, ruling R1) |
| terminate_chunked, terminate_chunked_oneshot (4365, 4370) | chunked replies not used; migrated as "client resets during a large reply" | C13 |
| on_complete (891) | not applicable: evhttp_send_reply_with_cb not used | - |
| highport (2381) | not applicable: bind API; port changes are covered by Rw23PortChangeRestartsTheListener | - |
| dispatcher (1917) | not applicable: evhttp_set_cb not used | - |
| multi_line_header (3910) | migrate: folded header lines | P11 |
| negative_content_length (3975) | the original injects a bad length into a reply; migrated as the server-side twin: a request with a negative or non-numeric Content-Length gives 400 | P12, P13 |
| chunk_out, stream_out (3394, 3440) | chunked replies not used; migrated as "every 1.1 reply has Content-Length, never chunked" | C09 |
| stream_in, stream_in_cancel (3518, 3545) | client side; migrated as the server-side twin: a chunked request body is read | P14 |
| connection_fail, connection_retry, connection_retry_conn_address (3596, 3876) | not applicable: client side | - |
| data_length_constraints (4152) | migrate at the defaults (no limit set): 3 MiB header, 3 MiB target, 3 MiB body are not refused; `Expect: 100-continue`; `Expect: 101-continue` gives 417 | P15, P16, P17, C11, C12 |
| read_on_write_error (4154) | not applicable: client flag | - |
| non_lingering_close, lingering_close (4210, 4212) | not applicable: need a body limit, none is set (P17 locks "no limit") | - |
| ipv6_for_domain (4407), get_addr (4436), set_family, set_family_ipv4, set_family_ipv6 (4475-4485) | not applicable: client side; an IPv6 listener is tested | W18 |
| write_during_read (4539) | migrate | C14 |
| request_own (4544) | not applicable: client side | - |
| request_extra_body (4606) | migrate: HEAD with a body (HEAD is 501 here) | C04 |
| all HTTPS(*) cases | not applicable: no TLS | - |

## (b) Existing tests through rpc_server.rs

Run unmodified, black-box already (phase 2 must keep them green; nothing to write):

- `crates/libtransmission/src/tests/rpc_test.rs`: `Rw23HttpHandshakeAndReply`, `Rw23DisableStopsTheListenerAndEnableRestarts`, `Rw23PortChangeRestartsTheListener`, `Rw23SessionCloseWithRequestInFlight` (lines 1965-2067). The other rpc_test.rs tests call `tr_rpc_request_exec` directly and do not reach the HTTP layer.
- `crates/daemon/tests/rw31e_daemon.rs` (6 tests, daemon binary over HTTP), among them `rw31e_session_close_always_answers_200` (the daemon-level side of D-19041).
- Settings and API-level tests that reach rpc_server.rs but not evhttp: `session_test.rs` (RPC setters), `serializer_tests.rs` (`tr_rpc_server__Settings` round trip), `uns23_gzip_parity.rs` (`rpc_gzip`), in-file `rs06_tests` (3: `HttpStatus`, `simple_response_body`, `tr_rpc_address`) and `bug21_tests` `socket_mode_text_matches_alt_form_octal`, `simple_response_body_escapes_the_text`, `set_password_does_not_log_the_salted_hash`. They stay valid as long as phase 2 keeps those names.
- Seams used by `bug80_regress.rs` (2 tests) and `bug80b_regress.rs` (3 tests): `rpc_server_`, `hold_cfg_for_test`, `weak_count_for_test`, `clone_weak_for_test`, `upgrade_weak_for_test`. Phase 2 keeps these seams (ruling R3).

White-box, evhttp-internal (cannot pass unmodified once evhttp is gone; ruling R2). Each has a black-box twin in this inventory:

| In-file test (rpc_server.rs) | Line | Uses | Black-box twin |
|---|---|---|---|
| `bug21_tests::bind_unix_socket_rejects_an_over_long_path` | 2797 | `event_base_new`, `evhttp_new`, `bindUnixSocket` | W17 |
| `rw23_tests::ev_request_rejects_a_null_request` | 2893 | `EvRequest` | none possible (no null request on a socket) |
| `rw23_tests::the_trampoline_ignores_a_null_request` | 2898 | `handle_request` | none possible |
| `rw23_tests::ev_buf_owns_and_frees_its_buffer` | 2903 | `EvBuf`, `evbuffer_get_length` | none (ownership of a libevent buffer) |
| `rw23_tests::construction_starts_nothing` | 2836 | `inner.ev.httpd`, `gencb_arg` | covered in part: an enabled-false session has no listener (existing Rw23 disable test) |
| other `rw23_tests` (reply token, retry timer, handle drop; 5) | 2847-2884 | `Inner`, `ReplyToken` | none needed if phase 2 keeps `Inner`/`ReplyToken`; else ruling R2 |

GRPC HTTP-level corpus (`tools/rpcdiff/requests`, run by `scripts/rpc-diff.sh` in Docker against the reference daemon): the gate itself runs unmodified in phase 2. Every case below gets its own Rust test so the behaviour is also locked in `cargo test`:

- `http.jsonl` 47 cases: 41 in G3 (H01-H41), 6 web-file cases in G5 (W01-W06).
- `auth.jsonl` 21, `ipwl.jsonl` 3, `hostwl.jsonl` 19: G4 (A01-A43).
- `close-http.jsonl` (session_close timing): covered by W22 (D-19041) and the daemon test above.
- Other corpus groups (main, protocol, malformed, add, assert-*, d163-*, close-*, hang-*, deep, remote, tracker-timing) go through `/transmission/rpc` with a valid session id and test rpcimpl, not the HTTP layer: not migrated; they keep running as the GRPC gate.

GW (`scripts/smoke-webui.sh`): the HTTP checks (web index and every asset 200 with matching bytes and content type, `/transmission/web` 301, 409 handshake, session-get success) become W07, W10 with a fixture web directory. The transmission-remote steps test the remote client and rpcimpl, not the HTTP layer: they stay in GW and GDC smoke only.

## (c) Behaviours named in the unit entry, and where they are tested

| Behaviour | Source | Ids |
|---|---|---|
| default `Content-Type: text/html; charset=ISO-8859-1` on replies whose handler set none | http.c:567-573, 3680 | C10, and the corpus asserts in H, A |
| evhttp error page (`text/html`, `Connection: close`, headers cleared, ERR_FORMAT body) | http.c:2804-2824, 3074-3084 | C03, C04 |
| 405 (`GET /rpc`; non-GET on a web file with `Allow: GET`) | rpc_server.rs:1365, 1549 | H05, H40, H41, W10 |
| 501 (methods outside GET/POST/OPTIONS, unknown methods) | rpc_server.rs:2208, http.c:3482-3486 | C01, C02, H06, H08, H09 |
| body limit: none (evhttp default), 400 on a bad length | http.c:2165-2185, 2394-2395 | P12, P13, P15-P17 |
| keep-alive / close, HTTP/1.0 | http.c:468-497, 529-582 | C05-C09 |
| unix-socket listener (bind, mode, unlink, whitelists off, stale file, long path) | rpc_server.rs:2003-2075, 2339-2348, load | W12-W17 |
| Basic auth 401 + `WWW-Authenticate`, anti-brute-force 403, counter reset | rpc_server.rs:1811-1881 | A01-A21, A44-A46 |
| IP whitelist 403 (IPv4-mapped) | rpc_server.rs:1578-1616, 1830 | A22-A24, A47, A48 |
| host whitelist 421 (localhost, IP, password bypass, web bypass, URI host) | rpc_server.rs:1633-1702, 1908-1927 | A25-A43, A49-A51 |
| CSRF 409 (body, `X-Transmission-Session-Id`, `X-Transmission-Rpc-Version`) | rpc_server.rs:1933-1956 | H01, H02, H04, H37, H46 |
| OPTIONS 200 before auth | rpc_server.rs:1847 | H07, A44 |
| gzip (substring "gzip", only when shorter, `Content-Encoding`) | rpc_server.rs:1286-1345 | H24-H27, H47, H48, W09 |
| redirect 301 to `{url}web/` (empty location, `web`, a target outside the url) | rpc_server.rs:1887-1900 | H13-H18, H20, H21, H49 |
| 404 with escaped URI text | rpc_server.rs:1976, deviation rpc_server.261 | H12, H19, H22, H23, H45 |
| standard headers (Server, X-Frame-Options, CSP) on every gencb reply | rpc_server.rs:1807-1809 | H42 |
| 204 for a reply without content (JSON-RPC notification) | rpc_server.rs:1509-1511 | H43 |
| `tr_rpc_response_func: Send` (D-19045) | rpcimpl.rs:34 | no test (type-level; noted for phase 2) |

## (d) Flush before free (D-19041)

W22 `rw31d_session_close_reply_is_flushed_before_the_server_is_freed`: a session with RPC on; an RPC callback (`tr_sessionSetRPCCallback`, kind `TR_RPC_SESSION_CLOSE`) signals the test thread over a channel; the test thread calls `tr_sessionClose` at once (the immediate-wake order of the RW-31e daemon before its fix). The client, which sent `{"method":"session-close"}` with a valid session id, must get a complete `HTTP/1.1 200` with `"result":"success"` in every round (rounds: 50, or `RW31D_CLOSE_ROUNDS`). On the evhttp build this may lose the reply (UB-daemon-001: `evhttp_send_reply` only buffers; `closeImplPart1` frees the server before the session loop writes). The migrator runs it on the evhttp build and reports the lost count; if it is not 0 the COORD decides the marking (ruling R4), e.g. `#[ignore = "UB-daemon-001: fails on the evhttp build; RW-31d phase 2 must pass it"]`, and records it.

## Test list

### G1 `rw31d_evhttp_parse.rs` (19)

| Id | Test | Source | Checks |
|---|---|---|---|
| P01 | split request | regress basic | head sent in two writes (`GET ... HTTP/1.1\r\nHost: some` then the rest): one reply |
| P02 | trailing space after version | basic_trailing_space | `GET /transmission/rpc HTTP/1.1 ` is accepted (409) |
| P03 | absolute-form target | basic | `GET http://localhost/transmission/rpc HTTP/1.1`: status as on the evhttp build (the raw target does not start with the url) |
| P04 | target with a space | simple_nonconformant | `GET /transmission/rpc x HTTP/1.1`: status as on the evhttp build |
| P05 | base request | base, simple | `GET` + `Connection: close`: one reply with Content-Type and Content-Length matching the body, then close |
| P06 | empty request | bad_request | connect, write nothing, half-close: 0 bytes back, connection closed, server still serves |
| P07 | HTTP/1.0 keep-alive | bad_request | `HTTP/1.0` + `Connection: Keep-Alive`: reply `HTTP/1.0`, `Connection: keep-alive`, the connection serves a second request |
| P08 | illegal request line | failure | `illegal request\r\n`: 400 |
| P09 | incomplete head then EOF | incomplete | head without the blank line, half-close: no reply, closed |
| P10 | incomplete head, no EOF | incomplete_timeout | closed by the server after the read timeout (default 50 s); ruling R1 |
| P11 | folded headers | multi_line_header | a folded header before `X-Transmission-Session-Id` and a folded session-id value: status as on the evhttp build |
| P12 | negative Content-Length | negative_content_length | `Content-Length: -100` on POST: 400 |
| P13 | non-numeric Content-Length | negative_content_length | `Content-Length: abc`: 400 |
| P14 | chunked request body | stream_in (server twin) | `Transfer-Encoding: chunked` POST of a session-get: 200 JSON success |
| P15 | 3 MiB header | data_length_constraints | not refused (no 400/413); reply as without it |
| P16 | 3 MiB target | data_length_constraints | 404 (unknown URI), not 400/413/414 |
| P17 | 3 MiB POST body | data_length_constraints, lingering_close | not 413; 200 with a JSON parse error reply |
| P18 | header line without colon | (bad header) | 400 |
| P19 | byte-by-byte writer | basic | the request written one byte per write: one normal reply |

### G2 `rw31d_evhttp_conn.rs` (15)

| Id | Test | Source | Checks |
|---|---|---|---|
| C01 | disallowed known methods | allowed_methods, put, delete | PUT, DELETE, PATCH, TRACE, CONNECT, HEAD: 501 each |
| C02 | unknown method | allowed_methods | `FLOOP`: 501 |
| C03 | the 501 page | http.c send_error | `Content-Type: text/html`, `Connection: close`, body `<HTML><HEAD>\n<TITLE>501 Not Implemented</TITLE>\n</HEAD><BODY>\n<H1>Not Implemented</H1>\n</BODY></HTML>\n`, no `Server` header, then close |
| C04 | HEAD with a body | request_extra_body, http.0006 | 501, no body bytes, connection closed |
| C05 | persistent connection | persist_connection | two requests on one 1.1 connection without `Connection: close`: two replies, same socket |
| C06 | Connection: close | connection | reply carries `Connection: close`, server closes |
| C07 | pipelining | (http.c read loop) | two requests in one write: two replies in order |
| C08 | HTTP/1.0 without keep-alive | (http.c 529-582) | reply line `HTTP/1.0`, connection closed after; Date and Content-Length presence as on the evhttp build |
| C09 | framing of 1.1 replies | chunk_out, stream_out, http_request_empty_done | every 1.1 reply has one `Date` (RFC 1123 GMT) and a `Content-Length` equal to the body; never `Transfer-Encoding` |
| C10 | default Content-Type | http.c:567 | 409, 301, 404, 405, 401, 403, 421 and OPTIONS 200 carry `text/html; charset=ISO-8859-1`; JSON replies `application/json; charset=UTF-8` |
| C11 | Expect: 100-continue | post, data_length_constraints | head sent first: `HTTP/1.1 100 Continue` arrives before the body is sent; then 200 |
| C12 | Expect: 101-continue | data_length_constraints | 417 |
| C13 | client reset during a large reply | terminate_chunked (twin) | request a large reply (torrent-get on a session with torrents, or a 3 MiB 404 echo), close after a few bytes; a new connection is served |
| C14 | write during a large reply | write_during_read | send a request with a large reply, write garbage while not reading; server survives, next connection served |
| C15 | idle keep-alive closed | close_detection | an idle 1.1 connection is closed by the server after the default timeout (50 s); ruling R1 |

### G3 `rw31d_rpc_http.rs` (50)

H01-H41 are the `http.jsonl` cases in corpus order without 0019-0023 and 0047 (those are W01-W06). Expected: status, Content-Type, Content-Encoding, Location, body of `steps[].ref` in `target/rpc-diff/results-release/http.json`. `sid` "auto" means a valid id from `session_id()`, "bad" means `not-the-session-id`, "none" means no header. Default session settings (IP whitelist on, loopback allowed).

| Id | Corpus case | Ref status |
|---|---|---|
| H01 | http.0001 post-no-session-id | 409 |
| H02 | http.0002 post-bad-session-id | 409 |
| H03 | http.0003 post-good-session-id | 200 JSON |
| H04 | http.0004 get-rpc-no-sid | 409 |
| H05 | http.0005 get-rpc-with-sid | 405 `<h1>405: Method Not Allowed</h1>` |
| H06 | http.0006 head-rpc | 501, `text/html`, no body |
| H07 | http.0007 options-rpc | 200 `<h1>200: OK</h1>` |
| H08 | http.0008 put-rpc | 501 |
| H09 | http.0009 delete-rpc | 501 |
| H10 | http.0010 post-rpc-trailing-slash | 200 JSON |
| H11 | http.0011 post-rpc-query | 200 JSON |
| H12 | http.0012 post-rpc-uppercase | 404 |
| H13 | http.0013 post-transmission-root | 301 `/transmission/web/` |
| H14 | http.0014 post-rpc-wrong-prefix | 301 |
| H15 | http.0015 get-root | 301 |
| H16 | http.0016 get-transmission | 301 |
| H17 | http.0017 get-transmission-slash | 301 |
| H18 | http.0018 get-web | 301 |
| H19 | http.0024 get-transmission-foo | 404 `<h1>404: Not Found</h1>/transmission/foo` |
| H20 | http.0025 get-nonexistent | 301 |
| H21 | http.0026 get-favicon | 301 |
| H22 | http.0027 get-upload | 404 |
| H23 | http.0028 post-upload | 404 |
| H24 | http.0029 post-gzip-accepted | 200, `Content-Encoding: gzip`, gunzipped body is the JSON |
| H25 | http.0030 post-deflate-accepted | 200, no Content-Encoding |
| H26 | http.0031 post-identity | 200, no Content-Encoding |
| H27 | http.0032 post-gzip-torrent-get | 200, gzip |
| H28 | http.0033 post-content-type-text | 200 |
| H29 | http.0034 post-content-type-form | 200 |
| H30 | http.0035 post-empty-body | 200 parse-error JSON (`-32700`, "No content") |
| H31 | http.0036 post-origin-header | 200 |
| H32 | http.0037 post-x-requested-with | 200 |
| H33 | http.0038 post-host-ip | 200 |
| H34 | http.0039 post-host-evil | 200 (host whitelist off by default) |
| H35 | http.0040 post-host-localhost | 200 |
| H36 | http.0041 post-host-ipv6 | 200 |
| H37 | http.0042 post-session-id-lowercase-header (wrong id) | 409 |
| H38 | http.0043 post-expect-100 | 200 |
| H39 | http.0044 post-http-trace-method-like | 200 |
| H40 | http.0045 get-rpc-query | 405 |
| H41 | http.0046 get-rpc-slash | 405 |

Added (not in the corpus):

| Id | Checks | Source |
|---|---|---|
| H42 | every reply from the generic callback carries `Server: Transmission`, `X-Frame-Options: SAMEORIGIN`, `Content-Security-Policy: frame-ancestors 'self'` (200, 301, 404, 405, 409) | rpc_server.rs:1807-1809 |
| H43 | JSON-RPC notification (no `id`) gets 204 with no body | rpc_server.rs:1509 |
| H44 | `/transmission/rpcfoo` is handled as rpc (prefix match) | rpc_server.rs:1962 |
| H45 | 404 body escapes `<`, `>`, `&`, `"`, `'` of the URI | rpc_server.rs:1976, deviation rpc_server.261 |
| H46 | 409 body text exact (session id masked) and `X-Transmission-Rpc-Version` value | rpc_server.rs:1950-1956 |
| H47 | `Accept-Encoding: x-gzip` (substring) compresses | rpc_server.rs:1300 |
| H48 | a reply that does not shrink is sent uncompressed even with gzip accepted | rpc_server.rs:1322 |
| H49 | `rpc-url` `/custom` (no slash): redirect to `/custom/web/`, rpc at `/custom/rpc`, `/transmission/rpc` is 301 | rpc_server.rs:2603 load, 1887-1900 |
| H50 | batch request (JSON array) over HTTP: one 200 with an array reply | rpcimpl via handle_rpc |

### G4 `rw31d_access.rs` (51)

A01-A43 are the corpus cases. Settings from `tools/rpcdiff/requests/manifest.json`: auth group `rpc-authentication-required` true, user `alice`, password `secret`, `anti-brute-force-enabled` true, threshold 3; ipwl group `rpc-whitelist-enabled` true, `rpc-whitelist` `127.0.0.1` (the corpus client was not 127.0.0.1: in the Rust test use a whitelist that excludes loopback, e.g. `10.0.0.1`); hostwl group `rpc-host-whitelist-enabled` true, `rpc-host-whitelist` `rd-allowed.example,*.rd-allowed.example`. The corpus statuses of auth.0002 onward are 403 because the harness's own unauthenticated probes used up the brute-force threshold first: the Rust test gives each auth case a fresh session (A01-A14) and replays the brute-force sequence (A15-A21) from a known count; the 401/403 page bytes and headers are the ref ones.

| Id | Corpus case | Checks |
|---|---|---|
| A01-A14 | auth.0001-auth.0014 | fresh session each: no auth 401 + `WWW-Authenticate: Basic realm="Transmission"`; good auth without sid 409, with sid 200; wrong password/user, empty, no colon, password with colon (`sec:ret` is not `secret`), bad base64, Bearer, lowercase `basic`: 401; web without auth 401, web with auth 200 or 404 per web dir |
| A15-A21 | auth.0015-auth.0021 | brute-force run: failures 1..3 give 401, then 403 even for good credentials (ref 403 page) |
| A22-A24 | ipwl.0001-ipwl.0003 | 403 for rpc with and without sid and for web |
| A25-A43 | hostwl.0001-hostwl.0019 | statuses of the ref: localhost, `localhost.`, `localhost:9091`, IPv4, IPv6 with and without port, allowed names and wildcard: 200; `RD-ALLOWED.example` (wildmat is case-sensitive), evil, evil:9091, empty Host, `rd-allowed.example.`, no Host: 421 with the DNS-rebinding body; web with evil Host: 200 or 404 per web dir (the web path is checked before the host); hostwl.0019 per ref |

Added:

| Id | Checks | Source |
|---|---|---|
| A44 | OPTIONS without credentials on an auth session: 200 (checked before auth) | rpc_server.rs:1847 |
| A45 | a success before the threshold resets the failure count | rpc_server.rs:1881 |
| A46 | anti-brute-force disabled: never 403, always 401 | rpc_server.rs:1817, 1867 |
| A47 | whitelist wildcard `127.0.0.*` allows loopback; `10.*` refuses it | rpc_server.rs:1612 |
| A48 | IPv4-mapped peer (bind `::`, connect from `::ffff:127.0.0.1`) matches the IPv4 entry; skipped without IPv6 | rpc_server.rs:1599-1603 |
| A49 | host whitelist on and password on: any Host accepted | rpc_server.rs:1639 |
| A50 | absolute-form target `http://evil.example/transmission/rpc` with `Host: localhost`: the URI host is the one checked (evhttp_request_get_host); status as on the evhttp build | virtual_host (host lookup), rpc_server.rs:1653 |
| A51 | IP-whitelist refusal comes before the auth check (403, no `WWW-Authenticate`) | rpc_server.rs:1830-1857 |

### G5 `rw31d_web_listener.rs` (22)

Web tests use a fixture web directory in the sandbox (`index.html` and one file per suffix), set with `EnvGuard::set("CLUTCH_HOME", dir)` around `RpcSession::start`.

| Id | Checks | Source |
|---|---|---|
| W01 | http.0019 `GET /transmission/web/`: 200, `Content-Type: text/html`, body is index.html | corpus, GW |
| W02 | http.0020 `GET /transmission/web/index.html`: same | corpus |
| W03 | http.0021 `/transmission/web/../rpc`: 404 `<h1>404: Not Found</h1>` (traversal) | corpus, rpc_server.rs:1457 |
| W04 | http.0022 `%2e%2e` traversal is not decoded: 404 for a missing file | corpus, parse_uri (not used) |
| W05 | http.0023 nonexistent file: 404, body starts `<h1>404: Not Found</h1>` and names the file | corpus, rpc_server.rs:1381 |
| W06 | http.0047 `/transmission/web/?x=1`: index.html | corpus, rpc_server.rs:1442 |
| W07 | mime type per suffix (.css .gif .html .ico .js .png .svg, other: application/octet-stream); bytes match | GW asset loop, rpc_server.rs:1245 |
| W08 | a served file has one `Date` (RFC 1123) and no `Expires` (the `%n` value is rejected) | regress bad_headers, rpc_server.rs:1353 |
| W09 | a compressible file with `Accept-Encoding: gzip`: gzip, gunzips to the file | rpc_server.rs:1397 |
| W10 | POST to a web file: 405 with `Allow: GET` | rpc_server.rs:1363-1369 |
| W11 | no web dir (CLUTCH_HOME/TRANSMISSION_WEB_HOME unset, XDG dirs pointed into the sandbox): 404 with "Couldn't find Transmission's web interface files!"; skipped when a system web dir exists (/usr/share, /usr/local/share) | rpc_server.rs:1411-1423 |
| W12 | unix socket `unix:<sandbox>/rpc.sock`: 409 then 200 over `UnixStream` | rpc_server.rs:2003, unit entry |
| W13 | socket file mode equals `rpc-socket-mode` (e.g. 0o750) | rpc_server.rs:2059 |
| W14 | unix socket: IP whitelist and host whitelist are off even when set (served with an evil Host) | load (is_unix) |
| W15 | socket file removed when the session closes and when RPC is disabled | rpc_server.rs:2339-2348 |
| W16 | a stale file at the socket path is replaced (bind succeeds) | rpc_server.rs:2035 |
| W17 | over-long unix path: no listener, no file at the truncated path (twin of `bind_unix_socket_rejects_an_over_long_path`) | rpc_server.rs:2023 |
| W18 | `rpc-bind-address` `::1`: served on [::1]; skipped without IPv6 | rpc_server.rs:2177 |
| W19 | port busy at start: the server retries and listens once the port is free (first retry after 5 s) | rpc_server.rs:2241-2253 |
| W20 | RPC disabled while a keep-alive connection is open: behaviour as on the evhttp build (connection closed, port refused) | stop_server |
| W21 | GW sequence: index bytes, `/transmission/web` 301, POST rpc without id 409 with header, with id `"result":"success"` | scripts/smoke-webui.sh:42-62 |
| W22 | D-19041 flush before free (see (d)) | D-19041, UB-daemon-001 |

## Rulings needed (COORD)

- R1: P10 and C15 wait for evhttp's default 50 s timeout (rpc_server.rs sets none). Run them in the normal suite (about 50 s each, parallel) or mark `#[ignore = "slow: 50 s default timeout"]` and run them in the batch gate only.
- R2: the five evhttp-internal in-file tests of rpc_server.rs (table in (b)) cannot pass unmodified after phase 2. D-697 forbids removing tests: keep them behind a feature or cfg of the evhttp build, or rule them replaced by their black-box twins (W17; none possible for the null-request and EvBuf ones).
- R3: phase 2 keeps the test seams used by bug80/bug80b (`rpc_server_`, `hold_cfg_for_test`, `weak_count_for_test`, `clone_weak_for_test`, `upgrade_weak_for_test`) and the names used by rs06/bug21 tests (`HttpStatus`, `simple_response_body`, `response_text`, `rpc_socket_mode_text`, `tr_rpc_address`, `rpc_gzip`, `set_password`, `settings`).
- R4: W22 marking if it fails on the evhttp build (UB-daemon-001).
- R5: expected values that differ between the evhttp build and a reading of the code (P03, P04, P11, C08, A50, W20) are asserted as seen on the evhttp build; the migrator lists them in its report.
- R6: `tools/gen-mods/gen_mods.py --check` already reports `lib.rs` and `tests/mod.rs` out of date at 1c022e10 (the generator's format differs from the hand-kept files); the six `pub mod rw31d_*;` lines were added by hand in sorted order like `rw29_regress`.
- R7: the scaffold was not type-checked. `cargo check -p libtransmission --tests` fails on the host before our code (no cmake for the -sys build scripts); the only route is `scripts/dev.sh` (Docker), which this worker's rules forbid. The six files parse (`rustfmt --check` clean); the first migrator (or the COORD) runs the check in the container.
- Note D-19045: `tr_rpc_response_func` (rpcimpl.rs:34) becomes `Box<dyn FnMut(*mut tr_session, tr_variant) + Send>`; the reply closure that phase 2 builds in rpc_server.rs must be `Send`; no test is added for it (type-level).
