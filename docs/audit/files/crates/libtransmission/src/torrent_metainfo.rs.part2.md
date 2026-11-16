# crates/libtransmission/src/torrent_metainfo.rs lines 1005-2074
lines: 1070 | unsafe: 47

## BUG?
- crates/libtransmission/src/torrent_metainfo.rs:1054,1429,1496 — passes a third `true` argument to `sanitize_subpath`, while the C++ calls at lines 1053, 1427 and 1494 pass only two; confirm the Rust overload keeps upstream semantics.
- crates/libtransmission/src/torrent_metainfo.rs:1356,1496 — `file_length_`/`length_` are i64 cast with `as u64`, so a negative bencoded length wraps to a huge file size unless the Int64 handler (outside this range) rejects negatives.
- crates/libtransmission/src/torrent_metainfo.rs:1449,1452 — no check that `end >= begin`; a negative `offset_from` cast `as usize` yields an enormous length in `slice_from_raw_parts`, which is UB.
- crates/libtransmission/src/torrent_metainfo.rs:2022,2031 — the exists-check on the new filename and the rename are not atomic; a file created at the new path in between is silently overwritten.
- crates/libtransmission/src/torrent_metainfo.rs:2035,2043,2045 — on rename failure it logs "Migrated torrent file" and returns true; this mirrors upstream bug UB-torrent_metainfo-001 (kept for parity), so the failure is reported as success.

## UNSAFE
- crates/libtransmission/src/torrent_metainfo.rs:1098,1106,1126,1134,1149,1157,1166,1194,1212,1220,1226,1230,1245,1248,1356,1388,1401,1429,1435,1460,1463,1466,1469,1472,1493,1496,1504,1510,1545,1549,1579 — removable-with-refactor (handler holds `&'a mut tr_torrent_metainfo` instead of `*mut`, with one safe accessor) — every block only dereferences the raw `self.tm_` pointer to a metainfo that the handler could borrow for its lifetime.
- crates/libtransmission/src/torrent_metainfo.rs:1169,1186,1346,1379,1391,1418,1514,1517,1531,1535,1553,1562 — removable-with-refactor (handlers return `Result<_, tr_error>`, or the context carries `&mut tr_error`) — each block only writes an error code/message through the raw `context.error` out-param.
- crates/libtransmission/src/torrent_metainfo.rs:1197 — removable-with-refactor (zip `pieces_.iter_mut()` with `value.chunks_exact(20)` and `copy_from_slice` per digest) — raw byte copy into a Vec of digests whose length was set by the preceding resize.
- crates/libtransmission/src/torrent_metainfo.rs:1242 — removable-trivially (`info_hash_.copy_from_slice(value)` on the 20-byte digest array, once `tm_` is a safe reference) — a fixed-size copy done as a raw pointer copy.
- crates/libtransmission/src/torrent_metainfo.rs:1441,1452 — removable-with-refactor (keep the info dict as a borrowed `&'a [u8]` of the benc input, or as offsets, instead of `*const [u8]` plus `slice_from_raw_parts`) — pointer arithmetic over the input buffer; line 1441 is a debug-only assert.

## RUSTIFY
- crates/libtransmission/src/torrent_metainfo.rs:1169,1186,1346,1379,1391,1418,1517,1535,1562 — error codes are written through a `tr_error` out-param while the handler returns `bool`; use `Result` with a typed error.
- crates/libtransmission/src/torrent_metainfo.rs:1900-1906,1951-1957 — `if x.is_none() { &mut local } else { x.unwrap() }` is `x.unwrap_or(&mut local)`.
- crates/libtransmission/src/torrent_metainfo.rs:1410-1422 — sentinel `unwrap_or(sorted_paths.len())` plus `position` is only used to build the error; `windows(2).find(...)` returns the duplicate directly.
- crates/libtransmission/src/torrent_metainfo.rs:1049,1245,1356,1463,1469,1514,1531,1553 — transliterated C++ operator names (`operator_add_assign`, `operator_move_assign`, `operator_string_view`, `operator_bool`) instead of `+=`, `=`, `as_ref`/`Deref`, and `Option`/`Result` checks.
- crates/libtransmission/src/torrent_metainfo.rs:1843-1851 — `#[repr(C)]` on the handler with raw `*mut tr_torrent_metainfo` and `*const [u8]` fields; `#[repr(C)]` is unnecessary unless C reads this struct, and the pointers can be `&'a mut` / `&'a [u8]`.
- crates/libtransmission/src/torrent_metainfo.rs:1989 — `&info_hash_string[0..std::cmp::min(16, info_hash_string.len())]` is `&info_hash_string[..info_hash_string.len().min(16)]`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent_metainfo.rs:1586-1841 — 64 separate one-constant `impl MetainfoHandler { const X: &[u8] = sv!(...); }` blocks; a single impl block (or a `consts` module) holds the same values.
- crates/libtransmission/src/torrent_metainfo.rs:1074-1080,1280-1304 — long `||` chains of `pathIs`/`pathStartsWith` calls repeating the same prefix (`InfoKey, FilesKey, sv!("")`) and the same ignored-key list; a static table of key paths with `.iter().any(...)` removes the repetition.
- crates/libtransmission/src/torrent_metainfo.rs:1098-1245 — about 31 identical `unsafe { (*self.tm_).field = ... }` sites repeat the same deref; a single accessor covers all of them.
- crates/libtransmission/src/torrent_metainfo.rs:1928-1933 — `if name_.is_empty() { // TODO }` has an empty body and does nothing; dead branch.
- crates/libtransmission/src/torrent_metainfo.rs:1857-1879 — the `benc::Handler` impl only forwards each method to a same-named inherent method; implement the trait methods directly.
- crates/libtransmission/src/torrent_metainfo.rs:2007-2031,2062-2071 — `migrate_file` and `remove_file` each build the same two filename formats and repeat the same exists/remove/rename sequence; loop over the two formats.
- crates/libtransmission/src/torrent_metainfo.rs:1141,1849 — `encoding_` is written in `String` and never read in this file; YAGNI candidate, confirm no reader elsewhere before removing (not a feature removal).

## COMPLEXITY
- crates/libtransmission/src/torrent_metainfo.rs:1006 `MetainfoHandler::String` — about 65 branch points (18 else-if arms, a 25-term and a 7-term `pathIs` OR chain, plus nested if/else in the FileTree, Files and Pieces branches); nesting depth 4 (1041 → 1044 → 1047).
- crates/libtransmission/src/torrent_metainfo.rs:1482 `finish` — about 12 branch points; nesting depth 4 (1502 → 1505 → 1510 → 1514).

## REWRITE?
yes — the handler can hold `&mut` metainfo and return `Result`, eliminating the 47 raw-pointer unsafe sites and the C-style error out-params, and the key-path dispatch in `String` can be table-driven.
