# crates/libtransmission/src/crypto_utils_openssl.rs
lines: 430 | unsafe: 17

## BUG?
- crates/libtransmission/src/crypto_utils_openssl.rs:218,282 — `EVP_MD_CTX_new()` is never null-checked, and `clear()` (L220, L284) passes the possibly-null handle straight to `EVP_DigestInit_ex`.
- crates/libtransmission/src/crypto_utils_openssl.rs:199,201 — an `EVP_DigestFinal_ex` failure is seen only by `TR_ASSERT` (debug builds) and the error log, so release builds return a zeroed digest as if it succeeded.
- crates/libtransmission/src/crypto_utils_openssl.rs:426 — `length as i32` silently truncates lengths above `i32::MAX`, so `RAND_bytes` fills only part of the buffer and still reports success (same as C++ `(int)length`).
- crates/libtransmission/src/crypto_utils_openssl.rs:378 — `der_length as i64` is passed where OpenSSL expects C `long`, which is 32-bit on LLP64 targets, with no range check.
- crates/libtransmission/src/crypto_utils_openssl.rs:252,316,414 — the safe `pub fn add` (two copies) and `tr_rand_buffer_crypto` take raw pointers plus a length and forward them to unsafe FFI, so safe callers can trigger UB.
- crates/libtransmission/src/crypto_utils_openssl.rs:358,395 — safe `tr_x509_store_add` and `tr_x509_cert_free` take raw handles, and `tr_x509_cert_free` lets safe code double-free the same X509.
- crates/libtransmission/src/crypto_utils_openssl.rs:121 — `cstr_to_sv` returns a `&'static [u8]` view over a stack buffer; the lifetime is false and the code is sound only because the view is used inside this function.

## UNSAFE
- crates/libtransmission/src/crypto_utils_openssl.rs:78,95,110,181,199,218,233,244,282,297,308,352,366,378,406,428 — FFI-required — direct OpenSSL calls, each with a SAFETY note; there are no `unsafe fn` or `unsafe impl` items.
- crates/libtransmission/src/crypto_utils_openssl.rs:121 — removable-with-refactor (`CStr::from_bytes_until_nul(&buf)` on the local array) — the raw-pointer cast only converts a zero-initialised local buffer into a byte slice.

## RUSTIFY
- crates/libtransmission/src/crypto_utils_openssl.rs:67,141-145,167-171 — C-style file/line passing through `*const c_char` and manual `concat!(file!(), "\0")`; `#[track_caller]` with `Location::caller()` removes both.
- crates/libtransmission/src/crypto_utils_openssl.rs:149-164 — `check_openssl_result` returns bool and logs as a side effect; a `Result` would let the caller decide what to log.
- crates/libtransmission/src/crypto_utils_openssl.rs:106-110 — a hand-rolled `[u8; 512]` plus raw `ERR_error_string_n` call; reading the result with `CStr::from_bytes_until_nul` is the idiomatic path.
- crates/libtransmission/src/crypto_utils_openssl.rs:190-203 — `digest_finish` uses an out-parameter `hash_length` and writes through a raw pointer from `digest.as_mut().as_mut_ptr()`; a safe wrapper over `EVP_DigestFinal_ex` returning a fixed array removes both.
- crates/libtransmission/src/crypto_utils_openssl.rs:211-236,275-300 — manual `EVP_MD_CTX_new`/free in constructor and `Drop` around a raw `handle_`; an owning RAII wrapper makes the handle type-safe and the constructor fallible.
- crates/libtransmission/src/crypto_utils_openssl.rs:252,316 — `add(&mut self, data: *const c_void, data_length: usize)` should take `&[u8]`.
- crates/libtransmission/src/crypto_utils_openssl.rs:341-354 — a null handle is the error sentinel (L344-347); `Option<NonNull<_>>` expresses that.
- crates/libtransmission/src/crypto_utils_openssl.rs:370-391 — `tr_x509_cert_new` returns null on failure and takes a `(*const c_void, usize)` pair; a `Result` taking `&[u8]` would remove the pointer-to-pointer cast at L378.
- crates/libtransmission/src/crypto_utils_openssl.rs:414-430 — `tr_rand_buffer_crypto(buffer: *mut c_void, length)` should take `&mut [u8]` and return `Result` instead of bool.

## DRY / YAGNI / KISS
- crates/libtransmission/src/crypto_utils_openssl.rs:211-271,275-335 — the `tr_sha1` and `tr_sha256` impls are identical apart from the EVP digest function and digest type; one generic type over a digest-algorithm trait removes about 60 lines.
- crates/libtransmission/src/crypto_utils_openssl.rs:178 — the `if data_length != 0` guard in `digest_add_bytes` is redundant, since `EVP_DigestUpdate` with length 0 is a no-op.
- crates/libtransmission/src/crypto_utils_openssl.rs:80-104 — a function-local `static` flag inside nested blocks emulates `static bool strings_loaded`; `std::sync::Once::call_once` expresses the same one-time init directly.

## COMPLEXITY
- none

## REWRITE?
no — this is a thin OpenSSL shim; the fixes are local (null check, slice-based APIs, one generic SHA type, RAII context).
