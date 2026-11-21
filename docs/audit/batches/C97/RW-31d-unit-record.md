# RW-31d phase 2 unit record (COORD 97, worker 97-16, S6 records)

Scope: the record of RW-31d phase 2 (design r4, `RW-31d-design.md`; rulings D-10301, D-10302, D-10303). Base **bef0bea9** (C90 phase 1 + B94 + B95). Head of the code stages: **6349b84c** on branch C97 (this record is on branch C97-P, from 6349b84c). Records written here change no `.rs` code.

## 1. Stages and commits

| Stage | Commit(s) | What |
|---|---|---|
| design r4 | 67d02f91 | design note r4 (re-check 12 changes, D-10301..D-10303) |
| S1t | 3153b058 | NEW black-box tests N1-N7 (`rw31d_conn_extra.rs`), passing on the evhttp build before the swap (D-697) |
| S1 | f757cf86 | `rpc_http.rs`: 1:1 port of the http.c codec paths (D-695), codec and golden tests |
| S1g | d5df48c3 | `sys_getaddrinfo` in `sys_net.rs` (1:1 port of the evutil_getaddrinfo native branch, D-10303), tests `c97_getaddrinfo.rs`; +3 unsafe |
| S2 | ff75132f, e7d61f22 | `rpc_http.rs` `make_addrinfo`, `bind_socket`, `create_bind_socket_nonblock`; `rpc_conn.rs` connection core (own design, D-10301 (B)), not wired; tests `rw31d_conn_core.rs` (16) |
| S1 review fixes | d63b1897 | MAX_BODY_SIZE u64, libc-differential tests, Content-Length codec cases (the S1 review was ACCEPT WITH CHANGES; the fix commit is d63b1897 on this line; the same message exists as ed8761b2 on a line that is not an ancestor of 6349b84c) |
| S1 review | cfd14afd | S1 review (`reviews/RW-31d-S1-review.md`) |
| S3 | a280426c | the switch: `rpc_server.rs` serves through `rpc_conn.rs`/`rpc_http.rs`; evhttp gone; seven seam helpers rewritten; unsafe rpc_server.rs 50 -> 8 |
| S2+S3 code review | 49c184c1 | `reviews/RW-31d-S3-code-review.md`: ACCEPT WITH CHANGES, no MUST-FIX; rulings on the S3 open issues |
| S3 drop review | e5656a51 | `reviews/RW-31d-S3-drop-review.md`: ACCEPT, 0 MUST-FIX, 2 SHOULD-FIX (S1 and S2, carried to S4/S5) |
| S4 | eb4fd825 | D-19041 close flush (`Drop for tr_rpc_server`, 1 s cap, session thread only); `build.rs` line 5 removed (W22 runs); with_http release warning; seam dispatch helper runs a live core |
| S5 | 4949cef6 | D-19045 on our side: `Send` `ReplyToken` with rule R1, `SessionWeak` doc and SAFETY text (design 5.2); two new in-file tests |
| S5 review | pending | cross-thread drop review 2 (`Send` token, R1, 5.2 text) |
| S6 | this branch (C97-P) | records: DEVIATIONS rows, PLAN status, this record, LEDGER rows, D-10304 |

Not in this unit: RW-31d-U (rpcimpl.rs, `tr_rpc_response_func: Send`) waits for track A wave 2 (D-10303). RW-31b2 is closed (D-10301 (A)).

## 2. Changed lines of existing tests

Migrated tests: **none changed**. `git diff --stat bef0bea9 6349b84c -- crates/libtransmission/src/tests/ crates/libtransmission/tests/ crates/daemon/tests/` shows only additions: the five new files below and `tests/mod.rs` (+5 `pub mod` lines). The phase-1 files (`tests/rw31d_*.rs` 157 tests, `tests/bug90_regress.rs`) are byte-identical (checked in S2+S3 code review, section 1).

The W22 attribute (`crates/libtransmission/src/tests/rw31d_web_listener.rs:742-745`, `cfg_attr(rw31d_evhttp, ignore = ...)`) is unchanged; the cfg it names is no longer emitted (below).

### 2.1 In-file tests: `rpc_server.rs` `mod http_test_seam` (helper bodies only)

The five white-box test bodies are unchanged (`#[cfg(test)]` text from the first one after the seam to EOF is byte-identical; review check). The seven seam helper bodies changed, with asserts inside the helper as design 5.1 requires (`git diff bef0bea9 6349b84c -- crates/libtransmission/src/rpc_server.rs`, hunks at new lines 2847-2953):

| Helper | Reason |
|---|---|
| bind over-long unix path (`bind_unix_socket`, 2847-2870) | evhttp `bindUnixSocket` replaced by `bindUnixSocket(path, mode)` returning the listener; asserts: a failed bind leaves no file at the path or at the truncated path; a successful one leaves the socket file, removed here |
| `has_no_listener` (2871) | `httpd` null check replaced by `inner.ev.borrow().http.is_none()` |
| `has_no_request_handler` (2877) | `gencb_arg` null check replaced by the same `http.is_none()` check |
| `request_without_connection` (2881-2901) | `EvRequest::new(null)` no longer exists; builds an `EvRequest` for an unknown `RequestRef` on a bare `Inner` and asserts it is inert (no connection, no peer, reply writes nothing, no server made) |
| `dispatch_request_without_connection` (2905-2937) | trampoline null-request path replaced by `ConnHost::handle_request` on a closed and a stale request, with a live core (`HttpServer::with_in_flight_conn_for_test`), asserting no reply bytes and no state change (review S3 finding 1 fixed here) |
| `new_buf` (2946-2949) | `EvBuf::new()` non-null check replaced by `EvBuf::new()?` plus `len() == 0` assert |
| `buf_len` (2953) | `evbuffer_get_length` replaced by `buf.len()` |

Seam unsafe lines (2775, 2781, 2816 at bef0bea9) are gone with the helper bodies.

### 2.2 Build script: `crates/libtransmission/build.rs`

`git diff bef0bea9 6349b84c -- crates/libtransmission/build.rs`: one line removed, `println!("cargo:rustc-cfg=rw31d_evhttp");` (design r4 W22 cfg ruling, S4). The `cargo:rustc-check-cfg=cfg(rw31d_evhttp)` line stays, so W22's `cfg_attr` line stays unmodified and `unexpected_cfgs` stays quiet.

### 2.3 Production code in `rpc_server.rs` (not tests, listed for the reviewers)

- S3: the listener and connection lines of the switch (S3 code review sec. 1).
- S4: `Drop for tr_rpc_server` (2775-2785): `debug_assert_session_thread`, `invalidate_replies`, `flush_for_close` (design 3).
- S4: `with_http` release warning on the failed borrow (S3 code review finding 2).
- S5: `ReplyToken` (R1), `SessionWeak` doc and SAFETY text (design 5.2), the reply closure (1503, 1509, as the design 4.1 capture).

## 3. New test files and counts

| File | Tests | Stage | Notes |
|---|---|---|---|
| `crates/libtransmission/src/tests/rw31d_conn_extra.rs` | 7 (N1-N7) | S1t | black-box; pass on the evhttp build claimed in 3153b058, not re-verified here (section 6) |
| `crates/libtransmission/src/tests/rw31d_codec.rs` | 29 | S1, S1 fixes | codec unit tests, libc-differential `strtoll`/`sscanf` cases |
| `crates/libtransmission/src/tests/rw31d_codec_golden.rs` | 3 | S1 | golden response bytes captured from the evhttp build |
| `crates/libtransmission/src/tests/rw31d_conn_core.rs` | 16 | S2 | loopback and core tests on the new state machine |
| `crates/libtransmission/src/tests/c97_getaddrinfo.rs` | 6 | S1g | `sys_getaddrinfo` against libc |
| `rpc_server.rs` `mod rw31d_s5_reply_token_tests` | 2 | S5 | R1: a token dropped on a foreign thread and in a thread-local destructor leaks its `Weak` |

Test runs recorded so far: S3 review (d63b1897, Linux container): `scripts/dev.sh cargo test -p libtransmission --lib -- rw31d bug90 rpc_server:: rw31c_bridge_io`: 237 passed, 0 failed, 1 ignored (W22, cfg still emitted at that commit), 331.49 s. After S4 (W22 enabled) the W22 result is in the S4 log (see section 6). The gates (G0, GRPC, GW, GS, the hang loops) are COORD work and are not recorded here.

## 4. Unsafe figures

Command: `scripts/count-unsafe.sh <root>` (TOTAL counts `unsafe` keywords in `crates/*/src/**`, `shim` and `tr-*-sys` excluded).

| Measure | Figure | Source |
|---|---|---|
| TOTAL at bef0bea9 | **1813** | count-unsafe.sh on `git archive bef0bea9` |
| rpc_server.rs at bef0bea9 | 50 | same |
| rpc_server.rs at 6349b84c | **8** | count-unsafe.sh on the worktree (kept: SessionWeak Send/Sync, debug thread check, sessionId, run_in_session_thread, timerMaker, event_base(), unique_lock) |
| sys_net.rs at bef0bea9 / at 6349b84c | 25 / 28 | `sys_getaddrinfo` +3 (design sec. 6; D-10303) |
| rw31d_codec.rs / rw31d_conn_core.rs | 2 / 1 | test-only +3 (S1 and S2 test lines, each with SAFETY) |
| TOTAL at 6349b84c | **1777** | count-unsafe.sh on the worktree |

Arithmetic: 1813 - 42 (rpc_server.rs 50 -> 8) + 3 (sys_getaddrinfo) + 3 (test-only) = **1777**. The S3 code review's "1819" is the pre-S3 figure and is wrong; 1777 is the number (S3 code review finding 4). RW-31d-U will take the TOTAL to **1776** (delta -1, D-10301 (C)); design sec. 6 says 1773 because it started from the r4 figure 1774 before the test-only lines were counted. Recount when RW-31d-U runs.

## 5. Follow-ups

- `announcer_udp.rs:1808` and `tr_dht.rs:1425` stay on inline libc `getaddrinfo`; move them to `sys_getaddrinfo`: home **RW-31f** (D-10303).
- DEV row `rpc_server.269` (DV-8) and the anchor comment at `rpc_server.rs` 2080 both say close-on-exec for the unix listener; the S3 code review said the old comment "the daemon execs nothing" was false and S4 corrected it.
- `sys_net.rs` `sys_getaddrinfo` decodes `sin6_flowinfo` with `from_be_bytes` (S3 code review finding 11): fix when sys_net.rs is next open.
- `rpc_conn.rs` `fill_input`/`drain_readable` allocate 64 KiB per readiness (S3 code review note 9): reuse a buffer in RW-31f.
- O(n^2) front drain of the input buffer (`rpc_http.rs` `Vec::drain(..k)`, DEV `rpc_http.002`): RW-31d follow-up.
- macOS compile of the `SO_NOSIGPIPE` branch (DEV `rpc_conn.009`, DV-12): no macOS CI exists (docker-ci runs Linux only); check with a macOS build before a mac release.
- Anchor comments: the 13 new DEV rows have no `// [deviation: <id>]` anchor in the code (section 7). No `.rs` change is made by this record.
- S5 cross-thread drop review (review 2) pending. W22 50/50 proof: see section 6.

## 6. Evidence status

- S1t N1-N7 on the evhttp build: commit 3153b058 says they pass on the evhttp build; no log file for that run is in this worktree, so the pass is not re-verified here.
- W22 "50/50 lost 0" (COORD brief for D-10304): **no log for the C97 S4 run is in `ci-logs`**; the figure is taken from the COORD brief and is not verified in this record. The S4 run log must be linked before the figure is quoted as evidence.
- Gates G0, GRPC, GW, GS, hang loops (90 loops, reduced stack form, D-10302): not run here (COORD work).

## 7. DEVIATIONS rows added (this record, branch C97-P)

| DV (design/review) | DEV id | File | Category |
|---|---|---|---|
| DV-1 eager write | rpc_conn.001 | rpc_conn.rs | replaced-library |
| DV-2 drain-before-close | rpc_conn.002 | rpc_conn.rs | replaced-library |
| DV-3 session-close flush, 1 s cap | rpc_conn.003 | rpc_conn.rs | replaced-library |
| DV-4 0 ms pump timer | rpc_conn.004 | rpc_conn.rs | replaced-library |
| DV-5 one-shot IoWatch | rpc_conn.005 | rpc_conn.rs | replaced-library |
| DV-6 unix peer localhost/0, macOS evhttp exit | rpc_conn.006 | rpc_conn.rs | platform |
| DV-9 256 KiB read budget per readiness | rpc_conn.007 | rpc_conn.rs | replaced-library |
| DV-10 4 MiB drain cap | rpc_conn.008 | rpc_conn.rs | replaced-library |
| DV-12 macOS SO_NOSIGPIPE (not compiled anywhere) | rpc_conn.009 | rpc_conn.rs | platform |
| DV-11 getaddrinfo error printed as a number | rpc_http.001 | rpc_http.rs | replaced-library |
| O(n^2) front drain (performance note) | rpc_http.002 | rpc_http.rs | replaced-library |
| DV-8 unix listener close-on-exec | rpc_server.269 | rpc_server.rs | platform |
| DV-13 core that cannot be made counts as a failed bind | rpc_server.270 | rpc_server.rs | replaced-library |

- DV-7 (half-close after the request): **not recorded**. The design says "only if N7 shows a difference"; the S3 code review (section 4) states N7 pins the same outcome on both builds (full 200 then close, `rw31d_conn_extra.rs`).
- CORRECTION rows (append-only file, the file's own form for corrections, no DEV id changed): `rpc_server.150`, `.156`, `.158`, `.252` (S3 code review finding 5; the rewritten text describes the new code).
- devcheck: the 13 new DEV rows have a valid locator, category and reason (checks b, e, f clean), and no duplicate id; check c-anchor reports 13 findings, one per new row, because each needs a `// [deviation: <id>]` comment in its `.rs` file and this record may not change `.rs` code. The anchor comments are owed by a code worker (or COORD rules that comment-only anchors are a separate small change): rpc_conn.rs (rpc_conn.001-009 at lines 607, 190, 855, 292, 479, 232, 68, 71, 426), rpc_http.rs (rpc_http.001 at 3333, rpc_http.002 at 471), rpc_server.rs (rpc_server.269 at 2080, rpc_server.270 at 2271).
