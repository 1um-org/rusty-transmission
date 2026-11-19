# RW-08 (wide unit: tr_address/net on std + sys_net), cell C58

Branch C58-RW08 on 524360b5 (C58 base 7ddad50c + file list). Four commits, each builds and passes the golden tests:
part 1 4bf49785 (golden tests on the unchanged code), part 2 2584f4c1 (address core + text on std),
part 3 90202e41 (socket syscalls and getifaddrs into sys_net), part 4 a9e470ad (union -> private `[u8; 16]`).
net.rs keeps its `//|` lines (not declared rewritten under docs/audit/PLAN.md §4); line-check OK on every changed 1:1 file.

## Changes
- Part 1: golden tests `tests/net_test.rs` `rw08_*` (address strings incl. libevent's parse/display rules, sockaddr round trips,
  compact forms, hash, predicates) and `blocklist.rs` `mod rw08_tests` (the 40-byte .bin record), all run on the base code first.
- Part 2 (`net.rs`): every constructor goes through `set_bytes` (all 16 bytes written), one `raw_bytes` read; typed accessors
  `from_v4_octets`/`from_v6_octets`/`v4_octets`/`v6_octets`/`v4_in_addr`; predicates are byte checks; `from_string`/`display_name`
  are std ports of libevent's own `evutil_parse_sockaddr_port`/`inet_pton`/`inet_ntop` (the bundled libevent has
  `EVENT__HAVE_INET_NTOP/PTON 0`, so its internal code, not glibc, is the oracle: IPv4-compatible needs words 6 and 7 non-zero,
  an IPv6 name of exactly out.len() bytes is strlcpy-truncated, IPv4 parse is `sscanf("%u.%u.%u.%u%c")` so "01.02.03.04" and
  " 1.2.3.4" are accepted). `from_storage`, `from_sockaddr_in`, `from_sockaddr_in6` are the safe forms of `from_sockaddr`;
  `to_compact_ipv4/6` take `[u8; 4]`/`[u8; 16]`; `to_compact__3` removed. `blocklist.rs` mirror struct gone (`BIN_RECORD_LEN = 40`);
  `tr_buffer.rs`, `tr_dht.rs` (4 sites, safe bindgen `in6_addr` constructor), `tr_lpd.rs:939`, `ip_cache.rs` (1 site) use the accessors.
- Part 3: `sys_net.rs:105-178` adds `sys_socket_type`, `sys_setsockopt_bytes` (TCP_CONGESTION), `sys_connect` (length clamped like
  `sys_bind`; `to_sockaddr` never exceeds it), `sys_listen`, `sys_accept` (same clamp), `sys_close` (`evutil_closesocket`), `IfAddr` and
  `sys_getifaddrs` (list copied into a `Vec<IfAddr>` in list order and freed inside sys_net; `Err(errno)` read right after the call).
  `IfAddr.addr` is the copied `sockaddr_in`/`sockaddr_in6` (or only the family for other families), and `to_interface_index`
  (`net.rs:~2350`) converts it with `from_storage` at the same point as upstream, so the "Unsupported address family" debug log is
  emitted for the same entries in the same order (the design's `Option<tr_socket_address>` would have logged for down
  interfaces and entries past the match). net.rs sockets (`tr_make_listen_socket_ipv6only`, `tr_netSetDiffServ`,
  `tr_netSetCongestionControl`, `createSocket`, `tr_net_open_peer_socket`, `tr_netBindTCPImpl`, `tr_netAccept`, `tr_net_close_socket`)
  call the wrappers; `tr_netAccept` uses `CPlain::zeroed()` and `from_storage`. Logs, `sockerrno` reads and call order unchanged.
- Part 4: `tr_address__addr` deleted; `tr_address { pub r#type, bytes: [u8; 16] }` (private), `#[repr(C)]` dropped; `raw_bytes` is a
  plain read. `tests/announcer_udp_test.rs` 6 call-site lines (:1463, :1619, :1838, :1846, :2036, :2239 after the edit) read
  `v4_octets`/`v6_octets` instead of the union (same bytes, same assertions); their 6 `// SAFETY:` lines removed. Nothing else in that file.

## Tests
`cargo test -p libtransmission --lib -- net blocklist ip_cache dht lpd buffer announcer_udp`: 133 passed, 0 failed, 3 ignored on the
base (ci-logs/gr-C58-RW-08-before.log) and after every part (ci-logs/gr-C58-RW-08-after.log). `cargo build --workspace --all-targets`,
`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` clean after parts 3 and 4; line-check OK on
net.rs and tests/announcer_udp_test.rs (part 4) and on net, blocklist, tr_buffer, tr_dht, tr_lpd, ip_cache (part 2). No test removed or weakened.
devcheck: 8 findings, all the records below still to be written (net.019/net.020 "no anchor": superseded; net.030 x2 and net.031 x4
"tag with no DEV row": new rows). They go to 0 with the records commit.

## Unsafe (sh scripts/count-unsafe.sh), base 7ddad50c -> after part 4
| module | before | after |
|---|---|---|
| net.rs | 58 | 4 (the raw-pointer `from_sockaddr` wrapper: 1 `unsafe fn` + 3 inside) |
| sys_net.rs | 10 | 26 (allowed to grow: +16 wrapper calls) |
| tr_buffer.rs | 5 | 3 |
| tr_dht.rs | 46 | 44 |
| tr_lpd.rs | 13 | 12 |
| ip_cache.rs | 6 | 5 |
| tests/announcer_udp_test.rs | 24 | 18 |
| blocklist.rs, tests/net_test.rs | 0, 2 | 0, 2 |
| TOTAL | 2993 | 2943 (-50) |

## Crate choice
std + vendored libc; rustix/socket2 not adopted: fds stay raw i32 shared with libevent/libutp/dht until RW-31, so their I/O-safety
API would need a wrapper at every call and removes no extra unsafe; neither crate is vendored. No Cargo.toml/Cargo.lock/vendor change.

## Wrappers
Deleted: `tr_address__addr` (union), `to_compact__3`, the blocklist mirror struct. Kept: `tr_socket_address::from_sockaddr` (raw
pointer; callers announcer_udp.rs:1961, tr_dht.rs:1434 on `addrinfo.ai_addr`, both outside the list) and `sys_net::address_of_storage`
(callers announcer_udp.rs, tr_udp.rs, tr_utp.rs, tr_lpd.rs). `shim::sys::IN6_IS_ADDR_*` have no caller left in net.rs (left for DC).
DEFERRED: none. Files outside the list touched: none (announcer_udp_test.rs only the 6 forced call-site lines).

## Possible behaviour change (tr_lpd.rs:939)
`mcast_req.imr_interface = bind_address(TR_AF_INET).v4_in_addr().unwrap_or(in_addr{0})`. The old code read the union's first
4 bytes whatever the address type. It differs only if a mediator returns a non-IPv4, non-zero address for TR_AF_INET (the session
never does). Suggested DEV row: `tr_lpd.NNN` "imr_interface takes the bind address only when it is IPv4, else INADDR_ANY; upstream
reads addr4 of whatever bind_address(TR_AF_INET) returns. Unreachable with the session mediator." with `[deviation: tr_lpd.NNN]` at tr_lpd.rs:939.

## Suggested records
- DEV net.030 (new): tr_address stores a private `[u8; 16]` instead of the in6_addr/in_addr union; every constructor writes all 16 bytes
  (IPv4 in 0-3), callers use typed accessors. Anchors net.rs:~733 and ~807.
- DEV net.031 (new): from_string/display_name are std ports of libevent's evutil_parse_sockaddr_port/inet_pton/inet_ntop; no observable
  change; pinned by rw08_from_string_table and rw08_display_name_* tests.
- DEV net.019, net.020: superseded/WITHDRAWN (no evutil cast left).
- DEV net.024: reword: the raw-pointer from_sockaddr is only a wrapper; from_storage/from_sockaddr_in/from_sockaddr_in6 are the safe
  forms; to_compact__3 removed; getifaddrs goes through sys_net::sys_getifaddrs (copied list, freed in sys_net).
- DEV net.025: extend: to_compact_ipv4/6 take `[u8; 4]` / `[u8; 16]`.
- DEV blocklist.022: reword: the mirror struct is gone; BIN_RECORD_LEN = 40.
- DEV tr_dht.014: reword: a safe bindgen in6_addr constructor replaces the transmute.
- DEV tr_lpd.NNN: see above.
- LEDGER: RW-08 done in C58 (4 commits), unsafe TOTAL 2993 -> 2943, net.rs 58 -> 4.
- DECISIONS: "RW-08: std + vendored libc for socket wrappers; rustix/socket2 not adopted until fds are owned (RW-31)"; "the display/parse
  oracle for tr_address text is libevent's internal code (bundled without inet_ntop/pton), not glibc".
