# UNS-14 rest (ip_cache part), cell C58

Changes
- `ip_cache.rs`: `tr_ip_cache` owns its mediator (`Box<dyn tr_ip_cache__Mediator>`; `fetch` and `settings_bind_addr` take `&self`), is built by `Rc::new_cyclic` (`create(Box<dyn Mediator>) -> Rc<tr_ip_cache>`), keeps its data fields in one `Mutex<tr_ip_cache__State>` and its timers in a second `Mutex`; timer callbacks and the fetch done callback hold a weak handle. All methods take `&self`; no lock is held across a mediator call, so a synchronous done callback re-enters safely. Removed: `update_addr_raw`, raw `update_global_addr`/`on_response_ip_query`, the mediator pointer transmute, `SharedPtr`/`SharedMutex` use. `update_addr` (timer entry and session caller) stays.
- `session.rs`: `ip_cache_: Option<Rc<tr_ip_cache>>`, the `ip_cache_` sites (has_ip_protocol, global_address, source_address, bind_address, set_global_address, updateSettings, shutdown x2) no longer deref a raw cache pointer; `ip_cache_mediator_` field removed (the cache owns the mediator); mediator `fetch`/`settings_bind_addr` take `&self`.
- `tests/ip_cache_test.rs`: 0 unsafe (helper `ip_cache_mut` gone, mock mediators take `&self`, cache is an `Rc`); same assertions.
- DEVIATIONS.md: new rows ip_cache.018, session.6580; rows ip_cache.016/017, ip_cache_test.002/009 reworded.

Tests: `cargo test -p libtransmission --lib -- ip_cache session`: 39 passed, 0 failed before and after (ci-logs/gr-C58-UNS-14-{before,after}.log). build --workspace --all-targets, fmt, clippy -D warnings, line-check (3 files), devcheck 0 findings.

Unsafe (scripts/count-unsafe.sh): ip_cache.rs 24 -> 6; ip_cache_test.rs 2 -> 0; session.rs 464 -> 460; TOTAL 3023 -> 2999 (-24).
Remaining in ip_cache.rs: libc socket/bind/connect/getsockname/zeroed FFI (5) and `tr_socket_address::from_sockaddr` (net.rs, RW-08).

DEFERRED: none. Wrappers deleted: `update_addr_raw`, raw-receiver `update_global_addr`/`on_response_ip_query` (no caller left). Kept: `update_addr` (caller: timers and session.rs updateSettings), `set_global_address(this: *mut tr_session)` (raw receiver, other callers).
No behaviour change: same timers, intervals, address semantics, logs.
