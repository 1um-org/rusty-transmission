# crates/libtransmission/src/tr_dht.rs lines 1-757
lines: 757 | unsafe: 28

## BUG?
- crates/libtransmission/src/tr_dht.rs:363 — a negative `hash_size` makes `0..(hash_size as usize)` write about 2^64 bytes past `hash_return`, while upstream `std::fill_n` with a negative count does nothing.
- crates/libtransmission/src/tr_dht.rs:367,370,373 — C++ `string_view` accepts a null pointer with length 0, but `slice::from_raw_parts` (if `shim::slice_from_raw_parts` wraps it) is UB for null, so null `v1`/`v2`/`v3` with zero length is unsound.
- crates/libtransmission/src/tr_dht.rs:464,472 — `new()` returns `Box<Self>` with no lifetime tied to `mediator`, and L472 erases that lifetime, so `Drop` (L550,558) can dereference a mediator the caller has already dropped.
- crates/libtransmission/src/tr_dht.rs:124,132,144,148,214,233 — the trait methods are safe `fn`s that forward raw pointers and lengths unchecked into C, so safe callers can cause UB.
- crates/libtransmission/src/tr_dht.rs:389 — `size as i32` truncates for `size > i32::MAX`; this matches upstream `static_cast<int>`, so it is noted, not a divergence.
- crates/libtransmission/src/tr_dht.rs:689 — the return code of `nodes()` is ignored; upstream also ignores it, but a failed call reads as zero counts and reports `Broken` (L701).

## UNSAFE
- crates/libtransmission/src/tr_dht.rs:126,130,134,138,142,146,150 — FFI-required — trait default bodies call the dht C API; the methods are safe `fn`s, so pointer validity is not checked by the type system (see BUG at L124).
- crates/libtransmission/src/tr_dht.rs:363,367,370,373,378,400 — FFI-required — raw byte writes, slice construction over C-supplied buffers, and `libc::sendto` on dht buffers, all inside `extern "C"` entry points.
- crates/libtransmission/src/tr_dht.rs:484,488,490,492,524 — removable-with-refactor (own timers and state via Rc/Weak handles and return an owned value instead of `Box::into_raw`/`from_raw`) — the raw `this_ptr` is shared with timer closures and reclaimed manually.
- crates/libtransmission/src/tr_dht.rs:472 — removable-with-refactor (make `tr_dht_impl` generic over a mediator lifetime, `&'a mut dyn Mediator`, instead of transmuting to a raw pointer) — lifetime erased by `transmute`.
- crates/libtransmission/src/tr_dht.rs:550,558,585,604,689 — removable-with-refactor (hold the mediator as a borrowed reference, not a raw pointer) — raw deref of `mediator_` to reach `api()` and `may_write_config_dir()`.
- crates/libtransmission/src/tr_dht.rs:574,593 — removable-with-refactor (zero-initialise via a struct literal or `Default` where the bindgen type allows) — `mem::zeroed()` on plain C structs.
- crates/libtransmission/src/tr_dht.rs:580 — removable-with-refactor (safe accessor on `tr_address` for the IPv4 member) — union read guarded only by the `is_ipv4()` check.
- crates/libtransmission/src/tr_dht.rs:599 — removable-with-refactor (copy the `s6_addr` bytes field by field) — `transmute` between two distinct `in6_addr` types, relying on identical layout.

## RUSTIFY
- crates/libtransmission/src/tr_dht.rs:124,128 — out-params `num`, `num6`, `good_return`, `dubious_return`, `cached_return`, `incoming_return` — return a tuple or small struct of counts.
- crates/libtransmission/src/tr_dht.rs:132 — out-param `tosleep: *mut i64` — return the sleep duration as a value.
- crates/libtransmission/src/tr_dht.rs:190-193 — `#[repr(C)]` on a Rust struct holding a `Box<dyn>` field; it is not FFI-safe and nothing passes it to C.
- crates/libtransmission/src/tr_dht.rs:214,233 — pointer plus length pairs (`pex`/`n_pex`, `msg`/`msglen`) — take `&[tr_pex]` and `&[u8]`.
- crates/libtransmission/src/tr_dht.rs:363 — manual index loop zeroing the buffer — `slice::from_raw_parts_mut(..).fill(0)`.
- crates/libtransmission/src/tr_dht.rs:378 — `shim::copy_n` — use `copy_from_slice` on a mutable slice.
- crates/libtransmission/src/tr_dht.rs:428-449 — integer-as-enum: `SwarmStatus` is a `u8` newtype with associated consts — use `#[repr(u8)] enum` with derived `Ord`, since the variants are already in order.
- crates/libtransmission/src/tr_dht.rs:500-501 — clones `state_filename_` only to satisfy the borrow checker before `init_state`.
- crates/libtransmission/src/tr_dht.rs:504,506 — out-param `&mut bootstrap_queue_` filled by helpers — return a `VecDeque`.
- crates/libtransmission/src/tr_dht.rs:511 — `std::ptr::null()` sentinel for the optional `v` argument — acceptable at the FFI call only.
- crates/libtransmission/src/tr_dht.rs:653 — `TR_BAD_SOCKET` sentinel returned from `udp_socket` — return `Option<tr_socket_t>`.
- crates/libtransmission/src/tr_dht.rs:664 — out-param `setme_node_count: Option<&mut i32>` — return the count alongside the status.
- crates/libtransmission/src/tr_dht.rs:343,389,400,653 — `return x;` in tail position — drop the keyword.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_dht.rs:664,744 — YAGNI: `setme_node_count` is never passed `Some` anywhere in the file (both call sites pass `None`), so the out-param is unused.
- crates/libtransmission/src/tr_dht.rs:437,439,441,443,445,463,567,613,635,663,731,741,751 — eight separate `impl tr_dht_impl` blocks and five one-const `impl` blocks for `SwarmStatus`; merge into one block each.
- crates/libtransmission/src/tr_dht.rs:568-608 — the IPv4 and IPv6 branches each repeat the socket-address build and `ping_node` call; share one helper.
- crates/libtransmission/src/tr_dht.rs:621-624 — jitter-and-reschedule logic duplicated from `on_periodic_timer` (L909-912); extract one helper.
- crates/libtransmission/src/tr_dht.rs:486,504 — `tr_pathbuf::new__2((&config_dir, ...))` path join repeated for `dht.dat` and `dht.bootstrap`; use one helper.
- crates/libtransmission/src/tr_dht.rs:189-215 — `tr_dht__Mediator` exists only to hold `api_`, reached through `base()`/`base_mut()` indirection (L204-205, L211-212); KISS: the mediator can own the API directly.
- crates/libtransmission/src/tr_dht.rs:132,233 — two `sockaddr` types for the same C struct (`tr_dht_sys::sockaddr` at L132 and `libc::sockaddr` at L233); pick one.
- crates/libtransmission/src/tr_dht.rs:732,742,752 — three `is_ready` variants named `is_ready`, `is_ready__2`, `is_ready__3` to dodge overloading; name them by purpose.

## COMPLEXITY
- crates/libtransmission/src/tr_dht.rs:664 — `swarm_status`: about 8 branches (early return, two `if let`, an `||` threshold chain, and three further thresholds), nesting depth 2.

## REWRITE?
no — the module is a thin FFI and mock seam; the targeted changes above (lifetime-tied mediator, `#[repr(u8)]` enum, slice APIs, Rc/Weak timer handles) remove most unsafe without a rewrite.
