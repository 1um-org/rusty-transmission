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

No test removed or renamed. Files not touched: rpcimpl.rs, session.rs, test_fixtures.rs, crates/daemon. rpc_server.rs: only `simple_response_body` and its deviation comment (BUG-90, see Review-2).

## A50 (note)
A50 cannot test the URI-host lookup (rpc_server.rs virtual_host) on the old code: the absolute-form target does not start with the rpc url, so the 301 to `/transmission/web/` is sent first and the host check is never reached. The stale "not run here" NOTE in the test is dropped; the asserted 301 is the value seen on the evhttp build.

## Review-1 changes
Made after the opus review, before freeze. BUG-90 (commit d192be41) restores the reference markup of the 409 and 421 pages (only the inserted text is escaped), so the phase-1 "escaped body" expectations are reverted.
- A33, A36, A37, A38, A39, A41, A43 (rw31d_access.rs, const `G4_421`, line 53, comment line 52): the body is the reference 421 page, fixed markup unescaped (`<p>`, `<ul>`, `'`, `<a href="...">`). Reason: BUG-90; the entity-escaped page was the BUG-21 over-escape.
- H01, H02, H04, H37, H46, H49 (rw31d_rpc_http.rs, `g3_assert_409`, lines 116 and 123): the body is the reference 409 page, fixed markup unescaped, only `{id}` is inserted text. Doc comment reworded. Reason: BUG-90.
- H34 (rw31d_rpc_http.rs, `h34_post_host_evil_is_200`): the session is started with `rpc-host-whitelist-enabled=false` (as the corpus base, tools/rpcdiff/settings.json:42) and asserts the full reference 200 (`g3_assert_stats_ok`). Old 421 expectation removed. Reason: the corpus case runs with the whitelist off.
- C04 (rw31d_evhttp_conn.rs, `rw31d_c04_head_with_a_body`): after the 501 head the tail may be empty or exactly the 501 page. Reason: libevent versions differ for HEAD.
- C15 renamed `rw31d_c15_idle_keep_alive_is_not_closed_by_the_server` (rw31d_evhttp_conn.rs); P10 renamed `rw31d_p10_incomplete_head_is_not_closed_by_the_server` (rw31d_evhttp_parse.rs). Reason: the names now state what is asserted (no close by the server within 55 s). Ids stay in the doc comments.
- A50 (rw31d_access.rs): stale "not run here" NOTE removed (see above).
- W22 (rw31d_web_listener.rs): `#[cfg_attr(rw31d_evhttp, ignore = "UB-daemon-001: ...")]` added, nothing else changed. crates/libtransmission/build.rs did not exist: it is created with `cargo:rustc-cfg=rw31d_evhttp` and `cargo:rustc-check-cfg=cfg(rw31d_evhttp)` (plus rerun-if-changed). RW-31d phase 2 removes the cfg emit line. Reason: W22 fails on the old server by design (D-19041).

### Review-1 runs
Fixes applied (BUG-90 d192be41 + the changes above); Linux container, worktree C90-T.
| run | result |
|---|---|
| `rw31d_` run 1 | 156 passed, 0 failed, 1 ignored (W22), 298.5 s |
| `rw31d_` run 2 | 156 passed, 0 failed, 1 ignored (W22), 299.5 s |
| W22 alone: `-- --ignored rw31d_web_listener::rw31d_session_close_reply_is_flushed_before_the_server_is_freed` (the name has no "w22"; the filter `rw31d_web_listener::w22` matches 0 tests) | failed as expected: 45 of 50 replies lost, 46.9 s |
| `bug90` + `rpc_test` | 40 passed, 0 failed, 2 ignored (bug90: 4, rpc_test: 36 + 2 ignored) |
| `cargo fmt --all --check` | rc 0 (after `cargo fmt --all` on the touched test files; formatting only, after the runs) |

## Review-2 changes
Made after the second opus review of BUG-90.
- rpc_server.rs `simple_response_body` (lines ~1183-1215): the web-UI-missing 404 page (fixed markup, rpc-server.cc:312) is matched exactly (`404 if text == WEB_UI_MISSING`) and not escaped; any other 404 text is still all inserted and escaped. Reason: same over-escape as the 409/421 pages. Visibility back to private `fn` (as at 582a0c62). Comment at line 1183 corrected: only the inserted part of `text` is escaped.
- bug90_regress.rs: all tests rewritten as black-box socket tests (rw31d_common helpers); names kept, none removed. 409 tests read the server's own session id from the reply and assert the full page; 421 uses host whitelist on with a foreign Host; 404 test GETs `/transmission/<x>&` with a valid id; the escaping of arbitrary inserted text remains covered by the in-module unit tests in rpc_server.rs. Reason: no dependence on an internal function, survives phase 2.
- bug90_regress.rs: new `bug90_404_web_ui_missing_is_fixed_markup_unescaped` (no web dir found, as W11, skipped if a system web dir exists). Before the fix it failed with the escaped page; after, it passes.
- DEVIATIONS.md row rpc_server.261: line refs 1012, 1048 -> 1183, 1248; text mentions the 404 page.

## Q7 seam (D-19048)
OWNER ruling Q7: the five evhttp white-box tests in rpc_server.rs are not adapted in phase 2. They now reach the HTTP layer only through the tests-only module `http_test_seam` in `crates/libtransmission/src/rpc_server.rs` (seven helpers, implemented by the evhttp code); phase 2 replaces the helper bodies (replacements in design note C90-D 738ea753 sec. 5.1) and leaves the test bodies as they are. Production code unchanged. Unsafe count unchanged (scripts/count-unsafe.sh: TOTAL 1808, rpc_server.rs 50, before and after): the 3 test unsafe blocks moved into the helpers.

Changed test lines (18 old lines replaced by 7 new ones, plus 2 `use` lines added):
- `bug21_tests`, `rw23_tests`: `use super::http_test_seam as seam;` added. Reason: the tests call the seam.
- `bug21_tests::bind_unix_socket_rejects_an_over_long_path`: the `SAFETY` comment, the `unsafe` block creating base and evhttp (4 lines), the `bindUnixSocket(base, httpd, path.as_ptr(), 0o750)` line, and the `SAFETY` comment plus `unsafe` block freeing them (5 lines) become `let ok = seam::bind_unix_socket(&path, 0o750);`. Reason: the listener setup is evhttp; `truncated.exists()` is now checked after the listener is freed, which is equivalent (freeing an evhttp listener does not unlink the socket file).
- `rw23_tests::construction_starts_nothing`: `inner.ev.borrow().httpd.get().is_null()` -> `seam::has_no_listener(&inner)`; `inner.ev.borrow().gencb_arg.is_null()` -> `seam::has_no_request_handler(&inner)`. Reason: `httpd` and `gencb_arg` are evhttp fields. The other four asserts are unchanged.
- `rw23_tests::ev_request_rejects_a_null_request`: `EvRequest::new(std::ptr::null_mut())` -> `seam::request_without_connection()`. Reason: a null `evhttp_request` is the evhttp form of a request with no live connection.
- `rw23_tests::the_trampoline_ignores_a_null_request`: `handle_request(null, null)` -> `seam::dispatch_request_without_connection()`. Reason: same.
- `rw23_tests::ev_buf_owns_and_frees_its_buffer`: `EvBuf::new()` -> `seam::new_buf()`; the `SAFETY` comment and `unsafe { evbuffer_get_length(..) }` -> `seam::buf_len(&buf)`. Reason: the length read is a libevent call. `buf.add(b"abc")` unchanged.

OWNER exceptions (no counterpart outside evhttp): none. Each of the five asserts something phase 2 keeps (design sec. 5.1): over-long unix path refused, no listener after construction, a request without a connection is rejected or ignored, a reply buffer holds what was added. Test names are unchanged although three mention evhttp terms (`null_request`, `trampoline`, `ev_buf`); renaming is not part of this ruling.

## Phase-2 carry-overs (COORD 93)
- (i) Q7 (D-19048) overrides design 5.1 "each is adapted": the five tests keep their bodies. Phase 2 implements the seam helpers (rpc_server.rs ~2766-2818) and puts design 5.1's stronger checks (has_connection()==false, peer()==None, no reply bytes for unknown ConnId or stale seq) as asserts INSIDE the helpers request_without_connection/trampoline (rpc_server.rs ~2799/2804), so they cannot pass vacuously.
- (ii) The expected text "evbuffer_new returned null" at rpc_server.rs ~2970 will be stale but stays (body unmodified).
- (iii) D-19048 rulings Q1, Q8, Q11, Q12 as in PLAN-units-rewrites.md (RW-31b2, RW-31d-U, RW-31d).
