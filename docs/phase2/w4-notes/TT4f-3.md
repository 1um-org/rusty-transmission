# TT4f-3 notes: tests net-test.cc 687-977 and tr-peer-info-test.cc (whole)

Parts and files:
- `crates/libtransmission/parts/net_test.cc.03.rs.part`: upstream `tests/libtransmission/net-test.cc:687-977` (`TEST_F(NetTest, isIPv6Loopback)` .. `IPv4MappedAddress`). No `//@` line, no head (part 01 holds it). Ends at upstream 977 (the file's last line), no trailing blank.
- `crates/libtransmission/src/tests/tr_peer_info_test.rs`: whole file, upstream `tests/libtransmission/tr-peer-info-test.cc` (161 lines), written straight to `src/tests`, not a part.

Verification: `line-check --upstream upstream` on part 01 + 02 + 03 concatenated (scratch copy) → `OK (1 sections, 977 lines)`; on `tr_peer_info_test.rs` → `OK (1 sections, 161 lines)`. Cargo not run. Generators: scratchpad `TT4f-3/gen_net.py`, `TT4f-3/gen_peer.py` (`//|` lines copied from upstream by line number).

## Counts (upstream vs part)

| | TEST_F | tables | cases |
|---|---|---|---|
| net-test 687-977 | 8 | 8 (6 × `bool` 26 rows, `ipCompare` 8, `IPv4MappedAddress` 14) | 8 |
| tr-peer-info-test (whole) | 2 | 2 (`mergeConnectable` 25 rows, `updateCanonicalPriority` 16 rows) | 2 |

Pass-list names: `NetTest_isIPv6Loopback`, `NetTest_isIPv6IPv4Mapped`, `NetTest_isIPv6Teredo`, `NetTest_isIPv6And6to4`, `NetTest_isIPv6LinkLocal`, `NetTest_isIPv6Multicast`, `NetTest_ipCompare`, `NetTest_IPv4MappedAddress`; `PeerInfoTest_mergeConnectable`, `PeerInfoTest_updateCanonicalPriority`. Net-test total with parts 01-02: 9 + 14 + 8 = 31 TEST_F-cases (the 31 of D-095).

## Gaps: 0. UB: 0. UPSTREAM_BUGS: none.

## DEV (both `compile`, appended to DEVIATIONS.md)
- `tr_peer_info_test.300` (line 107, upstream :60) and `.301` (line 110, upstream :61): the C++ `{}` empty `std::function<tr_port()>` argument is `Box::new(|| -> tr_port { panic!(…) })`. `Box<dyn FnMut>` has no empty state; the closure panics where C++ would throw `std::bad_function_call`. The port callback is never reached in `mergeConnectable` (verified: `set_connected`, `set_connectable`, `merge` do not reach `update_canonical_priority`, the only caller of `get_client_advertised_port_` in that path, `peer-mgr.cc:272`).
- net_test.300-349: none used. tr_peer_info_test.302-349: unused.

## Decisions
- `using PeerInfoTest = …TransmissionTest;` is `pub type PeerInfoTest = TransmissionTest;` (precedent completion_test.rs).
- `#include <ctime>` is tagged `#include of C/C++ standard library` with no `use libc;`: `time_t` is translated as `i64`, so no name needs libc (R4.26 first-include rule applies only when a name is used through libc).
- `static_assert(std::size(Tests) == 25U);` is `const _: () = assert!(Tests.len() == 25);` (R4.20, `const fn` `len`).
- `auto const& [a, b, c, d] = condition;` over a `std::tuple` is `let (a, b, c, d) = condition;`; `for (auto const& [x, y] : Tests)` over pairs is `for &(x, y) in Tests.iter()` (all table element types are `Copy`).
- `if (opt)` is `if opt.is_some()`; `*opt` is `opt.unwrap()` (Copy values, R4.11 table).
- `auto` locals that C++ does not const are `let mut` (R4.10), so `peer_sockaddr` is `let mut` although unmutated (unused-mut lint only).
- Lambda `[&client_sockaddr] { return client_sockaddr->port(); }` is stored in `tr_peer_info` (it outlives the statement): R4.16 by-reference-capture form, `let client_sockaddr__p: *mut Option<tr_socket_address> = &mut client_sockaddr;` taken just before the statement, `move` closure with `unsafe` and a SAFETY line. Rule-mandated, not a deviation.
- `set_connected(time_t{}, x)` is `set_connected(0, x, false)` (R4.12 default arguments written out); `set_connectable(*x)` is `set_connectable(x.unwrap())`.
- `EXPECT_EQ(info.is_connectable(), result)` where the getter returns `&Option<bool>` is `EXPECT_EQ!(*info_this.is_connectable(), result)`.
- `EXPECT_TRUE(a && b) << msg` is `EXPECT_TRUE!(a.is_some() && b.is_some(); msg)`; `if (!a || !b) { continue; }` is `if a.is_none() || b.is_none() { continue; }` (the `for` body loop continues in Rust).
- Net part: `ip1.compare(ip2)` is `ip1.compare(&ip2)`; `*tr_address::from_string(sv)` is `tr_address::from_string(sv).unwrap()`; `ASSERT_TRUE(mapped)` is `ASSERT_TRUE!(mapped.is_some())`; `mapped->from_ipv4_mapped()` is `mapped.as_ref().unwrap().from_ipv4_mapped()`; `EXPECT_EQ(native_sv, native->display_name())` is `EXPECT_EQ!(native_sv, native.as_ref().unwrap().display_name__2())` (same form as part 01).
- `EXPECT_EQ(...) << sv1 << ' ' << sv2` is `EXPECT_EQ!(…; sv1, ' ', sv2)` (`&[u8]` Display via the gtest helper, TT4f-1 decision).

## Names and signatures used from other parts (must resolve)
- `tr_peer_info::new(socket_address: tr_socket_address, pex_flags: u8, from: tr_peer_from, client_external_address: tr_address, get_client_advertised_port: Box<dyn FnMut() -> tr_port>) -> Self` (h.01).
- `tr_peer_info::new__2(address: tr_address, pex_flags: u8, from: tr_peer_from, get_client_advertised_port: Box<dyn FnMut() -> tr_port>) -> Self` (h.01).
- `set_connectable(&mut self, value: bool)`, `is_connectable(&self) -> &Option<bool>` (h.01).
- `set_connected(&mut self, now: i64, is_connected: bool, is_disconnecting: bool)` (h.01).
- `merge(&mut self, that: &mut tr_peer_info)` (declared h.02, defined cc.01).
- `get_canonical_priority(&self) -> u32` (h.02).
- `tr_socket_address::from_string(&[u8]) -> Option<tr_socket_address>` (net.rs:2572), `address(&self) -> &tr_address` (net.rs:881), `port(&self) -> tr_port` (net.rs:890).
- `tr_address::default()` (net.rs:852), `tr_address::from_string`, `from_ipv4_mapped(&self) -> Option<tr_address>` (net.rs:2529), `compare(&self, &tr_address) -> i32` (net.rs:2470), `display_name__2(&self) -> Vec<u8>` (net.rs:2269), the `is_ipv6_*` predicates (net.rs:689-744).
- `TR_PEER_FROM_PEX` (transmission.rs:2256).

## Signature differences from `src/stubs/peer_mgr.rs` (for the build-fix)
- The stub has no `tr_peer_info::new`, `new__2`, `set_connectable`, `is_connectable`, `merge`, `get_canonical_priority`: these tests need them (the real ones come from the h.01/h.02/cc.01 parts).
- `set_connected(&mut self, _now: i64, _connected: bool, _is_disconnecting: bool)` matches.
- `listen_socket_address(&self) -> tr_socket_address` in the stub is by value; the real one returns `&tr_socket_address` (T4f-1 note). Not used by these tests.

## Rulebook problems
- R4.16 covers stored by-reference captures but not a `std::function` argument given as `{}` (empty) to a `Box<dyn FnMut>` parameter; the DEV above is the chosen form. Suggest a rule row.
- R4.26: no row for `<ctime>` used only for `time_t` (translated to `i64`) when `libc` is not needed; tagged as a plain C std include here.
