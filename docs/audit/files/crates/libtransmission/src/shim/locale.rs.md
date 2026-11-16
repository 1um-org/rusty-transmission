# crates/libtransmission/src/shim/locale.rs
lines: 75 | unsafe: 5

## BUG?
- crates/libtransmission/src/shim/locale.rs:22 — `std_locale::new` is a safe `pub fn` that dereferences its raw `*const c_char` argument (L24, L32), so any safe caller can pass a dangling or non-NUL-terminated pointer; it should be `unsafe fn` or take `&CStr`.
- crates/libtransmission/src/shim/locale.rs:44 — the return value of `libc::setlocale(LC_ALL, name)` is ignored, so `global` reports success and returns the previous locale even when the switch failed.
- crates/libtransmission/src/shim/locale.rs:39 — `setlocale` reads and writes process-global locale state without synchronisation (L39 query, L44 set), so concurrent calls from other threads race on it; the module doc (L1-6) does not mention this.

## UNSAFE
- crates/libtransmission/src/shim/locale.rs:24,29,39,44 — FFI-required — `newlocale`, `freelocale`, and two `setlocale` calls, plus `CStr::from_ptr` on the pointer `setlocale` returns.
- crates/libtransmission/src/shim/locale.rs:32 — removable-with-refactor (take `&CStr` in `new`; `as_ptr()` then supplies the pointer for `newlocale`) — the raw-pointer `CStr::from_ptr` of the argument disappears.

## RUSTIFY
- crates/libtransmission/src/shim/locale.rs:22 — raw `*const c_char` parameter; take `&CStr` (this also fixes the BUG? above).
- crates/libtransmission/src/shim/locale.rs:14,42 — the name is stored as `Vec<u8>` and rebuilt as a `CString` with `unwrap()` at L42; storing a `CString` removes the copy and the `unwrap`, and `name()` (L49) can return `&CStr`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/locale.rs:54 — TEST-ONLY: `classic()` has no production caller; its only caller is the test at L73.

## COMPLEXITY
- none

## REWRITE?
no — the module is 75 lines and each finding is a local signature or storage change.
