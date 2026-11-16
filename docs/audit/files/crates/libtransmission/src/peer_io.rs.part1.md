# crates/libtransmission/src/peer_io.rs [lines 1-1180]
lines: 1180 | unsafe: 25

## BUG?
- crates/libtransmission/src/peer_io.rs:873 — `as usize` truncates the u64 output-buffer size on 32-bit targets; the `max(Floor, ...)` result is not range-checked.
- crates/libtransmission/src/peer_io.rs:1046-1063 — when `utp_connect` fails the `utp_create_socket` socket is neither closed nor freed before falling through to the TCP path; upstream peer-io.cc:153-161 has the same omission (divergence matches upstream).
- crates/libtransmission/src/peer_io.rs:1096 — `get_socket[transport.0 as usize]` indexes a 2-element array with an unchecked `u8` newtype, so any preferred-transport value >= 2 panics (upstream `std::array` operator[] is UB).
- crates/libtransmission/src/peer_io.rs:276-282 — `write<T>` passes the element count `buf.size()` to `write_bytes`, which takes a byte count; correct only for `T = u8`, and `T` is not bounded to that (same as upstream template).
- crates/libtransmission/src/peer_io.rs:576 — the 5x growth factor of upstream `PeerBuffer` (peer-io.h:318, C++ line 574) is dropped; known deviation peer_io.115, but high-volume buffers now grow at the default rate.

## UNSAFE
- crates/libtransmission/src/peer_io.rs:605 — removable-with-refactor (return the error from `got_error` dispatch and invoke the callback after the borrow ends, as handshake.rs does) — `unsafe fn` takes `*mut tr_peerIo` only because the got_error callback may re-enter and free the object.
- crates/libtransmission/src/peer_io.rs:904 — removable-with-refactor (take `Option<&mut tr_bandwidth>` with a lifetime tied to the peer instead of a raw parent pointer) — converts raw `parent_bandwidth` into a reference.
- crates/libtransmission/src/peer_io.rs:914,949,1030,1072,1075,1091,1093,1118 — removable-with-refactor (take `&mut tr_session` / `&tr_session` once at the top of `create`/`new_outgoing` instead of re-dereferencing the raw `*mut tr_session` per call) — session is a raw pointer re-derived at each site, including inside the `while` loop.
- crates/libtransmission/src/peer_io.rs:927,930 — removable-trivially (call `set_socket` on the `Box` before any raw conversion, and drop the `Box::into_raw`/`from_raw` round trip) — the raw pointer is only needed to hand `this` to `set_socket`.
- crates/libtransmission/src/peer_io.rs:957,960,964,977,980,988,991,993 — removable-with-refactor (use a `new_cyclic`-style constructor that sets `weak_this`, the flush callback and bandwidth parent before the object is wrapped, so `create` needs no `io.get()` derefs) — object is mutated through a raw `get()` after it is already shared.
- crates/libtransmission/src/peer_io.rs:1046,1053,1164 — FFI-required (libutp: `utp_create_socket`, `utp_connect`, `utp_set_userdata`).
- crates/libtransmission/src/peer_io.rs:1152,1155 — FFI-required (libevent `event_new`); the `(*self.session_)` deref is removable with the session refactor above.

## RUSTIFY
- crates/libtransmission/src/peer_io.rs:87-108 — integer-as-enum: `ReadState` is a `u8` newtype with `Now/Later/Break/Err` consts; use `#[repr(u8)] enum ReadState`.
- crates/libtransmission/src/peer_io.rs:110-121 — integer-as-enum: `tr_preferred_transport` newtype with `TR_PREFER_UTP/TR_PREFER_TCP/TR_NUM_...` consts; a real enum also removes the `transport.0 as usize` index at line 1096.
- crates/libtransmission/src/peer_io.rs:129-134,688-694,736-739 — C-style callback triple (`Option<fn(*mut tr_peerIo, *mut c_void, ...)>` plus `user_data_: *mut c_void`); replace with a boxed `FnMut` per callback and drop `user_data`.
- crates/libtransmission/src/peer_io.rs:246-253 — out-param read `read_uint8(&mut u8)`; return the byte (sole caller peer_msgs.rs:4015).
- crates/libtransmission/src/peer_io.rs:1038-1084 — array of boxed closures indexed by transport to choose a connect method; a `match transport { ... }` returning `Option<tr_peer_socket>` is the idiomatic form.
- crates/libtransmission/src/peer_io.rs:1089-1103 — manual index `while` loop with per-iteration session re-deref; iterate over a copied `Vec` / slice with `for &transport in ...`.
- crates/libtransmission/src/peer_io.rs:1063,1079,1106 — error sentinels: `tr_peer_socket::new()` (checked with `is_valid()` at 1096) and `shim::SharedPtr::null()` as "no socket / no peer"; return `Option`.
- crates/libtransmission/src/peer_io.rs:905 — `if info_hash.is_some() { *info_hash.unwrap() } else { default }`; use `info_hash.copied().unwrap_or_default()`.
- crates/libtransmission/src/peer_io.rs:608-610 — `if is_some() { unwrap() }`; use `if let Some(cb) = (*this).got_error_`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_io.rs:164-556 — one `impl tr_peerIo { ... }` block per method (about 45 blocks, e.g. 164, 180, 193, 214, 225); merge into a single impl block.
- crates/libtransmission/src/peer_io.rs:383-401 — `bandwidth()` / `bandwidth__2()` pair with a name-mangling suffix; rename the mutable accessor to `bandwidth_mut()`.
- crates/libtransmission/src/peer_io.rs:1124 — constant trace message allocates via `b"...".to_vec()`; pass a `&str` or `bformat!` directly.
- crates/libtransmission/src/peer_io.rs:1148-1155 — two `event_new` calls differ only in event flag and callback; a helper taking `(flags, cb)` removes the duplication.
- TEST-ONLY: none in lines 1-1180 (checked external call sites for the accessors; each has production callers in peer_msgs.rs, handshake.rs, peer_mgr.rs or bandwidth.rs).

## COMPLEXITY
- crates/libtransmission/src/peer_io.rs:1023 `new_outgoing` — about 7 branches (utp if, utp_connect if, net-open if, is_valid if, while loop, two boxed closures); nesting depth 4 (while > if > block > closure).
- crates/libtransmission/src/peer_io.rs:1038 `get_socket__0` closure — 3 branches, nesting depth 3.
- crates/libtransmission/src/peer_io.rs:943 `create` — about 4 branches including the flush closure; nesting depth 3 (closure > if let > if).
- crates/libtransmission/src/peer_io.rs:1138 `set_socket` — 3 branches (if / else if / else), depth 2.
- crates/libtransmission/src/peer_io.rs:896 `new` — 1 branch, `info_hash` conditional (line 905).

## REWRITE?
no — The file is mostly one-line forwarders, and the raw-pointer core (re-entrant got_error, libevent/libutp userdata, weak self in `create`) must stay to preserve upstream lifetime behaviour; the findings are local refactors.
