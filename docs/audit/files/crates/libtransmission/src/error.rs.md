# crates/libtransmission/src/error.rs
lines: 176 | unsafe: 2

## BUG?
- crates/libtransmission/src/error.rs:147-152 — `#[repr(C)]` on `tr_error` with a `Vec<u8>` field promises a C layout that does not match upstream's `std::string` plus `int`; this is harmless only if no C code reads the struct by layout (not verified here).

## UNSAFE
- crates/libtransmission/src/error.rs:118 — removable-with-refactor (take `Option<&CStr>` in `set__3` instead of `*const c_char`) — the null check and `cstr_to_sv` exist only to turn a C string pointer into bytes.
- crates/libtransmission/src/error.rs:173 — removable-with-refactor (have `tr_strerror` return a safe string type, or take the platform message from `std::io::Error::from_raw_os_error`) — the unsafe read exists only because `tr_strerror` returns a raw pointer.

## RUSTIFY
- crates/libtransmission/src/error.rs:72-74,149-152 — error code 0 doubles as the "no error" sentinel (`code_ != 0` at L72); `Option<NonZeroI32>` or an error enum makes "no error" a type rather than a value.
- crates/libtransmission/src/error.rs:126-130 — `prefix_message` uses `splice(0..0, ...).for_each(drop)`, where `for_each(drop)` only drives the `Splice` drop; a plain `splice(0..0, prefix.iter().copied());` states the intent.
- crates/libtransmission/src/error.rs:166-175 — `set_from_errno` copies a C message from a raw errno; `std::io::Error::from_raw_os_error` supplies the platform message without a pointer read, at the cost of a changed message suffix.

## DRY / YAGNI / KISS
- crates/libtransmission/src/error.rs:27-34 — `new()` and `impl Default` duplicate each other; `#[derive(Default)]` (empty Vec, code 0) removes both.
- crates/libtransmission/src/error.rs:88-98,100-110 — `set(Vec<u8>)` and `set__2(&[u8])` repeat the same two assignments; one `impl Into<Vec<u8>>` or `AsRef<[u8]>` parameter covers both.
- crates/libtransmission/src/error.rs:40-46,100-121 — overloads are emulated by name suffix (`new__2`, `set__2`, `set__3`), a stand-in for C++ overloading that `with_code`, `From` and one generic `set` express more plainly.
- crates/libtransmission/src/error.rs:81-86 — `operator_bool` is a pure alias for `has_value` (L70-76); a candidate for removal once callers are checked (caller check not done).

## COMPLEXITY
- none

## REWRITE?
no — a 176-line error holder; the fixes are local (derive Default, drop the suffix overloads, typed "no error" and C-string input).
