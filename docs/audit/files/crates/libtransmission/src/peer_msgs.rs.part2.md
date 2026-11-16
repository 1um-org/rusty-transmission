# crates/libtransmission/src/peer_msgs.rs lines 1182-2378
lines: 1197 | unsafe: 27

## BUG?
- crates/libtransmission/src/peer_msgs.rs:1348 — `span.add(n_spans)` runs on the caller's `block_spans` pointer before any null check, so a null pointer with `n_spans == 0` is pointer arithmetic on null.
- crates/libtransmission/src/peer_msgs.rs:1364,1371,1380 — `wrapping_add`/`wrapping_sub` on byte offsets and block lengths silently hide overflow or underflow, where a checked or asserted form would surface it.
- crates/libtransmission/src/peer_msgs.rs:1466 — `update_interest()` has an empty body (upstream TODO), yet `on_piece_completed` at 1302-1303 relies on it to re-evaluate interest, so interest is never updated after a piece completes (mirrors the C++ TODO).
- crates/libtransmission/src/peer_msgs.rs:2177,2188,2199 — `*self as i32` in `log_param` prints u32 values >= 2^31 as negative in trace logs (mirrors the C++ `static_cast<int>`; logging only).
- crates/libtransmission/src/peer_msgs.rs:2349 — the pex timer closure captures the raw `this_ptr` by value, which dangles if the impl is ever moved; the existing `weak_this` field (1872) is the safe handle but is not used here.
- crates/libtransmission/src/peer_msgs.rs:2127,2245 — `msg_len as u32` truncates a `usize`; harmless for bounded peer messages but unchecked.

## UNSAFE
- crates/libtransmission/src/peer_msgs.rs:1191 — removable-with-refactor (give `tr_peer` a safe accessor for `peer_info` instead of deref through `UnsafeCell`) — the deref is only needed because `peer_info` is held in an `UnsafeCell`.
- crates/libtransmission/src/peer_msgs.rs:1214,1333,1757,2321 — removable-with-refactor (take `&mut self` and re-derive borrows after callbacks) — raw `this` receivers exist so no `&mut self` is live across the re-entrant `publish` callback (D-088, D-075(e)); removing them needs a redesign of that callback path.
- crates/libtransmission/src/peer_msgs.rs:1238,1923 — removable-with-refactor (drop once 1214 and 1333 take `&mut self`) — `self as *mut Self` exists only to feed the raw-receiver functions.
- crates/libtransmission/src/peer_msgs.rs:1221,1224,1430,1571,1643,2245,2268 — removable-with-refactor (store `tor_` as `&'a tr_torrent` or expose one safe `tor()` accessor) — raw deref of `tor_` that upstream guarantees outlives the peer.
- crates/libtransmission/src/peer_msgs.rs:1490,1524,1675,2250,2263,2308 — removable-with-refactor (one `io()`/`io_mut()` accessor, or `RefCell`/`&mut self` for `io_`) — `UnsafeCell::get` deref of `io_` repeated in six places.
- crates/libtransmission/src/peer_msgs.rs:1348,1351,1393,1396 — removable-with-refactor (one `slice::from_raw_parts` at the trait boundary in 1921-1923, then safe slice iteration) — walks the caller's raw `block_spans` pointer manually.
- crates/libtransmission/src/peer_msgs.rs:1559 — removable-with-refactor (store `session` as a reference or `Weak` rather than a raw deref) — raw deref of the session pointer.
- crates/libtransmission/src/peer_msgs.rs:1763 — removable-with-refactor (replace the fn-pointer plus `void*` callback with a stored closure) — the callback call passes a raw `this` derived from the unsafe `publish` path (D-081).
- crates/libtransmission/src/peer_msgs.rs:2347,2349 — removable-with-refactor (capture `weak_this` instead of a raw pointer in the timer closure) — raw pointer captured by a boxed `'static` closure.

## RUSTIFY
- crates/libtransmission/src/peer_msgs.rs:1333,1348,1355,1367,1387,1396 — raw `*const` span pointer plus count and manual `while` index loops; use a slice and `for block in block_begin..block_end`.
- crates/libtransmission/src/peer_msgs.rs:1587-1596 — `front().unwrap()` followed by `pop_front()`; `reqs.pop_front()` returns the `Option` directly.
- crates/libtransmission/src/peer_msgs.rs:1937-1988 — `is_message_length_correct` uses `switch`-style `return` in each arm and a mutable `len` rebinding; an expression `match` returning `bool` is the idiomatic form.
- crates/libtransmission/src/peer_msgs.rs:1948,1954,1964,1976,1980,2232,2330,2359 — message types are integer constants passed as `r#type: u8` (integer-as-enum), and `UT_PEX_ID.0`/`UT_METADATA_ID.0` unwrap newtypes at comparison sites; a typed enum with `TryFrom<u8>` would remove the raw integers.
- crates/libtransmission/src/peer_msgs.rs:1858,1870,1871 — `tor_: *mut tr_torrent` and the `callback_` fn-pointer plus `callback_data_: *mut c_void` pair are C++-style reference and `void*` handles; a stored closure or `&'a` reference replaces them.
- crates/libtransmission/src/peer_msgs.rs:2208-2210,2220-2222 — `buffer.add(ptr as *const c_void, len)` is a raw-pointer and length pair; `buffer.add(&[u8])` with a slice takes the same data safely.
- crates/libtransmission/src/peer_msgs.rs:2321 — `payload: *mut MessageReader` parameter; `&mut MessageReader` expresses the same contract.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_msgs.rs:1430,1571,1643,2245,2268 — the same `unsafe { &*self.tor_ }` deref with an identical SAFETY comment is repeated five times; one `tor()` accessor replaces them.
- crates/libtransmission/src/peer_msgs.rs:1490,1524,1675,2250,2263,2308 — the same `unsafe { &*self.io_.get() }` deref is repeated six times; one `io()` accessor replaces them.
- crates/libtransmission/src/peer_msgs.rs:2204-2214 and 2216-2226 — the `&[u8]` and `Vec<u8>` `tr_peerMsgsImpl__Arg` impls have identical bodies; one generic impl over `AsRef<[u8]>` covers both.
- crates/libtransmission/src/peer_msgs.rs:2169-2201 — the `u8`, `u16` and `u32` impls differ only in the width and the `add_uintN` call; a small macro removes the triplication.
- crates/libtransmission/src/peer_msgs.rs:1883-1900,1909-1929 — `tr_peerMsgs__virtual` and `tr_peer__virtual` methods are one-line forwarders to inherent methods of the same name, adding indirection without behaviour.
- crates/libtransmission/src/peer_msgs.rs:1466-1472 — `update_interest` is a no-op with only comments; it is called from `on_piece_completed` (1303), so it is dead behaviour in the port.
- crates/libtransmission/src/peer_msgs.rs:1675-1677 — the `io_` unsafe deref exists only to feed `TR_ASSERT!`, so it is unused in release builds.
- crates/libtransmission/src/peer_msgs.rs:1993-2166 — the variadic `protocol_send_message` emulation (`tr_peerMsgsImpl__Arg`, `tr_peerMsgsImpl__Args`, a macro, per-arity impls, and a helpers module that is mostly "no-equivalent" comments) is about 170 lines for five arities; callers building a byte body would remove it.
- crates/libtransmission/src/peer_msgs.rs:1416,1373,2349 — overload-mangled names (`update_active__2`, `piece_size__2`, `create__2`) are harder to read than distinct names.
- crates/libtransmission/src/peer_msgs.rs:1840-1848 — each constant and method is wrapped in its own `impl tr_peerMsgsImpl { }` block, a transliteration artifact that could be one block.

## COMPLEXITY
- crates/libtransmission/src/peer_msgs.rs:request_blocks (1333) — three nested loops (1345, 1355, 1367) plus an inner `if`-free body, depth 4, about 4 branch points.
- crates/libtransmission/src/peer_msgs.rs:parse_ltep (2321) — four-arm `if`/`else if` chain with a nested `if can_send_ut_pex()`, about 5 branches, depth 3.
- crates/libtransmission/src/peer_msgs.rs:set_choke (1248) — `if`/`else if` plus a nested `if peer_is_choked`, about 4 branches, depth 3.
- crates/libtransmission/src/peer_msgs.rs:is_message_length_correct (1937) — 8-arm `match`, about 8 branches.

## REWRITE?
yes — the raw-pointer span loops in `request_blocks` and the variadic `protocol_send_message` glue could be slice- and byte-based safe code; the raw `this` receivers must stay wherever a re-entrant callback can drop or re-enter the peer (D-088).
