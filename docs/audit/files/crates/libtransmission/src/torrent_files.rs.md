# crates/libtransmission/src/torrent_files.rs
lines: 1209 | unsafe: 4

## BUG?
- crates/libtransmission/src/torrent_files.rs:567 — `is_junk_file` omits the upstream `__APPLE__` check that treats `._*` AppleDouble files as junk (C++ lines 571-578); the port marks it out-of-scope, but this build targets darwin, so those files are kept.
- crates/libtransmission/src/torrent_files.rs:604,648 — `find` and `has_any_local_data` are safe `pub fn`s taking a raw `*const &[u8]` that is dereferenced at line 615, so any safe caller can pass a dangling pointer; the API is unsound.
- crates/libtransmission/src/torrent_files.rs:1186-1204 — `sanitize_subpath` unconditionally truncates the last byte of `append_me` (line 1204) even when no segment was appended, so pre-existing caller content is cut; this matches C++ and is tagged UB-torrent_files-002, but the tag does not cover that case.
- crates/libtransmission/src/torrent_files.rs:202 — `total_size_` uses `wrapping_add`, silently masking u64 overflow from malformed size values rather than surfacing it (C++ also wraps, so this is a silent-overflow risk, not a port divergence).
- crates/libtransmission/src/torrent_files.rs:274 — `subpath()` uses `base_len_.wrapping_add(1)`, which would wrap to 0 and return the whole filename instead of failing if `base_len_` were `usize::MAX`; unreachable from the constructors at 623 and 633, but it hides the error.
- crates/libtransmission/src/torrent_files.rs:705-707 — the primary-MIME tie-break keeps the first maximum in map iteration order, while C++ `std::max_element` over `small::unordered_map` uses a different order, so equal-size MIME types can resolve differently.

## UNSAFE
- crates/libtransmission/src/torrent_files.rs:465 — FFI-required — converts a readdir C string from `tr_sys_dir_read_name` via `cstr_to_sv`, then copies it with `.to_vec()` before the next read.
- crates/libtransmission/src/torrent_files.rs:471 — removable-trivially — `libc::toupper` can become `u8::to_ascii_uppercase`; identical under the C locale, which is the only locale unless `setlocale` is called.
- crates/libtransmission/src/torrent_files.rs:615 — removable-with-refactor (take `&[&[u8]]` instead of `*const &[u8]` plus `n_paths`) — raw pointer dereference to read the caller's path array.
- crates/libtransmission/src/torrent_files.rs:811 — removable-with-refactor (have the `remove` callback take `&[u8]` instead of `*const c_char`, since `func_wrapper` already works on slices) — converts a C pointer back to a slice inside the callback.

## RUSTIFY
- crates/libtransmission/src/torrent_files.rs:126 — `splice(0..0, ...).for_each(drop)` is an indirect way to force the prefix insertion; a plain `splice` statement or building a new `Vec` expresses it directly.
- crates/libtransmission/src/torrent_files.rs:183-185 — manual three-way comparison closure; `ret.sort_unstable_by(|a, b| a.0.cmp(&b.0))` is equivalent because `Vec<u8>` ordering matches `std::string` `<`.
- crates/libtransmission/src/torrent_files.rs:480 — `info.is_some() && info.as_ref().unwrap().isFolder()` becomes `info.is_some_and(|i| i.isFolder())`.
- crates/libtransmission/src/torrent_files.rs:531 — `max_depth.is_none() || max_depth.unwrap() > 0` becomes `max_depth.map_or(true, |d| d > 0)`.
- crates/libtransmission/src/torrent_files.rs:549 — `if max_depth.is_some() { Some(max_depth.unwrap() - 1) } else { max_depth }` becomes `max_depth.map(|d| d - 1)`.
- crates/libtransmission/src/torrent_files.rs:612,651,678,757,875 — manual index `while` loops with `wrapping_add` counters; `(0..n).any(...)`, `for i in 0..n`, or iterator adaptors express these directly.
- crates/libtransmission/src/torrent_files.rs:589,982,1034 — `position(...).is_some()` on a constant array; `contains(&x)` is the direct form.
- crates/libtransmission/src/torrent_files.rs:1015-1022 — manual uppercase copy loop; `r#in.to_ascii_uppercase()` returns the uppercased `Vec<u8>` in one call.
- crates/libtransmission/src/torrent_files.rs:1082,1112 — `(ch as i32) == (b'/' as i32)` and `(ch as i32) <= 31` are plain `u8` comparisons.
- crates/libtransmission/src/torrent_files.rs:807,846 — callbacks typed `FnMut(*const c_char)` pass C strings through safe Rust code; `FnMut(&[u8])` would remove the pointer round-trip.
- crates/libtransmission/src/torrent_files.rs:287,374,386 — `#[repr(C)]` on Rust-only structs (`tr_torrent_files`, `file_t`, `FoundFile`) is unneeded unless C++ reads these layouts; verify before removing.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent_files.rs:56,66,76,86,96,106,116,137,147,157,169 — every method sits in its own `impl tr_torrent_files { }` block (about 40 blocks through line 1185); merge them into one impl per type.
- crates/libtransmission/src/torrent_files.rs:1031,1045 — `ReservedPrefixes` duplicates `ReservedNames` with a trailing `.`; derive the prefix check from the name list.
- crates/libtransmission/src/torrent_files.rs:221,459 — `tr_torrent_files__FileFunc` and `file_func_t` are declared, but `file_func_t` is unused in this file and `remove` uses an inline `dyn FnMut` signature instead.
- crates/libtransmission/src/torrent_files.rs:618,628,772,882,906 — the `tr_pathbuf::new__2((&parent, &b'/', x))` join is repeated inline; one helper would cover all five.
- crates/libtransmission/src/torrent_files.rs:498,534 — `is_empty_folder` and `depth_first_walk` repeat the open/read/close directory loop; a shared iterator would remove the duplication.

## COMPLEXITY
- crates/libtransmission/src/torrent_files.rs:724 `move` — about 8 branches, nesting depth 3 (for-loop, found/same-path checks, error path).
- crates/libtransmission/src/torrent_files.rs:846 `remove` — about 8 branches, nesting depth 3 (existence check, temp-dir check, move loop, top-level walk, junk pass).
- crates/libtransmission/src/torrent_files.rs:604 `find` — about 5 branches, nesting depth 3 (loop, two probes).
- crates/libtransmission/src/torrent_files.rs:528 `depth_first_walk` — about 5 branches, nesting depth 3 (folder check, open, read loop).
- crates/libtransmission/src/torrent_files.rs:671 `primary_mime_type` — about 4 branches, nesting depth 2 (loop, empty fallback, max scan).

## REWRITE?
no — the module is a mechanical transliteration of a small C++ file with a stable surface; the raw-pointer `find`/`has_any_local_data` signatures and the darwin `._` junk check can be fixed in place.
