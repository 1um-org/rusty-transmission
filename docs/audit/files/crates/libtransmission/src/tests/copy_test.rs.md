# crates/libtransmission/src/tests/copy_test.rs
lines: 169 | unsafe: 2

## BUG?
- crates/libtransmission/src/tests/copy_test.rs:107 — the return value of `tr_sys_file_read` is discarded; if a read fails or returns zero bytes, `bytes_read` stays 0 and the `while` at :99 never advances, so it loops forever. Upstream copy-test.cc:62 has the same unchecked call, so this is inherited rather than a port regression.
- crates/libtransmission/src/tests/copy_test.rs:90 — `fillBufferFromFd` is a safe `fn` that takes `*mut u8` and dereferences it at :93 and :107; the SAFETY comments at :92 and :106 depend on a caller guarantee that a safe fn cannot enforce.
- crates/libtransmission/src/tests/copy_test.rs:50,63 — `&(filename1 as *const u8)` passes a raw C-string pointer as a path component, which is only sound because callers pass NUL-terminated `c"..."` literals (:157, :159); any non-terminated pointer would be read past its end.
- crates/libtransmission/src/tests/copy_test.rs:77,79 — `tr_sys_path_remove__2(&path1, None)` ignores the cleanup failure; upstream copy-test.cc also discards the result of `tr_sys_path_remove`, so this matches the original.

## UNSAFE
- crates/libtransmission/src/tests/copy_test.rs:93 — removable-with-refactor (take `buf: &mut [u8]` and call `buf.fill(0)`, dropping `libc::memset`) — a plain zeroing of a caller-owned buffer; no FFI is involved.
- crates/libtransmission/src/tests/copy_test.rs:107 — removable-with-refactor (take `&mut [u8]` and pass `&mut buf[buf_pos..]` to a slice-based read, dropping the `buf.add` pointer arithmetic) — the offset is only needed because the buffer is passed as a raw pointer.

## RUSTIFY
- crates/libtransmission/src/tests/copy_test.rs:48 — `testImpl` takes `*const c_char` filenames that are only ever string literals; `&CStr` or `&str` would carry the terminator and type.
- crates/libtransmission/src/tests/copy_test.rs:57-60 — `contents.as_mut_ptr() as *mut c_void` and `contents.as_ptr() as *const c_void` with a separate length; passing `&mut contents` and `&contents` slices would remove the casts and the length argument.
- crates/libtransmission/src/tests/copy_test.rs:68-71 — `tr_sys_path_copy(..., Some(&mut error))` with `error.operator_bool()` is an out-param error; a `Result` return would remove the mutable `error` local.
- crates/libtransmission/src/tests/copy_test.rs:90 — `fillBufferFromFd(fd, bytes_remaining, buf: *mut u8, buf_len)` is pointer-plus-length; `(&mut [u8]) -> u64` would carry the length.
- crates/libtransmission/src/tests/copy_test.rs:99-118 — manual `buf_pos`/`bytes_remaining` index bookkeeping in a `while` loop; an iterator over chunks would state the progress directly.
- crates/libtransmission/src/tests/copy_test.rs:126-135 — `filesAreIdentical` uses a bool-returning `tr_file_read` with out-param buffers chained by `&&`; a `Result` return would remove the chain.
- crates/libtransmission/src/tests/copy_test.rs:48 — `testImpl` takes `&mut self` but only reads `self.base`; `&self` suffices.
- crates/libtransmission/src/tests/copy_test.rs:160-164 — `1024 * 1024 * 10` is untyped and then cast `as usize` at :164; typing the constant as `usize` removes the cast.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/copy_test.rs:90-123 — `fillBufferFromFd` is defined but never called anywhere in this file; it is a dead helper.
- crates/libtransmission/src/tests/copy_test.rs:141-151 — `CopyTest` hand-forwards `__new`, `SetUpTestSuite`, `SetUp` and `TearDown` to `base`, duplicating the fixture lifecycle of `SandboxedTest`.
- crates/libtransmission/src/tests/copy_test.rs:140 — `#[repr(C)]` on `CopyTest` has no FFI boundary to serve.
- crates/libtransmission/src/tests/copy_test.rs:50,63 — the `tr_pathbuf::new__2((&self.base.sandboxDir(), &b'/', ...))` construction is written out twice; a helper would take the filename and return the path.

## COMPLEXITY
- crates/libtransmission/src/tests/copy_test.rs:90 — `fillBufferFromFd`, one `while` with an `&&` condition (rough branch count 2), nesting depth 2.

## REWRITE?
no — the only function with real logic is dead code, and the rest is a short port; local refactors suffice.
