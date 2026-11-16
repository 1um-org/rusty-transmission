# crates/libtransmission/src/handshake.rs lines 1115-2307
lines: 1193 | unsafe: 35

## BUG?
- crates/libtransmission/src/handshake.rs:1375 — `pad_a_len_ = read_buffer_size() as u16` truncates buffers of 65536 bytes or more, so the `PadaMaxlen` early-exit at 1378 can pass on a truncated value (already tagged upstream-bug UB-handshake-102).

## UNSAFE
- crates/libtransmission/src/handshake.rs:1118,1271,1325,1407,1464,1579,1611,2120,2153 — removable-with-refactor (take `&mut self` and `&mut tr_peerIo` instead of the raw `*mut` pair; `done()`/`fire_done()` must return a state that the caller fires after the borrow ends) — the raw pointers exist so no `&mut` is held across the on_done callback (D-075(e)), and every body dereferences them.
- crates/libtransmission/src/handshake.rs:1212,1308,1504,1955,1974 — removable-with-refactor (pass `&dyn Mediator` into the call, or hold the mediator as an owned Rust handle, instead of the raw `*mut dyn` stored at 2259) — every mediator call is an unsafe deref of that stored pointer.
- crates/libtransmission/src/handshake.rs:1305,2123 — removable-with-refactor (use the `peer_io` / `&mut tr_peerIo` parameter instead of `(*this).peer_io_.get()`) — raw deref of the shared peer io member; 1305 reads the hash from the member even though `read_peer_id` receives `peer_io`.
- crates/libtransmission/src/handshake.rs:1298 — removable-trivially (`CStr::from_bytes_until_nul(&client)` replaces `shim::cstr_to_sv` over the NUL-terminated buffer; the `tr_clientForId` call itself stays).
- crates/libtransmission/src/handshake.rs:1721,1731,1736,1744,1752,1760,1768,1776,1784,1792,1800,1808,1816,1825 — removable-with-refactor (`can_read` takes `&mut tr_handshake` once the `read_*` methods take `&mut self`; the dispatch match and log/assert derefs become safe) — raw `handshake` pointer re-derived for each state call.
- crates/libtransmission/src/handshake.rs:1846 — removable-with-refactor (`on_error` takes `&mut self`/`&mut tr_peerIo`, so the closures `retry_plain`/`fail` capture plain references) — the whole body, including mediator and io calls at 1879 and 1886, sits in one `unsafe` block.
- crates/libtransmission/src/handshake.rs:2265,2275 — FFI-required (`set_callbacks` takes C-style fn pointers plus a `void*` context at 2275, so the handshake needs a stable raw address while the io holds it).
- crates/libtransmission/src/handshake.rs:2269 — removable-with-refactor (timer closure captures an owned or weak handle, not `this_ptr`) — calls `fire_timer` through a raw pointer from inside the closure.
- crates/libtransmission/src/handshake.rs:2306 — removable-with-refactor (build the `Box<Self>` first, then register io callbacks and the timer in a post-construction method on `&mut Box<Self>`; removes the into_raw/from_raw pair) — the raw context pointer at 2275 would still be needed for the C-style callbacks.

## RUSTIFY
- crates/libtransmission/src/handshake.rs:1505-1506 — `is_some() && as_ref().unwrap().is_running` followed by `info.unwrap()`; use `if let Some(info) = ...filter(|i| i.is_running)`.
- crates/libtransmission/src/handshake.rs:1958-1965 — `is_none() || !as_ref().unwrap().is_running` followed by `info.unwrap()`; use `let Some(info) = ...filter(...) else { return false }`.
- crates/libtransmission/src/handshake.rs:1710,1716 — `piece: &mut usize` out-param that is only ever set to 0; return the value instead if the callback type allows it.
- crates/libtransmission/src/handshake.rs:1175,1192,1206,1287,1366,1535 — `read_bytes(ptr as *mut c_void, len)` into fixed arrays; take a `&mut [u8]` slice so the length comes from the buffer.
- crates/libtransmission/src/handshake.rs:1984,1987,1990,1993 — `buf.add(ptr as *const c_void, len)` raw-pointer add; take `&[u8]` and drop the casts.
- crates/libtransmission/src/handshake.rs:1547,1553,1595 — `read_uint32(&mut field)` / `read_uint16(&mut field)` out-param reads; return the integer.
- crates/libtransmission/src/handshake.rs:2064,2072,2079,2081,2088,2090 — `n_choices: i32` manual index counter writing `choices[n_choices as usize]`; build the choice list per match arm as a slice or small array literal.
- crates/libtransmission/src/handshake.rs:1652,1683,2033-2050,2068-2095 — integer-as-enum: `crypto_select_` uses `0` as the "none selected" sentinel (1652) and `TR_*`/`CryptoProvide*` are C-style integer consts matched in switches; use `Option<CryptoSelect>` and an enum.
- crates/libtransmission/src/handshake.rs:2137-2141 — `Box::new(no-op)` allocated and swapped in on every `fire_done` call to emulate "take"; `Option<DoneFunc>::take()` does the same without the allocation.

## DRY / YAGNI / KISS
- crates/libtransmission/src/handshake.rs:1115,1268,1322,1404,1461,1576,1608,1708,1838,1940,2002,2026,2059,2117,2150,2163,2235 — one `impl tr_handshake { ... } }` block per method with mechanical `} }` closers; the methods can share a single impl block.
- crates/libtransmission/src/handshake.rs:1144,1153,1163,1180,1215,1234,1247,1339,1485,1643,1663,1670,1894,1927,2296 — `tr_logAddTraceHand!(&*this, b"...".to_vec())` repeated with the same receiver and `.to_vec()` conversion; a `trace_hand!(this, "literal")` helper would remove the repetition.
- crates/libtransmission/src/handshake.rs:2122-2123 — `unsafe { ... }` nested inside the `unsafe fn fire_done` body, which is already unsafe context.

## COMPLEXITY
- crates/libtransmission/src/handshake.rs:1710 `can_read` — about 14 branches (12-arm state match, loop, nested unsafe match).
- crates/libtransmission/src/handshake.rs:1118 `read_handshake` — about 12 branches, nesting depth 3 (encryption-mode checks inside the plaintext-prefix branch).
- crates/libtransmission/src/handshake.rs:1842 `on_error` — about 8 branches, nesting depth 3 (uTP check, then reconnect, then encryption-mode check).

## REWRITE?
no — the range is a line-by-line transliteration of the C++ with deviation tags; the raw-pointer discipline is needed for the D-075(e) callback ordering, and the 35 unsafe sites can be removed incrementally by moving `read_*` to `&mut self`.
