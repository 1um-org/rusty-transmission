# crates/libtransmission/src/tr_udp.rs
lines: 712 | unsafe: 25

## BUG?
- crates/libtransmission/src/tr_udp.rs:581,590 — `pub fn sendto` is safe but dereferences the caller's raw `to` pointer (line 590) with no null check, so a safe caller can trigger UB.
- crates/libtransmission/src/tr_udp.rs:622 — `buf` is turned into a slice with `shim::slice_from_raw_parts` in a safe fn with no null or length validation, so a null `buf` with nonzero `buflen` is UB.
- crates/libtransmission/src/tr_udp.rs:444-446,523-525 — `event_new` may return null and the `sys_event_add` result is discarded, so a socket can stay bound without ever being polled and nothing is logged (upstream also ignores the result).
- crates/libtransmission/src/tr_udp.rs:635,645 — errno is read at 645 after `display_name__2()` at 635 may allocate and clobber it; the same order exists upstream, so capturing errno first would be safer.
- crates/libtransmission/src/tr_udp.rs:238 — the `from_sa` closure returns a raw pointer that escapes the `&mut from` borrow used at lines 295, 305 and 319, so the aliasing rules are not enforced by the borrow checker.

## UNSAFE
- crates/libtransmission/src/tr_udp.rs:59,64,69,74,79,84,89,94,103,108 — FFI-required — each is the single libc/libevent/strerror call inside a safe wrapper.
- crates/libtransmission/src/tr_udp.rs:113,585 — removable-with-refactor (make `tr_socket_address::from_sockaddr` take `&libc::sockaddr_storage` or a byte slice) — both callers already hold a live reference or a slice that is converted to a raw pointer only to be converted back.
- crates/libtransmission/src/tr_udp.rs:222 — FFI-required — the libevent callback ABI requires an `unsafe extern "C"` fn with a raw userdata pointer.
- crates/libtransmission/src/tr_udp.rs:232 — removable-with-refactor (a shared safe zeroed-`sockaddr_storage` helper in the shim) — an all-zero `sockaddr_storage` is valid, so the unsafe is not intrinsic.
- crates/libtransmission/src/tr_udp.rs:269 — removable-with-refactor (give `tr_utp_issue_deferred_acks` a `&mut tr_session` parameter) — the raw pointer is only passed through.
- crates/libtransmission/src/tr_udp.rs:290,295,305,315,444,523 — removable-with-refactor (one checked accessor for the callback's session pointer instead of a raw deref per field) — each site repeats `(*session)` on the same pointer.
- crates/libtransmission/src/tr_udp.rs:319 — removable-with-refactor (make `tr_utp_packet` take `&[u8]` and `&sockaddr`) — the wrapper only forwards raw pointers.
- crates/libtransmission/src/tr_udp.rs:357 — removable-with-refactor (pass `&tr_session` into the methods that need it, or hold a lifetime-bound reference) — the raw `session_` self-pointer is the only reason for this deref.
- crates/libtransmission/src/tr_udp.rs:590 — removable-with-refactor (make `sendto` take `&libc::sockaddr`) — the function only reads the family field through the raw pointer.
- crates/libtransmission/src/tr_udp.rs:622 — removable-with-refactor (make `sendto` take `&[u8]`) — the slice is built from a raw pointer only because the signature takes one.

## RUSTIFY
- crates/libtransmission/src/tr_udp.rs:581 — public `sendto` takes `*const c_void`, `usize` and `*const sockaddr`; take `&[u8]` and `&sockaddr` instead.
- crates/libtransmission/src/tr_udp.rs:146,157,396,475 — `< 0` and `!= 0` sentinel checks on libc results; wrap them in `Result` (or `io::Result`) so the error path is explicit.
- crates/libtransmission/src/tr_udp.rs:169,177 — getsockopt returns the value through `&mut i32` and `&mut socklen_t` out-params and a sentinel return; return `io::Result<i32>` instead.
- crates/libtransmission/src/tr_udp.rs:286,299-301 — byte-by-byte `buf[0] as i32 == b'd' as i32` chains; use slice patterns or `buf[..n].starts_with(...)`.
- crates/libtransmission/src/tr_udp.rs:290-295,305 — `is_some()` followed by `as_mut().unwrap()`; use `if let Some(dht) = ...`.
- crates/libtransmission/src/tr_udp.rs:610-614,633-635 — `addrport.is_some()` followed by three `addrport.as_ref().unwrap()` calls; use `if let Some(addr) = &addrport`.
- crates/libtransmission/src/tr_udp.rs:630-637 — `let mut display_name = Vec::new()` then reassigned inside an `if`; use `Option::map_or_default` or a single expression.
- crates/libtransmission/src/tr_udp.rs:256-257 — `buf.len().wrapping_sub(1)` hides the intent; use `buf.len() - 1` or a named constant.
- crates/libtransmission/src/tr_udp.rs:407,425,486,504 — `shim::fmt_runtime` with `&[(&str, &dyn Display)]` arrays mirrors C++ fmt; `format!` with named arguments would remove the dyn-slice boilerplate.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_udp.rs:376-451,453-530 — the IPv4 and IPv6 blocks in `tr_udp_core::new` are near-identical (socket, reuseable, bind address, nonblocking, bind, diffserv, buffers, event_new, event_add) and differ only by family; a single `open_udp_socket(family)` helper would remove about 70 lines.
- crates/libtransmission/src/tr_udp.rs:407,486 and 425,504 — the non-blocking and bind warning messages are duplicated per family, differing only by the word IPv4/IPv6.
- crates/libtransmission/src/tr_udp.rs:376-380,455-458 — empty `if !session.has_ip_protocol(...) { // no IPv4; do nothing }` branches mirror the C++ structure; `if session.has_ip_protocol(...) { ... }` is simpler.
- crates/libtransmission/src/tr_udp.rs:22 — `use libc;` is redundant in edition 2018+ (the crate name is already in scope).
- crates/libtransmission/src/tr_udp.rs:437-439,516-518 — `setSocketDiffServ` and `set_socket_buffers` calls repeat per family; they fall out of the helper above.

## COMPLEXITY
- crates/libtransmission/src/tr_udp.rs:222 — `event_callback` (lines 222-342): about 14 branches including a four-term `&&` chain and a loop with an early return; nesting depth 4.
- crates/libtransmission/src/tr_udp.rs:359 — `tr_udp_core::new` (lines 359-541): about 24 branches, nesting depth 4, two copies of the same socket setup.
- crates/libtransmission/src/tr_udp.rs:125 — `set_socket_buffers` (lines 125-217): about 10 branches, nesting depth 3.
- crates/libtransmission/src/tr_udp.rs:581 — `sendto` (lines 581-649): about 9 branches including a `&&` chain and nested `else if`.

## REWRITE?
no — this is a faithful port with safety wrappers; the remaining work is de-duplicating the IPv4/IPv6 setup and replacing the raw-pointer `sendto` and session-pointer surface, not a rewrite.
