# crates/tr-curl-sys/tests/link.rs
lines: 20 | unsafe: 1

## BUG?
- crates/tr-curl-sys/tests/link.rs:17 — `ver.contains("OpenSSL")` fails for a libcurl built on another TLS backend (SecureTransport, GnuTLS, Schannel); the check depends on the linked curl, not on this crate.

## UNSAFE
- crates/tr-curl-sys/tests/link.rs:6 — FFI-required — calls libcurl global, easy and version C APIs through raw handles.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — a 20-line FFI smoke test; only the OpenSSL substring check is backend-specific.
