# crates/tr-openssl-sys/tests/link.rs
lines: 55 | unsafe: 4

## BUG?
- none

## UNSAFE
- crates/tr-openssl-sys/tests/link.rs:5 — FFI-required — EVP digest calls on a raw context.
- crates/tr-openssl-sys/tests/link.rs:27 — FFI-required — RAND_bytes into a 32-byte array whose length matches the call (SAFETY comment at 25-26 is accurate).
- crates/tr-openssl-sys/tests/link.rs:34 — FFI-required — X509_free on NULL.
- crates/tr-openssl-sys/tests/link.rs:41 — FFI-required — d2i_X509 with a raw input cursor.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — small FFI tests; the `len: u32` out-param matches the OpenSSL signature.
