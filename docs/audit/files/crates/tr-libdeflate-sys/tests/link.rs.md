# crates/tr-libdeflate-sys/tests/link.rs
lines: 51 | unsafe: 2

## BUG?
- crates/tr-libdeflate-sys/tests/link.rs:21-22 — the gzip output buffer is sized with `libdeflate_deflate_compress_bound`, but gzip output needs `libdeflate_gzip_compress_bound` (upstream/third-party/libdeflate/libdeflate.h:150), so incompressible input would make `libdeflate_gzip_compress` return 0; production crates/libtransmission/src/rpc_server.rs:1115 makes the same choice, though its 0-return path falls back to uncompressed output safely (rpc_server.rs:1131-1133).

## UNSAFE
- crates/tr-libdeflate-sys/tests/link.rs:6,18 — FFI-required — crc32 and compressor/decompressor C calls on raw buffers.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — a short FFI round-trip test; only the output bound should change.
