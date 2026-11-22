# A106-M5: small checks at 15212a09

## (i) `sys_getaddrinfo` follow-up sites: nothing left

Owed: D-10303 (C97): "announcer_udp.rs:1808 and tr_dht.rs:1425 stay on inline libc getaddrinfo, follow-up candidate with home RW-31f"; D-19048 Q12; RW-31f-design.md:184 gave them to S4d.

State on 15212a09 (grep over crates):
- `libc::getaddrinfo` appears once: sys_net.rs:1843 inside `getaddrinfo_list` (1835); `freeaddrinfo` once, sys_net.rs:1989 (the `AddrInfoList` guard Drop).
- announcer_udp.rs:1795 (`tr_announcer_udp__Mediator__dns_lookup`) and tr_dht.rs:1432 (`get_nodes_from_name`) call `crate::sys_net::sys_getaddrinfo_bytes` (sys_net.rs:1855) and `sys_gai_strerror`; the inline hints, `addrinfo*` and `AddrinfoUniq` guard are gone (RW-31f S4d: commits 42ab8c01, 6537e912, 54269df7; unit record docs/audit/batches/C100/RW-31f-unit-record.md row S4d and DEV announcer_udp.604, tr_dht.035/036; docs/audit/batches/C100/S4d-record.md).
- The original RW-31d user rpc_http.rs:13008/13015 calls `sys_getaddrinfo` (sys_net.rs:1796); c97_getaddrinfo.rs tests it.
- Tests: sys_net rw31f_s4d_tests (6), announcer_udp 25, dht_test 19 (record row S4d); in the C100 G0 log (below).
Left (not a getaddrinfo item): (a) S4d part 2, the BUG-96 tests under Miri after B101, "open: D-11003" in the unit record row (the HEAD commit 15212a09 records its Miri result); (b) `tr_socket_address::from_sockaddr` stays `pub unsafe fn` (net.rs:2520) only for the 1:1 tests net_test.rs:74 and dht_test.rs:382 (D-10017); production callers use the safe `from_storage`.

## (ii) `tr_direction` users in files RW-31f touched

`git diff --name-only 3a2f1ce3 15212a09 -- crates` (non-test .rs): daemon.rs, daemon_posix.rs, announcer_http.rs, announcer_udp.rs, ev_loop.rs, lib.rs, net.rs, peer_io.rs, rpc_conn.rs, rpc_server.rs, session.rs, session_thread.rs, shim/conc.rs, sys_net.rs, timer_ev.rs, tr_dht.rs, tr_lpd.rs, tr_udp.rs, utils_ev.rs, watchdir_inotify.rs; test files with direction hits: rs03_peer_wire_golden.rs, rw31c_peer_io.rs (the other touched test files have none).
Files with users (grep `tr_direction|TR_UP|TR_DOWN|TR_PEER_TO_CLIENT|TR_CLIENT_TO_PEER`):

| File | Hits | Forms |
|---|---|---|
| daemon/src/daemon.rs | 3 | param `dir: tr_direction` (461), args `TR_UP`/`TR_DOWN` (712, 713) |
| announcer_http.rs | 8 | params, `direction == TR_DOWN`, args |
| peer_io.rs | 42 | params, `const Dir: tr_direction = TR_UP/TR_DOWN` (1395, 1612), args |
| session.rs | 88 | params, args, `==`, and 10 `match dir { TR_DOWN => .., _ => .. }` / `TR_UP` arms (2349, 2358, 2663, 2674, 2687, 4707, 5938, 7507, 7541; 4043 an argument) |
| tests/rs03_peer_wire_golden.rs | 39 | args, consts |
| tests/rw31c_peer_io.rs | 19 | args, `first: tr_direction`, `== TR_UP` |

Check against the A105 enum form (transmission.rs:739-746: `#[repr(u8)] enum tr_direction { Up = 0, Down = 1 }` with `Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default` and the four consts; RS-0405-map.md sec. c2): grep of these six files for `tr_direction(`, `direction.0`, `dir.0`, `as usize` on a direction, `transmute` finds nothing. Uses are the type name, the four consts as values, `==`, const items, and const patterns in `match` (legal because the enum derives `PartialEq, Eq`; the match arms are session.rs lines B101 G3 wrote, which A105 compiled unchanged). RW-31f did not change any direction line: `git diff 3a2f1ce3 15212a09 -U0` on daemon.rs, announcer_http.rs, peer_io.rs, session.rs shows no added or removed line mentioning tr_direction/TR_UP/TR_DOWN. Result: all users use the A105 enum form unchanged.
Proof of build: C100's final gate on 15212a09 (branch C100-g, commit 4a9b1d98, docs/audit/batches/C100/GATE-final.md): G0 `scripts/ci-inner.sh` rc 0, "CI PASSED" 1, 2371 passed / 0 failed / 12 ignored (ci-logs/ci-C104g.log, .rc), including `tests::rs05_direction_enum::tr_direction_values_and_aliases`; full ASan rc 0, 218 groups (ci-logs/asan-C104g-full.log); fmt and devcheck clean. I did not build.
