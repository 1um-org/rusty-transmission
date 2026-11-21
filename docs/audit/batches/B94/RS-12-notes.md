# RS-12 dht-udp leftovers (B94-S, D-10010..D-10017)

Base 2c048030. Files: tr_dht.rs, tr_lpd.rs, ip_cache.rs, tests/rs12_regress.rs (new), tests/mod.rs (one line). tr_udp.rs and net.rs unchanged.

## Done
- tr_dht: SwarmStatus u8 newtype -> `#[repr(u8)]` enum (D-10010, DEV tr_dht.032). Counts struct returns were done before (tr_dht.030).
- tr_dht: bootstrap file read with `BufRead::split(b'\n')` and a `parse_port(&[u8]) -> Option<u16>` helper (D-10012, DEV tr_dht.033). CompactLen hoisted to one constant (tr_dht.034). `IsBadPex` -> `is_bad_pex`. `#[repr(C)]` dropped (tr_dht__Mediator, AnnounceInfo, tr_dht_impl).
- tr_lpd: `if constexpr` glue traits (tr_lpd_Af, two traits, four impls) -> plain `if` + `join_ipv4_group`/`join_ipv6_group` (D-10011, DEV tr_lpd.017 reworded). `sort_unstable_by_key(|t| (activity, announce_after))` (tr_lpd.206). `for` over families with `continue` (tr_lpd.207). `&Vec<&[u8]>` -> `&[&[u8]]`. `#[repr(C)]` dropped (TorrentInfo, ParsedAnnounce, tr_lpd_impl).
- ip_cache: `get_source_address` on `std::net::UdpSocket` (libc socket/bind/connect/getsockname gone), DEV ip_cache.019, D-10015 (D-19027 Add), as corrected by D-10017 below.
- New tests/rs12_regress.rs: 5 tests (parse_port table, SwarmStatus order/values, lpd sort key equals the C comparator, get_source_address loopback and EADDRNOTAVAIL error code).

## Skipped (reason)
- `Option<tr_socket_t>`: the socket fields come from the session API and the mocks of the 1:1 dht_test; changes session.rs.
- `create` returns Box (tr_dht, tr_lpd): callers assign the Option in session.rs:5646, 5670 (not my file).
- tr_udp `open_udp_socket(family)` twin and `match` on the packet type: the twin shares `tr_udp_core::new` with the watch registration, and the match is in `event_callback` (RW-31f Add below). `getsockopt -> io::Result` is in sys_net.rs (not my file).
- Test fixture helpers for dht_test/lpd_test: every `create`/setup line pairs with a `//|` gtest line of a 1:1 test; unused `state_file`/`id_timestamp_` mock fields kept for the same reason.
- `setme_node_count` drop and the `AnnounceScope`/`MaxIncomingPerUpkeep` YAGNI constants: each pairs with `//|` upstream lines.
- `from_sockaddr` (net.rs) stays `unsafe fn`: callers announcer_udp.rs:1842 and tr_dht.rs:1454 (getaddrinfo `ai_addr` pointer); the safe forms `from_storage`/`from_sockaddr_in` already exist. Home (D-10017): UNS-14 Adds line (safe sys_net getaddrinfo -> SocketAddr wrapper; the 1:1 tests dht_test.rs:382 and net_test.rs:74 keep their paired `//|` lines).

## Changed lines of existing tests
None. tests/mod.rs gains `pub mod rs12_regress;`. The inline tr_lpd.rs test (makeAnnounceMsg with `&vec![h1, h2]`) compiles unchanged through deref coercion.

## RW-31f Add (left untouched, driver-coupled)
tr_udp.rs: `event_callback` and `watch_udp_socket`/`event_add_or_close`/`FdWatch` registration in `tr_udp_core::new` (and the `open_udp_socket(family)` twin that must wait for it, plus the `match` on the first bytes of a packet, `if let` for dht_/announcer_udp_); tr_lpd.rs: `onCanRead` and its registration in `initImpl` (event_new/event_add); tr_dht.rs: nothing driver-coupled besides the timers' bridge tokens (untouched).

## Unsafe (scripts/count-unsafe.sh, per file, before -> after)
ip_cache.rs 6 -> 1 (AssertSend); tr_dht.rs 44 -> 44; tr_lpd.rs 12 -> 12; tr_udp.rs 12 -> 12; net.rs 4 -> 4; dht_test 8 -> 8; lpd_test 2 -> 2. TOTAL 1771 -> 1766.

## Evidence
`cargo test -p libtransmission --lib`: dht_test 17 passed; lpd_test 1 passed 3 ignored; ip_cache 7 passed; tr_udp p6_u13 8 passed; tr_lpd 10 passed; net_test 47 passed; rs12 5 passed. `cargo fmt --all --check` clean; `cargo clippy -p libtransmission --all-targets -- -D warnings` clean.

## D-10017 (review fix, corrects D-10015)
- D-10015 said the family of the probe socket comes from the destination address. Wrong: std `UdpSocket::bind` opens the socket in the family of bind_addr, equal to the destination family only under the TR_ASSERT and in get_global_source_address (ip_cache.rs:458). DEV ip_cache.019 says so.
- DEV ip_cache.012 is WITHDRAWN (its anchor is gone); tr_dht.019 reworded (BufRead::split + parse_port); line numbers of the new rows checked against the files.
- tr_lpd: the sort is the helper `sort_torrents_for_announce` (production code calls it; rs12 test calls it too).
- Homes: from_sockaddr rest in PLAN-units-unsafe.md UNS-14, driver-coupled spots in PLAN-units-rewrites.md RW-31f, status in PLAN-units-rustify-dc.md RS-12.
