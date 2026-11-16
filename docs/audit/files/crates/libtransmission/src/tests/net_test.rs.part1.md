# crates/libtransmission/src/tests/net_test.rs lines 1-938
lines: 938 | unsafe: 17

## BUG?
- crates/libtransmission/src/tests/net_test.rs:112,233 — calls safe `tr_socket_address::from_compact_ipv4/6(*const u8)` without `unsafe`, but net.rs:942,957 dereference that raw pointer, so the safe API is unsound for arbitrary pointers.
- crates/libtransmission/src/tests/net_test.rs:184,305 — calls safe `tr_pex::from_compact_ipv4/6(*const c_void, len, ...)` without `unsafe`, while peer_mgr.rs:4311,4350 read through the raw pointer, so the same unsound safe-over-raw-pointer pattern applies.
- crates/libtransmission/src/tests/net_test.rs:135,150,175,203,256,271 — `offset_from(...)` (isize) is cast with `as usize`, so a negative offset would wrap instead of failing cleanly (the EXPECT still fails, so impact is low).

## UNSAFE
- crates/libtransmission/src/tests/net_test.rs:68 — removable-with-refactor (safe byte-view or `read_unaligned` helper for sin_port in net.rs) — raw `sockaddr_storage` to `sockaddr_in` reinterpret read exists only to check network byte order of the port.
- crates/libtransmission/src/tests/net_test.rs:74 — removable-with-refactor (make `tr_socket_address::from_sockaddr` (net.rs:2601) take `&libc::sockaddr_storage` instead of `*const sockaddr`) — the test passes a live local, so a reference parameter is sound and needs no unsafe.
- crates/libtransmission/src/tests/net_test.rs:131,146,171,199,252,267,295,320 — removable-with-refactor (writers take `&mut [u8]` and return the written length instead of a raw `OutputIt` cursor; net.rs:364,994,1031, peer_mgr.rs:1104) — the target buffers are local arrays, so a safe slice API removes the unsafe entirely.
- crates/libtransmission/src/tests/net_test.rs:134,149,174,184,202,255,270 — removable-with-refactor (drop raw `offset_from` once writers return lengths) — the offsets only recover the written length from the raw cursor.

## RUSTIFY
- crates/libtransmission/src/tests/net_test.rs:112,233,184,305 — raw pointer plus separate length passed where a `&[u8]` slice would carry the length (net.rs:942,957; peer_mgr.rs:4311,4350).
- crates/libtransmission/src/tests/net_test.rs:128,143,168,196,249,264,292,317 — `let mut out = buf.as_mut_ptr()` out-cursor pattern (C++ `out = x.to_compact(out)`) should be a slice-plus-length API.
- crates/libtransmission/src/tests/net_test.rs:117,239,297,322 — compares end-of-buffer raw pointers instead of comparing slices or lengths.
- crates/libtransmission/src/tests/net_test.rs:56-60,374-378,434-438,492-496,552-556,612-616,670-674,722-726,774-778,826-830,878-882,930-934 — `ASSERT_TRUE(is_some)` then `.as_ref().unwrap()`; use `let Some(address) = ... else { panic!(...) }`.
- crates/libtransmission/src/tests/net_test.rs:102,126,217 — `TR_AF_INET.0 as usize` and `CompactAddrMaxBytes as usize` C-enum/int-as-index casts; use typed constants or `usize` consts directly.
- crates/libtransmission/src/tests/net_test.rs:60,88,90,120,131,164,171,199,241,252,288,295,320 — transliteration overload suffixes (`display_name__2`, `to_compact__2/__4`, `to_sockaddr__2`) leak into the test; idiomatic names would read better.
- crates/libtransmission/src/tests/net_test.rs:65 — `ss.ss_family as i32` compares against `libc::AF_INET` via a cast; a typed comparison avoids the cast.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/net_test.rs:372-380,432-440,490-498,550-558,610-618,668-676,720-728,772-780,824-832,876-884,928-936 — eleven identical predicate loops; one helper taking the table and predicate would replace them.
- crates/libtransmission/src/tests/net_test.rs:350-368,408-428,467-486,526-546,586-606,645-664,695-715,747-767,799-819,851-871,903-923 — each table repeats the same IPv6 and boundary-address rows; a shared address list with per-predicate expectations would remove the copy-paste.
- crates/libtransmission/src/tests/net_test.rs:63,164,288 — `sslen` is bound from `to_sockaddr` and never used.
- crates/libtransmission/src/tests/net_test.rs:28 — `use libc;` is redundant with the `libc` crate already in scope for the `libc::` paths.
- crates/libtransmission/src/tests/net_test.rs:133,148,173,183,201,254,269 — SAFETY comments copy-pasted as "out and buf (or compact6)" even where only `buf` is involved.

## COMPLEXITY
- none — the longest test, compact6 (lines 211-326), is linear with no branches; each predicate loop has a single assertion.

## REWRITE?
no — the test logic is linear and matches the C++ intent; the real debt is the raw out-pointer and raw-pointer input API shape in net.rs and peer_mgr.rs, which needs targeted refactors rather than a rewrite of this file.
