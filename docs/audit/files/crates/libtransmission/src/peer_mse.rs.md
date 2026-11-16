# crates/libtransmission/src/peer_mse.rs
lines: 507 | unsafe: 1

## BUG?
- crates/libtransmission/src/peer_mse.rs:146,169 — `Filter::decrypt` and `Filter::encrypt` are safe `pub fn`s taking raw `*const T`/`*mut T` and forward them to the unsafe copy at :210 (and to `arc4.process` at :203, which is outside any unsafe block), so safe callers can trigger UB that the SAFETY precondition at :209 says the caller must rule out.
- crates/libtransmission/src/peer_mse.rs:210 — `copy_nonoverlapping` is UB for partially overlapping distinct buffers, whereas upstream `std::copy_n` (peer-mse.cc copy in `process`) tolerates overlap when the destination precedes the source, so this diverges from the C++ line.
- crates/libtransmission/src/peer_mse.rs:203 — `arc4.process(buf_in as *const u8, buf_len, ...)` treats `buf_len` as a byte count for any generic `T`, which is only correct for `T = u8`, and nothing in the signatures at :146, :169, :189 restricts `T`.
- crates/libtransmission/src/peer_mse.rs:343-360 — `import_bits` accepts a slice of any length with no size check (upstream enforces the size by type via `std::array`), so an over-long input silently shifts high bytes out; current call sites at :431 and :457-458 pass exact sizes, so this is latent.
- crates/libtransmission/src/peer_mse.rs:368-390 — `export_bits<BITS, N>` does not tie `N` to `BITS / 8`, so a mismatched `N` silently truncates the high bytes with no assert (upstream fixes the size by type at peer-mse.cc:369).
- crates/libtransmission/src/peer_mse.rs:118-119,242-243 — `#[derive(Debug)]` on `DH` and `Filter` would print `private_key_`, `secret_` and the arc4 key state, and `#[derive(Copy)]` lets key material be silently duplicated without zeroization.
- crates/libtransmission/src/peer_mse.rs:449-453 — `setPeerPublicKey` does no range check on the peer key (0, 1 or >= Prime) before exponentiation; upstream does the same, so this is a carried-over gap rather than a new divergence.

## UNSAFE
- crates/libtransmission/src/peer_mse.rs:210 — removable-with-refactor (change `process`/`encrypt`/`decrypt` to take `&[T]` and `&mut [T]` and use `copy_from_slice`, with the null-pointer branch at :195 dropped) — the block exists only to copy between caller-supplied raw pointers; no FFI boundary is visible in this file.

## RUSTIFY
- crates/libtransmission/src/peer_mse.rs:69,71 — C++-mangled alias names `DH__private_key_bigend_t` and `DH__key_bigend_t` should be plain `[u8; N]` aliases or a newtype with a descriptive name.
- crates/libtransmission/src/peer_mse.rs:146,169,189,192 — raw-pointer-plus-length signatures are a C++ out-param pattern; take `&[T]` input and `&mut [T]` output instead.
- crates/libtransmission/src/peer_mse.rs:351-356 — manual `for`-loop with `ret <<= 8; ret += walk` should use the wide integer's big-endian byte constructor if the shim provides one.
- crates/libtransmission/src/peer_mse.rs:372-390 — C++ reverse-iterator loop is translated into a manual index counter with `wrapping_sub`/`wrapping_add` and a `__idx` name; `for b in ret.iter_mut().rev()` expresses this directly.
- crates/libtransmission/src/peer_mse.rs:394,399 — `LazyLock` globals stand in for C++ `constexpr` values (`Generator`, `Prime`), adding a runtime parse on first use where a `const` would suffice if the shim permits it.
- crates/libtransmission/src/peer_mse.rs:427-429 — an all-zero array is used as the "public key not yet computed" sentinel; `Option<DH__key_bigend_t>` would make the cache state explicit.
- crates/libtransmission/src/peer_mse.rs:413,426,449 — camelCase method names (`randomPrivateKey`, `publicKey`, `setPeerPublicKey`) follow the C++ names rather than Rust snake_case.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mse.rs:31,296 — `use crate::tr_macros::*;` is imported twice.
- crates/libtransmission/src/peer_mse.rs:33-34,292 — `use crate::tr_arc4::*;` is imported twice and the explicit `use crate::tr_arc4::tr_arc4;` at :34 is redundant with the glob.
- crates/libtransmission/src/peer_mse.rs:294 — `use crate::tr_assert::*;` appears unused in this file.
- crates/libtransmission/src/peer_mse.rs:54-57,61-64 — each DH constant gets its own `impl DH` block; one block would do.
- crates/libtransmission/src/peer_mse.rs:132-140,143-151,155-163,166-174 — the encrypt and decrypt halves are identical apart from which field they touch and could share one helper taking `&mut bool` and `&mut tr_arc4`.
- crates/libtransmission/src/peer_mse.rs:473-504 — `decrypt_init` and `encrypt_init` differ only in the key label order and could share one helper parameterized by label.
- crates/libtransmission/src/peer_mse.rs:80-82 — `let mut this = Self { ... }; this` is just `Self { ... }`.
- crates/libtransmission/src/peer_mse.rs:98-100 — explicit `return` on the final expression of `secret()`; also at :181, :441.
- crates/libtransmission/src/peer_mse.rs:331,337 — `DH::KeySize.wrapping_mul(u8::BITS as usize)` uses `wrapping_mul` on a constant where plain `*` is clearer.
- crates/libtransmission/src/peer_mse.rs:455-461 — `let secret = { powm(...) };` has a redundant block around the call.

## COMPLEXITY
- none

## REWRITE?
no — a small, mostly mechanical port; fix the raw-pointer API at :146,:169 and the duplicates in place rather than rewrite.
