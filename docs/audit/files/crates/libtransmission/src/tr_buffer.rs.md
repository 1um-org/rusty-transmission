# crates/libtransmission/src/tr_buffer.rs
lines: 838 | unsafe: 18

## BUG?
- crates/libtransmission/src/tr_buffer.rs:749 — the shared slice over `data()..data()+size` is still alive while the raw copy writes to `buf_` start, which overlaps it when begin_pos_ > 0 (aliasing hazard); use `self.buf_.copy_within(begin..begin+size, 0)`.
- crates/libtransmission/src/tr_buffer.rs:537 — `add` is a safe fn that reads `span_len` values through a caller-supplied raw `span_begin`, so safe callers can cause out-of-bounds reads; take `&[value_type]` instead.
- crates/libtransmission/src/tr_buffer.rs:271 — `to_buf` is a safe fn that writes `n_bytes` through a caller-supplied `*mut c_void`, an unsound API; take `&mut [value_type]` instead.
- crates/libtransmission/src/tr_buffer.rs:258,260 — needle bytes are reinterpreted as `n_bytes` elements of `value_type`, which reads past the needle when `value_type` is wider than u8 (mirrors upstream reinterpret_cast at tr-buffer.h line 92).
- crates/libtransmission/src/tr_buffer.rs:558 — `push_back<OneByteType>` has no size bound, and `add` then reads `size_of::<value_type>()` bytes from `&ch`, out of bounds when `value_type` is wider than `OneByteType`.
- crates/libtransmission/src/tr_buffer.rs:286,292,298 — a short buffer copies only `min(size, N)` bytes into a zeroed temp and returns a silently zero-padded integer while still draining the partial bytes; matches upstream, but the caller gets no short-read signal.
- crates/libtransmission/src/tr_buffer.rs:611 — an unknown address family only asserts in debug and writes nothing in release, so wire output is silently wrong; matches upstream default arm.
- crates/libtransmission/src/tr_buffer.rs:323 — `to_socket` returns 0 both for "zero bytes sent" and for "send failed with no `error` out-param", an ambiguous sentinel; matches upstream.

## UNSAFE
- crates/libtransmission/src/tr_buffer.rs:288,294,567,576 — removable-trivially — libc `ntohs`/`ntohl`/`htons`/`htonl` are pure; use `u16::from_be`, `u32::from_be`, `to_be()`.
- crates/libtransmission/src/tr_buffer.rs:311,622 — FFI-required — `libc::send` and `libc::recv` on a raw `tr_socket_t`.
- crates/libtransmission/src/tr_buffer.rs:249 — removable-with-refactor (compute `end()` from a slice length instead of raw `begin().add(size())`) — pointer arithmetic on a raw pointer.
- crates/libtransmission/src/tr_buffer.rs:260,262,266,275,540,749 — removable-with-refactor (take `&[T]`/`&mut [T]` and use `copy_from_slice`/`copy_within` instead of `shim::slice_from_raw_parts`/`copy_n`/`copy`) — raw-pointer views rebuilt from `data()`.
- crates/libtransmission/src/tr_buffer.rs:705,771 — removable-with-refactor (index `buf_` with `begin_pos_..end_pos_` ranges or return slices) — raw pointer offsets into the Vec.
- crates/libtransmission/src/tr_buffer.rs:833 — removable-with-refactor (return `&self.buf_[self.begin_pos_..self.end_pos_]`, which is safe) — `from_raw_parts` over the readable region.
- crates/libtransmission/src/tr_buffer.rs:600,606 — removable-with-refactor (typed safe accessor on `tr_address`, or match by value) — union field read through `addr_of!`.

## RUSTIFY
- crates/libtransmission/src/tr_buffer.rs:240,244,247,534 — raw pointer returns from `data`/`begin`/`end`/`reserve_space`; return slices instead.
- crates/libtransmission/src/tr_buffer.rs:302,617 — `Option<&mut tr_error>` out-param plus a 0 sentinel; return `Result<usize, tr_error>`.
- crates/libtransmission/src/tr_buffer.rs:271 — `*mut c_void` out-buffer; return `[u8; N]` or fill a `&mut [T]`.
- crates/libtransmission/src/tr_buffer.rs:279,284,290,296 — `to_uint8`..`to_uint64` round-trip through a temp plus `to_buf`; read a byte array with `from_be_bytes`.
- crates/libtransmission/src/tr_buffer.rs:558,562,571,580,588,593,601,607 — `&x as *const _ as *const c_void` writes; use `extend_from_slice(&x.to_be_bytes())`-style helpers.
- crates/libtransmission/src/tr_buffer.rs:537 — `add(*const c_void, usize)`; take `&[value_type]`.
- crates/libtransmission/src/tr_buffer.rs:597,604,610 — address family matched against integer constants `TR_AF_INET`/`TR_AF_INET6`; match on an enum.
- crates/libtransmission/src/tr_buffer.rs:800,801,802,803 — hand-rolled `begin_pos_`/`end_pos_` offsets over a Vec mirroring the C++ small::vector model; `VecDeque<T>` or Vec with compact-on-drain would drop the manual offset bookkeeping.
- crates/libtransmission/src/tr_buffer.rs:323,640,772 — explicit `return` at function end; use tail expressions.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_buffer.rs:810,821 — trait impls forward to same-named inherent methods at 691-785; the inherent methods exist only for forwarding, so implement the traits directly.
- crates/libtransmission/src/tr_buffer.rs:652,675,691,701,712,731,779 — seven separate `impl StackBuffer` blocks; merge into one.
- crates/libtransmission/src/tr_buffer.rs:546 — `add__2` duplicates `add` (537) under a C++-overload-style name; `new__2` (676) duplicates `new` (653) the same way.
- crates/libtransmission/src/tr_buffer.rs:800 — `const N: usize` is unused in the body (`buf_` is a plain Vec, see comment at 796), so every impl carries a dead const generic.
- crates/libtransmission/src/tr_buffer.rs:798 — `#[repr(C)]` on `StackBuffer` has no FFI use in this file; drop unless a caller relies on layout.
- crates/libtransmission/src/tr_buffer.rs:538,619 — `reserve_space` always returns `buflen == n_bytes` (line 772), so `_buflen` at 538 and the `min` at 619 are no-ops.
- crates/libtransmission/src/tr_buffer.rs:318,632 — the same errno-to-`tr_error` branch is written out twice in `to_socket` and `add_socket`.

## COMPLEXITY
- crates/libtransmission/src/tr_buffer.rs:reserve_space (732-773) — about 5 branches, nesting depth 4 at 742-758, plus two bare-brace wrapper blocks (735, 740) that add no logic.
- crates/libtransmission/src/tr_buffer.rs:add_socket (617-641) — about 4 branches, including a nested `if n_read == 0` inside the error `if let`.
- crates/libtransmission/src/tr_buffer.rs:to_socket (302-324) — about 3 branches (`n_bytes == 0`, `n_sent >= 0`, `if let Some`).
- crates/libtransmission/src/tr_buffer.rs:add_address (596-615) — 3 match arms, 2 of which carry an unsafe `addr_of!`.

## REWRITE?
yes — the trait surface is built on raw pointers, out-params and safe functions that dereference caller pointers; a slice-and-Result API over a Vec with offsets removes most of the 18 unsafe blocks and the soundness items above, at the cost of updating callers.
