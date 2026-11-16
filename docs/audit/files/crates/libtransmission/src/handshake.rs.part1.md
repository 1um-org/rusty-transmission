# crates/libtransmission/src/handshake.rs [lines 1-1114]
lines: 1114 | unsafe: 13

## BUG?
- crates/libtransmission/src/handshake.rs:834 — `pad_b_len_` (u16) is assigned `read_buffer_size() as u16`, so buffers of 65536+ bytes wrap past the `PadbMaxlen` check; mirrors upstream truncation (already tagged UB-handshake-101 at line 833).
- crates/libtransmission/src/handshake.rs:488,491,494 — the `pad_len` returned by `mediator.pad()` is trusted to be <= `PadMax`; `walk.add(pad_len)` and the `write_bytes` length have no bounds check against `outbuf`.

## UNSAFE
- crates/libtransmission/src/handshake.rs:400,784,945,1023,1077 — removable-with-refactor (read_* return an outcome to the caller on `&mut self`, and the caller fires on_done after the borrow ends) — raw `this` pointer exists only because `fire_done` may destroy the handshake mid-method; documented by the SAFETY comments.
- crates/libtransmission/src/handshake.rs:414,752 — removable-with-refactor (safe accessor on `shim::SharedPtr` for `peer_io_`) — raw `get()` deref solely to call `is_incoming` / `display_name`.
- crates/libtransmission/src/handshake.rs:485,491,494 — removable-with-refactor (write into a `&mut [u8]` slice with `copy_from_slice` and indexing) — raw pointer walk over `outbuf`.
- crates/libtransmission/src/handshake.rs:488,576 — removable-with-refactor (hold the mediator as a borrowed `&dyn` trait object or pass it in, instead of dereferencing `*mut dyn`) — raw mediator deref.
- crates/libtransmission/src/handshake.rs:881 — removable-trivially (`iter_mut().zip()` over the digests instead of raw `x_or.add(i)` write) — raw write into reserved space.

## RUSTIFY
- crates/libtransmission/src/handshake.rs:305-355 — integer-as-enum: `tr_handshake__State` is a `u8` newtype with ~15 associated consts; use a real `enum` with explicit discriminants (ordering is preserved).
- crates/libtransmission/src/handshake.rs:161 — trait `pad(&self, setme: *mut c_void, max_bytes)` is a raw out-buffer; take `&mut [u8]` and return the written count.
- crates/libtransmission/src/handshake.rs:474-499 — hand-rolled raw pointer walk over a heap `Vec`; build the output with slice indexing and return `pad_len`.
- crates/libtransmission/src/handshake.rs:826,1034,1050 — out-param reads (`read_bytes(ptr, len)`, `read_uint32(&mut x)`, `read_uint16(&mut x)`); return values instead.
- crates/libtransmission/src/handshake.rs:877-884 — manual index `while` loop with `wrapping_add`; use a zipped iterator over the two digests.
- crates/libtransmission/src/handshake.rs:531-543 — `if is_empty { return None }` then `pop().unwrap()`; becomes `return dh_pool.pop();`.
- crates/libtransmission/src/handshake.rs:572-582 — `if is_none() { set }` then `unwrap()`; use `get_or_insert_with` (pop-or-create inside the closure).
- crates/libtransmission/src/handshake.rs:602-608 — `if is_some() { take().unwrap() }`; use `if let Some(dh) = self.dh_.take()`.
- crates/libtransmission/src/handshake.rs:517-518 — global `static` Mutex<Vec<DH>> pool (C++ `static inline`); could be owned by the owner of handshakes if global state is not required.

## DRY / YAGNI / KISS
- crates/libtransmission/src/handshake.rs:201-351 — one `impl` block per constant (about 35 blocks) and one per State variant; merge into a single impl per type.
- crates/libtransmission/src/handshake.rs:759 — `key_bigend_t` is a second alias of `DH__key_bigend_t`; use the one alias.
- crates/libtransmission/src/handshake.rs:576 — `DH::new(...)` fallback is built on every `get_dh()` call even when the pool supplies a key; `unwrap_or_else` avoids the key generation (upstream `value_or` is also eager).
- crates/libtransmission/src/handshake.rs:798,990,1011,1043,1058 — constant trace messages allocate via `b"...".to_vec()`; pass a `&str` or `bformat!` directly.

## COMPLEXITY
- read_vc (crates/libtransmission/src/handshake.rs:945) — ~7 branches, nesting depth 4 (while → if → if); the resync loop could be a helper.
- read_yb (crates/libtransmission/src/handshake.rs:784) — ~6 branches with a long sequential outbuf build (lines 850-933).

## REWRITE?
yes — the raw-pointer `this` pattern across five `unsafe fn`s and the integer-state newtype need a `&mut self` state machine that returns outcomes; this is structural, not line fixes.
