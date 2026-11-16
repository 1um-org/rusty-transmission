# crates/libtransmission/src/tests/phase4_regress.rs
lines: 456 | unsafe: 3

## BUG?
- crates/libtransmission/src/tests/phase4_regress.rs:45,63 — aliasing hazard: the reader thread holds a shared `&tr_bandwidth` derived from `root`, while the main thread creates `&mut` references to the same objects on every iteration (:63) and calls clamp, notify and allocate on them; this is sound only if all mutable state is interior-synchronised, which the test does not establish.
- crates/libtransmission/src/tests/phase4_regress.rs:65-67 — unwind hazard: EXPECT_LE and the notify and allocate calls run before `reader.join()` at :73; if one of them panics, `root` and `leaf` are dropped while the reader thread still dereferences `top.0` (:45), a use-after-free.
- crates/libtransmission/src/tests/phase4_regress.rs:451-453 — the release-only speed guard asserts a 0.5 s wall-clock limit, which can flake on a loaded CI runner.

## UNSAFE
- crates/libtransmission/src/tests/phase4_regress.rs:16 — removable-with-refactor (std::thread::scope borrowing the root bandwidth into the reader, which removes the `unsafe impl Send` and needs tr_bandwidth to be Sync) — the impl only smuggles a `*mut` across the thread boundary.
- crates/libtransmission/src/tests/phase4_regress.rs:45 — removable-with-refactor (same scoped borrow, so the reader takes `&tr_bandwidth` directly) — the deref is needed only because the pointer is raw.
- crates/libtransmission/src/tests/phase4_regress.rs:63 — removable-with-refactor (keep root and leaf as owned locals used directly by the main thread instead of re-deriving `&mut` from raw pointers at :56-57) — this is the access the BUG? aliasing item refers to.

## RUSTIFY
- crates/libtransmission/src/tests/phase4_regress.rs:13,37,56-57 — raw `*mut tr_bandwidth` used for cross-thread access; a scoped borrow replaces it.
- crates/libtransmission/src/tests/phase4_regress.rs:209-216 — `limbs_of` builds limbs with a manual byte index loop (`out[i / 8] |= (byte as u64) << (8 * (i % 8))`); chunking the big-endian bytes with `u64::from_be_bytes` expresses the same.
- crates/libtransmission/src/tests/phase4_regress.rs:218-224 — `wide_of` does the inverse with a manual shift loop; the same chunking applies.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/phase4_regress.rs:100-131 — the MSE prime literal is pasted as the modulus in most KA_768_160 rows although `MSE_PRIME_HEX` (:94) exists; reference one source.
- crates/libtransmission/src/tests/phase4_regress.rs:93 — the doc comment says this constant is the MSE prime from peer_mse.rs; copying it means two sources can drift, so importing it is preferable if it is exposed.
- crates/libtransmission/src/tests/phase4_regress.rs:226-229 — `cmp_limbs` allocates two Vec copies on every call, and divrem calls it once per bit at :285, so the oracle makes O(bits) allocations per division.
- crates/libtransmission/src/tests/phase4_regress.rs:369-378 and 405-418 — `known_answers` and `addback` repeat the same assert-equal-over-powm pattern.
- TEST-ONLY: crates/libtransmission/src/tests/phase4_regress.rs:13 SharedBandwidth, :160 Rng, :202 trim, :209 limbs_of, :218 wide_of, :226 cmp_limbs, :232 mul, :247 add, :261 sub_in_place, :273 divrem, :294 check_pair — oracle and helper code with no production caller; not removed now.

## COMPLEXITY
- crates/libtransmission/src/tests/phase4_regress.rs:23 bandwidth_cross_thread_raw_speed_read_does_not_panic — about 6 loop and branch points, nesting 3 (while, for, for).

## REWRITE?
no — each test is self-contained; the raw-pointer sharing in the bandwidth test can be replaced by a scoped borrow locally.
