# crates/libtransmission/src/file.rs
lines: 783 | unsafe: 2

## BUG?
- crates/libtransmission/src/file.rs:757-768 — `tr_sys_dir_read_name` returns null for both end-of-directory and read failure; the loop treats both as success and returns the partial `filenames`, and `tr_sys_dir_close(odir, error)` at L764 can overwrite any error readdir left in `error` (same as upstream L763).
- crates/libtransmission/src/file.rs:174-175 — `last_modified_at: i64` under `#[repr(C)]` where upstream uses `time_t`, which is 32-bit on some targets; the layout diverges from the C struct if it is ever shared with C.

## UNSAFE
- crates/libtransmission/src/file.rs:773,777 — removable-with-refactor (have `tr_sys_dir_read_name` return `Option<&[u8]>` so the caller needs no `cstr_to_sv`) — the same raw name pointer is converted twice under `unsafe` only to get bytes.

## RUSTIFY
- crates/libtransmission/src/file.rs:47,50 — `tr_sys_file_t = i32` with `TR_BAD_SYS_FILE = -1` is a raw descriptor plus sentinel; `OwnedFd` or `Option<OwnedFd>` gives close-on-drop and removes the sentinel.
- crates/libtransmission/src/file.rs:53,67-68 — `tr_sys_dir_t = *mut c_void` with a null `TR_BAD_SYS_DIR` sentinel; a `Dir` RAII type or `Option<NonNull<_>>` replaces manual close.
- crates/libtransmission/src/file.rs:127-138 — `tr_sys_path_type_t(pub u8)` is an integer-as-enum with `TR_SYS_PATH_IS_*` consts; a real `enum` replaces the `+ 1` arithmetic at L132 and L134.
- crates/libtransmission/src/file.rs:151-166 — `isFile` and `isFolder` keep C++ camelCase; `is_file` and `is_dir` are the Rust names.
- crates/libtransmission/src/file.rs:186-205 — `-1` is the "unknown" sentinel for `free` and `total` (L187-189, L200); `Option<u64>` fields make unknown capacity a type.
- crates/libtransmission/src/file.rs:232,370,393,412 — the documented wrapper signatures take `char const*` C-string paths, re-exported unchanged from file_posix (L233, L371, L394, L413); `&Path` or `&[u8]` inputs are idiomatic.
- crates/libtransmission/src/file.rs:232-258,605-620 — every documented wrapper uses an optional `tr_error*` out-parameter beside a bool or nullopt result; `Result<T, tr_error>` is the Rust idiom.
- crates/libtransmission/src/file.rs:571,587,620 — documented `int flags`, `int operation` and `int permissions` take raw ints where typed flag newtypes exist (L109-116, L87-98, L118-125).
- crates/libtransmission/src/file.rs:736-740 — a literal port of `if (auto const info = ...; !info || !info->isFolder())` using `is_some()` then `unwrap()`; `is_some_and(|i| i.isFolder())` removes the unwrap, and the stray `{ }` wrapper block can go.

## DRY / YAGNI / KISS
- crates/libtransmission/src/file.rs:83-85,96-98,105-107,114-116,123-125 — five identical `#[repr(transparent)]` derive-and-newtype blocks for flag types; one macro or `bitflags!` covers them.
- crates/libtransmission/src/file.rs:278-282,315-319,376-380,399-403,626-630 — five `__2` generic overloads repeat the `.c_str().as_ptr()` forwarding; one generic over `AsRef<[u8]>` or `AsRef<Path>` replaces them.
- crates/libtransmission/src/file.rs:773,777 — `cstr_to_sv(name)` is computed twice on the same pointer; compute it once and `to_vec()` it.
- crates/libtransmission/src/file.rs:689-694 — `sv.is_empty() || *sv.first().unwrap() != b'.'` is equivalent to `!sv.starts_with(b".")`.
- crates/libtransmission/src/file.rs:280,317,378,401,628,693 — needless `return` on the tail expression of each function.
- crates/libtransmission/src/file.rs:16 — `use libc;` is a redundant import under edition 2018+.

## COMPLEXITY
- none

## REWRITE?
no — mostly a header-mirroring re-export table plus one small directory helper; the two BUG items and the L773/L777 unsafe are local fixes.
