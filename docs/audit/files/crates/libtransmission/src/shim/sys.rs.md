# crates/libtransmission/src/shim/sys.rs
lines: 114 | unsafe: 5

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/shim/sys.rs:8,14 — FFI-required — `libc::__errno_location()` / `libc::__error()` return the thread's errno slot.
- crates/libtransmission/src/shim/sys.rs:23 — removable-with-refactor (`std::io::Error::last_os_error().raw_os_error()`) — reads errno through the standard library.
- crates/libtransmission/src/shim/sys.rs:28 — FFI-required — writes errno through the raw pointer; std has no errno setter.
- crates/libtransmission/src/shim/sys.rs:48 — FFI-required — test-only `libc::open` call that sets errno.

## RUSTIFY
- crates/libtransmission/src/shim/sys.rs:88-114 — the IN6 predicates slice and compare the raw `s6_addr` bytes by hand; `std::net::Ipv6Addr::from(a.s6_addr)` with `is_unspecified`, `is_loopback`, `is_multicast`, `is_unicast_link_local` and `to_ipv4_mapped().is_some()` express the same checks.
- crates/libtransmission/src/shim/sys.rs:63 — `_PATH_MOUNTED` is a raw pointer from a `c""` literal; `pub const _PATH_MOUNTED: &CStr = c"/etc/mtab";` is the idiomatic form, with callers using `.as_ptr()`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/sys.rs:70-78 — `S_ISREG` and `S_ISDIR` are identical apart from the `S_IFREG`/`S_IFDIR` constant; one helper taking the kind covers both.
- crates/libtransmission/src/shim/sys.rs:17-19 — misplaced doc comment: "The calling thread's errno." (line 17) documents `evutil_socket_t`, not `errno()` at line 21.

## COMPLEXITY
- none

## REWRITE?
no — this is a small set of libc and POSIX macro stand-ins; the RUSTIFY items are local replacements.
