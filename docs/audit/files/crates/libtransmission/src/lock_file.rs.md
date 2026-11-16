# crates/libtransmission/src/lock_file.rs
lines: 204 | unsafe: 0

## BUG?
- crates/libtransmission/src/lock_file.rs:141 — `try_acquire` returns `bool` without `#[must_use]`, dropping the C++ `[[nodiscard]]` from upstream line 82, so an ignored failure compiles silently (config_dir_lock.rs:122 discards it explicitly with `let _ =`).
- crates/libtransmission/src/lock_file.rs:91 — `is_held` lacks `#[must_use]`, dropping the C++ `[[nodiscard]]` from upstream line 88.
- crates/libtransmission/src/lock_file.rs:102 — `status` lacks `#[must_use]`, dropping the C++ `[[nodiscard]]` from upstream line 99.
- crates/libtransmission/src/lock_file.rs:151 — Safe `try_acquire` passes a raw pointer from `self.filename_.operator_auto()` straight into `tr_sys_file_open`; soundness relies on that pointer being NUL-terminated and on `tr_sys_file_open` being a safe wrapper.
- crates/libtransmission/src/lock_file.rs:121 — `filename_` is a mutable `tr_pathbuf`, while the C++ member at upstream line 111 is `tr_pathbuf const`; the const-ness is dropped (no mutation site exists in this file).

## UNSAFE
- none (no `unsafe` blocks, fns or impls; FFI calls at lines 151, 166, 172, 197 are made from safe fns)

## RUSTIFY
- crates/libtransmission/src/lock_file.rs:38-45 — C++ `enum class Status : uint8_t` is emulated as a newtype `tr_lock_file__Status(pub u8)` with associated consts; a `#[repr(u8)] enum` gives exhaustive matching (check numeric values against any FFI users first).
- crates/libtransmission/src/lock_file.rs:54,113,144,192,194,199 — `TR_BAD_SYS_FILE` sentinel stored in `handle_` instead of `Option<tr_sys_file_t>`, so `is_held` (line 93) is a sentinel comparison.
- crates/libtransmission/src/lock_file.rs:141-186 — `try_acquire` reports failure through a bool plus a separately stored `status_` field instead of returning `Result<(), Status>`, and the error is an out-param (`Some(&mut error)` at line 166).
- crates/libtransmission/src/lock_file.rs:151,166 — Raw flag bitmasks built by casting `.0 as i32` and OR-ing by hand instead of a typed flag set.
- crates/libtransmission/src/lock_file.rs:93,104,183 — Trailing `return` statements in tail position (clippy `needless_return`).

## DRY / YAGNI / KISS
- crates/libtransmission/src/lock_file.rs:50,90,101,140,190 — The methods of the single type `tr_lock_file` are split across five `impl tr_lock_file` blocks that mirror the C++ layout; one block would do.
- none beyond the above (no dead code in this file; `is_held`, `status`, `try_acquire` and `release` are used by crates/libtransmission/src/config_dir_lock.rs:56-67, 121-122).

## COMPLEXITY
- none (`try_acquire` at line 141 has about 4 decision points at nesting depth 2)

## REWRITE?
no — a small faithful FFI wrapper of 204 lines; targeted fixes (`#[must_use]`, a typed Status enum, `Option` handle, `Result` return) are enough.
