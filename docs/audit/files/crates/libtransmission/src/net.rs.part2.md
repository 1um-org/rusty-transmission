# crates/libtransmission/src/net.rs [lines 1354-2702]
lines: 1349 | unsafe: 66

## BUG?
- crates/libtransmission/src/net.rs:1688 — `tr_netSetCongestionControl` is a safe `pub fn` that takes a raw `*const c_char` and calls `strlen` on it, so a safe caller can pass a dangling pointer.
- crates/libtransmission/src/net.rs:1695 — The `TCP_CONGESTION` setsockopt is unguarded, while the C++ at line 1689 is wrapped in `#ifdef TCP_CONGESTION` and no equivalent cfg exists here.
- crates/libtransmission/src/net.rs:1695 — `(libc::strlen(algorithm).wrapping_add(1)) as socklen_t` narrows usize to u32 without a check, and `wrapping_add` is meaningless on a strlen result.
- crates/libtransmission/src/net.rs:1752 — The static `AtomicBool` check-then-store log-once guard is a benign race: two threads can both log the SO_SNDBUF/SO_RCVBUF sizes.
- crates/libtransmission/src/net.rs:2031 — The `TCP_FASTOPEN` setsockopt is unguarded, while the C++ at line 2017 is wrapped in `#ifdef TCP_FASTOPEN`.
- crates/libtransmission/src/net.rs:2164 — Safe `tr_port::from_compact` reads two bytes through an arbitrary `*const u8`; the same hazard applies to `from_compact_ipv4` (line 2281) and `from_compact_ipv6` (line 2306).
- crates/libtransmission/src/net.rs:2248 — Safe `display_name(out, outlen)` writes through a raw caller pointer with no null or size check, and its `-> &[u8]` is bound to `&self` although the bytes live in `out`.
- crates/libtransmission/src/net.rs:2316 — `from_compact_ipv6` copies `Addr6Len` bytes (from a table) into the 16-byte `s6_addr` with no static assert, unlike the IPv4 twin at line 2288.
- crates/libtransmission/src/net.rs:2450 — When `if_nametoindex` fails it returns 0, which is wrapped as `Some(0)`; the C++ at lines 2443-2449 does the same, so 0 leaks out as a valid index.

## UNSAFE
- crates/libtransmission/src/net.rs:1561,1647,1665,1695,1833,1953,2031 — FFI-required — setsockopt on the caller's socket with a local integer; the seven sites share one shape (see DRY).
- crates/libtransmission/src/net.rs:1762,1777 — FFI-required — getsockopt(SO_SNDBUF / SO_RCVBUF) into a local i32; identical blocks.
- crates/libtransmission/src/net.rs:1716,1925 — FFI-required — socket(2) call.
- crates/libtransmission/src/net.rs:1741,1939,2108 — FFI-required — evutil_make_socket_nonblocking on an open descriptor.
- crates/libtransmission/src/net.rs:1854,1977 — FFI-required — bind(2) with a sockaddr_storage cast to sockaddr.
- crates/libtransmission/src/net.rs:1880 — FFI-required — connect(2).
- crates/libtransmission/src/net.rs:1956 — FFI-required — evutil_make_listen_socket_reuseable on an open descriptor.
- crates/libtransmission/src/net.rs:2048 — FFI-required — listen(2).
- crates/libtransmission/src/net.rs:2089 — FFI-required — accept(2) into a local sockaddr_storage.
- crates/libtransmission/src/net.rs:2126 — FFI-required — evutil_closesocket.
- crates/libtransmission/src/net.rs:2202,2584 — FFI-required — evutil_parse_sockaddr_port into a local sockaddr_storage.
- crates/libtransmission/src/net.rs:2255 — FFI-required — evutil_inet_ntop writes into the caller's raw buffer.
- crates/libtransmission/src/net.rs:1458,1699,2259,2411 — FFI-required — cstr_to_sv on a C string from tr_strerror or a raw algorithm pointer.
- crates/libtransmission/src/net.rs:2405,2421,2445 — FFI-required — getifaddrs, freeifaddrs (the Drop guard, the only RAII for the list), and if_nametoindex.
- crates/libtransmission/src/net.rs:2432,2442,2456 — FFI-required — walk of the getifaddrs linked list through `(*ifa)`, including the `from_sockaddr` call on `ifa_addr`; the walk could be wrapped once in a safe iterator.
- crates/libtransmission/src/net.rs:2084,2195,2577,2664 — FFI-required — std::mem::zeroed for libc::sockaddr_storage; libc offers no safe zero constructor.
- crates/libtransmission/src/net.rs:2104,2217,2228,2593,2601,2614,2623,2626,2633,2642,2645,2652 — removable-with-refactor (take a typed `&libc::sockaddr_storage` so `from_sockaddr` is a safe fn and match the family once; one cast-read per family arm remains) — the raw-`*const sockaddr` contract forces the casts at every call site.
- crates/libtransmission/src/net.rs:2174,2177,2293,2296,2316,2319,2542 — removable-with-refactor (take `&[u8]` and return the remaining slice; `copy_from_slice` and slicing are safe, and 2542 can slice `s6_addr[12..]`) — removes the pointer arithmetic and copy_n casts.
- crates/libtransmission/src/net.rs:2485 — removable-trivially (compare `addr4.s_addr.to_ne_bytes()` and `s6_addr` as byte slices; lexicographic byte order matches memcmp).
- crates/libtransmission/src/net.rs:2673,2676,2679,2689,2692,2695,2698 — removable-with-refactor (build typed `libc::sockaddr_in` / `sockaddr_in6` locals and copy them into the zeroed storage in one write, instead of seven field writes through casts).

## RUSTIFY
- crates/libtransmission/src/net.rs:1526 — `tr_af_to_ip_protocol` returns the sentinel `NUM_TR_AF_INET_TYPES` (line 1545) on error; return `Option`.
- crates/libtransmission/src/net.rs:1489 — `tr_ip_protocol_to_sv` returns `&[]` on the default arm (and `tr_ip_protocol_to_af` returns sentinel `0` at line 1517); return `Option`.
- crates/libtransmission/src/net.rs:1554 — `tr_make_listen_socket_ipv6only` returns the raw setsockopt int with the -1 convention; return `Result<(), io::Error>`.
- crates/libtransmission/src/net.rs:1734 — `createSocket` signals failure with the `TR_BAD_SOCKET` sentinel (also line 1745); return `Option<tr_socket_t>`.
- crates/libtransmission/src/net.rs:2067 — `tr_netBindTCP` uses the out-param `err_out: &mut i32` plus a dummy `unused` local; return `Result<tr_socket_t, i32>`.
- crates/libtransmission/src/net.rs:1594 — `is_some()` then `unwrap()`; use `if let Some(value)`.
- crates/libtransmission/src/net.rs:2116 — `addrport.is_none()` at line 2108 then `addrport.unwrap()`; bind once with let-else.
- crates/libtransmission/src/net.rs:2164 — Raw `*const u8` cursor parsers (`from_compact`, `from_compact_ipv4`, `from_compact_ipv6`) returning a pointer; take `&[u8]` and return the remainder.
- crates/libtransmission/src/net.rs:2401 — Manual `*mut ifaddrs` walk with `while` plus a labeled block to emulate `continue` (`break 'cont` at line 2434); use an iterator and `continue`.
- crates/libtransmission/src/net.rs:1749 — `static AtomicBool` for log-once; use `std::sync::Once` or `OnceLock`.
- crates/libtransmission/src/net.rs:2272 — Inline `if` expression to pick the buffer size; use a `const` with `max`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/net.rs:1647,1665,1833,1953,2031,1762,1777 — Seven setsockopt and two getsockopt sites repeat the same `&x as *const i32 as *const c_void` plus `size_of_val(&x) as socklen_t` shape; one integer-option helper covers them.
- crates/libtransmission/src/net.rs:1925 — `tr_netBindTCPImpl` repeats the socket and nonblocking setup of `createSocket` (line 1713) without its EAFNOSUPPORT suppression and buffer logging; share the helper or document the difference.
- crates/libtransmission/src/net.rs:2079 — `TR_ASSERT!((session as *const tr_session) != null)` on a `&mut` reference is always true, so it checks nothing.
- crates/libtransmission/src/net.rs:2191 — `new__2((address_sv,))` wraps the argument in a tuple, a transpile leftover; a plain argument suffices (same at line 2574).
- crates/libtransmission/src/net.rs:2137 — Single-function `is_valid_for_peers_helpers` module wrapping `is_martian_addr`; a private fn is enough.
- crates/libtransmission/src/net.rs:2502 — `is_global_unicast` is a 21-term `!a && !b && ...` chain; a const array of predicates reads more clearly.
- crates/libtransmission/src/net.rs:2669 — `to_sockaddr` duplicates the field-write pattern across the IPv4 arm (2669-2681) and the IPv6 arm (2685-2700).
- TEST-ONLY: none found; each of the 19 functions checked (tr_net_strerror through to_sockaddr, excluding the diffserv helpers) has a caller outside net.rs in production code.

## COMPLEXITY
- crates/libtransmission/src/net.rs:2326 — `to_interface_index`, about 7 branches, nesting depth 4 at lines 2428-2457 (while, labeled block, if, if-let).
- crates/libtransmission/src/net.rs:1796 — `tr_net_open_peer_socket`, about 11 branches (allowsTCP/valid check, seed buffer, bind, connect with errno compound, tmperrno filter).
- crates/libtransmission/src/net.rs:1917 — `tr_netBindTCPImpl`, about 12 branches (socket, nonblocking, keepalive, IPv6-only, bind with message selection, listen).
- crates/libtransmission/src/net.rs:1629 — `tr_netSetDiffServ`, about 6 branches, nesting depth 3.
- crates/libtransmission/src/net.rs:2502 — `is_global_unicast`, 21 short-circuit `&&` terms in one expression.

## REWRITE?
no — the range is mostly thin FFI wrappers; the listed refactors (typed sockaddr views, slice-based compact parsers, Option/Result returns) are local and do not need a rewrite.
