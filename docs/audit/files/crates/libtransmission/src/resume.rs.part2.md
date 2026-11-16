# crates/libtransmission/src/resume.rs [lines 1017-2030]
lines: 1014 | unsafe: 48

## BUG?
- crates/libtransmission/src/resume.rs:1035 — `make_raw__2(&b.raw())` borrows a temporary `Vec` (bitfield.rs:575 returns an owned Vec) that is dropped when `bitfield_to_raw` returns, so the returned variant can outlive its buffer if `make_raw` keeps an unowned slice (as variant.rs:520 does); upstream has the same `make_raw(b.raw())` shape.
- crates/libtransmission/src/resume.rs:1060 — `set_raw(raw.as_ptr(), raw.len())` accepts a stored blob of any length without checking it against the bitfield's bit count (bitfield.rs:769-772 copies it as-is).
- crates/libtransmission/src/resume.rs:1231 — `time_checked` starts at `i64::MAX` and the loop at 1234 stops at `n_ll`, so a file with no per-piece offsets, or a list shorter than its piece count, is treated as checked at any mtime (same logic as upstream).
- crates/libtransmission/src/resume.rs:1238 — `base + offset` is unchecked i64 addition on file-supplied values, which panics in debug builds and wraps in release.
- crates/libtransmission/src/resume.rs:1271 — `mtimes[pos]` is an unchecked index that panics if the alignment expects more entries than `mtimes` holds (upstream's equivalent is unchecked UB).
- crates/libtransmission/src/resume.rs:1438,1484,1500 — `i.unwrap() as u64` turns a negative stored counter (corrupt, downloaded, uploaded) into a huge value instead of rejecting it.
- crates/libtransmission/src/resume.rs:1516 — `i.unwrap() as u16` silently truncates max_peers (65537 becomes 1), matching upstream's static_cast with no range check.
- crates/libtransmission/src/resume.rs:1620 — `i.unwrap() as i8` truncates before the `tr_isPriority` check, so a stored 257 is accepted as priority 1 (upstream line 1618 has the same order).
- crates/libtransmission/src/resume.rs:1654 — `i.unwrap() as tr_piece_index_t` truncates a sequential-download piece index with no range check against piece_count.

## UNSAFE
- crates/libtransmission/src/resume.rs:1141,1146,1225,1258,1269,1287,1303,1345,1371,1375,1396,1413,1425,1695,1932,1937,1942,1945,1951,1954,1957,1960,1965,1968,1971,1976,1979,1982,1990,1993,1996,1999,2002,2005,2008,2019 — removable-with-refactor (take `&tr_torrent` instead of `*mut tr_torrent` in `load_progress`, `load_from_file` and `save`, leaving FFI only at the entry point if C++ callers pass raw pointers) — each block is a read-only getter or log call through the raw pointer.
- crates/libtransmission/src/resume.rs:1438,1484,1500,1516,1577,1638,1654,1796,1827,1843,2023 — removable-with-refactor (take `&mut tr_torrent` in `load_from_file`, `set_from_ctor` and `save`) — each block calls a setter or mutates a counter, which a `&mut` parameter expresses directly.
- crates/libtransmission/src/resume.rs:1342 — removable-with-refactor (carry the error as `Option<&'static str>` instead of `*const c_char`) — the `cstr_to_sv` round trip exists only because the error is a C string pointer.

## RUSTIFY
- crates/libtransmission/src/resume.rs:1126,1365,1769,1862,1874,1884,1909 — `*mut tr_torrent` parameters drive about 47 raw dereferences; take `&mut tr_torrent` or `&tr_torrent` instead.
- crates/libtransmission/src/resume.rs:1305,1319,1333,1339 — `*const c_char` error sentinel checked with `is_null()`; use `Option<&str>` or a `Result`.
- crates/libtransmission/src/resume.rs:1296-1297 — `mtimes.as_ptr()` is passed with its length implied; pass `&[i64]`.
- crates/libtransmission/src/resume.rs:1041,1060,1068 — out-parameters `&mut tr_bitfield` and `&mut tr_variant__Map`, plus pointer-and-length `set_raw`; return the value and pass a slice.
- crates/libtransmission/src/resume.rs:1133,1382,1399,1416,1428 — `fields_t` is an integer bitmask returned as `0` for "nothing loaded"; use the bitflags type.
- crates/libtransmission/src/resume.rs:1193,1231,1234 — `i64::MAX` and `0` act as "not checked" sentinels; use `Option<i64>`.
- crates/libtransmission/src/resume.rs:1189,1234,1265-1275 — manual `while` loops indexed by `fi`, `i` and `pos`; use `enumerate()` and an iterator for the aligned list.

## DRY / YAGNI / KISS
- crates/libtransmission/src/resume.rs:1862,1874 — `use_mandatory_fields` and `use_fallback_fields` are one-line wrappers that only pick the mode; inline them into `load`.
- crates/libtransmission/src/resume.rs:1430-1758 — 14 repeated gates `if (fields & X) != 0 { if let Some(v) = map.value_if(K) { apply; fields_loaded |= X } }`; a table or helper collapses them.
- crates/libtransmission/src/resume.rs:1773-1849 — the same gate pattern is repeated five times in `set_from_ctor`.
- crates/libtransmission/src/resume.rs:1396,1413,1425 — `let tor_ref = unsafe { &*tor }` is repeated three times; hoist it once.
- crates/libtransmission/src/resume.rs:1153,1177,1186,1308,1323,1327 — `prog.unwrap()` is repeated six times after the `is_none` return at 1131; bind it once.
- crates/libtransmission/src/resume.rs:1942,1945 — `incomplete_dir()` is dereferenced twice in one check; bind it once.
- crates/libtransmission/src/resume.rs:1932-1968 — 14 `try_emplace` calls each carry their own `unsafe` deref of `tor`; one shared reference covers them.
- crates/libtransmission/src/resume.rs:1971-2008 — eight separate `unsafe { &*tor }` for the save helpers; one shared reference covers them.

## COMPLEXITY
- crates/libtransmission/src/resume.rs:1126 load_progress — about 28 branches, nesting depth 5 (for, if, while, if-let).
- crates/libtransmission/src/resume.rs:1365 load_from_file — about 35 branches (14 flag gates, 3 early returns, nested if-lets).
- crates/libtransmission/src/resume.rs:1769 set_from_ctor — about 10 branches.
- crates/libtransmission/src/resume.rs:1909 save — about 5 branches.

## REWRITE?
no — this is a faithful line-by-line port; the pointer, sentinel and gate-table fixes are local refactors, not a redesign.
