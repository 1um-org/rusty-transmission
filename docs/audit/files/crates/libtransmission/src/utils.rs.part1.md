# crates/libtransmission/src/utils.rs lines 1-971
lines: 971 | unsafe: 14

## BUG?
- crates/libtransmission/src/utils.rs:776,779 — `umask(0)` then restore is process-global and races with any other thread creating files; upstream does the same at C++ lines 774-777.
- crates/libtransmission/src/utils.rs:798-806 — write loop has no zero-progress guard; if `tr_sys_file_write` returns true with `n_written == 0` the loop never terminates.
- crates/libtransmission/src/utils.rs:800-815 — on write or close failure the `.tmp.XXXXXX` file is left on disk, since nothing unlinks `tmp` before `return false`.
- crates/libtransmission/src/utils.rs:665-668 — the error check tests the caller-supplied `error` object rather than the call's result, so a stale error in that object reads as failure; upstream line 666 has the same `if (*error)` check.
- crates/libtransmission/src/utils.rs:715 — `info.size as usize` truncates a u64 on 32-bit targets with no bounds check before `resize`.
- crates/libtransmission/src/utils.rs:830,839,846 — `pub fn tr_strv_to_buf` is a safe function that writes through a raw `*mut u8` without being `unsafe fn`, so safe callers can pass an invalid pointer (soundness hole).
- crates/libtransmission/src/utils.rs:860,865 — `pub fn tr_wildmat` is safe but dereferences raw `*const c_char` arguments; same soundness hole.
- crates/libtransmission/src/utils.rs:583,590 — `pub fn tr_locale_set_global` is safe and forwards a raw `*const c_char` into `std_locale::new`; same soundness hole.

## UNSAFE
- crates/libtransmission/src/utils.rs:153,169 — removable-with-refactor (`u8::make_ascii_lowercase` / `make_ascii_uppercase` on the Vec, dropping `libc::tolower`/`toupper`) — behavior differs only for non-ASCII bytes under a non-C LC_CTYPE, which upstream's `std::tolower` would honor.
- crates/libtransmission/src/utils.rs:294,303 — removable-trivially (`std::slice::from_ref(&delim)`) — the slice borrows a live local, no unsafe is needed.
- crates/libtransmission/src/utils.rs:776,779 — FFI-required — `libc::umask` has no safe std equivalent for reading the mask.
- crates/libtransmission/src/utils.rs:782 — removable-with-refactor (`File::set_permissions` with `std::os::unix::fs::PermissionsExt` on a `File` built from the fd) — avoids a raw `fchmod`.
- crates/libtransmission/src/utils.rs:839,846 — removable-with-refactor (take `&mut [u8]` and use `copy_from_slice` plus a bounds-checked NUL write, instead of `*mut u8` with `buflen`) — only if no C caller needs the raw signature.
- crates/libtransmission/src/utils.rs:865 — FFI-required (`DoMatch` is the wildmat C call); the two raw `pattern` derefs are removable-with-refactor (take `&CStr`), which would drop the two other unsafe blocks on this line.
- crates/libtransmission/src/utils.rs:876 — FFI-required — `libc::strerror` (returns a libc-owned static buffer).
- crates/libtransmission/src/utils.rs:898 — removable-with-refactor (`u8::is_ascii_whitespace`) — differs from C `isspace` on 0x0B (`\v`), which C counts as whitespace.

## RUSTIFY
- crates/libtransmission/src/utils.rs:146-157,162-173 — C `tolower`/`toupper` loops over a Vec with unsafe calls; `make_ascii_lowercase`/`make_ascii_uppercase` is the idiomatic form.
- crates/libtransmission/src/utils.rs:189 — `sv_find` returns `usize::MAX` as the not-found sentinel; use `Option<usize>` or `contains`.
- crates/libtransmission/src/utils.rs:234-253 — `tr_compare_3way` returns an `i32` of -1/0/1; use `Ord::cmp` and `Ordering` (requires `Ord` instead of `PartialOrd`).
- crates/libtransmission/src/utils.rs:256-268 — `tr_strv_sep` uses `usize::MAX` as the not-found sentinel (lines 261, 264-265); return an `Option` or split-once style.
- crates/libtransmission/src/utils.rs:273-287,300-305 — out-param `token: &mut &[u8]` plus a bool return; return `Option<&[u8]>`.
- crates/libtransmission/src/utils.rs:647-662 — `tr_file_read` takes `&mut Vec<u8>` and `Option<&mut tr_error>` out-params and returns bool; `Result<Vec<u8>, tr_error>` removes the `local_error` dance at 652-662.
- crates/libtransmission/src/utils.rs:743 — `tr_file_save` error reporting is an out-param `Option<&mut tr_error>` plus bool; `Result<(), tr_error>` is the idiomatic form.
- crates/libtransmission/src/utils.rs:583 — raw `*const c_char` argument; `&CStr` is the safe form.
- crates/libtransmission/src/utils.rs:830-855 — `tr_strv_to_buf` takes a raw buffer and `buflen` and returns the source length; take `&mut [u8]` and return the number of bytes written.
- crates/libtransmission/src/utils.rs:871-886 — `tr_strerror` returns a raw `*const c_char` with a static "Unknown Error" fallback (884); return `Cow<str>` or `&'static str`.
- crates/libtransmission/src/utils.rs:895-900 — `Test` closure returns the `i32` from `isspace` as a predicate; a `bool` predicate is the idiomatic form.
- crates/libtransmission/src/utils.rs:932-951 — `tr_getRatio` returns the `TR_RATIO_NA` / `TR_RATIO_INF` float sentinels (944-945, 949-950); an enum or `Option<f64>` removes the magic values.
- crates/libtransmission/src/utils.rs:382-384,399-409 — the time counter is a global `static AtomicI64` updated by `tr_timeUpdate`; the C++ global is mirrored as-is, and an owned clock value would remove the global.

## DRY / YAGNI / KISS
- crates/libtransmission/src/utils.rs:676,708,726 — the same three-line `tr_logAddError!` error block is repeated verbatim in `tr_file_read`; one helper covers all three.
- crates/libtransmission/src/utils.rs:146-157,162-173 — `tr_strlower` and `tr_strupper` are the same function differing only in the libc call; one helper or the std `make_ascii_*` methods cover both.
- crates/libtransmission/src/utils.rs:56-60 — the `__!` macro expands to `($a)`, an identity macro that only exists to stand in for C's `_()`; a plain string or identity call is enough.
- crates/libtransmission/src/utils.rs:99-103 — `tr_file_save__2` is a generic overload that only forwards `AsRef<[u8]>` to `tr_file_save`; `tr_file_save` could accept `impl AsRef<[u8]>` directly.
- crates/libtransmission/src/utils.rs:961-965 — `tr_strv_convert_utf8` is a one-line forwarder to `tr_strv_replace_invalid(sv, 0xFFFD)`; it is also compiled unconditionally, while upstream guards it with `#if !(defined(__APPLE__) && defined(__clang__))` at C++ line 956.
- crates/libtransmission/src/utils.rs:155,171,252,267,285,400,409 — needless trailing `return x;` at the end of function bodies; drop the keyword.

## COMPLEXITY
- crates/libtransmission/src/utils.rs:743 (`tr_file_save`) — about 8 branches (symlink `if` with `&&`, open-temp failure, `while` plus write-failure `if`, close/`ok`/rename short-circuit), nesting depth 2.
- crates/libtransmission/src/utils.rs:647 (`tr_file_read`) — about 6 branches (default error, stat failure, `isFile` with `||`, open failure, read failure), nesting depth 2.

## REWRITE?
no — the chunk is about 1000 lines of small self-contained helpers; targeted changes (Result/Option returns, safe slice APIs, `unsafe fn` markers on raw-pointer functions) are enough and no rewrite is needed.
