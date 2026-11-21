# RW-31d design review 1 (phase-2 note `RW-31d-design.md`, 3dbfb86b)

Reviewer: worker 93-7b (opus) for COORD 93. Read-only review. Inputs read: the note; DECISIONS D-695, D-697, D-19029, D-19041, D-19045, D-19047; `git show C87g:docs/audit/PLAN-units-rewrites.md` (RW-31d, RW-31f); RULEBOOK-OPS "Migrations and third-party C"; the inventory (c1bacc93); the phase-1 tests on C90-M1 (ea454a26) and C90-M2 (d4bf8003); at 1c022e10: `rpc_server.rs`, `timer_ev.rs` (Bridge, FdWatch), `session.rs` (`closeImplPart1`, `tr_sessionClose`), `rpcimpl.rs` (alias :34, `Pending` :206, `add_torrent_idle_data` :1421, `owned_done` :2221), the eleven test files that call `tr_rpc_request_exec`; libevent `http.c` (vendored). No build was run.

## Verdict: ACCEPT WITH CHANGES

The overall shape is right: same thread, same loop, the RW-23 `EvRequest` seam kept, flush-before-free in `Drop`, and a `Send` token. Two points would make phase 2 fail its own tests: the parser choice (httparse) and the `ReplyToken` change. Both are fixable inside the design. The required changes are listed at the end.

## 1. evhttp behaviour completeness

Checked against the inventory's 157 tests and the P/C tests already written.

**1a. httparse cannot pass the pinned G1 tests (blocking).** The phase-1 tests pin how evhttp's line-by-line parser (`evhttp_parse_firstline_`, `evhttp_parse_request_line`, `evhttp_parse_headers_`) behaves:
- P04 `GET /transmission/rpc x HTTP/1.1` is accepted, with the version taken after the last space. httparse returns a version error.
- P11: obs-fold is accepted and joined with one space (a folded session id gives 409, not 400). httparse rejects obs-fold in requests; it has the option only for responses. The note itself says so (Q4).
- P02: trailing space after the version is accepted (409). httparse rejects it by default; at best this depends on a config flag.
- P08 `illegal request\r\n` with no blank line and no half-close (`roundtrip` does not shut down the write side) must give 400. evhttp fails on the first line. The note's rule "re-parse only when a new `\r\n\r\n` can have arrived" never parses this input, so the test waits for the 50 s read timeout and fails.

So item 8 and Q4's suggestion ("take httparse's stricter result") contradict D-697: the tests are the oracle and they pin the lenient behaviour. Fix: drop httparse and port the evhttp request parser 1:1, the D-695 form with C lines above:
- the request line, headers (with continuation), `evhttp_get_body_length`, the chunk reader and the trailer reader;
- line-based, so it stays O(n) without the `\r\n\r\n` rule, and errors surface per line as in evhttp.

This also removes the vendoring step from S0 and makes Q4 and Q9 moot. It is the reading of D-695's RW-31d sentence ("the evhttp paths we use are ported 1:1 with libevent's http tests reused") for the parser, with the server and state machine as own design under D-697.

**1b. Missing from section 1.2:**
- Input header lookup (`evhttp_find_header`): case-insensitive, first match wins on duplicates (Authorization, X-Transmission-Session-Id, Accept-Encoding, Host). Values have leading and trailing LWS trimmed. H37, P11 and A-group tests depend on this.
- Body by method (`evhttp_method_may_have_body`, http.c:2194-2212): HEAD, TRACE and unknown methods never read a body, so Content-Length, Expect and a bad length on them are ignored and the 501 follows. GET, DELETE, OPTIONS and CONNECT do read one. Item 4 states the body rule without the method condition, and item 5 (Expect) applies only on this path. C04 and P12/P13 depend on it.
- `evhttp_add_header` also refuses a key containing CR or LF (item 14 names only the value).
- The 501 for a disallowed method with a body comes after the body is read (http.c 3481 runs in `evhttp_handle_request`). Only the timing is observable, but the state machine must not answer before the body is complete.

**1c. Covered correctly:**
- status line and version echo;
- header order and the Date, Connection, Content-Length and default Content-Type additions;
- the 204 and 1xx rule;
- the error page without `Server`;
- the 100-continue condition;
- keep-alive and close rules;
- one request in flight, with a deferred re-parse (the pump timer models `evhttp_start_read_`'s deferred read);
- 50 s timeouts;
- unix unlink, chmod and over-long path;
- backlog;
- CR/LF value rejection (W08).

Q5 (peer strings) is a test-pinning question, not a design gap. Note that on macOS, `getnameinfo` for AF_UNIX probably fails, so the peer may be absent rather than `localhost`. W14 and the log path must not depend on it.

## 2. Event loop: bridge reuse vs an RPC thread

Bridge reuse is the right choice: no new ordering domain, no join, and RW-31f folds it in for free. Checked against timer_ev.rs:
- callbacks are `Box<dyn FnMut + Send>`, and `Arc<SessionWeak>` + ConnId is Send;
- `dispatch_ready` holds its own `Arc` of the callback;
- `wait_not_running` skips its own thread;
- `remove_source` uses `event_del_noblock` under the state lock (ev_ctl :501-516).

The D-19029 (4) "no blocking libevent call under a lock" argument holds.

The S0 hunk needs three precisions:
- (a) `set_interest(Some)` after `None` must `register`, not `reregister`. On epoll, `EPOLL_CTL_MOD` on a deregistered fd fails with ENOENT, and today's `dispatch_ready` ignores reregister errors, so the connection would go silent. The bridge needs a per-source "registered" flag.
- (b) WRITABLE interest only while the output buffer is non-empty. The level-trigger emulation (reregister after every callback) otherwise spins on an idle writable socket. The no-spin test should cover WRITABLE as well as `None`.
- (c) The watch must be dropped before the socket is closed, on the session thread, and the note should say so. It is implied by R2 but not stated as an order.

The overlap with RW-31c is real: RW-31c needs write readiness for peer_io. "Whichever lands first owns it" gives two tracks a hunk in one file. A micro-unit before both (bridge interest API, about 40 lines, its own timer_test cases and one review) fits RULEBOOK "Wide units" better. Adding that unit is an OWNER call (Q1). Option B as the fallback is described adequately.

## 3. Flush before free, and the 1 s budget

Ordering is race-free:
- The `session-close` handler notifies the daemon and then replies synchronously, in the same session-thread callback.
- `tr_sessionClose` runs off the session thread (it asserts this), so `closeImplPart1` is queued behind that callback.
- With the eager write, a small reply is in the kernel before `closeImplPart1` can run, whatever the daemon's fix-A status tick does.
- `closeImplPart1` holds no session lock where `rpc_server_ = None` runs. The flush sits in `Drop` before `stop_server` takes `unique_lock` (rpc_server.rs:2302), so it waits under no lock.
- Async replies are dropped through the generation bump, as today.

Changes:
- Budget: use `min(1 s, deadline − now)`, where `deadline` is the one `closeImplPart1` receives, so the flush never eats the caller's close timeout. 1 s is fine as the cap. It blocks only the session thread, during close.
- RST hazard: "`shutdown(Write)` then close" with unread bytes in the receive buffer makes Linux send RST, which can destroy a reply the client has not read yet. Before close, drain the readable bytes (non-blocking, inside the budget). The same applies to the normal close-after-reply path.
- Private `mio::Poll`: fine (safe API; an fd may sit in two epoll sets). If `Poll::new` fails, fall back to a single non-blocking write attempt.
- Q6 needs no hook. W22 is the library-level test without fix A: it calls `tr_sessionClose` from the test thread at once. A test hook in `crates/daemon` would add production code for a test and touches a file outside the unit. D-19041 already ruled that fix A stays as reference timing, so it stays; reverting it would need a new ruling outside RW-31d.
- D-19047: the note predates it and must add a paragraph.
  - BUG-89 (track C) will reorder the RPC callback against the server start and make `rpc_func_` a synchronised field, in session.rs and possibly in `tr_rpc_server::start`.
  - RW-31d should keep `tr_rpc_server::start()` → `run_in_session(start_server)` as the only start entry and never read `rpc_func_`, so BUG-89 can move the call site without touching the responder.
  - The 300-run close loop runs with the D-19047 (1) test change in place, and any startup-race failure is classed as BUG-89, not RW-31d.

## 4. The Send change (D-19045)

- The rpc_server.rs side (S5) is sound: a `Send` closure coerces into today's non-`Send` box, so S5 lands before the alias change.
- Cost beyond the note, which must be listed:
  - Changing `Pending::session` to `SessionPtr` also breaks the struct literal `tr_rpc_idle_data { session: this.session_, … }` in rpc_test.rs `BlocklistGzipBombRejected` (~:1741-1748), beyond its `Rc` capture.
  - The alias change breaks every `Rc`/`RefCell` capture in rpc_test.rs and in bug85, bug86 (3 sites), phase6, rs06_rpcimpl_golden, rs07b x2, rw18 (:730 and possibly :1121/:1144-1170), rw22 and uns18.
- Avoidable? Not while D-19045 is read literally. The alias is public and the tests pass non-`Send` closures and fill the field directly. Every adapter either keeps a non-`Send` path, which needs the `AssertSend` that D-19045 removes, or is itself a test edit.
- Is it a D-697 collision? Partly not:
  - These tests are not in the phase-1 set. The HTTP tests in rpc_test.rs (`Rw23*`, 1965-2067) capture nothing non-`Send` and stay unmodified.
  - D-697 allows changed lines when each one is listed with its reason.
  - The edits are mechanical (`Rc<RefCell<T>>` → `Arc<Mutex<T>>`) and keep every assertion.
  - It still mixes "passes unmodified" (RW-31d) with "edits 11 test files". The OWNER should rule it a listed exception and split it out (Q8).
- Hand-over: one "named hunk" is not workable as described. The alias change, the `Pending` field type and the 11 test files must land in one commit or the build breaks. Make it a separate unit (or stage) owned by the track that holds rpcimpl.rs, after RW-31d S5, with the full file list and the changed-line list. The `add_torrent_idle_data`/`tr_ctor` `Send` check goes first. A narrowed AssertSend for one caller is acceptable if recorded.
- **ReplyToken (blocking for "unmodified").** The note redefines `ReplyToken` as `{ Arc<SessionWeak>, conn, seq, generation }`. Then `rw23_tests::reply_token_does_not_keep_the_server_alive` (rpc_server.rs:2856-2862, `Rc::weak_count(&inner) == 2`) fails: cloning `Inner.weak_self` adds no `Weak`. Keep it unmodified this way:
  - `reply_token()` builds a fresh `Arc::new(SessionWeak(self.weak(), session))` per token, so the weak count is 2 again;
  - keep the names `reply_token`, `ReplyToken::server` (generation check) and `invalidate_replies`;
  - the R1 leak-off-thread `Drop` (via `mem::replace(&mut self.0, Weak::new())` + `forget`, no unsafe) covers the token's own `Weak`.

  The inventory (b) row "other rw23_tests … none needed if phase 2 keeps Inner/ReplyToken" then holds.

## 5. White-box tests (inventory R2, R3)

- The note's table row "2797-2825, 2893-2908" omits `construction_starts_nothing` (2836). S3 says "four" tests where the inventory has five.
- None of the five can pass unmodified once evhttp and its seam are gone. "Adapted" is the only honest option. Hiding them behind a cfg of the evhttp build means they never run again, which is removal in effect.
- The design must give the replacement assertion per test so the changed-line list is reviewable:
  - `bind_unix_socket_rejects_an_over_long_path`: `bind_unix_socket(path, 0o750).is_none()` and no file at the truncated path. The base/httpd lines and their 2 unsafe go; the twin is W17.
  - `ev_request_rejects_a_null_request`: an `EvRequest` for an unknown ConnId reports `has_connection() == false` and `peer() == None`.
  - `the_trampoline_ignores_a_null_request`: `handle_request` on a closed or stale-seq request does nothing (no reply bytes, no panic).
  - `ev_buf_owns_and_frees_its_buffer`: `EvBuf::new().is_some()`, `add(b"abc")`, length 3 through a safe accessor.
  - `construction_starts_nothing`: `inner.ev.borrow().http.is_none()` in place of the `httpd`/`gencb_arg` lines; the other four asserts unchanged.
- The OWNER rules this (Q7 = inventory R2).
- R3 seams: the note keeps `rpc_server_`, the `*_for_test` hooks, `HttpStatus`, `simple_response_body`, `response_text`, `rpc_socket_mode_text`, `tr_rpc_address`, `rpc_gzip`, `set_password` and `settings`. It should say so explicitly in section 1.1.

## 6. Unsafe delta 50 → 8

Verified line by line at 1c022e10 (lines that contain `unsafe`, excluding comments): exactly 50.
- Removed 42: `EvRequest`/`EvBuf` 22, the trampoline 1, `bindUnixSocket` 6, `evhttp_bind_socket` 1, `start_server` 7, `stop_server` 2, tests 3.
- Kept 8: 575, 577, 613, 672, 680, 2091, 2197, 2308.

The arithmetic is right. Totals: 1771 − 42 = 1729, then 1728 with the rpcimpl −1. "0 new" holds under three conditions:
- R1 uses `mem::replace` + `forget` (no `ManuallyDrop` tricks);
- the session-thread check reuses the existing helper (613);
- SIGPIPE on macOS: socket2 0.6 `set_nosigpipe` may need the `all` feature, which is a Cargo.toml change, not unsafe. Verify it, or rely on `send_with_flags`/the existing process disposition.

The Q5 `if_indextoname` path would add 1.

## 7. Staged plan, tests, risks

- Precondition missing: phase 1 is not finished. The inventory's R7 says the scaffold is not type-checked, and C90-M5 (G5, W tests) is uncommitted. All 157 tests must be type-checked and green (or R4-marked) on the evhttp build before S3; S1/S2 may start earlier.
- S0: drop httparse vendoring (1a); the bridge hunk becomes the micro-unit (section 2).
- S1: the 1:1 parser port plus the regress_http cases; golden bytes from the evhttp build. Good.
- S2/S3: fine. The switch is one step, which is acceptable because the seam keeps the handler body unchanged.
- The D-19029 (4) "separate cross-thread drop review" is not scheduled. Add it as a named step with its own reviewer after S3 (watches, connections, `SessionWeak`) and again after S5 (the `Send` token and the R1 leak rule).
- 90 hang loops: name the loop set (W22 plus the Rw23 close tests, the rw31e daemon tests, and the rw13a group for the D-19029 (5) rule) and where stacks are captured (Linux container).
- Risks not in the note:
  - RST on close (section 3);
  - ENOENT on reregister (section 2);
  - the macOS unix-socket peer (section 1c);
  - merge friction with BUG-89 (section 3);
  - P10/C15 add about 50 s each to the suite (inventory R1).

## 8. Open questions: which need the OWNER

| Q | OWNER? | Reason or recommendation |
|---|---|---|
| 1 | yes | cross-track file ownership (timer_ev.rs, RW-31c); recommend a bridge-interest micro-unit before both; option B only if refused |
| 2 | no | COORD: cap `min(1 s, close deadline)`, close path only (D-19041 scope) |
| 3 | no | parity: no limits (P15-P17 pin it); hardening would be its own unit later |
| 4 | no | moot with the 1:1 parser; the tests are the oracle |
| 5 | no | pin on the evhttp build; a difference becomes a DEVIATIONS row |
| 6 | no | already ruled by D-19041 (fix A stays); drop the daemon test hook, W22 covers it |
| 7 | yes | D-697/R2: five white-box tests cannot pass unmodified; adapt with listed lines (section 5) |
| 8 | yes | D-19045 as its own unit/stage, edits to 11 test files plus the `Pending` literal as a listed exception, narrowed AssertSend if `tr_ctor` is not `Send` |
| 9 | no | moot or covered: own-design server plus a 1:1 ported parser fits D-695 and D-697 |
| 10 | no | a recorded DEVIATIONS row; delivery only becomes earlier |

## Required changes

1. Replace httparse with a 1:1 port of evhttp's request parser (request line, headers with obs-fold, body length, chunks and trailers; C lines above). Drop the `\r\n\r\n` re-parse rule. P02, P04, P08, P11 and P18 must pass.
2. Add the missing behaviours to 1.2:
   - first-match, case-insensitive input header lookup;
   - LWS trimming;
   - the body-by-method rule (HEAD, TRACE and unknown methods read no body);
   - key CR/LF check;
   - 501 after the body is read.
3. Keep `ReplyToken`/`reply_token()`/`server()`/`invalidate_replies` with a per-token `Arc<SessionWeak>` so all rw23 reply-token tests pass unmodified. State the R3 seams explicitly.
4. Section 5 / Q7: list all five white-box tests (`construction_starts_nothing` included), each with its replacement assertion.
5. D-19045 as a separate unit/stage with one atomic commit: rpcimpl.rs, the 11 test files and the `tr_rpc_idle_data { session: … }` literal. Give the complete changed-line list and state that the `Rw23*` HTTP tests stay untouched.
6. Close flush:
   - budget `min(1 s, deadline − now)`;
   - drain unread input before close;
   - fallback if `Poll::new` fails.
7. Bridge hunk:
   - register after `None`, never reregister;
   - WRITABLE only while output is pending;
   - watch dropped before the socket is closed;
   - a no-spin test for WRITABLE as well.

   Proposed as a micro-unit (Q1).
8. Add a D-19047/BUG-89 paragraph:
   - `start()` stays the only entry;
   - no `rpc_func_` access in rpc_server.rs;
   - the close loops run with the D-19047 (1) test change, and startup-race failures are classed as BUG-89.
9. Drop the Q6 daemon test hook (W22 covers it); fix A stays (D-19041).
10. Plan:
    - phase 1 type-checked and green on evhttp before S3;
    - the cross-thread drop review scheduled after S3 and after S5;
    - the 90-loop test set named.
