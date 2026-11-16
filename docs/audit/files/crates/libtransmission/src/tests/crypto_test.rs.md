# crates/libtransmission/src/tests/crypto_test.rs
lines: 551 | unsafe: 4

## BUG?
- crates/libtransmission/src/tests/crypto_test.rs:147,167 — `cstr_to_sv` scans until a NUL with no length bound; safe only because the 128-byte buffers are zero-initialised past the input length, so a decrypt that wrote 128 non-zero bytes would read out of bounds.
- crates/libtransmission/src/tests/crypto_test.rs:185,207 — `libc::memcmp` reads `hash1.len()` bytes from a 20-byte byte-string literal; an out-of-bounds read if the digest length ever differs from the literal length.

## UNSAFE
- crates/libtransmission/src/tests/crypto_test.rs:147,167 — removable-with-refactor (compare `&decrypted1[..Input1.len()]` slices directly instead of going through a C string) — the NUL-terminated C-string view is only needed to mirror the C++ `EXPECT_EQ(Input1, std::data(decrypted1))`.
- crates/libtransmission/src/tests/crypto_test.rs:185,207 — removable-trivially (`hash1 == *b"..."` slice equality) — `libc::memcmp` over two byte arrays of known length is a plain equality check.

## RUSTIFY
- crates/libtransmission/src/tests/crypto_test.rs:138,144,160,164 — `encrypt`/`decrypt` take raw pointer plus length and write through an out-pointer; a slice-in/slice-out signature would remove the pointer and length pair.
- crates/libtransmission/src/tests/crypto_test.rs:452,468,484 — `tr_rand_buffer*` take `(*mut c_void, len)`; a `&mut [u8]` signature would remove the cast and the manual length.
- crates/libtransmission/src/tests/crypto_test.rs:270,401,448,464,480,524,529,541 — manual `while` loops with a `let mut` counter and `wrapping_add(1)` at the tail; `for _ in 0..N` or `for i in 1..=N` would be idiomatic.
- crates/libtransmission/src/tests/crypto_test.rs:60-77 — `toString` hand-builds a bracketed byte vector with a manual push loop; a `format!`/`join(" ")` over the array would be shorter.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/crypto_test.rs:446,462,478 — three near-identical loops in `randBuf` differ only in which random-buffer function they call; a single loop over a function table would cover them.
- crates/libtransmission/src/tests/crypto_test.rs:210-226 — `hash3`, `hash4` and `hash5` repeat the same hex-string expectation with different inputs; a loop over the input cases would remove the repetition.
- crates/libtransmission/src/tests/crypto_test.rs:529-535,541-547 — the two random-buffer generation and round-trip blocks in `base64` are duplicated apart from the byte-range expression.
- crates/libtransmission/src/tests/crypto_test.rs:96-98,107-109 — each pair asserts the same secret equality twice, once via `toString` and once directly.
- crates/libtransmission/src/tests/crypto_test.rs:147-148,167-168 — the decrypt-then-compare block is written out twice for Input1 and Input2.

## COMPLEXITY
- none

## REWRITE?
no — this is a 1:1 port of a gtest file; the issues are local cleanups (unsafe removal, loop idioms, repeated assertions), not a structural problem.
