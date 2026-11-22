# BUG-99: every reader of `ip_cache_` after the take (worker 106-C99)

Code: branch A106-C99 (take at session.rs closeImplPart2, DEV session.617). Line numbers are of this branch.
Classes: **T** = runs on the session thread before the take (closeImplPart1/Part2 ticks, still `Some`); **W** = reached only through
`tr_web::fetch`, which now returns at `deadline_exists()` before any mediator read (web.rs, web.cc:250-253); **S** = `if let Some`,
no panic; **G** = the owner object that reads is already gone (reset/dropped earlier in closeImplPart1/Part2, so no caller exists);
**OPEN** = none of T/W/S, still `expect`s on a `None` cache after the take.

| # | reader | file:line | class | why safe after the take |
|---|---|---|---|---|
| 1 | `try_shutdown()` in closeImplPart1 | session.rs:6397 | T | session thread, before the first Part2 tick, cache is `Some` |
| 2 | `try_shutdown()` in closeImplPart2 condition | session.rs:6461 | T | session thread, evaluated before the take on the same tick; the take is the last cache access of the final tick and the timer is reset after it |
| 3 | `take()` itself | session.rs:6497 | T | the drop point |
| 4 | `update_addr` (v4) in setSettings | session.rs:5155 | S | `if let Some` (this change) |
| 5 | `update_addr` (v6) in setSettings | session.rs:5165 | S | `if let Some` (this change) |
| 6 | `has_ip_protocol` | session.rs:2619; callers tr_udp.rs:492/569 | G | callers are `udp_core_` code; `udp_core_ = None` runs before the take (Part2); also the setSettings rebuild (see OPEN-1) |
| 7 | `global_address` | session.rs:2633; callers announcer_http.rs:464/484, peer_msgs.rs:3003/3023, peer_mgr.rs:2408 | G | announcer_ reset (Part2), peer_mgr_ reset (Part2) before the take |
| 8 | `set_global_address` | session.rs:2643; caller announcer.rs:2628 | G | announce done closures are gated on `announcer_` (announcer.rs 3416/3564), which is `None` before the take |
| 9 | `source_address` | session.rs:2654; callers tr_udp.rs:732, session.rs:4245 | G / OPEN-1 | tr_udp.rs: `udp_core_` gone before the take; session.rs:4245 is inside `bind_address` (row 10) |
| 10 | `bind_address` (v4: `ip_cache_.expect`) | session.rs:4234; callers session.rs:462 (port forwarding mediator), 685 (lpd mediator), 3996/4016 (`WebMediator::bind_address_V4/V6`), net.rs:1824, peer_msgs.rs:3005/3025, tr_udp.rs:504/583, tr_lpd.rs:919/938, session.rs:5078 | W / G / OPEN-1 | `WebMediator::bind_address_V4/V6` (3996/4016): only from `tr_web::fetch`, guarded (W). port forwarding, lpd, dht: dropped in Part1 (G). net.rs:1824, peer_msgs: `peer_mgr_` gone (G). tr_udp.rs: `udp_core_` gone (G). session.rs:5078 (`rebind_listener`): OPEN-1 |
| 11 | `tr_sessionFetch` / `tr_session::fetch` | session.rs:2749 -> web.rs fetch | W | web early return; the mediator is never read; the fetch (and its done function) is dropped, as the existing locked check does |
| 12 | `tr_rpc_request_exec` blocklist-update / port-test (rpcimpl.rs:1357/1416/1624) | -> session.rs:2749 | W | same chain as row 11 |
| 13 | test code: announcer_http.rs:1479 (`Uns03AnnounceUrlTest`), tests/bug99_regress.rs:91, tests/ip_cache_test.rs (own field `IPCacheTest::ip_cache_`) | - | n/a | live session, not after close |
| 14 | construction | session.rs:8108/8135 | n/a | init |

## OPEN

**OPEN-1: `tr_sessionSet` / `setSettings` with a changed port or bind address, called after closeImplPart2 took the cache.**
`rebind_listener` (session.rs:5076, called at 5222 and 5235) reads `bind_address(family)` -> session.rs:4234 `expect("ip_cache_")`
(and for v6 `source_address` 4245 -> 2654 `expect`); the `udp_core_` rebuild at session.rs:5280 (`tr_udp_core::new`) reads
`has_ip_protocol` (2619, `expect`) and `bind_address`. After the take these `expect`s panic on `None`. Reached by an embedder API
call (or an RPC `session-set`) that races `tr_sessionClose`: a contract violation upstream too (upstream frees the session), but there it does not
panic while the session object is alive. Not one of T/W/S; no fix invented here (it needs a ruling: e.g. `if let Some` in the four
`tr_session` readers 2619/2633/2643/2654 plus 4234, or a closing flag checked in setSettings).
