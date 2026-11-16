# crates/libtransmission/src/bitfield.rs
lines: 1178 | unsafe: 9

## BUG?
- crates/libtransmission/src/bitfield.rs:527 — the inherited upstream-bug UB-bitfield-001 is reproduced: the assert bounds ret by `begin.wrapping_sub(end)`, which is vacuous when begin < end; the bound should be end - begin.
- crates/libtransmission/src/bitfield.rs:412-414,432-433 — count_range with end <= begin is only rejected by TR_ASSERT; in release, begin = end = 5 takes the single-byte path and returns the popcount of bits 5-7 instead of 0.
- crates/libtransmission/src/bitfield.rs:664,667 — set_true_count(0) on a zero-length bitfield (reached from set_raw line 796 or set_from_bools line 835) sets both have_all_hint_ and have_none_hint_, so has_all() (line 100) and percent() (lines 165-168) report an empty bitfield as full.
- crates/libtransmission/src/bitfield.rs:884,894,899-902 — set() never checks nth < bit_count_, so true_count_ can exceed bit_count_ and count() and percent() can exceed size; mirrors the C++ with no guard.
- crates/libtransmission/src/bitfield.rs:777-796 — set_raw masks spare bits only when byte_count equals the needed size; a longer buffer keeps spare bits that rebuild_true_count() counts, inflating true_count_ (same as C++ 775-795).
- crates/libtransmission/src/bitfield.rs:769,772,804,821 — public safe fns take raw pointers and dereference them, so any safe caller can pass a dangling pointer; mark them unsafe or take slices.
- crates/libtransmission/src/bitfield.rs:319 — wrapping_add in getBytesNeededSafe turns bit_count > usize::MAX-7 into a silently too-small byte count instead of failing; the upstream precondition is unenforced.

## UNSAFE
- crates/libtransmission/src/bitfield.rs:338,347 — removable-with-refactor (setAllTrue takes &mut [u8] and uses slice fill) — writes n bytes through a raw pointer whose length is only implied by bit_count.
- crates/libtransmission/src/bitfield.rs:374,378,381 — removable-with-refactor (rawCountFlags takes &[u8] and sums count_ones) — manual pointer walk over the caller's buffer.
- crates/libtransmission/src/bitfield.rs:772 — removable-with-refactor (set_raw takes &[u8]) — builds a slice from a raw pointer; keep a C-ABI wrapper only if a C caller exists.
- crates/libtransmission/src/bitfield.rs:821 — removable-with-refactor (set_from_bools takes &[bool]) — per-element deref of a raw bool pointer.
- crates/libtransmission/src/bitfield.rs:983,1027 — removable-trivially — the inner fill loops are `self.flags_[walk..last_byte].fill(0xff)` and `.fill(0)`; ensure_nth_bit_alloced(end) already guarantees the range is in bounds.

## RUSTIFY
- crates/libtransmission/src/bitfield.rs:325-351 — setAllTrue(*mut u8, bit_count) writes through a raw pointer; take &mut [u8] and fill.
- crates/libtransmission/src/bitfield.rs:366-388 — rawCountFlags(*const u8, n) is a pointer walk; use `flags.iter().map(|b| b.count_ones() as usize).sum()`.
- crates/libtransmission/src/bitfield.rs:769 — set_raw(ptr, byte_count) is out-param style; take `&[u8]`.
- crates/libtransmission/src/bitfield.rs:804 — set_from_bools(ptr, n) should take `&[bool]` and use enumerate.
- crates/libtransmission/src/bitfield.rs:214,446,450,468,516,789,826,871,964,972,976,1001,1003,1008,1016,1020,1076,1122,1164 — `as i32` emulates C integer promotion on u8 values; u8 bit ops work directly (e.g. `!first_mask` instead of `(!(first_mask as i32)) as u8`).
- crates/libtransmission/src/bitfield.rs:1047,1093 — operator_bitor_assign / operator_bitand_assign return &mut Self; implement BitOrAssign<&Self> and BitAndAssign<&Self>.
- crates/libtransmission/src/bitfield.rs:817-831,1069-1080,1115-1126,1156-1171 — manual while/index loops; use iter().zip(), enumerate() and any().
- crates/libtransmission/src/bitfield.rs:641,854,942 — ensure_nth_bit_alloced returns bool for the usize::MAX sentinel and callers early-return on it; make the impossible case a debug assert or use Option/Result.

## DRY / YAGNI / KISS
- crates/libtransmission/src/bitfield.rs:306-321 — getBytesNeeded and getBytesNeededSafe duplicate the same ceiling division; `usize::div_ceil(bit_count, 8)` replaces both without overflow.
- crates/libtransmission/src/bitfield.rs:1047-1088,1093-1134,1156-1171 — |=, &= and intersects repeat the same has_all/has_none short-circuit and byte-wise loop; factor one helper over the byte op.
- crates/libtransmission/src/bitfield.rs:957-995,1000-1038 — set_span's set and clear branches duplicate the walk/first-mask/last-mask logic; one pass parameterized by the fill byte (0xff or 0) removes half.
- crates/libtransmission/src/bitfield.rs:356-362 — doPopcount is a pass-through wrapper around tr_popcnt::<u8>::count; `u8::count_ones` replaces it along with the tr_popcnt import at line 296.
- crates/libtransmission/src/bitfield.rs:408,537,555 — count_flags__2 and count__2 are overload-flattening artifacts; rename to count_flags_range and count_range.
- crates/libtransmission/src/bitfield.rs:477-501 — the hand-unrolled 2x accumulator in count_flags__2 is a latency trick that a plain sum over the middle slice makes unnecessary.
- crates/libtransmission/src/bitfield.rs:266 — #[repr(C)] on a struct holding a Vec has no layout consumer visible in this file; drop unless a C ABI reads it.

## COMPLEXITY
- crates/libtransmission/src/bitfield.rs:910 — set_span, ~12 branches, nesting depth 4.
- crates/libtransmission/src/bitfield.rs:408 — count_flags__2, ~7 branches, nesting depth 4.

## REWRITE?
no — The file is a small, faithful bitset whose wire-format bit order and cached counts must be kept; refactor in place by replacing raw pointers, i32 casts and the duplicated set_span and operator loops.
