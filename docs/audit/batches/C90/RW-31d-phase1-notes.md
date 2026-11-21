# RW-31d phase 1: compile and old-code run notes (worker 93-8)

Command: `scripts/dev.sh cargo test -p libtransmission --lib rw31d_` in the Linux container, worktree C90-T. Old server (rpc_server.rs, evhttp) unchanged.

## Runs (157 tests)
| run | passed | failed | failing | time |
|---|---|---|---|---|
| 0 (first compile, before fixes) | 136 | 21 | A33 A36 A37 A38 A39 A41 A43 A50 C04 C15 P10 P17 H01 H02 H04 H34 H37 H46 H49 W18 W22 | 376 s |
| 1 (after fixes) | 156 | 1 | W22 (44 of 50 lost) | 346 s |
| 2 | 156 | 1 | W22 (39 of 50 lost) | 343 s |
| 3 | 156 | 1 | W22 (39 of 50 lost) | 348 s |
Run 0 W22: 38 of 50 lost. `rpc_test` (`cargo test -p libtransmission --lib rpc_test`): 36 passed, 0 failed, 2 ignored. No flaky test other than W22's varying count.
Slow tests: P10 and C15 each about 55 s plus the 30 s tail only on failure (they sleep 55 s by construction); the whole set is dominated by them and W22 (50 session rounds).

## W22 (not changed, expectation untouched)
`rw31d_session_close_reply_is_flushed_before_the_server_is_freed` fails on the old code in every run: replies lost or empty (`got ""`) in 38/44/39/39 of 50 rounds. Consistent with the D-19041 flush-before-free defect (UB-daemon-001 in the old evhttp path: `evhttp_free` at session close drops the pending reply). Genuine old-server defect; this is the test the new server must pass.

## Changes (compile)
- W (rw31d_web_listener.rs): `use crate::torrent::tr_torrent;` added (E0425 at the RPC callback signature). The only compile error.

## Changes (expectation = observed old behaviour)
- A33, A36, A37, A38, A39, A41, A43 (rw31d_access.rs, const `G4_421`) and H01, H02, H04, H37, H46, H49 (rw31d_rpc_http.rs, `g3_assert_409`): old 421/409 body had literal `<p>...` markup after the `<h1>`; the server HTML-escapes everything after the heading (`rpc_server.rs` `simple_response_body`, deviation BUG-21, `&lt; &gt; &quot; &#39; &amp;`). New expectation: the same text escaped. Evidence: run 0 output. Note for the owner: this escapes the fixed advisory markup as well, so a browser shows the tags as text; probably an unintended side effect of BUG-21, kept because the old code is the oracle.
- A50 (rw31d_access.rs): the 301 has no `Connection: close` (persistent connection), `g4_std_headers` asserted it. Replaced by the other standard-header assertions plus `Connection != close`.
- C04: HEAD with a body gives 501 and close, but the reply carries the 501 page body (113 bytes: `<HTML><HEAD>...`) after the head, no Content-Length (libevent `evhttp_send_error` ignores HEAD for the page). Old expectation "no body bytes". New: status 501, `Connection: close`, and the exact 501 page after the head. Possible libevent protocol defect (HEAD must not have a body), flagged to the COORD; not a server bug of ours.
- C15, P10: libevent's server side has no idle/read timeout (`http->timeout` only used when `evhttp_set_timeout` was called, http.c 4334-4336; rpc_server.rs never calls it; the 50 s `HTTP_READ_TIMEOUT` is for client connections). Old expectation: closed by the server after about 50 s. New: after 55 s idle the connection is still open and silent (read times out), and a following request (C15: `GET` gives 409; P10: the finishing `\r\n` of the head gives 409) is served normally. Test names kept (they now misdescribe the behaviour); doc comments updated.
- P17: the 3 MiB non-JSON body reply is a JSON-RPC 2.0 error object (`error.code` -32700, `id` null), no `result` member. Old expectation: a `"result"` member that is not success. New: contains `"error"` and `"code":-32700`, and has no `"result"`.
- H34 (name kept, `post_host_evil_is_200`): the host whitelist is ON by default (empty list, no password), so `Host: evil.example` gets 421 with the DNS-rebinding page, not 200. New: 421 and body starts with the `<h1>421` heading.
- W18: in the container only `lo` has IPv6 (`/proc/net/if_inet6`); libevent binds with AI_ADDRCONFIG, glibc then fails `getaddrinfo` for `::1` ("address family for nodename not supported"), the server never listens on [::1]. `g5_have_ipv6_loopback` now also requires, on Linux, a non-loopback IPv6 address in `/proc/net/if_inet6`; otherwise the test prints its skip line and returns (it passes without running its assertions in the container). Not a tautology on a host with IPv6; the new code must pass it there. Environment limit, not a server defect.

No test removed or renamed. Files not touched: rpc_server.rs, rpcimpl.rs, session.rs, test_fixtures.rs, crates/daemon.
