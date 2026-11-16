# crates/libtransmission/src/tr_arc4.rs
lines: 176 | unsafe: 2

## BUG?
- crates/libtransmission/src/tr_arc4.rs:84 — `i % key_length` panics with division by zero when `key_length == 0` in a safe `init`; the upstream C++ reads `key[i % 0]` (UB-tr_arc4-001), so the guard is missing in both.
- crates/libtransmission/src/tr_arc4.rs:83 — `init` is a safe `pub fn` that reads `key_length` bytes through a caller-supplied `*const c_void` with no length or null check; safe callers can trigger undefined behaviour.
- crates/libtransmission/src/tr_arc4.rs:106 — `process` is a safe `pub fn` that reads `n_bytes` from `src` and writes `n_bytes` to `tgt` with no bounds checks; an oversized `n_bytes` from safe code is undefined behaviour.
- crates/libtransmission/src/tr_arc4.rs:50-56 — `new__2` is a safe constructor taking a raw key pointer and calling the unchecked `init`; same hazard as :83 reached through the constructor.

## UNSAFE
- crates/libtransmission/src/tr_arc4.rs:83 — removable-with-refactor (take `key: &[u8]` and index `key[i % key.len()]`) — the raw pointer exists only because the signature passes a pointer without its length.
- crates/libtransmission/src/tr_arc4.rs:106 — removable-with-refactor (take `src: &[u8]` and `tgt: &mut [u8]`, then zip the two) — the raw pointers and separate `n_bytes` duplicate what slice lengths already encode.

## RUSTIFY
- crates/libtransmission/src/tr_arc4.rs:50,62,97 — raw pointer plus length pairs (`*const c_void, usize`, `*const u8, usize, *mut u8`) should be slices `&[u8]` and `&mut [u8]`.
- crates/libtransmission/src/tr_arc4.rs:62-72 and :74-89 — `while` loops with manual `i` counters over 256 entries; `for (i, s) in self.s_.iter_mut().enumerate()` and `for i in 0..256` are the native forms.
- crates/libtransmission/src/tr_arc4.rs:101-109 — manual `while i != n_bytes` loop; `for (s, t) in src.iter().zip(tgt.iter_mut())` is the native form.
- crates/libtransmission/src/tr_arc4.rs:120-124 — `while ({ let __old = length; length = length.wrapping_sub(1); __old }) > 0` emulates C++ `length--`; `for _ in 0..length { self.arc4_next(); }` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_arc4.rs:136-140 — `arc4_swap` hand-rolls a three-step swap; `self.s_.swap(i, j)` does the same with no helper.
- crates/libtransmission/src/tr_arc4.rs:84,150,152,158 — C integer-promotion casts (`(x as i32 + 1) as u8`, `((a as i32 + b as i32) as u8) as usize`, nested `wrapping_add` on `usize` holding `u8` values) obscure the mod-256 arithmetic; `u8::wrapping_add` expresses it directly.
- crates/libtransmission/src/tr_arc4.rs:40 and :51 — `new` and `new__2` each repeat the struct literal `[0; 256], 0, 0`; `new__2` can call `Self::new()` and then `init`.

## COMPLEXITY
- none (`init` has two loops, `arc4_next` is straight-line; no branches beyond loop conditions).

## REWRITE?
no — the RC4 KSA and PRGA steps match the C++ original (verified at :84-86 and :148-158); the required changes are slice signatures and wrapping `u8` arithmetic.
