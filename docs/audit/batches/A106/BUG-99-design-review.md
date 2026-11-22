# BUG-99 design review (106-RD99)

Reviewer 106-RD99 (read only, no build). Subject: docs/audit/batches/A106/BUG-99-design.md at A106-D99 ea18f6fd.
Code: 15212a09 (the worktree's crates/ tree is identical). Upstream: upstream/libtransmission (4.1.4).

**Verdict: ACCEPT WITH CHANGES.** The bug, its reach, the port-only verdict and the fix (`drop((*this).ip_cache_.take())`
after `udp_core_ = None`, session.rs:6449, both exits, DEV session.617) are right. The test's claimed base determinism
is wrong (M1), and the list of new `None` readers is incomplete (M2).

## 1. Reach and port-only verdict: confirmed

- Field drop order: `web_` (3327) and `web_mediator_` (3328) drop before `ip_cache_` (3330); `session_thread_` (3370)
  drops last. This matches upstream session.h (`ip_cache_` 1456 is declared before `web_` 1460, and
  `session_thread_` 1356 is declared first).
- Deadline exit: closeImplPart2 falls through at 6427 while `try_shutdown()` (ip_cache.rs:577-595) is still false, so
  `is_updating_` is YES.
- After `set_value` (6452), the closer runs `Box::from_raw` (6503) and then `tr_web::drop` (web.rs:802-810).
- On the curl thread, `deadline_reached` leads to `end(TimedOut)` (616-619), then `complete` (559-562), then
  `WebMediator::run` (session.rs:4062-4071). That call is a post to the live session thread.
- On the session thread, the posted closure runs `w.upgrade()` (ip_cache.rs:720) in parallel with the closer's drop
  of the `Rc`. Nothing orders the two sides.
- Port-only: upstream's `weak.lock()` (ip-cache.cc:258) and the `shared_ptr` reset are atomic.
- The X5 addition (the upkeep-timer closures' `rc::Weak` drops on the closer, ip_cache.rs:523-528) is right and is
  covered by the same fix.
- Production reach needs `timeout_secs` below about 11: the web deadline is 10 s, the curl loop runs at 1 s, and the
  default is 15 (daemon.rs:100). daemon.rs:856 (`tr_sessionClose(session, 1)`) and the tests reach it. I agree.

## 2. After the take: every remaining toucher of `ip_cache_`

The take runs on the session thread inside save_timer_'s callback. The strong count is 1 at that point: every other
`Rc` clone (session.rs:5154/5164, the done closure's `ptr`) is transient and on this same thread. The count therefore
reaches 0 there, and `drop_in_place` runs there.

| toucher | where | outcome after the fix |
|---|---|---|
| upkeep timer callbacks (`weak.upgrade()`) | ip_cache.rs:523-528 | Stopped by `try_shutdown` (580-583) on every Part2 tick, then freed inside the take on the loop thread. They cannot fire. Their `Weak` drops happen on the session thread. Safe. |
| the queued done closure | ip_cache.rs:715-723 | Runs on the session thread during the closer's `web_` drop: `upgrade()` returns None, then `drop(w)` frees the RcBox on the same thread. If the closure is dropped unrun (a registry miss, DEV session.616), `LeakUnrun` forgets the `Weak` (web.rs:80-84). Safe. |
| announcer late done closures (`set_global_address`) | announcer.rs:2628, gated at 3416/3564 | `announcer_` is None since 6441, so the gate blocks them. Not reached. |
| announcer request build (`global_address`) | announcer_http.rs:464/484 | The announcer is gone (6441). Not reached. |
| peers (`global_address`/`bind_address`) | peer_msgs.rs:3003-3025, net.rs:1824 | `peer_mgr_` is gone (6446). Not reached. |
| udp core | tr_udp.rs:504/583/732 | `udp_core_` drops at 6449, before the take. Not reached. |
| lpd, dht, bound sockets, rpc_server | session.rs:462/685/3996/4016/5078 | Gone in Part1 (6340-6346). Not reached. |
| curl thread during `web_`'s drop | web.rs:616-619, start of queued tasks | Reads `bind_v4`/`bind_v6` pre-read at fetch time (DEV web.611). It never calls `bind_address`. Not reached. |
| **`tr_rpc_request_exec`** (embedder API, not rpc_server) racing the close: blocklist-update, port-test, and so on | rpcimpl.rs:1357/1416/1624 -> session.rs:2749 -> web.rs:746 `med.bind_address_V4()` -> session.rs:4234 `expect` | **Panics on the session thread.** Upstream returns at web.cc:250 before any mediator read. Closed by the Q1 change (sec. 7). |
| **`tr_sessionFetch`** after Part2 | session.rs:4092 -> the same chain | Panics, as the design says. Closed by Q1 too. |
| **`tr_sessionSet` with a changed bind address** racing the close | session.rs:5154/5164 `.clone().expect("ip_cache_")` | **Panics.** Upstream calls `update_addr` on the still-live cache, and its fetch is dropped at web.cc:250. This is a contract violation (an API call racing `tr_sessionClose`, which upstream frees too). The design does not list it. See M2. |
| BUG-100's X1/X7 (reads of the session during its drop) | session.rs:6503 | Do not touch `ip_cache_` any more. Unchanged otherwise. |

## 3. Order of effects vs upstream

- Upstream: Part2, then `set_value`, then on the closer `~tr_web` (join; the closure is posted), then the
  `ip_cache_` reset. If `lock()` won, `on_response_ip_query` runs on the session thread: the "Couldn't obtain global"
  debug line, then `unset_global_addr`, then `set_interval` on a stopped timer (no restart). `~tr_ip_cache` then runs on
  whichever thread drops last.
- Port after the fix: `~tr_ip_cache` runs at the end of Part2 on the session thread, before `set_value`. The
  "Destructed while some global IP queries were pending." line moves ahead of the web shutdown. The late response is
  never applied, and the "Couldn't obtain" line is never logged.
- The only observable differences are the order of debug log lines and one debug line that is absent, during
  destruction. No user callback, no RPC reply and no timer is affected.
- Non-deadline exit: all types are ABORT, so no log line and no pending closure. The take only moves the drop to the
  session thread.
- I agree with the design's sec. 3.

## 4. Timers: thread, BUG-98, BUG-95

- The two upkeep EvTimers are now freed on the loop thread, inside another timer's (save_timer_) callback, before
  `set_value`. Before the fix they were freed on the closer, off-loop.
- Their own callbacks cannot be running at that point: the loop is single-threaded and they are stopped. A
  drop-waits-for-own-running-callback path (BUG-83, and BUG-98's D3 pre-disarm) therefore cannot self-wait.
- This removes one off-loop timer drop, so it adds no BUG-98 window.
- **BUG-98 design row 6** (A106-D98 BUG-98-design.md, the "timer drops on the tr_sessionClose caller thread ...
  `ip_cache_`" row) must drop `ip_cache_` from that row once BUG-99 lands (S2).
- **BUG-95 row 5:** clause (c) becomes true on both exits only with this fix, as the design says. The order
  BUG-99 before BUG-95 row 5 is right.
- The construction-window part (the `Rc`, the `Weak`s and the armed 30 min timers are created on the init caller
  thread at session.rs:8086) stays with BUG-98 and BUG-95 clauses (a) and (b). It is not changed here.

## 5. Test (bug99_regress)

- **The base failure is not deterministic (M1).**
  - On the base, the session thread can wake and `upgrade()` before the closer's `Rc` drop. That happens a few µs
    after the curl join returns, and it is comparable to the post wake-up.
  - `on_response_ip_query` then holds `ptr` across the closer's decrement. The final `drop_in_place`, and so
    `Redirect::drop`, then runs on the **session** thread, and `drop_thread == sid` passes on the base.
  - The design's "fails 100%" is therefore false.
  - Fix: before calling the original done function, the wrapper waits (bounded, about 5 s) for `probe.dropped`, then
    yields a short grace (about 50 ms) so the closer finishes its implicit weak release.
    - On the base, the closer then always drops first: the primary assertion and `cache_gone_at_done` both fail
      deterministically.
    - After the fix, `dropped` is already true (it was set in Part2, earlier on the same thread), so the wait costs
      nothing.
  - The base run can still show the weak-count race under ASan. Record that the base evidence is the assertion
    panic.
- **Keep the accepted `TcpStream` alive until after `tr_sessionClose`.** If it drops, curl sees EOF, the closure
  runs before the deadline (one service per family means no retry), and the exit is a non-deadline one. The
  `took >= 900 ms` check would then catch it as a false failure.
- **"No outbound network" is not shown (S1).** The SessionTest init runs `setSettings` with force, then `update_addr`
  (session.rs:5150-5166). When a route exists, that fetches IPQueryServices. Either state the container's network
  mode or say this belongs to the fixture, not to the test. The init cache's in-flight query after the `replace` is
  harmless: its `Weak` is dead, on the session thread.
- Otherwise race-free after the fix:
  - `dropped` and `done_thread` are written on one thread in program order.
  - The closure is posted before the curl join returns, and the `session_thread_` drop drains it, so
    `done_thread == sid` holds when `tr_sessionClose` returns.
- Hang loops: it fits. It is about 1.1 s, uses an ephemeral port and is safe in parallel. The row
  `bug99_regress|libtransmission|tests::bug99_regress|--lib|15|8|` is fine.

## 6. Upstream residue (UPSTREAM_BUGS row: latent, not reachable)

The residue is real and latent. Proposed row text:

> kind: latent use-after-destroy.
>
> - Where: `~tr_session` (session.cc:1533 `delete session`) resets `ip_cache_` (session.h:1456) on the caller thread
>   after `web_` (1460) is destroyed. A late ip-query done lambda (ip-cache.cc:256-262) can win `weak.lock()` on the
>   still-running session thread.
> - What it touches: `on_response_ip_query` (321 ff.) then runs during `~tr_session`.
> - Condition: only when `++ix_service < size(IPQueryServices[type])` (351-353). That retry calls
>   `update_global_addr` -> `mediator_.fetch` (268) -> `session_.fetch` on the destroyed `web_`, through
>   `ip_cache_mediator_` (session.h:1455), which the caller destroys right after `ip_cache_`.
> - Not reachable in 4.1.4: IPQueryServices has one URL per family (ip-cache.cc:39-40). Status: translated as is; the
>   port's BUG-99 drop makes it unreachable in the port.

## 7. OWNER Q1 ruling: exact lines

- Upstream web.cc:246-257, `Impl::fetch`:
  - 248 takes `tasks_mutex_`.
  - **250-253: `if (deadline_exists()) return;`** comes before any mediator use.
  - The mediator is read only later, on the curl thread: `Task::bind_address` (349-362, called at 632) and
    `proxyUrl` (647).
- Port web.rs:740-753, `tr_web::fetch`:
  - **745-746** read `med.proxyUrl()`, `med.bind_address_V4()` and `med.bind_address_V6()` (DEV web.611, BUG-15a).
  - 747 parses the URL.
  - 749 takes the lock.
  - **750-753** run the deadline check.
- Change: insert `if shared.deadline_exists() { return; }` (atomic, web.rs:290) at the head of `fetch`, before 745.
  - Keep the locked check at 750 as the authoritative one.
  - Keep the reads on the caller thread, after the new check. **Do not move them to the curl thread.** During
    `web_`'s drop the curl thread can start queued tasks, and it would then call `bind_address` on a `None`
    `ip_cache_`, a cross-thread read.
  - Add a line to DEV web.611 for the early return.
  - The dropped `options` behave as at 750 today: the done function is dropped unrun on the caller thread, and
    `LeakUnrun` leaks its state.
- This closes the `tr_sessionFetch` and `tr_rpc_request_exec` rows of sec. 2. It sits outside BUG-99's lines and can
  be its own small unit, landing with or after BUG-99.

## Must-fix

- **M1.** Make the test's base failure deterministic: the wrapper waits for `probe.dropped` (bounded), plus a short
  grace, before calling the original. Keep the accepted stream open until after the close. Correct the "fails 100%"
  text.
- **M2.** Complete the "New None readers" list and the DEV session.617 row:
  - `tr_sessionSet` bind-address change: session.rs:5154/5164. It panics on contract violation; upstream is benign.
  - `tr_rpc_request_exec` fetch paths: rpcimpl.rs:1357/1416/1624 via web.rs:746.
  - The fetch family is closed by Q1 (sec. 7). For setSettings, either name it as an accepted panic on a
    contract-violating call, or make 5154/5164 `if let Some(..)`. That is the COORD's call; it must not stay unlisted.

## Should-fix

- **S1.** The "no outbound network" claim (sec. 5).
- **S2.** Cross-note to BUG-98 row 6 (sec. 4).
- **S3.** Use the sec. 6 residue text, which names `ip_cache_mediator_` and the exact condition, for the UPSTREAM_BUGS
  row.

## Appendix: re-review of the A106-C99 additions (OWNER-ordered)

Commits: 2ba105e8, 9f368118, 69d2244c and b2025159 on A106-C99, all unbuilt. Read only. The large closeImplPart1/2
`unsafe { }` re-wrapping in the same diff is the inherited RS-01 lint flip and was not reviewed here.

**Verdict: ACCEPT WITH ONE MUST-FIX (A1).** The logic is right. The `//|` placement breaks line-check.

- **Fallbacks vs upstream (b2025159).**
  - `bind_address` v4: `None` -> `from_string(settings_.bind_address_ipv4)` if it parses and has the right family,
    else `any(AF_INET)`. This is exactly ip-cache.cc:197-205 with the mediator's
    `settings_bind_addr` (session.h:339, port session.rs:794-802). The upstream function holds no cached state, so the
    result is identical, not an interpretation.
  - The v6 branch goes through `source_address`, so it gets the right-family settings value or `any(AF_INET6)`, as
    session.cc:448-455 does when the source address is unknown.
  - `source_address` -> `None` and `has_ip_protocol` -> `true` are the cache's initial values (ip-cache.h:133 and
    :142). A live upstream cache could hold a learned value: a source address, or `has_ip_protocol_` false after a
    failed probe. These two are therefore "fresh cache" answers, not "this cache's" answers.
  - That difference is reachable only by an API call racing `tr_sessionClose`. `has_ip_protocol`'s only callers are
    tr_udp.rs:492/569 (a `udp_core_` rebuilt by such a late `setSettings`). It is acceptable under OWNER ruling (a);
    the DEV text should say "initial value" (A3).
- **No reachable `expect` left after the take.** I checked each remaining hit:
  - 2635 `global_address`: its callers are announcer_http.rs:464/484, peer_msgs.rs:3003/3023 and peer_mgr. Their owner
    objects (`announcer_`, `peer_mgr_`) are reset in Part2 before the take. Class G is right.
  - 2645 `set_global_address`: its only caller is announcer.rs:2628, gated on `announcer_.is_some()` (3416/3564).
    Class G is right.
  - 6411 (Part1) and 6475 (the Part2 condition): T is right. In the final tick save_timer_ is taken and stopped
    before the take, so Part2 cannot run again.
- **setSettings (69d2244c).** The `if let Some` at 5155/5165 matches upstream's effect: upstream's `update_addr` on a
  live cache with ABORT, then the fetch is refused at web.cc:250. It is fine.
- **web.rs early return (9f368118).** The lockless `deadline_exists()` (an atomic) at the head, with the locked check
  kept, is right and closes `tr_sessionFetch` and the rpcimpl.rs:1357/1416/1624 paths. The mediator reads stay on the
  caller thread. The dropped done function behaves as before (`LeakUnrun`).
- **Tests.**
  - bug99_regress (2ba105e8): the wait on `dropped` plus the 50 ms grace makes the base failure deterministic, and
    after the fix it costs nothing. The accepted stream is held. Sound.
  - Getter tests: take and restore run inside one session-thread closure, so no timer or closure can interleave.
    `catch_unwind` restores the cache on the base panic. Sound, and each fails on base through `expect`.
  - Only nit: `bug99_bind_address_after_take_follows_settings` restores `bind_address_ipv4` to an empty `Vec`
    instead of the saved original (A2).
  - bug99_web_fetch_regress: on base the `proxyUrl` read panics on the test thread, and the web is joined on unwind.
    After the fix there are zero reads and no done call. Sound.

### Must-fix

- **A1.** session.rs:2620, 2657, 4239-4240 add new `//|` lines quoting ip-cache.h and ip-cache.cc, with
  `(ip-cache.h:142)`-style trailers, inside session.rs's session.h and session.cc sections.
  - format-files.md:13 says the line checker compares `//|` lines in order against the upstream file, and no `//|`
    line may be added.
  - session.rs is a line-checked file (C104-R-linecheck.log: "OK crates/libtransmission/src/session.rs").
  - These lines will fail line-check. Make them plain `//` comments under the `[deviation: session.617]` tag, for
    example `// upstream ip-cache.h:142: array_ip_t<bool> has_ip_protocol_ = { true, true };`.

### Should-fix

- **A2.** Save and restore the original `bind_address_ipv4` in the bind test.
- **A3.** In the DEV session.617 text, call the `has_ip_protocol` and `source_address` fallbacks "the cache's initial
  value".
- **A4.** web.rs is `//@ rewritten-from` and had no `//|` lines before. Its 6 new `//|` lines (746-751) are not
  line-checked, but they are the only markers in a rewrite file. Prefer a plain
  `// upstream web.cc:248-253: ...` comment, as the file's other upstream references are written.
