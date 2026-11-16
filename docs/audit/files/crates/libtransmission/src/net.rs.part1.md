# crates/libtransmission/src/net.rs [lines 1-1353]
lines: 1353 | unsafe: 46

## BUG?
- crates/libtransmission/src/net.rs:942,957 — `from_compact_ipv4`/`from_compact_ipv6` are safe `pub fn`s that take a raw `*const u8` with no length and read through it (callee at 2281/2306 is also safe), so safe callers can read arbitrary memory; upstream has the same unbounded read but Rust exposes it as a safe API.
- crates/libtransmission/src/net.rs:1173,1175 — IPv6 address hash uses `DefaultHasher` instead of libstdc++ `_Hash_bytes`, so hash values diverge from upstream (tagged net.023); harmless unless persisted or compared across builds.
- crates/libtransmission/src/net.rs:1175 — `finish() as usize` truncates the u64 hash on 32-bit targets; harmless for bucketing.
- crates/libtransmission/src/net.rs:714,725 — `*const u32`/`*const u16` reads of `addr6` rely on the `tr_address__addr` union's 4-byte alignment coming from `in_addr`, not from `in6_addr` (align 1 in libc); correct today but fragile.
- crates/libtransmission/src/net.rs:1102,1106 — `wrapping_add` in const initializers silently hides overflow that plain `+` would reject at compile time.

## UNSAFE
- crates/libtransmission/src/net.rs:338,352,364,974,994,1009,1031 — removable-with-refactor (write into `Vec<u8>` / `impl Extend<u8>` instead of a raw-contract `OutputIt`) — the `unsafe fn`s exist only because `shim::copy_n` (shim/iter.rs:61) is unsafe for raw sinks.
- crates/libtransmission/src/net.rs:341,343,355,983,985 — removable-with-refactor (use `to_ne_bytes()` and `extend_from_slice`/iteration, dropping `shim::slice_from_raw_parts`) — raw byte views of live locals made only to feed `copy_n`.
- crates/libtransmission/src/net.rs:372,378,977,997,1017 — removable-with-refactor (disappears with the group above) — pure forwarding of the caller's contract.
- crates/libtransmission/src/net.rs:1013,1035 — FFI-required — reads the OS `sockaddr`/`sockaddr_storage` layout handed back by the socket API; 1035 is the prefix-cast of `sockaddr_storage`.
- crates/libtransmission/src/net.rs:476,487,499,510,522,534,547,560,573,585,597,610,623,634,647,659 — removable-with-refactor (replace the `tr_address__addr` union with a safe representation such as `std::net::Ipv4Addr`/`[u8; 4]`) — each reads byte 0/1/2 of `s_addr` through a raw pointer behind an `is_ipv4()` check.
- crates/libtransmission/src/net.rs:670 — removable-with-refactor (same union replacement; `Ipv4Addr::is_broadcast()`) — union field read.
- crates/libtransmission/src/net.rs:681,692,703,736,747 — removable-with-refactor (`std::net::Ipv6Addr::is_unspecified/is_loopback/to_ipv4_mapped/is_unicast_link_local/is_multicast`) — calls through `shim::sys::IN6_IS_ADDR_*` on a union field, not a libc call site in this range.
- crates/libtransmission/src/net.rs:714,725 — removable-with-refactor (`Ipv6Addr::segments()` comparisons) — raw `u32`/`u16` pointer casts into `addr6`.
- crates/libtransmission/src/net.rs:848 — removable-trivially (`libc::in6_addr { s6_addr: [0; 16] }` is a safe zero value; name the field instead of `mem::zeroed()`).
- crates/libtransmission/src/net.rs:1164,1171 — removable-with-refactor (same union-to-enum refactor as 476; a `match` on the address enum gives safe access) — union field reads in `ip_hash`.

## RUSTIFY
- crates/libtransmission/src/net.rs:86,91 — C-macro `sockerrno!`/`set_sockerrno!` wrapping `shim::errno()`; `std::io::Error::last_os_error()` / `raw_os_error()` cover it without exported macros.
- crates/libtransmission/src/net.rs:275,277,279,281 — `tr_address_type` is a `u8` newtype with sentinel consts, and `NUM_TR_AF_INET_TYPES` doubles as the invalid default and `TR_AF_UNSPEC` (C++ integer-as-enum); `#[repr(u8)] enum` with explicit variants fits.
- crates/libtransmission/src/net.rs:942,957 — raw `*const u8` cursor returned alongside the value (out-pointer style); take `&[u8]` and return the remaining slice.
- crates/libtransmission/src/net.rs:1009,1031 — raw `*const sockaddr` with null sentinel, and an `Option<&sockaddr_storage>` cast back to raw; pass the typed reference or an enum instead.
- crates/libtransmission/src/net.rs:1013,1017 — `is_some()` check followed by `as_ref().unwrap()`; `if let Some(sa) = ...` is the idiomatic form.
- crates/libtransmission/src/net.rs:1258 — C++ implicit `operator int` mapped to a named method; `impl From<tr_diffserv_t> for i32` is the idiomatic form.
- crates/libtransmission/src/net.rs:770,776 — hand-written `if`-max over `CompactAddrBytes` mirroring `std::max_element`; a literal with a `const _: () = assert!` is simpler.
- crates/libtransmission/src/net.rs:105,134,883,1022,1260 — explicit `return x;` at function tail throughout the range; drop `return` and the semicolon.

## DRY / YAGNI / KISS
- crates/libtransmission/src/net.rs:252-256,873-875,1248-1251 — `new__2` constructors bind `let mut this = Self { ... }; this`; the struct literal can be returned directly.
- crates/libtransmission/src/net.rs:186-196,434-444,1067-1077 — three identical `PartialOrd::partial_cmp` bodies built on `operator_lt`; `#[derive(PartialOrd, Ord)]` on `tr_port` (u16 ordering matches) or `Some(self.compare(other))` for the other two.
- crates/libtransmission/src/net.rs:181,201,217,429,449,458,1062,1082 — `operator_lt/eq/ne/le/gt` method wrappers duplicate the `PartialEq`/`PartialOrd` trait impls beside them.
- crates/libtransmission/src/net.rs:336-345,350-357 — `to_compact_ipv4` and `to_compact_ipv6` are the same copy with different source slices; one generic over `&[u8]` would serve both.
- crates/libtransmission/src/net.rs:473-660 — 16 `is_ipv4_*` predicates each repeat `self.is_ipv4() && unsafe { ... add(0) ... as i32 as u32 == N }`; a single `ipv4_octets()` helper with array comparison removes the repetition.
- crates/libtransmission/src/net.rs:942-951,957-966 — `from_compact_ipv4`/`from_compact_ipv6` on `tr_socket_address` are identical apart from the callee; one generic helper covers both.
- crates/libtransmission/src/net.rs:974-999 — `to_compact__2` is a one-line forwarder to the static `to_compact`; the two entry points duplicate each other.
- crates/libtransmission/src/net.rs:1130-1138,1196-1199 — unit struct `std__hash__tr_socket_address` exists only as a namespace for associated fns; free functions or `impl Hash` directly would be simpler.

## COMPLEXITY
- none

## REWRITE?
yes — the `tr_address` union with raw-pointer byte reads (lines 476-747, 765, 1164-1171) drives most of the 46 unsafe lines and the repeated predicates; an `IpAddr`-based enum collapses them. The remainder is a mechanical port.
