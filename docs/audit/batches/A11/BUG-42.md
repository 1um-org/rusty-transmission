# A11 BUG-42: ip_cache and webseed provenance (NW-B8, NW-B9, MIRI-N-01)

## What changed
- `crates/libtransmission/src/webseed.rs:440-460`: `tr_webseed_impl::new` and `tr_webseed::create` take `*mut tr_torrent`; fields initialise through that pointer (deviation webseed.012).
- `crates/libtransmission/src/ip_cache.rs`: `tr_ip_cache::new`/`create` take `*mut dyn tr_ip_cache__Mediator` (line ~496, ~546). `update_global_addr` is `unsafe fn(this: *mut Self, type)`: the query is built by `prepare_global_addr_query(&mut self) -> Option<FetchOptions>`, and the fetch runs after that borrow ends (ip_cache.016). `on_response_ip_query` is a raw wrapper over `handle_ip_query_response(&mut self) -> bool` (ip_cache.017). `update_addr_raw` is the timer entry; `update_addr(&mut self)` stays as a safe wrapper for session.rs.
- `crates/libtransmission/src/tests/ip_cache_test.rs:600`: the global-address loop calls `update_global_addr` through the raw SharedPtr pointer (ip_cache_test.009).
- Records: DEVIATIONS.md rows webseed.012, ip_cache.016, ip_cache.017, ip_cache_test.009; DECISIONS.md D-1708.

## Fixture ownership (deviation from the brief)
The brief asked for the ip_cache_test fixture to own a `Box<tr_ip_cache>`. Not done: `tr_ip_cache` needs `weak_this` (set from a SharedPtr) and its timers and fetch callbacks hold weak references, so it must stay in a SharedPtr. The aliasing that mattered (re-entrant `&mut self` during the synchronous done callback) is removed by the raw receivers.

## Regression test
No new test. The re-entrant `&mut` path is UB only under Stacked/Tree Borrows, so native runs cannot fail before the fix. The existing `IPCacheTest_onResponseIPQuery` drives that path. Miri (`scripts/miri.sh ip_cache_test`) is the gate that would show it; the COORD runs it.
- Before log (base code, `cargo test --lib ip_cache`): 5 passed. `ci-logs/gr-A11-BUG-42-before.log`
- After log (fixed code, `ip_cache` 5 passed, `webseed` 1 passed): `ci-logs/gr-A11-BUG-42-after.log`

## Unsafe counts (grep -c unsafe, lines)
- ip_cache.rs: 14 -> 25 (raw-receiver fns and wrappers, each with a SAFETY comment)
- webseed.rs: 91 -> 94 (three raw derefs of `tor_in` in the constructor)
- tests/ip_cache_test.rs: 1 -> 2 (one raw call to update_global_addr)
The per-module count grows; the new sites are raw-pointer derefs with SAFETY comments, and the counts are stated here for the COORD.

## Pending call-site hunks (outside this unit's files, do NOT apply here)
1. `crates/libtransmission/src/peer_mgr.rs:2734` (NW-B8, webseed create takes raw):
   replace `    let webseed = tr_webseed::create(unsafe { &mut *self.tor }, url, Some(tr_swarm::peer_callback_webseed), this_ptr);`
   with `    let webseed = tr_webseed::create(self.tor, url, Some(tr_swarm::peer_callback_webseed), this_ptr);`
2. `crates/libtransmission/src/session.rs:5268` (method form of update_addr, which now holds `&mut self` across the fetch):
   replace `            unsafe { (*(*this).ip_cache_.get()).update_addr(TR_AF_INET) };`
   with `            unsafe { tr_ip_cache::update_addr_raw((*this).ip_cache_.get(), TR_AF_INET) };`
   Until this lands the safe `update_addr` wrapper still compiles and behaves the same.

## Gates run (worktree, docker)
- `cargo test -p libtransmission --lib ip_cache`: 5 passed (after)
- `cargo test -p libtransmission --lib webseed`: 1 passed (after)
- `cargo clippy -p libtransmission --all-targets -- -D warnings`: clean
- `cargo fmt --all -- --check`: clean
- `python3 tools/devcheck/devcheck.py .`: 0 findings (1494 rows)
