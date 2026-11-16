# crates/libtransmission/src/peer_io.rs [lines 1181-2361]
lines: 1181 | unsafe: 38

## BUG?
- crates/libtransmission/src/peer_io.rs:1313,1316 — after did_write_ (1306) may re-enter and pop or clear outbuf_info_, the code re-reads front_mut().unwrap() instead of the held entry, so it panics on empty or decrements a different entry (upstream wrote through a dangling reference).
- crates/libtransmission/src/peer_io.rs:1868 — flush_outbuf_trigger_.as_mut().unwrap() panics if the trigger is None (upstream dereferences unconditionally; no guard documents the invariant).
- crates/libtransmission/src/peer_io.rs:1926 — read_bytes silently clamps n_bytes to inbuf_ size, so read_uint16/read_uint32 (1976-1978, 1990-1992) return a zero or partial value with no signal to the caller (same as upstream read_bytes).
- crates/libtransmission/src/peer_io.rs:1483 — used = old_size.wrapping_sub(read_buffer_size()) hides a buffer that grew inside can_read_, and the huge result is then passed to notify_bandwidth_consumed at 1496 (mirrors upstream unsigned math).
- crates/libtransmission/src/peer_io.rs:1876 — safe pub fn write_bytes takes a raw *const c_void and reads n_bytes from it through filter_.encrypt with no unsafe on the signature, so any caller can cause an out-of-bounds read.
- crates/libtransmission/src/peer_io.rs:1922 — safe pub fn read_bytes takes a raw *mut c_void and writes n_bytes through it at 1924-1962 with no unsafe on the signature, so any caller can cause an out-of-bounds write.
- crates/libtransmission/src/peer_io.rs:2131 — safe pub fn utp_init takes a raw *mut struct_utp_context and passes it to unsafe FFI at 2136-2239 without being unsafe itself, so the soundness contract is not enforced by the signature.
- crates/libtransmission/src/peer_io.rs:2068 — errcode is cast to usize and used to index libutp's name table before the match, with no bounds check; a negative errcode produces a huge index (upstream has the same unchecked index).
- crates/libtransmission/src/peer_io.rs:2168 — after can_read_wrapper (2162), which may close the io, utp_read_drained((*args).socket) runs with no is_utp() or liveness re-check, unlike try_read at 1610 which re-checks for the same pattern.

## UNSAFE
- crates/libtransmission/src/peer_io.rs:1700,1721,1756,1777 — FFI-required — event_add/event_del on the live libevent events created in set_socket(), per the libevent contract.
- crates/libtransmission/src/peer_io.rs:2136,2176,2197,2218,2239 — FFI-required — libutp context option and callback registration on the live context passed to utp_init.
- crates/libtransmission/src/peer_io.rs:1228,1244,1254,1446 — removable-with-refactor (hold the session as a borrowed reference per call instead of the raw session_ pointer; the re-entrancy design D-080/D-081 must be preserved) — each one dereferences the raw session_ pointer to call allowsTCP, open a socket, set the socket, or take the session lock.
- crates/libtransmission/src/peer_io.rs:1272,1332,1547,1827 — removable-with-refactor (queue deferred work or use a Weak handle per callback instead of passing *mut tr_peerIo, which D-075(e) needs because callbacks may free the io) — raw-pointer re-entry for did_write_wrapper, try_write, try_read and the flush dispatch.
- crates/libtransmission/src/peer_io.rs:1432 — removable-with-refactor (same as above, for can_read_wrapper, whose parser re-enters the io and may free it).
- crates/libtransmission/src/peer_io.rs:2007,2064 — removable-with-refactor (same re-entry refactor as 1272) — on_utp_state_change and on_utp_error take *mut self because their callbacks can free the io.
- crates/libtransmission/src/peer_io.rs:1402,1643,2147,2184,2205,2226 — FFI-required — libevent and libutp extern "C" entry points that receive opaque userdata and must keep the C ABI.
- crates/libtransmission/src/peer_io.rs:1626 — FFI-required — wrapper around the libutp utp_read_drained call (the cfg(test) branch only records the pointer).
- crates/libtransmission/src/peer_io.rs:2068,2112 — removable-with-refactor (a static slice or array of &CStr indexed with get(errcode)) — raw pointer arithmetic over libutp's C name table via addr_of! and cast.
- crates/libtransmission/src/peer_io.rs:1942 — removable-with-refactor (write decrypted output into a &mut [u8] destination with copy_from_slice, drop walk.add) — pointer arithmetic on the caller's buffer.
- crates/libtransmission/src/peer_io.rs:2262,2271,2329,2336 — removable-with-refactor (test fixture owns the session through a safe wrapper rather than raw session derefs) — test harness dereferences the session and io raw pointers.
- crates/libtransmission/src/peer_io.rs:2314 — removable-with-refactor (pass an Arc or Weak clone instead of Box::into_raw/from_raw) — test callback reclaims a leaked Box.
- crates/libtransmission/src/peer_io.rs:2323,2354,2357 — FFI-required — test-only libc socketpair, write and close calls.

## RUSTIFY
- crates/libtransmission/src/peer_io.rs:1415,1659,1690,1705,1711,1726,1744,1761,1765,1782 — pending_events_ is a raw i16 bitmask cast through i32 at every use; a typed event-flag set removes the casts.
- crates/libtransmission/src/peer_io.rs:1304,1306 — is_some() followed by unwrap() on did_write_; `if let Some(cb)` is the idiomatic form.
- crates/libtransmission/src/peer_io.rs:1480,1481 — is_some()/unwrap() pair with a ReadState::Err fallback; map_or(ReadState::Err, ...) expresses it directly.
- crates/libtransmission/src/peer_io.rs:1922,1924,1876 — read_bytes and write_bytes take raw c_void pointers plus a length; &mut [u8] and &[u8] parameters remove the pointer walk at 1924 and 1942.
- crates/libtransmission/src/peer_io.rs:1929,1932,1934,1936,1946,1956 — n_decrypt_remain_ is checked with is_some() and then unwrapped six times; `if let Some(n_remain)` or as_mut() binds it once.
- crates/libtransmission/src/peer_io.rs:1972,1974,1976,1978,1986,1992 — read_uint16 and read_uint32 use an out-param setme; returning the parsed value is the idiomatic form.
- crates/libtransmission/src/peer_io.rs:2068,2112 — libutp's error-name table is indexed by raw pointer arithmetic; a static slice with get() replaces it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_io.rs:1688,1709 — the read-enable and write-enable blocks in event_enable are identical apart from the flag and event pointer; one helper covers both.
- crates/libtransmission/src/peer_io.rs:1744,1765 — the read-disable and write-disable blocks in event_disable duplicate each other the same way, and event_enable (1677) and event_disable (1736) mirror each other; one helper taking the flag and pointer would cover all four.
- crates/libtransmission/src/peer_io.rs:1366,1582 — try_write and try_read repeat the same can-retry check plus trace-log plus call_error_callback block.
- crates/libtransmission/src/peer_io.rs:2112 — recomputes the libutp error-name lookup already done at 2068.
- crates/libtransmission/src/peer_io.rs:2150,2187,2208,2229 — four identical null-userdata wrappers around the utp callbacks; one generic helper would cover them.
- crates/libtransmission/src/peer_io.rs:1534 — the `_ => {}` arm is unreachable if ReadState has only the four variants used here (Now, Break, Later, Err), as in upstream.
- crates/libtransmission/src/peer_io.rs:1889,1890 — `reslen` is bound and never used, and `mut resbuf` is not needed.
- TEST-ONLY: crates/libtransmission/src/peer_io.rs:1635 — P6_UTP_READ_DRAINED_AFTER_PULSE thread_local exists only under cfg(test).
- TEST-ONLY: crates/libtransmission/src/peer_io.rs:2258 — pulse_read_with_utp_socket is a test helper with no production caller.
- TEST-ONLY: crates/libtransmission/src/peer_io.rs:2312 — drop_last_ref_can_read is a test callback with no production caller.

## COMPLEXITY
- crates/libtransmission/src/peer_io.rs:1432 — can_read_wrapper, ~9 branches (while condition with five leaf terms, plus a four-arm match), depth 3.
- crates/libtransmission/src/peer_io.rs:1547 — try_read, ~8 branches (including the two-condition uTP block at 1604-1610), depth 2.
- crates/libtransmission/src/peer_io.rs:1332 — try_write, ~7 branches, depth 2.
- crates/libtransmission/src/peer_io.rs:1272 — did_write_wrapper, ~6 branches (while with two conditions, three inner ifs), depth 3.
- crates/libtransmission/src/peer_io.rs:1922 — read_bytes, ~5 branches, nesting depth 4 (1929, 1930, 1939).
- crates/libtransmission/src/peer_io.rs:1677 — event_enable, ~6 branches, four conditions.
- crates/libtransmission/src/peer_io.rs:1736 — event_disable, ~6 branches, four conditions.
- crates/libtransmission/src/peer_io.rs:2007 — on_utp_state_change, ~6 branches (five-arm if/else chain plus one inner if).
- crates/libtransmission/src/peer_io.rs:2064 — on_utp_error, ~5 branches (four-arm match plus early return).

## REWRITE?
no — This is a faithful FFI-bound port with deliberate re-entrancy handling (D-075, D-080/D-081); the findings are fixable with local refactors (typed event flags, slice APIs, one enable/disable helper, a bounds-checked name table) rather than a rewrite.
