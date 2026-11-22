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

No open row. OPEN-1 is closed (OWNER ruling (a)): `has_ip_protocol` (session.rs:2615), `source_address` (2652) and the v4 branch of
`bind_address` (4231) take `if let Some` / `match` on `ip_cache_` instead of `expect`, each returning what upstream's cache answers when it holds
no data, explained in a plain comment above the fallback (not a `//|` line), tagged `[deviation: session.617]`. No guard in setSettings. Line numbers in the table above
predate this change (the take is now session.rs:6511).

| getter | fallback | upstream |
|---|---|---|
| `has_ip_protocol` | `true` | ip-cache.h:142 `has_ip_protocol_ = { true, true }` |
| `source_address` | `None` | ip-cache.h:133 `source_addr_` (`std::optional`, never set), returned by `source_addr()` ip-cache.h:72-77 |
| `bind_address` v4 | `from_string(settings_.bind_address_ipv4)` if valid and the right family, else `any(AF_INET)` | the cache stores nothing for it; ip-cache.cc:201-205 computes it from `mediator_.settings_bind_addr`, which is `session_.settings_.bind_address_ipv4` (session.h:339); the same computation on the session settings. v6 branch is session code and goes through `source_address` (None) |

Tests (src/tests/bug99_regress.rs): `bug99_has_ip_protocol_after_take_is_true`, `bug99_source_address_after_take_is_none`,
`bug99_bind_address_after_take_follows_settings` (take the cache on the session thread, assert the fallback, put it back).

Grep (`grep -n "ip_cache_" crates/libtransmission/src/session.rs | grep "expect\|unwrap"`):

```
2635:return self.ip_cache_.as_ref().expect("ip_cache_").global_addr(r#type);
2645:return self.ip_cache_.as_ref().expect("ip_cache_").set_global_addr(addr);
6411:    let _ = unsafe { (*this).ip_cache_.as_ref().expect("ip_cache_").try_shutdown() };
6475:        || !unsafe { (*this).ip_cache_.as_ref().expect("ip_cache_").try_shutdown() })
```

Remaining hits: 2635 `global_address` and 2645 `set_global_address` are class G (rows 7, 8: their callers, announcer_/peer_mgr_, are gone before the
take, so no caller exists after it); 6411 and 6475 are class T (rows 1, 2: before the take). None is reachable from setSettings.

Evidence status: unbuilt (no heavy slot at commit time); the evidence set is pending.
