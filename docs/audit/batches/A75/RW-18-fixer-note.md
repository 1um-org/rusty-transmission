# A75 RW-18 fixer note: `setSettings__2` (session rewrite 2)

Base: port c561de1e. Branch A75-RW18. Commits: aaf9489f (step 1: table test + test-only trace hook, alone), 1261c533 (step 2: rewrite), then this note and the records.

## Scope (step 0, width)
Files touched: `crates/libtransmission/src/session.rs` (setSettings__2 and its new helpers; the cfg(test) trace hook), new `crates/libtransmission/src/tests/rw18_regress.rs`, one line in `crates/libtransmission/src/tests/mod.rs`. No other file. Track C lines (udp4_event_/udp6_event_ field types, timer/event registration call sites) are not touched. No `//|` line changed (`git diff c561de1e -- crates | grep '^[-+] *//[|@]'` is empty; the 127 upstream lines of setSettings(Settings&&) are identical and in the same order). The signature of `setSettings__2` is unchanged except the dropped `mut` on `settings_in`; `setSettings(&tr_variant)`, `tr_sessionSet` and `set_in_session_thread` are unchanged.

## Design as done
- `let (new, old) = (*this).swap_settings(settings_in)` (`mem::replace` + refresh of the NUL copies + owned clone of the new settings).
- Field-only steps are `&mut self` / `&self` methods, each called from the raw `this` and ended before the next re-entrant call: `swap_settings`, `apply_peer_port` (random-on-start, `local_peer_port_`/`advertised_peer_port_`), `emplace_listener` (one family; session.564 drop-then-bind order kept), `drop_listeners`, `udp_core_rebuild_port` (`!udp_core_ || ...` + `udpPort()`), `dht_create_args` (`!dht_ || ...` + `advertisedPeerPort()` + sockets), `apply_verify_and_bandwidth` (verifier sleep, `update_bandwidth` up/down).
- One v4/v6 bind helper: `unsafe fn rebind_listener(this, family)` = `bind_address(family)` under `&tr_session` (the ip cache's mediator reads the session) then `emplace_listener` under `&mut`; the stored callback argument is still the raw session pointer, as before.
- The entry's `Vec<Deferred>` form is not used: each re-entrant call runs inline at its upstream position, between the `&mut` steps. A deferred list would only re-encode the same order; with the steps returning plain values (`port_changed`, `Option<port>`, `Option<args>`) no `&mut` is live at any re-entrant call either way.

## Re-entrancy table (calls left raw in setSettings__2, in upstream order)
| call | can call back into | why no `&mut tr_session` is live across it |
|---|---|---|
| `tr_logSetLevel`, `libc::umask` | nothing (process-global) | no session access |
| `tr_sessionSetCacheLimit_MB(this, ..)` | cache trim -> `tr_ioWrite` -> torrents -> `&mut *tor.session` | raw fn with field-level body (RW-17 review fix 1); called from the raw `this`, no helper borrow open |
| `ip_cache.update_addr(TR_AF_INET/6)` | ip cache mediator (reads session settings), web fetch queued on the session | the `Rc` is cloned out under a shared borrow that ends before the call |
| `setDefaultTrackers__raw(this, ..)` | announcer `resetTorrent` -> torrents -> session | raw receiver (BUG-16b), no borrow open |
| `(*this).set_blocklist_enabled(..)` | `Blocklists::changed_` emit -> peer_mgr reads `torrents_` and the blocklists | unchanged from base: a `&mut tr_session` is live inside this method across the emit (the observer only reads, and nothing writes through that `&mut` after the emit). Kept raw call, not made sound here; home RW-19 (same finding as RW-17 review fix 3 for `tr_blocklistSetEnabled`) |
| `bind_address(family)` (in `rebind_listener`) | ip cache `bind_addr` -> mediator `settings_bind_addr` reads `(*session).settings_` | runs under `&tr_session` (reads only); the `&mut` of `emplace_listener` starts after it returns |
| `tr_sessionSetPortForwardingEnabled(this, ..)` | runs inline on the session thread; `set_enabled(false)` -> `stopForwarding` -> natpmp/upnp -> port-forwarding mediator reads the session | raw fn, no borrow open |
| `port_forwarding_->local_port_changed()` | `natPulse` -> mediator reads the session | place access to the `port_forwarding_` field only (as base); no `&mut tr_session` |
| `tr_udp_core::new(this, port)` | reads the session (`has_ip_protocol`, `bind_address`) through its stored pointer while constructing | `udp_core_rebuild_port` (`&self`) has returned; the assignment to `udp_core_` happens after `new` returns (old core dropped after the new one is built, as upstream) |
| `tr_lpd::create(LpdMediator(this), event_base())` / `lpd_ = None` | LPD mediator (port, allowsLPD, torrents) | as base: `event_base()` borrow ends before create; field place assignment |
| `dht_ = None` / `tr_dht::create(DhtMediator(this), ..)` | DHT mediator (config dir, torrents); the drop saves state through the mediator | `dht_create_args` (`&self`) has returned; field place assignment as base |
Timers: none of these steps fires a timer synchronously (pf `startTimer` only arms one).

Also unchanged and outside this unit: `setSettings(&mut self, &tr_variant)` still calls `setSettings__2(self as *mut _)` while its own `&mut self` is suspended (D-115(a2) form), and `tr_sessionSet` reaches it through `(*session).setSettings` on the session thread; making those raw is RW-19 (raw receivers of initImpl/tr_sessionSet).

## Tests
- New `tests::rw18_regress` (2 tests): `rw18_init_and_force_true_take_every_step_in_order` (init path, force=true unchanged, force=true with peer_port_random_on_start, then force=false back to the configured port) and `rw18_each_setting_force_false` (29 table rows: unchanged, message_level, cache_size_mib, bind_address_ipv4/ipv6, default_trackers, blocklist_enabled, peer_port, tcp off/again/on, utp off/on, lpd on/off, dht on/off, port_forwarding on/off, sleep_per_seconds_during_verify, speed limits, alt speeds, queue, download_dir, and two combined rows for the cross-step order). Each row pins the exact ordered step list from the cfg(test) trace in session.rs plus the resulting state. The trace hook (`rw18_trace!`, cfg(test) only, records sessions whose config dir contains "rw18-") is in commit aaf9489f with the test; release/dev non-test builds expand it to nothing.
- Before (aaf9489f code): ci-logs/test-A75-RW18-step1-pre.log 2 passed. After (1261c533): ci-logs/test-A75-RW18-step2-rw18.log 2 passed; ci-logs/test-A75-RW18-step2-rw18-x3.log 3x2 passed. The test file is identical before and after.
- Module tests (filters `session settings rpc bug14 bug15a c30_ses rw18 blocklist lpd dht port_forwarding`; covers session_test, settings_test, session_alt_speeds_test, rpc_test incl. session-set, session::bug14_tests, bug15a_regress toggles via set_in_session_thread, c30_ses_regress, blocklist_test, lpd/dht/port_forwarding tests): before ci-logs/test-A75-RW18-step1-modules.log 183 passed / 0 failed / 5 ignored; after ci-logs/test-A75-RW18-step2-modules.log 183 / 0 / 5.
- `cargo fmt --all -- --check` and `cargo clippy -p libtransmission --all-targets -- -D warnings`: ci-logs/test-A75-RW18-clippy.log rc 0.
- Existing tests: no line changed, none removed.
- Builds and tests ran in the dev container (worktree `upstream/` is empty; main checkout's upstream mounted read-only).
- Upstream quirk pinned (not changed): turning tcp back on with unchanged port and bind addresses does not rebind (no listener until the port or address changes or force).

## Unsafe count (scripts/count-unsafe.sh)
- Base c561de1e: TOTAL 1866, session.rs 286.
- After step 1 (test adds 4 in rw18_regress.rs): TOTAL 1870, session.rs 286 (ci-logs/test-A75-RW18-unsafe-step1.log).
- After step 2: TOTAL 1857, session.rs 273 (ci-logs/test-A75-RW18-unsafe-step2.log). D-685 accounting: 17 sites removed from setSettings__2 (swap/clone 2->1, peer port 5->1, binds 8->2 calls, unbind 2->1, udp reads 2->1, dht reads 3->1, verifier+bandwidth 3->1), 4 added in helpers (`rebind_listener`: unsafe fn + 2 blocks; `emplace_listener`: 1 block around the unsafe `BoundSocket::new`, previously inside the removed assignment blocks); net -13 in session.rs.

## Rest
- `set_blocklist_enabled` `&mut` across the blocklists emit (table row): RW-19.
- Raw receivers of `setSettings(&mut self)` / `tr_sessionSet` / `set_in_session_thread`: RW-19.

## Review (D-8131)
- Opus review ACCEPT. The re-entrancy table was checked against the code; side-effect order equals `port` and upstream.
- Unsafe 1866 -> 1857 (session.rs 286 -> 273), as recorded above.
- Lows recorded, not fixed: (1) `set_blocklist_enabled` holds `&mut` across the blocklist changed emit (pre-existing; homed to RW-19). (2) The rw18 table test traces beside the call, not inside the callee, and asserts only `bound_ipv4_.is_some()`, so moving a call away from its trace line or dropping drop-before-bind in `emplace_listener` would not be caught.
- The `Vec<Deferred>` form is superseded: no `&mut` is open at any re-entrant call.
