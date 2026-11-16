# crates/libtransmission/src/shim/iter.rs
lines: 158 | unsafe: 21

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/shim/iter.rs:20,27,28,31 — FFI-required — raw `*mut T` output sink writes through a pointer into C-owned buffers (e.g. crates/libtransmission/src/rpc_server.rs:1146 writes into `iov_base`), so the trait-level `unsafe fn put` and the pointer advance (`self.add(1)`) are required.
- crates/libtransmission/src/shim/iter.rs:45,51 — removable-with-refactor (split `OutputIt` into a safe trait for `Vec`/`tr_strbuf` sinks and an unsafe raw-pointer trait) — the `Vec` and `tr_strbuf` bodies perform no unsafe operation; `unsafe` is inherited only from the trait.
- crates/libtransmission/src/shim/iter.rs:61,64,74,76,84,91 — removable-with-refactor (become safe once the raw-pointer sink has its own unsafe trait) — these wrappers only forward the trait contract; production callers such as crates/libtransmission/src/announcer_http.rs:1407 and web_utils.rs:173 already pass non-raw sinks.
- crates/libtransmission/src/shim/iter.rs:103,111,117,143,150,153 — removable-with-refactor (drop `unsafe` at the call sites once Vec/`tr_strbuf` sinks are safe) — test-only blocks.
- crates/libtransmission/src/shim/iter.rs:125,127,134,136 — FFI-required — test-only blocks that exercise the raw-pointer sink (`copy`/`copy_n` into `*mut u8`) and `offset_from`.

## RUSTIFY
- crates/libtransmission/src/shim/iter.rs:14 — C++ output-iterator emulation (`put` then advance); idiomatic `Extend<T>` (or `Vec::extend_from_slice`) covers the `Vec` and `tr_strbuf` cases with no custom trait.
- crates/libtransmission/src/shim/iter.rs:26 — raw `*mut T` cursor advanced by `add(1)`; needed only where a C buffer is written, otherwise `&mut [T]` with a `split_first_mut`-style cursor.
- crates/libtransmission/src/shim/iter.rs:61 — manual `for &value in &src[..n]` loop with a per-element `unsafe` call; idiomatic form is `Extend`/`for_each` once the sink is safe.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/iter.rs:36 — `BackInserter` (L37) and `back_inserter` (L40) are a wrapper over `&mut C` whose only job is to forward `push`/`append`; `Vec` and `tr_strbuf` could implement the sink trait directly. Callers are crates/libtransmission/src/utils/show.rs:662, crates/libtransmission/src/rpcimpl.rs:1835, and crates/libtransmission/src/peer_mgr.rs:5132,6148,6234.
- crates/libtransmission/src/shim/iter.rs:84 — `transform` repeats the same loop shape as `copy_n` (L61-67) with a mapping closure; one helper can express both.

## COMPLEXITY
- none

## REWRITE?
no — the file is small and the raw-pointer sink is still needed by FFI-facing callers; the cleanups are local to this file.
