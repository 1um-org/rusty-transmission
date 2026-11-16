# crates/libtransmission/src/shim/wide.rs
lines: 467 | unsafe: 0

## BUG?
- crates/libtransmission/src/shim/wide.rs:66 — `to_be_bytes` emits `BITS / 8` bytes, so when `BITS % 8 != 0` the top `BITS % 8` bits are silently dropped (`UintWide<70>` exports 8 bytes and loses bits 64-69).
- crates/libtransmission/src/shim/wide.rs:233 — the `u[top] == 0` and `v.len() == n` preconditions of `rem_in_place` are only `debug_assert`ed, so a release build would silently return a wrong remainder if a caller broke them; `powm` (lines 331, 340) satisfies them today, so this is latent.
- crates/libtransmission/src/shim/wide.rs:35 — `from_u64` writes `s.limbs[0]`, which does not exist for `BITS = 0` (`LIMBS` is 0 at line 31), so `UintWide::<0>::from_u64` panics; no caller uses width 0.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/wide.rs:116,140,210,307 — `iter_mut().for_each(|l| *l = 0)` is `fill(0)`.
- crates/libtransmission/src/shim/wide.rs:120,144 — `ShlAssign` and `ShrAssign` are hand-written index loops with a per-limb `bits == 0` special case; a word shift followed by one bit-shift pass expresses them more directly.
- crates/libtransmission/src/shim/wide.rs:362 — the manual zip loop copying `x` into `result.limbs` is `copy_from_slice` on the common prefix.
- crates/libtransmission/src/shim/wide.rs:30 — `pub const my_width2` keeps the C++ identifier; `BITS`/`WIDTH` is the Rust spelling, though renaming touches peer_mse.rs:431 and 457-458.
- crates/libtransmission/src/shim/wide.rs:26 — `Vec<u64>` limbs heap-allocate every value, and `powm` clones the operand limbs on each call (lines 320, 335); a fixed `[u64; N]` store is the idiomatic form but needs the const-expression workaround described in lines 6-7.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/wide.rs:55 — TEST-ONLY: `from_be_bytes` has no production caller (production uses peer_mse.rs:343 `import_bits`, a duplicate), so it is not removed now.
- crates/libtransmission/src/shim/wide.rs:65 — TEST-ONLY: `to_be_bytes` has no production caller (production uses peer_mse.rs:368 `export_bits`, a duplicate).
- crates/libtransmission/src/shim/wide.rs:78 — TEST-ONLY: `as_u64` has no production caller; it is used only by this file's tests.
- crates/libtransmission/src/shim/wide.rs:107 — `From<u64>` duplicates `from_u64` (line 33) with no added behaviour.

## COMPLEXITY
- crates/libtransmission/src/shim/wide.rs:230 — `rem_in_place`, roughly 10 branches (single-limb case, normalisation, the quotient-correction `while` with `||` and inner `break`, the add-back `if`, the un-normalise `if`), nesting depth 3.
- crates/libtransmission/src/shim/wide.rs:315 — `powm`, roughly 6 branches (assert, zero exponent, length check, square-and-multiply loop, two `if`s), nesting depth 2.
- crates/libtransmission/src/shim/wide.rs:113 — `shl_assign`, roughly 5 branches (range check, loop, two ternaries), nesting depth 2.

## REWRITE?
no — the limb arithmetic is isolated and checked against known Diffie-Hellman answers (tests at lines 399-411); the only larger change would be a bignum crate, which is a dependency decision rather than a rewrite.
