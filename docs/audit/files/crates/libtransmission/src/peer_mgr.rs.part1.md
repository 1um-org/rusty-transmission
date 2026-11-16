# crates/libtransmission/src/peer_mgr.rs lines 1-1413
lines: 1413 | unsafe: 7

## BUG?
- crates/libtransmission/src/peer_mgr.rs:920 — `step += 2` wraps on the u8 (`(step as i32 + 2) as u8`), so an unreachable peer with 254 or 255 fruitless attempts gets a 0 s or 10 s reconnect interval instead of the 120-minute cap; the C++ original (`auto step` of `uint8_t`, quoted at :914-919) has the same wrap, so it is inherited.
- crates/libtransmission/src/peer_mgr.rs:137 — the constructor increments the process-wide counter unconditionally, while Drop (:199) decrements only when the port is non-empty and the zero-port guard (TR_ASSERT at :134) is debug-only, so a zero-port peer built in a release build leaves the count permanently one too high; C++ `++n_known_connectable` has the same shape.
- crates/libtransmission/src/peer_mgr.rs:202 — `wrapping_sub` hides underflow and the only guard (`TR_ASSERT!(n_prev > 0)` at :204) is debug-only, so a double decrement in release wraps the counter near 2^64 and `candidates.reserve(...)` at :6529 (outside this chunk) panics or aborts.

## UNSAFE
- crates/libtransmission/src/peer_mgr.rs:137,202,216,262 — removable-with-refactor (replace `shim::UnsafeGlobal<usize>` at :981 with a `static AtomicUsize`) — unsynchronized process-wide counter reached through a raw pointer from `.get()`; no FFI requirement.
- crates/libtransmission/src/peer_mgr.rs:1093 — removable-with-refactor (give `tr_pex::to_compact` a safe sink type such as `&mut Vec<u8>` or `impl Write`) — the unsafety is inherited from `tr_socket_address::to_compact__2` (net.rs:994), which takes a raw output iterator; body has no own unsafe op.
- crates/libtransmission/src/peer_mgr.rs:1104,1110 — removable-with-refactor (take `&[tr_pex]` plus a safe sink instead of `*const tr_pex, usize`; callers peer_msgs.rs:2589,2631 already hold slices and pass `as_ptr()`/`len()`) — raw pointer plus length for a slice-shaped input; deref at :1110 is inside the unsafe fn.
- crates/libtransmission/src/peer_mgr.rs:1140,1150 — removable-with-refactor (take `&[tr_pex]` and build the result with `iter().map(...).collect()`; caller resume.rs:273,283 already holds a slice) — raw pointer plus length; deref at :1150 is inside the unsafe fn.

## RUSTIFY
- crates/libtransmission/src/peer_mgr.rs:981 — the global counter is a `static` behind `shim::UnsafeGlobal` with a non-snake-case name; an `AtomicUsize` static removes all four unsafe blocks at :137,:202,:216,:262.
- crates/libtransmission/src/peer_mgr.rs:705 — pex bit tests use `(pex_flags as i32) & (X as i32) != 0` casts; `pex_flags & X != 0` on u8 is the direct form (same at :713,:721,:729,:737).
- crates/libtransmission/src/peer_mgr.rs:759 — bit set/clear in `pex_flags()` round-trips through i32 casts; `ret |= X` and `ret &= !X` on u8 do the same (also :765,:778,:784,:797,:803,:816,:822,:832,:838).
- crates/libtransmission/src/peer_mgr.rs:757 — `is_some()` followed by `unwrap()` (also :776,:795,:814) should be `if let Some(v)` or `== Some(true)`; likewise :902 `is_some() && !unwrap()` is `== Some(false)`.
- crates/libtransmission/src/peer_mgr.rs:677 — manual `if x != u8::MAX { x = x + 1 }` with a cast round-trip at :679 is `saturating_add(1)`.
- crates/libtransmission/src/peer_mgr.rs:1107 — manual `while i < n_pex` index loop with `wrapping_add` (also :1147) should be a slice iterator; the pointer-plus-length signature (:1104) forces it.
- crates/libtransmission/src/peer_mgr.rs:1142 — `Vec::new()` plus `reserve` plus push loop (:1142-1156) is `iter().map(...).collect()`.
- crates/libtransmission/src/peer_mgr.rs:1183 — `operator_eq`/`operator_lt` wrapper methods plus hand-written PartialEq/PartialOrd; implement `Ord` once on `tr_pex` via `compare` and derive what is derivable.
- crates/libtransmission/src/peer_mgr.rs:1241 — free fn `tr_isPex` is non-snake-case, and its body at :1243 (`is_some() && as_ref().unwrap()`) is `is_some_and(|p| p.socket_address.is_valid())`.
- crates/libtransmission/src/peer_mgr.rs:277 — `display_name()` returns a raw `Vec<u8>` (also :1165) where C++ returned `std::string`; a `String` return is the idiomatic form if the content is always UTF-8.
- crates/libtransmission/src/peer_mgr.rs:1036 — `#[repr(C)]` on `tr_peer_info` (also :1232 on `tr_pex`) has no C-layout need visible in this chunk (the struct holds `Box<dyn FnMut>` and `Cell`); drop it unless an FFI consumer exists.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mgr.rs:108 — every method of `tr_peer_info` and `tr_pex` sits in its own `impl X { ... } }` block (65 `impl` blocks in lines 1-1413); one impl per type removes the noise.
- crates/libtransmission/src/peer_mgr.rs:154 — the second constructor repeats the 22-field struct literal of the first (:110-132); share the initializer or delegate.
- crates/libtransmission/src/peer_mgr.rs:703 — the five flag-to-field blocks in `set_pex_flags` (:703-741) and the five field-to-flag blocks in `pex_flags()` (:754-838) encode the same flag/field mapping twice; one table of (flag, field) pairs would serve both.
- crates/libtransmission/src/peer_mgr.rs:364 — accessors are inconsistent: `is_connectable`, `prefers_encryption`, `supports_holepunch` return `&Option<bool>` (:364,:404,:424) while `supports_utp` returns `Option<bool>` by value (:384); `Option<bool>` is Copy, so one style should be used.
- crates/libtransmission/src/peer_mgr.rs:1067 — the `let mut this = Self { .. }; this` binding pattern (also :110, :143, :154, :180, :1083-1085) adds nothing; return the literal directly.
- crates/libtransmission/src/peer_mgr.rs:1197 — `tr_pex::operator_lt` has no caller in the crate and `PartialOrd` does not use it; a dead-code-unit candidate (no caller found, not TEST-ONLY).
- crates/libtransmission/src/peer_mgr.rs:1307 — `use libc;` is redundant, and `RefCell`, `HashMap`, `BTreeMap`, `c_void`, `null_mut` (:1307-1310) have no use in lines 1-1413; prune them or confirm use in part 2.
- crates/libtransmission/src/peer_mgr.rs:279 — the `__2` suffix (`display_name__2`, `is_valid__2`, `new__2`, `to_compact__2`, `to_variant__2`) is applied to different signatures with no descriptive meaning; rename by purpose.
- crates/libtransmission/src/peer_mgr.rs:137 — the counter update expression is copied at :137 and :262 and mirrored at :202; one helper `adjust_known_connectable(delta)` removes the duplication.

## COMPLEXITY
- crates/libtransmission/src/peer_mgr.rs:748 — `pex_flags` (748-845): about 11 branches (five if/else pairs plus nested is_some/unwrap), nesting depth 3.
- crates/libtransmission/src/peer_mgr.rs:897 — `get_reconnect_interval_secs` (897-965): about 8 branches (two ifs and a 6-arm match), nesting depth 2.

## REWRITE?
no — the chunk is a mechanical transliteration of the C++ logic; the fixes (one impl per type, u8 bit ops, saturating_add, AtomicUsize counter, slice-based pex helpers) are local and keep behavior.
