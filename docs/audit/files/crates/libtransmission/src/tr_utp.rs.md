# crates/libtransmission/src/tr_utp.rs
lines: 431 | unsafe: 10

## BUG?
- crates/libtransmission/src/tr_utp.rs:206 — `ss.udp_core_.as_ref().unwrap()` panics when `udp_core_` is None, and this path is reached from the `extern "C"` `utp_callback` (line 213), where a panic aborts the process.
- crates/libtransmission/src/tr_utp.rs:314,316,320 — `timer_callback` is a safe fn that dereferences the raw `vsession` pointer, so safe code can invoke UB by passing any pointer; it should be `unsafe` or take a checked reference.
- crates/libtransmission/src/tr_utp.rs:225,356,359 — the callback ID is read with `as u32` in the match but registered with `as i32`, so the same constants are cast to different signedness in two places.
- crates/libtransmission/src/tr_utp.rs:169 — the return value of `utp_getpeername` is ignored (upstream line 167 also ignores it); on failure the zeroed storage falls into the "Unknown socket family" warning at line 186, which misreports the cause.

## UNSAFE
- crates/libtransmission/src/tr_utp.rs:148 — FFI-required — `unsafe fn utp_on_accept` takes the raw session and socket that libutp hands to its accept callback, and dereferences them at lines 159 and 180.
- crates/libtransmission/src/tr_utp.rs:150 — removable-with-refactor (a shared safe zeroed-`sockaddr_storage` helper, as in tr_udp.rs:232) — an all-zero storage is a valid value, so the unsafe is not intrinsic.
- crates/libtransmission/src/tr_utp.rs:176 — removable-with-refactor (make `tr_socket_address::from_sockaddr` take `&libc::sockaddr_storage`) — the pointer is taken from a live local, then only read back.
- crates/libtransmission/src/tr_utp.rs:213,215-247 — FFI-required — `unsafe extern "C" fn utp_callback` is the libutp callback ABI, and the body reads the `utp_callback_arguments` union through a raw pointer.
- crates/libtransmission/src/tr_utp.rs:320,421 — FFI-required — `utp_check_timeouts` and `utp_destroy` are libutp calls on the context pointer.
- crates/libtransmission/src/tr_utp.rs:323 — removable-with-refactor (have `timer_callback` take `&mut tr_session` from one checked place) — the raw-to-mutable reborrow is only needed because the callback receives a `*mut c_void`.
- crates/libtransmission/src/tr_utp.rs:332,385,400,411 — FFI-required — `tr_utp_init`, `tr_utp_packet`, `tr_utp_issue_deferred_acks` and `tr_utp_close` pass the session pointer to libutp as userdata or as the context, and `tr_utp_packet` hands a raw buffer to `utp_process_udp`.

## RUSTIFY
- crates/libtransmission/src/tr_utp.rs:225,356,359 — integer-as-enum: libutp callback IDs are compared via `as u32` and registered via `as i32`; use one typed enum or one integer type.
- crates/libtransmission/src/tr_utp.rs:169,247,389 — two distinct `sockaddr` types (`libc::sockaddr` and `tr_libutp_sys::sockaddr`) are reconciled with pointer casts; use one type alias.
- crates/libtransmission/src/tr_utp.rs:141-142,278-303 — intervals are held as `f64` milliseconds and scaled by hand; `std::time::Duration::mul_f64` would express the same thing without the casts.
- crates/libtransmission/src/tr_utp.rs:180 — `addrport.is_some()` followed by `addrport.unwrap()`; use `if let Some(addr) = addrport`.
- crates/libtransmission/src/tr_utp.rs:206 — `udp_core_` is an Option that is always expected to be set; make it a non-Option field or use `expect` with a reason.
- crates/libtransmission/src/tr_utp.rs:261,392 — explicit `return` as the final expression of a function body.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_utp.rs:204-208 — `utp_send_to` is a one-line forwarder to `sendto` with an unwrap; inline it into the match arm at line 247.
- crates/libtransmission/src/tr_utp.rs:278-284,296-303 — the same `MinInterval + random_percent * (MaxInterval - MinInterval)` and `milliseconds(target as i64)` sequence is written twice; compute the min/max once from the branch and apply the formula once.
- crates/libtransmission/src/tr_utp.rs:269 — `let mut interval = milliseconds(0)` is overwritten in both branches before any read; `let interval = if ... { ... } else { ... };` removes the dead initialization.
- crates/libtransmission/src/tr_utp.rs:23 — `use libc;` is redundant in edition 2018+ (also at tr_udp.rs:22).

## COMPLEXITY
- none

## REWRITE?
no — this is small, faithful libutp callback glue; the needed cleanup is unifying the sockaddr types, removing the `utp_send_to` forwarder and making the callback surface safe, not a rewrite.
