# RW-31d phase-2 design note r3: independent re-check against D-19048 and the bef0bea9 base

Worker 97-1 (opus), COORD 97, track C. Read-only check; no code changed. Inputs: `docs/audit/batches/C90/RW-31d-design.md` (r3, written on 1c022e10), reviews 1 and 2, `RW-31d-phase1-notes.md`, `RW-31d-test-inventory.md`, DECISIONS D-19048, D-19041, D-19029, D-695, D-697, D-19051 (main checkout; D-19048/D-19051 are not yet in the bef0bea9 DECISIONS.md), RULEBOOK-OPS "Migrations and third-party C", `handover/coord-93.md`, `docs/audit/PLAN-units-rewrites.md` (RW-31b2, RW-31d, RW-31d-U rows). Code at **bef0bea9** (B95g tip: C90 phase 1, B94 RW-31c W3, B95 BUG-89). All line numbers below are bef0bea9 unless marked "r3".

`scripts/count-unsafe.sh` at bef0bea9: rpc_server.rs 50, rpcimpl.rs 23, sys_net.rs 25, timer_ev.rs 9, TOTAL 1813 (r3 used 1771 / rpcimpl 22 on 1c022e10).

## Verdict: ACCEPT WITH CHANGES

The core design holds on this base: 1:1 ported codec (D-695), test-first (D-697), no new thread, flush in `Drop` with a 1 s cap and no session.rs edit (Q11), D-19041 order, R1-R5. But r3 predates three rulings/landings that change it materially: Q7 (seam, bodies unmodified), B94's `IoWatch` (makes RW-31b2's API exist already), and UNS-07b's second `AssertSend` in rpcimpl.rs. Twelve required changes are listed at the end; none needs new design work beyond rewriting sections 2, 2.1, 4.2, 5.1, 6, 7 and 8.3.

## 1. Conformance with the rulings

| Ruling point | r3 | Evidence | Status |
|---|---|---|---|
| D-19048 Q1 (RW-31b2 own micro-unit, track C, before S2) | S0 = RW-31b2, sec. 2.1, Q1 (a) | r3:133-142, 274, 324 | Conforms on paper; overtaken by B94 (see sec. 2): the API it specifies already exists as `IoWatch` (timer_ev.rs:1068-1105). Non-conformity N2. |
| D-19048 Q7 (five white-box tests moved in phase 1 onto `http_test_seam`; bodies unmodified in phase 2; seam helpers carry the stronger checks) | sec. 5.1 "Each is adapted; the unit record lists every changed line"; 1.1 row "2797-2908 adapted"; S3 "the five white-box tests adapted (5.1)"; Q7 (a) "adapt" recommended; sec. 6 counts "tests (2807, 2814, 2907): 3" | r3:69, 232-242, 264, 280, 327; seam at rpc_server.rs:2766-2818; test bodies call only `seam::*` (rpc_server.rs:2872 ff., 2902-2911, 2959-2973); phase1-notes:62-76 carry-over (i) | **Non-conformity N1.** r3 tells S3 to edit test bodies; D-19048 forbids it. |
| D-19048 Q8 (RW-31d-U: `tr_rpc_response_func: Send`, AssertSend narrowed to add-by-URL, unsafe delta 0, one atomic commit, OWNER exception for the test lines) | sec. 4.2, Q8 (a) | r3:182-201 | Conforms to the ruling, but the site list is stale: UNS-07b (A92, e88102ea, after 1c022e10) added a second `AssertSend` at rpcimpl.rs:1267 (`torrentRenamePath`, wrapping `ManuallyDrop<Box<Pending>>`). Once the callback is `+ Send` and `Pending::session` is `SessionPtr`, `Pending` is `Send` (its other fields are `tr_variant`/`tr_variant__Map`, already sent over `mpsc` in rpc_test.rs) and that `AssertSend` is no longer needed: delta becomes −1, not 0. PLAN-units-rewrites.md:290 names exactly this site as the one D-19045 was meant to remove. **N3.** |
| D-19048 Q11 (flush in Drop, fixed 1 s cap, no session.rs edit, DEVIATIONS row, W22 50/50) | Q11 (a) recommended; S4; S6 DEVIATIONS row | r3:150-153, 284-286, 292, 325 | Conforms. r3 still carries option (b) and the session.rs ordering text (3.1 bullet 3, Q11 (b)); now dead text. **N4** (clean-up). |
| D-19048 Q12 (new `sys_getaddrinfo` +3 only if no existing wrapper can be reused) | Q12 (a) recommends the new function without the reuse check; places it "appended at the end of sys_net.rs" | r3:105, 266, 326 | Outcome right, form wrong: see sec. 3. **N5.** |
| D-19048 BUG-90 (fixed in phase 1, tests assert reference bytes) | 1.3 row 1; "by construction" | r3:33, 112 | Conforms in substance. Stale fact: r3:33, 71, 112 say `simple_response_body` is `pub(crate)` and used by `bug90_regress.rs`. At bef0bea9 it is private (`fn simple_response_body`, rpc_server.rs:1184) and `bug90_regress.rs` is black-box (phase1-notes:57-58). **N6** (text). |
| D-19048 W22 cfg (ignored via build cfg until phase 2 removes it; test text unmodified; G0 13 ignored until then) | S4 deletes only `cargo:rustc-cfg=rw31d_evhttp` | r3:34, 284; build.rs:4-5; rw31d_web_listener.rs:742-747 | Conforms (line to delete is build.rs:5; line 4 `rustc-check-cfg` stays). |
| D-19048 RW-31b2 gates (G0, timer_test, bridge, tr_udp/lpd/watchdir, 90 container hang loops) | sec. 2.1 | r3:142 | Moot if RW-31b2 has no code (sec. 2); the shared-dispatch change was gated by B94. |
| D-19048 RW-31d-U (replaces the D-19045 add; separate unit) | sec. 4.2 | r3:182 | Conforms except N3 and stale line numbers (sec. 4). |
| D-19041 (real fix = replies flushed before free; test migrated first; fix A stays) | sec. 3; W22 + 300-round close loop; fix A kept | r3:29, 144-162 | Conforms. |
| D-19029 (3) test-first | binding constraints, sec. 7 precondition | r3:26, 272 | Conforms. |
| D-19029 (4) lock-enabled base; separate cross-thread drop review; no blocking libevent call under a lock; 90 hang loops **with stacks captured inside the container** | sec. 2 bullets; reviews after S3 and S5; S6 loops | r3:125-129, 283, 289, 294 | Partly. The stack-capture method is not named, and `docker run --cap-add SYS_PTRACE` is denied and the dev image has no gdb (handover/coord-93.md:32). **N7.** |
| D-19029 (5) one rw13a no-result hang stops the unit | rw13a group in the S6 loop set | r3:28, 294 | Conforms. With S0's loops gone (sec. 2), S6 is the only place the rw13a group is looped; keep it there. |
| D-695 (evhttp paths ported 1:1 with C lines above, libevent http tests reused; or a crate does the whole job) | codec 1:1; server/connection state machine "own design"; COORD ruling Q9 "moot" | r3:25, 38-39, 319 | **N8.** D-695's text is "either an existing crate does the whole job, or the evhttp paths we use are ported 1:1". The connection paths we use (`evhttp_get_request_connection`, `evhttp_read_cb`, `evhttp_write_cb`, `evhttp_send_done`, `evhttp_connection_done`, `evhttp_start_read_`) are evhttp paths. RULEBOOK-OPS:71 allows "Rust of our own design" for RW-31d, so the two texts differ; r3 resolved the gap by a COORD ruling (8.2 Q9). That is an OWNER rule, so it needs the OWNER's one-line confirmation (or those paths are ported 1:1 too). |
| D-697 (test-first; tests unmodified; none removed; every changed line listed) | binding constraints; "phase 2 changes no rw31d_* line" | r3:26, 120 | Conforms except N1 (r3 itself would modify five test bodies). |
| D-19051 (c) BUG-89 form D landed (B95) | 3.1: BUG-89 "after C87", "lands before S4" | r3:164-169 | Satisfied by the base: `rpc_func_` is `Mutex<(tr_rpc_func, *mut c_void)>` (session.rs:3724), set in `new_with_rpc_func` before `tr_rpc_server::new` (session.rs:8316, 8365, 8428), copied out and unlocked before the callback runs (session.rs:2965-2970). 3.1's conditional text ("If S4 ever runs before BUG-89 lands") is dead. Part of N4. |

## 2. RW-31b2 versus B94's `IoWatch`

What r3 sec. 2.1 asks for, and where it is on bef0bea9:

| RW-31b2 item (r3 2.1, PLAN:272-277) | On the base | Evidence |
|---|---|---|
| Register (not reregister) after `None`; ENOENT case | Done for io sources: `IoSource::registered: Option<Interest>`; `sync_io` does ADD when not registered, MOD when the set changes or is re-armed, DEL when nothing is armed; a failed MOD/DEL clears the flag | timer_ev.rs:541-542, 861-871 |
| WRITABLE only while output is pending | Done by construction: WRITE is armed per `set_armed(IO_WRITE, true)` and disarmed when it fires (one-shot); interest is the union of armed directions | timer_ev.rs:550-557, 839-857, 933-940 |
| Read interest off while a request is in flight | `set_armed(IO_READ, false)` (DEL when nothing else armed) | timer_ev.rs:852-856 |
| Watch dropped before the socket closes | `IoWatch::drop` → `remove_io` → `remove_source` deregisters only if registered; contract "the socket itself stays the caller's to close, after the drop" | timer_ev.rs:797-818, 1065-1067, 1101-1105 |
| `dispatch_ready` honours a stored interest for every source | Done differently: io sources are disarmed per fired direction and epoll is synced before any callback (no re-register afterwards); Fd sources keep the hard-coded READABLE re-register, now explicitly Fd-only. The shared-path change and its DEV rows (timer_ev.007, timer_ev.008) were gated by B94 | timer_ev.rs:922-964; D-10030, D-10031 |
| Readiness for HUP/ERR | EPOLLERR / HUP map to both directions, delivered to whichever is armed (epoll.c:489-492) | timer_ev.rs:895-906 |
| No wait when dropped from inside its own callback; cross-thread drop waits | `wait_not_running` skips the own thread; dispatch holds an `Arc` of the closure | timer_ev.rs:677-683, 1000-1002 |

**Can RW-31d use `IoWatch` as is? Yes.** evhttp's connection is a bufferevent whose read and write events are enabled and disabled per state (read off while the request is handled, write on while the output buffer is non-empty, read back on in `evhttp_send_done`). `IoWatch` is libevent's two non-persistent events on one fd; the connection re-arms READ at the end of each read callback while it is in a reading state and re-arms WRITE after each partial write. A re-arm is an ADD/MOD, which re-evaluates readiness, so data or space that remains is reported again on the next poll: level behaviour without a spin (an idle writable socket is never armed). Two closures (`on_read`, `on_write`), each `Box<dyn FnMut(i32) + Send>` capturing `Arc<SessionWeak>` + `ConnId`, replace r3's single `(i32, Ready)` closure. The listener stays an `FdWatch` (persistent READ), as B94's W2 did for the session `BoundSocket` (2f1ac9b1). Costs: one DEL+ADD pair of `epoll_ctl` per readiness, irrelevant for RPC traffic. The pump timer (r3 1.2 item 13) is still needed: bytes already in the user-space input buffer do not make the socket readable again.

**Remaining change RW-31d needs in timer_ev.rs: none.** `IoWatch`, `IoWatch::new`, `set_armed`, `IO_READ`, `IO_WRITE` are `pub(crate)` (timer_ev.rs:530-531, 1068-1085), and the test hooks `registered_for_test`/`bridge_for_test` exist (1086-1099). RW-31b2 has no remaining scope; it should be closed as delivered by RW-31c W3 (B94, D-10030) — an OWNER call, since D-19048 created the unit. The tests r3 wanted (writable delivered, no spin when not armed, re-arm after none delivers again) map onto `tests/rw31c_bridge_io.rs` (5 tests, fdd97c87); any missing case is added there as a test-only change inside RW-31d S2.

Extra rule the drop review needs (not in r3): `remove_source` drops a source's closures **under the bridge `state` lock** (timer_ev.rs:809-811). A connection or listener closure must therefore own nothing whose `Drop` calls into the bridge (no `FdWatch`, `IoWatch` or timer); r3's closures capture only `Arc<SessionWeak>` and `ConnId`, which is fine, but the rule must be written down (R6) or a later edit deadlocks.

## 3. Q12: getaddrinfo

Search of `crates/` at bef0bea9 (`grep -rn "getaddrinfo\|ToSocketAddrs\|to_socket_addrs\|lookup_host"`):
- announcer_udp.rs:1781-1846: Transmission's own `tr_announcer_udp` DNS lookup, open-coded `libc::getaddrinfo` (1808) + an `AddrinfoUniq` guard (1829-1836); returns one `tr_socket_address`, rejects v4-mapped results, logs. Not callable as a wrapper.
- tr_dht.rs:1406-1469: DHT bootstrap lookup, open-coded `getaddrinfo` (1425), walk, `freeaddrinfo` (1469); pushes into a node list. Not callable as a wrapper.
- sys_net.rs: carries evutil.c as `//|` lines (including `evutil_getaddrinfo` at sys_net.rs:1595 = evutil.c:1385, and `evutil_freeaddrinfo` at 1786 = evutil.c:1576) but has **no Rust code** for them: sys_net.rs:2976 `[no-equivalent: evutil.c 462-2765: ...not ported]`. net.rs ports only `evutil_inet_ntop/pton/parse_sockaddr_port` (net.rs:4528 ff.).
- No `std::net::ToSocketAddrs` use; no `dns-lookup`/`nix` in Cargo.lock (only `socket2`); `CPlain::zeroed()` already covers `libc::addrinfo` (sys_net.rs:181), so `hints` needs no new unsafe either way.

**Answer: no reusable wrapper exists; add `sys_getaddrinfo` in sys_net.rs (+3 unsafe: the `getaddrinfo` call, the read of the first result's `ai_addr`, `freeaddrinfo`).** Form (D-695): the Rust goes under the existing `//| evutil_getaddrinfo` lines at sys_net.rs:1595 ff. (native branch) and under `//| evutil_freeaddrinfo` at 1786 ff., and the `[no-equivalent: evutil.c 462-2765]` marker at 2976 is split around the ported ranges. r3's "appended as a new function at the end of sys_net.rs" (Q12 (a)) does not fit the file's existing 1:1 layout. The +3 recount at S1 stays.

## 4. Line numbers at bef0bea9 (for the stages)

rpc_server.rs: lines up to ~1037 are unchanged; after ~1181 the shift from r3 (1c022e10) is **+20**, not "~+16".

| What | r3 | bef0bea9 |
|---|---|---|
| `weak_count_for_test` | ~443 | 317 |
| `EvState` | 552-556 | 551-556 |
| `SessionWeak` + Send/Sync | 572-577 | 572-577 (unsafe 575, 577) |
| `ReplyToken` | 588-593 | 588-593 (`server()` ~597) |
| `debug_assert_session_thread` | 613 | 606 (unsafe 613) |
| `GencbArg` | 622-626 | 622-626 |
| `EvState` init in `Inner::new` | 644 | 644 |
| `reply_token` / `invalidate_replies` | 662 / — | 662 / 666 |
| `session_id` unsafe, `run_in_session` | 672, 676-691 | 672, 676-691 (unsafe 680) |
| `use ...evhttp_unique_ptr`, `use tr_libevent_sys::*` | 728, 767 | 728, 767 |
| `EvRequest` + methods | 1037-1146 | 1038-1147 (has_connection 1045, peer 1051, add_header 1067, input_header 1081, command 1096, uri 1101, host 1111, body 1122, reply 1142) |
| `EvBuf` | 1149-1168 | 1149-1170 |
| `simple_response_body` | ~1183 | 1184 (private `fn`) |
| `EvBuf::new()` null branches | 1217, 1291 | 1237, 1308 |
| Method compares GET/POST/OPTIONS | 1363, 1536, 1847 | 1383, 1556, 1867 |
| `handle_rpc_from_json` (token, closure) | 1494-1529 | 1514 (token 1520, closure 1521-1545) |
| `handle_request` trampoline, GencbArg cast | 1759-1791, 1786 | 1779, 1806 |
| `Server: Transmission` | 1806 | 1827 |
| `bindUnixSocket` (unsafe lines) | 2000-2075 (2015, 2020, 2035, 2046, 2059, 2071) | 2023 (2035, 2040, 2055, 2066, 2079, 2091) |
| retry `timerMaker` | 2091 | 2111 |
| `tr_evhttp_bind_socket` / `evhttp_bind_socket` | 2126-2178 / 2177 | 2146 / 2197 |
| `start_server` (`event_base`, `evhttp_new`, allowed methods, binds, free on failure, `set_gencb`) | 2197-2286 | 2204 (2217, 2220, 2228, 2245/2248, 2259, 2297-2305) |
| `stop_server` (`unique_lock`, `Box::from_raw`, `unlink`) | 2308-2346 | 2325 (2328, 2356, 2366) |
| `restart_server`, `set_enabled` | — | 2386, 2437 |
| `tr_rpc_server::new`, `start` | — | 2607, 2748 |
| `Drop for tr_rpc_server` (Q11 entry) | 2735-2743 | 2755-2764 |
| `http_test_seam` (helpers to rewrite; 3 unsafe) | — | 2766-2818 (unsafe 2775, 2781, 2816) |
| bug21 `bind_unix_socket_rejects_an_over_long_path` | 2797 | 2872 |
| rw23: `bare_inner`, `construction_starts_nothing`, reply-token tests, `ev_request_...`, `the_trampoline_...`, `ev_buf_...` | 2836-2908 | 2897, 2902, 2913/2922/2931, 2959, 2964, 2969 ("evbuffer_new returned null" 2970) |

session.rs: `rpcNotify` 2959-2970 (BUG-89 Mutex copy 2965); `rpc_func_` field 3724; `tr_sessionInitWithRPCCallback` 4874; `closeImplPart1` **6705**, `(*this).rpc_server_ = None;` **6714** (r3: 6661/6670); `tr_sessionClose` 6850 (posts at 6866-6870); `tr_sessionSetRPCCallback` 7721; `new_with_rpc_func` 8316; server creation 8428 (r3: 8351); `SessionPtr` 1922. session_thread.rs: `Drop for tr_session_thread_impl` 500-533 (join 532).

timer_ev.rs (r3 cited RW-31b lines that no longer exist): `ev_ctl` 503-518; `SourceKind`/`IoSource` 525-548; `for_base` 635-668; `wait_not_running` 677-683; `add_source` 771-795; `remove_source` 797-818; `add_io`/`set_armed`/`sync_io` 823-871; `dispatch_ready` 894-965 (Fd re-register 962); `run_io` 969-1003; `release_base` 1025-1036; `FdWatch` 1045-1064; `IoWatch` 1068-1105.

rpcimpl.rs (RW-31d-U): alias 34; `Pending` 206-212 (`session` 208); **`torrentRenamePath` `AssertSend` 1267 (new since r3)**; `add_torrent_idle_data` 1423 (r3 1421); torrent-add-by-URL `owned_done(d, onMetadataFetched)` 1587 (the caller that gets the narrowed `AssertSend`); other `owned_done` callers 1325, 1388; `sessionClose` 2171, `SyncFn::Notify(sessionClose)` 2207 (r3 2205); `owned_done` 2223-2225 (r3 2221-2223); batch closure 2328 (r3 "port :2354"). Test files (same 10, `git grep -l tr_rpc_request_exec`): rpc_test.rs 44, 123, 1741-1748 (literal `session: this.session_` 1745), 1767, 2087; bug85 18; bug86 444, 493, 565 (r3 442/491/563); phase6 55 (r3 53); rs06 16; rs07b_sitename 15; rs07b_trackerstats 19; rw18 732 (r3 730); rw22 18; uns18 16.

## 5. Other risks on this base

1. **Flush-in-Drop vs BUG-89's `rpc_func_` Mutex: no interaction.** The flush writes bytes only; it never calls `rpcNotify`. `rpcNotify` copies the pair and releases the lock before the callback (session.rs:2965-2970), so no path holds `rpc_func_` across `closeImplPart1`. `closeImplPart1` runs from the session thread's work queue, which is drained out of its mutex before the closures run (session_thread.rs:701), and libevent runs callbacks without the base lock, so the up-to-1-s flush blocks no lock. In W22 the RPC callback (which wakes `tr_sessionClose`) runs inside the handler before the reply closure; the eager write then puts the 200 in the kernel before the queued `closeImplPart1` runs (rw31d_web_listener.rs:747-805). Sound.
2. **Drop off the session thread.** `stop_server`'s own comment (rpc_server.rs:2355) allows a drop "after the join (server destroyed with the session)". If that path ever runs, a flush there would block a non-session thread and drop `IoWatch`es after `release_base`, breaking R2. Required: `flush_for_close` runs only when `session` is non-null, a server is running **and** the caller is on the session thread (`am_in_session_thread`); otherwise it is skipped (and the `debug_assert` on the dropping thread fires in debug builds).
3. **Closure drop under the bridge lock** (sec. 2): add R6.
4. **Cross-thread drop of `ReplyToken` (R1)**: unchanged and sound; the reply closure now also moves across threads only inside `Pending` (web fetch, `LeakUnrun`) or the stack. With RW-31d-U removing the 1267 `AssertSend`, the rename path's `ManuallyDrop` leak must be kept (a reply dropped unrun with the torrent gone still leaks, as today).
5. **`rw13a` hang (D-19029 (5))**: no RW-31d code is on the peer path; the new risk is only through the shared bridge (one more `IoWatch` user). Add `tests/rw31c_bridge_io.rs` and `tests/rw31c_peer_io.rs` to the S6 loop set next to the rw13a group, so a bridge regression shows up where D-19029 (5) watches.
6. **Seam helpers must not pass vacuously** (phase1-notes:76): `request_without_connection()` must build an `EvRequest` on a bare `Inner` for an unknown `ConnId`, assert `has_connection() == false`, `peer() == None` and that `reply()` writes nothing, then return `None` (the test asserts `.is_none()`, rpc_server.rs:2960); `dispatch_request_without_connection()` must run `handle_request` for a closed or stale-`seq` request and assert no bytes; `has_no_listener`/`has_no_request_handler` both read `ev.http.is_none()`; `new_buf`/`buf_len` become `Some(EvBuf(Vec::new()))`/`len()`. The seam's 3 unsafe lines (2775, 2781, 2816) go with the helper bodies: same −3 as r3 counted, at different lines.
7. **Unsafe arithmetic on this base**: 1813 − 42 + 3 = **1774** after RW-31d (r3: 1732); RW-31d-U then −1 → 1773 (or 0 if the OWNER keeps the 1267 `AssertSend`).
8. **G0 ignored count**: D-19048 says G0 shows 13 ignored until S4 (C90 gate: 2132/0/13); r3's "+1" matches; S4 returns it to 12.

## Required changes (r4)

1. **Q7 (N1):** replace sec. 5.1 "each is adapted" by "test bodies unmodified; S3 rewrites only the seven `http_test_seam` helpers (rpc_server.rs:2766-2818) with the stronger checks of 5.1 as asserts inside them" (sec. 5 item 6 here); drop the 1.1 row "2797-2908 adapted", the S3 bullet and Q7 (a)/(b); sec. 6 test unsafe lines become 2775, 2781, 2816.
2. **RW-31b2 (N2):** rewrite sec. 2, 2.1, S0 and Q1: connections use `IoWatch` (one-shot READ/WRITE, re-armed by the state machine), the listener an `FdWatch`; no timer_ev.rs change; ask the OWNER to close RW-31b2 as delivered by RW-31c W3 (D-10030), with the missing interest tests (if any) added to `rw31c_bridge_io.rs` as test-only adds in S2.
3. **RW-31d-U site list (N3):** add rpcimpl.rs:1267 (`torrentRenamePath` `AssertSend`, UNS-07b), removed once `Pending` is `Send`, keeping the `ManuallyDrop` leak; state the delta as −1 (or why it is kept), and tell the OWNER that this differs from D-19048's "delta 0".
4. **Q11/BUG-89 clean-up (N4):** delete Q11 (b), the session.rs ordering bullets of 3.1 and the "if S4 runs before BUG-89" clause; record BUG-89 as on the base (D-19051 (c), session.rs:3724, 8316-8365).
5. **Q12 (N5):** record the reuse search (sec. 3) and place `sys_getaddrinfo`/its free under the existing `//| evutil_getaddrinfo` (sys_net.rs:1595) and `//| evutil_freeaddrinfo` (1786) lines, splitting the `[no-equivalent: evutil.c 462-2765]` marker at 2976; `hints` via a struct literal or the existing `CPlain::zeroed()` (no new unsafe).
6. **BUG-90 text (N6):** `simple_response_body` stays private (rpc_server.rs:1184); `bug90_regress.rs` is black-box; fix r3:33, 71, 112.
7. **Stacks (N7):** name how the 90 S6 hang loops capture stacks inside the container without `SYS_PTRACE`/gdb, and put it to the OWNER before S3 (coord-93 gotcha).
8. **D-695 scope (N8):** move Q9 from "COORD ruling, moot" to the OWNER questions: confirm that the connection/server state machine may be own design under RULEBOOK-OPS:71, or port `evhttp_get_request_connection`/`evhttp_read_cb`/`evhttp_write_cb`/`evhttp_send_done`/`evhttp_connection_done` 1:1 as well.
9. **Session-thread guard:** `flush_for_close` only on the session thread (sec. 5 item 2).
10. **R6:** watch closures own no bridge object (their drop runs under the bridge `state` lock, timer_ev.rs:809-811).
11. **Loop set:** add `rw31c_bridge_io` and `rw31c_peer_io` to the S6 hang loops beside the rw13a group.
12. **Re-anchor** every line number and the unsafe baseline to the phase-2 base (sec. 4 table; TOTAL 1813 → 1774 expected), and name the phase-2 base commit (C90 on `port` / bef0bea9 or its successor) instead of "the C90-T head".
